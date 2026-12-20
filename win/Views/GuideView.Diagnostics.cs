using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using System.Text.Json;

namespace ArchMap.Views;

public sealed partial class GuideView
{
    // The check is read-only. Re-reading sources may change the graph, so never
    // transfer an index-based selection to a different set of files or owners.
    public async Task ShowDiagnostics()
    {
        if (project is not { } map || guide is not { Diagnostics: { } } current) return;
        (string File, int Line)? jump = null;
        string? symptom = null;
        var dialog = new ContentDialog { Title = Tr.T("guide-diagnose"), CloseButtonText = Tr.T("library-close") };
        var header = Kit.Column(4);
        var list = Kit.Column(8);
        var scroll = Kit.Scroll(list, new Thickness(0, 0, 8, 4));
        var search = new TextBox { PlaceholderText = Tr.T("guide-diag-search"), MinWidth = 180 };
        AutomationProperties.SetAutomationId(search, "GuideDiagnosticSearch");
        AutomationProperties.SetName(search, search.PlaceholderText);
        using var cancel = new CancellationTokenSource();
        var entries = new List<GuideCheck>();
        var unseenOnly = new ToggleButton();
        var draftOnly = new ToggleButton();
        var screens = new Grid();
        var locate = Kit.Ghost("\uE721", Tr.T("guide-trace-open"), () =>
        {
            var home = screens.Children[0];
            home.Visibility = Visibility.Collapsed;
            screens.Children.Add(TracePanel(map, cancel.Token, () =>
            {
                screens.Children.RemoveAt(1);
                home.Visibility = Visibility.Visible;
            }, at => { jump = (at.File, at.Line); dialog.Hide(); }, text => { symptom = text; dialog.Hide(); }));
        });
        AutomationProperties.SetAutomationId(locate, "GuideTraceOpen");
        var filtersRow = Kit.Wrap(unseenOnly, draftOnly, locate);
        AutomationProperties.SetAutomationId(unseenOnly, "GuideDiagnosticUnobserved");
        AutomationProperties.SetAutomationId(draftOnly, "GuideDiagnosticDraft");

        UIElement Details(GuideCheck entry)
        {
            var places = Kit.Column(4);
            void Place(string key, GuideSite? site, string? method = null)
            {
                if (site == null) return;
                if (site.Line <= 0) { places.Children.Add(Kit.Mono(site.File)); return; }
                var path = $"{site.File} · {site.Line}";
                var title = Tr.T(key) + (method == null ? "" : " · " + method);
                var open = Kit.Ghost(null, title + " · " + path, () => { jump = (site.File, site.Line); dialog.Hide(); });
                open.HorizontalContentAlignment = HorizontalAlignment.Stretch;
                open.HorizontalAlignment = HorizontalAlignment.Stretch;
                open.Content = Kit.Column(2, Kit.Hint(title), Kit.Strong(path));
                places.Children.Add(open);
            }
            Place(entry.IsTranslation ? "guide-diag-translation" :
                entry.Code is "noDesktopCall" or "noSender" ? "guide-diag-receiver" : "guide-diag-source", entry.At);
            Place(entry.IsTranslation ? "guide-diag-reference" :
                entry.Code == "replyId" ? "guide-diag-reply" : "guide-diag-receiver", entry.Receiver);
            Place("guide-diag-schema", entry.Schema);
            Place("guide-diag-handler", entry.Handler);
            if (entry.Candidates != null)
                for (int j = 0; j < entry.Candidates.Length; j++)
                    Place("guide-diag-candidate", entry.Candidates[j], entry.Methods?.ElementAtOrDefault(j));
            return places;
        }

        void FilterChecks()
        {
            list.Children.Clear();
            scroll.ChangeView(null, 0, null, true);
            var query = search.Text.Trim();
            var source = unseenOnly.IsChecked == true ? current.Diagnostics?.Unobserved
                : draftOnly.IsChecked == true ? current.Diagnostics?.DraftGaps : entries;
            var found = (source ?? []).Where(e => e.Matches(query)).ToList();
            if (found.Count == 0 && (query.Length > 0 || current.Diagnostics?.TranslationFiles is not > 0))
                list.Children.Add(Kit.Hint(Tr.T(entries.Count == 0 ? "guide-diag-none" : "guide-diag-empty")));
            int cursor = 0;
            void More()
            {
                var end = Math.Min(cursor + 10, found.Count);
                while (cursor < end)
                {
                    var e = found[cursor++];
                    var name = e.Subject;
                    if (name.Length == 0)
                    {
                        var folder = Path.GetFileName(Path.GetDirectoryName(e.At.File));
                        name = string.IsNullOrEmpty(folder) ? Path.GetFileName(e.At.File) : $"{folder}/{Path.GetFileName(e.At.File)}";
                    }
                    if (e.Caller != null) name += " · " + e.Caller;
                    if (e.IsTranslation && e.Subject.Length > 0) name += " · " + Path.GetFileName(e.At.File);
                    if (e.IsTranslation && e.At.Line > 0) name += " · " + e.At.Line;
                    var tone = e.Code switch {
                        "matched" => "success",
                        "noDesktopCall" or "withoutFunctions" or "unreached" or "notIndexed" => "neutral",
                        "unknownMethod" or "missingFields" or "rejectedFields" or "typeMismatch"
                            or "invalidTranslation" or "duplicateTranslation" => "danger",
                        _ => "warn"
                    };
                    var reason = e.Methods is { Length: > 0 }
                        ? Tr.T("guide-diag-methodmismatch", ("methods", string.Join(Tr.T("list-sep"), e.Methods.Distinct())))
                        : Tr.T("guide-diag-" + e.Code.ToLowerInvariant());
                    var row = Kit.Column(3, Kit.Strong(name), Kit.Tone(tone, reason));
                    foreach (var mismatch in e.Types ?? [])
                        row.Children.Add(Kit.Hint(Tr.T("guide-diag-types", ("field", mismatch.Field),
                            ("expected", Tr.T("guide-type-" + mismatch.Expected)), ("actual", Tr.T("guide-type-" + mismatch.Actual)))));
                    if (e.Missing is { Length: > 0 })
                        row.Children.Add(Kit.Hint(Tr.T(e.IsTranslation ? "guide-diag-varmissing" : "guide-diag-missing", ("keys", string.Join(Tr.T("list-sep"), e.Missing)))));
                    if (e.Extra is { Length: > 0 })
                        row.Children.Add(Kit.Hint(Tr.T(e.IsTranslation ? "guide-diag-varextra" : "guide-diag-extra", ("keys", string.Join(Tr.T("list-sep"), e.Extra)))));
                    var fold = Kit.Disclosure(name, () => Details(e));
                    fold.Header = row;
                    AutomationProperties.SetAutomationId(fold, "GuideDiagnostic-" + cursor);
                    AutomationProperties.SetName(fold, name + " · " + reason);
                    list.Children.Add(fold);
                }
                if (cursor == found.Count) return;
                var more = Kit.Ghost("\uE70D", Tr.T("guide-more", ("count", found.Count - cursor)), () => { });
                AutomationProperties.SetAutomationId(more, "GuideDiagnosticMore");
                more.Click += (_, _) => { list.Children.Remove(more); More(); };
                list.Children.Add(more);
            }
            More();
        }

        void Show(Guide data)
        {
            var report = data.Diagnostics!;
            header.Children.Clear();
            if (report.Errors + report.Review > 0)
                header.Children.Add(Kit.Tone(report.Errors > 0 ? "danger" : "warn",
                    Tr.T("guide-diag-issues", ("errors", report.Errors), ("review", report.Review))));
            if (report.Passed + report.MatchedHttp > 0 || report.TranslationFiles == 0)
                header.Children.Add(Kit.Strong(Tr.T("guide-diag-count", ("messages", report.Passed), ("web", report.MatchedHttp))));
            if (report.TranslationFiles > 0)
                header.Children.Add(Kit.Strong(Tr.T("guide-diag-translationcount", ("files", report.TranslationFiles), ("count", report.TranslationMessages))));
            header.Children.Add(Kit.Hint(Tr.T("guide-diag-note")));
            var unseen = report.ReceiverMethods - report.ObservedMethods;
            void Option(ToggleButton button, string label, int count)
            {
                button.Visibility = count > 0 ? Visibility.Visible : Visibility.Collapsed;
                if (count == 0) button.IsChecked = false;
                button.Content = Tr.T(label, ("count", count));
            }
            Option(unseenOnly, "guide-diag-unobserved", unseen);
            Option(draftOnly, "guide-diag-draft", report.DraftGapCount);
            header.Children.Add(filtersRow);
            if (report.Truncated || unseen > (report.Unobserved?.Count ?? 0) || report.DraftGapCount > (report.DraftGaps?.Count ?? 0)
                || data.Coverage.Limited || data.Groups.Any(g => g.AffectedLimited))
                header.Children.Add(Kit.Tone("warn", Tr.T("guide-diag-limited")));
            entries.Clear();
            entries.AddRange(report.Entries);
            // HTTP evidence is already part of the graph. No second copy on the wire.
            foreach (var link in data.Links.Where(l => l.Kind == "http").DistinctBy(l => (l.File, l.Line, l.Label)))
                entries.Add(new("matched", link.Label, new(link.File, link.Line), Handler: new(link.TargetFile, link.TargetLine)));
            if (report.Unobserved != null) entries.AddRange(report.Unobserved);
            if (report.DraftGaps != null) entries.AddRange(report.DraftGaps);
            FilterChecks();
        }

        async Task<bool> Refresh()
        {
            try
            {
                var next = await Engine.ReadGuideAsync(map, cancel.Token);
                if (cancel.IsCancellationRequested) return false;
                if (map != project || guide != current) { dialog.Hide(); return false; }
                if (next?.Diagnostics == null || next.Revision != current.Revision)
                {
                    // The open host still refers to the old revision. Never use
                    // that revision's checkboxes against the newly read map.
                    chosen.Clear();
                    mode = ListMode.All;
                    filters.Children.Clear();
                    map.Features = guide = null;
                    layout.Visibility = Visibility.Collapsed;
                    status.Child = Kit.Tone("warn", Tr.T("guide-stale"));
                    count.Text = "";
                    UpdatePlan();
                    dialog.Hide();
                    return false;
                }
                var same = next.Groups.Count == current.Groups.Count && next.Groups.Zip(current.Groups)
                    .All(pair => pair.First.Id == pair.Second.Id && pair.First.Files.SequenceEqual(pair.Second.Files));
                if (!same && chosen.Count > 0)
                {
                    chosen.Clear();
                    mode = ListMode.All;
                }
                current = guide = map.Features = next;
                filters.Children.Clear();
                ShowCards();
                UpdatePlan();
                Show(next);
                if (!same) header.Children.Add(Kit.Tone("warn", Tr.T("guide-diag-changed")));
                return true;
            }
            catch (OperationCanceledException) { return false; }
            catch (Exception e) when (e is Engine.LoadError or JsonException or IOException or System.ComponentModel.Win32Exception)
            {
                if (!cancel.IsCancellationRequested)
                {
                    entries.Clear();
                    list.Children.Clear();
                    header.Children.Clear();
                    header.Children.Add(Kit.Tone("warn", Tr.T("guide-unavailable")));
                    header.Children.Add(Kit.Mono(e.Message));
                }
                return false;
            }
        }

        var refresh = Kit.Ghost("\uE72C", Tr.T("guide-diag-refresh"), Refresh);
        AutomationProperties.SetAutomationId(refresh, "GuideDiagnosticRefresh");
        search.TextChanged += (_, _) => FilterChecks();
        unseenOnly.Click += (_, _) => { draftOnly.IsChecked = false; search.Text = ""; FilterChecks(); };
        draftOnly.Click += (_, _) => { unseenOnly.IsChecked = false; search.Text = ""; FilterChecks(); };
        var top = Kit.Column(10, header, Kit.Split(search, refresh, 6));
        var panel = new Grid { RowSpacing = 10, MinWidth = 300 };
        panel.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        panel.RowDefinitions.Add(new RowDefinition());
        Grid.SetRow(scroll, 1);
        dialog.Content = Kit.Fill(screens, Kit.Fill(panel, top, scroll));
        Show(current);
        await shell.ShowDialog(dialog);
        cancel.Cancel();
        if (project == map && guide == current && jump is { } at) shell.OpenCodeAt(at.File, at.Line);
        if (project == map && guide == current && symptom != null) await SignalPanel.Show(shell, map, symptom);
    }
}
