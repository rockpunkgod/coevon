using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using System.Text;
using System.Text.Json;

namespace ArchMap.Views;

public sealed partial class GuideView
{
    sealed record TraceLocation(string File, int Line, string State, string[] Steps, bool MoreSteps);
    sealed record TraceResult(string Revision, TraceLocation[] Locations, bool Truncated, int External);

    UIElement TracePanel(MapData map, CancellationToken cancel, Action back, Action<GuideSite> open, Action<string> signals)
    {
        var input = new TextBox
        {
            AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, Height = 102,
            PlaceholderText = Tr.T("guide-trace-paste"), IsSpellCheckEnabled = false,
            IsTextPredictionEnabled = false,
        };
        AutomationProperties.SetAutomationId(input, "GuideTraceInput");
        AutomationProperties.SetName(input, input.PlaceholderText);
        var results = Kit.Column(6);
        var scroll = Kit.Scroll(results, new Thickness(0, 0, 8, 4));

        async Task<bool> Find()
        {
            results.Children.Clear();
            var text = input.Text;
            if (Encoding.UTF8.GetByteCount(text) > 256 * 1024)
            {
                results.Children.Add(Kit.Tone("warn", Tr.T("guide-trace-long")));
                return false;
            }
            input.IsReadOnly = true;
            try
            {
                var raw = await Engine.RunAsync(map.MapPath, ["--repo", map.Repo, "locate-error"], cancel, text);
                if (cancel.IsCancellationRequested) return false;
                var trace = JsonSerializer.Deserialize<TraceResult>(raw, HostClient.Json);
                if (map != project || trace == null || trace.Revision != map.Doc.Revision)
                {
                    results.Children.Add(Kit.Tone("warn", Tr.T("guide-stale")));
                    return false;
                }
                if (trace.Locations.Length == 0)
                {
                    results.Children.Add(Kit.Hint(Tr.T("guide-trace-empty")));
                    return false;
                }
                input.Text = "";
                input.Height = 52;
                results.Children.Add(Kit.Hint(Tr.T("guide-trace-note")));
                var frames = string.Join("\n", trace.Locations.Select(x => $"File \"{x.File}\", line {x.Line}"));
                results.Children.Add(Kit.Ghost("\uE9D9", Tr.T("signals-title") + $" · {Tr.T("signals-noise")} {trace.External}", () => signals(frames)));
                if (trace.Truncated) results.Children.Add(Kit.Tone("warn", Tr.T("guide-trace-limited")));
                int index = 0;
                foreach (var at in trace.Locations)
                {
                    var path = $"{at.File} · {at.Line}";
                    if (at.State != "found")
                    {
                        results.Children.Add(Kit.Column(2, Kit.Strong(path), Kit.Tone("warn",
                            Tr.T(at.State == "outOfRange" ? "guide-trace-range" : "guide-trace-unavailable"))));
                        continue;
                    }
                    var jump = Kit.Ghost(null, path, () => open(new(at.File, at.Line)));
                    jump.HorizontalAlignment = HorizontalAlignment.Stretch;
                    jump.HorizontalContentAlignment = HorizontalAlignment.Stretch;
                    AutomationProperties.SetAutomationId(jump, "GuideTraceLocation-" + ++index);
                    var row = Kit.Column(2, Kit.Strong(path));
                    if (at.Steps.Length > 0)
                    {
                        var names = at.Steps.Select(id => map.Title(id) == id ? id : $"{map.Title(id)} ({id})");
                        var hint = Tr.T("guide-trace-steps") + " · " + string.Join(Tr.T("list-sep"), names) + (at.MoreSteps ? "…" : "");
                        var related = Kit.Hint(hint);
                        related.MaxLines = 2;
                        related.TextTrimming = TextTrimming.CharacterEllipsis;
                        ToolTipService.SetToolTip(jump, hint);
                        row.Children.Add(related);
                    }
                    jump.Content = Kit.Split(row, Kit.QuietIcon("\uE8A7"));
                    results.Children.Add(jump);
                }
                scroll.ChangeView(null, 0, null, true);
                return true;
            }
            catch (OperationCanceledException) { return false; }
            catch (Exception e) when (e is Engine.LoadError or JsonException or IOException or System.ComponentModel.Win32Exception)
            {
                if (!cancel.IsCancellationRequested) results.Children.Add(Kit.Tone("warn", Tr.T("guide-unavailable")));
                return false;
            }
            finally { input.IsReadOnly = false; }
        }

        var find = Kit.Primary("\uE721", Tr.T("guide-trace-find"), Find);
        AutomationProperties.SetAutomationId(find, "GuideTraceFind");
        var close = Kit.Ghost("\uE72B", Tr.T("guide-trace-back"), back);
        AutomationProperties.SetAutomationId(close, "GuideTraceBack");
        find.IsEnabled = false;
        // TextChanged can run after Find has already displayed the matches.
        // Clear old results synchronously, before the text is replaced.
        input.BeforeTextChanging += (_, e) =>
        {
            if (e.NewText.Length > 0) input.Height = 102;
            results.Children.Clear();
        };
        input.TextChanged += (_, _) => find.IsEnabled = !string.IsNullOrWhiteSpace(input.Text);
        var top = Kit.Column(8, Kit.Strong(Tr.T("guide-trace-open")), Kit.Hint(Tr.T("guide-trace-local")),
            input, Kit.Wrap(find, close));
        var panel = new Grid { RowSpacing = 10, MinWidth = 300 };
        panel.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        panel.RowDefinitions.Add(new RowDefinition());
        Grid.SetRow(scroll, 1);
        return Kit.Fill(panel, top, scroll);
    }
}
