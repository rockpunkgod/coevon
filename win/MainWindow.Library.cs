using System.Text.Json;
using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;

namespace ArchMap;

/// <summary>
/// The module library: one search over every stage, step and interface of the repo group's maps, by name, description
/// and the functions a step names, in Chinese or English, with no model. A result opens its repository's map with it
/// selected.
/// </summary>
public sealed partial class MainWindow
{
    async Task ShowLibrary()
    {
        if ((Group?.Repos ?? []).Count == 0) { ShowMessage(Tr.T("library-empty-group"), error: true); return; }
        var box = new TextBox { PlaceholderText = Tr.T("library-placeholder"), MinWidth = 480 };
        AutomationProperties.SetName(box, Tr.T("library-title"));
        var status = Kit.Hint("");
        AutomationLive(status);
        var rows = new StackPanel { Spacing = 4 };
        // Steps ticked to compare side by side, in the order they were ticked.
        var picked = new List<JsonElement>();
        var compare = Kit.Secondary("\uE9D5", Tr.T("library-compare"), () => { }, Tr.T("library-compare-tip"));
        compare.IsEnabled = false;
        var dialog = new ContentDialog
        {
            Title = Tr.T("library-title"), CloseButtonText = Tr.T("library-close"), DefaultButton = ContentDialogButton.Close,
            Content = Kit.Column(12, box, Kit.Split(status, compare), new ScrollViewer { Content = rows, MaxHeight = 460 }),
        };
        void Picked()
        {
            compare.IsEnabled = picked.Count is >= 2 and <= 4;
            if (picked.Count > 0)
                status.Text = Tr.T("library-picked", ("count", picked.Count)) + (picked.Count > 4 ? Tr.T("library-picked-max") : picked.Count < 2 ? Tr.T("library-picked-more") : "");
        }
        compare.Click += async (_, _) =>
        {
            if (picked.Count is < 2 or > 4) return;
            dialog.Hide();
            await CompareSteps([.. picked]);
        };
        var asked = 0;
        async Task Run()
        {
            var query = box.Text.Trim();
            var mine = ++asked;
            if (query.Length == 0) { rows.Children.Clear(); status.Text = ""; return; }
            try
            {
                var reply = await Host.CallAsync("searchLibrary", new { query });
                if (mine != asked) return;
                rows.Children.Clear();
                var results = reply.GetProperty("results").EnumerateArray().ToList();
                status.Text = results.Count == 0 ? Tr.T("library-none") : Tr.T("library-found", ("count", results.Count));
                foreach (var r in results) rows.Children.Add(FoundRow(r, dialog, picked, Picked));
            }
            catch (HostClient.HostError e) { status.Text = e.Message; }
        }
        var timer = DispatcherQueue.CreateTimer();
        timer.Interval = TimeSpan.FromMilliseconds(250);
        timer.IsRepeating = false;
        timer.Tick += (_, _) => _ = Run();
        box.TextChanged += (_, _) => { timer.Stop(); timer.Start(); };
        dialog.Opened += (_, _) => box.Focus(FocusState.Programmatic);
        await ShowDialog(dialog);
        timer.Stop();
    }

    UIElement FoundRow(JsonElement r, ContentDialog dialog, List<JsonElement> picked, Action changed)
    {
        var (kind, repo, place, title, id) = (Str(r, "kind"), Str(r, "repo"), Str(r, "place"), Str(r, "title"), Str(r, "id"));
        var dot = new FontIcon { Glyph = "\uE91F", FontSize = 10, Foreground = RepoBrush(Str(r, "color")), VerticalAlignment = VerticalAlignment.Top, Margin = new Thickness(0, 5, 0, 0) };
        // The kind comes from the host in Chinese (it is data); it is said in the interface's language.
        var kindSaid = kind switch { "段" => Tr.T("library-kind-stage"), "步骤" => Tr.T("library-kind-step"), "接口" => Tr.T("library-kind-module"), _ => kind };
        var where = string.Join(" · ", new[] { kindSaid, repo, place }.Where(s => s.Length > 0));
        var text = Kit.Column(2, Kit.Strong(kind == "步骤" ? $"{id} {title}" : title, wrap: false), Kit.Hint(where, wrap: false),
            Str(r, "what") is { Length: > 0 } what ? Kit.Hint(what) : null);
        var row = new Button
        {
            Content = Kit.Row(8, dot, text), Style = Res.Style("GhostButtonStyle"), HorizontalAlignment = HorizontalAlignment.Stretch,
            HorizontalContentAlignment = HorizontalAlignment.Left, Padding = new Thickness(8, 6, 8, 6),
        };
        AutomationProperties.SetName(row, Tr.T("library-row-name", ("title", title), ("where", where)));
        var (map, repoPath) = (Str(r, "map"), Str(r, "repoPath"));
        row.Click += async (_, _) =>
        {
            if (map.Length == 0) return;
            dialog.Hide();
            await OpenMap(map, repoPath.Length > 0 ? repoPath : null);
            if (kind != "段" && Data?.Has(id) == true) Reveal(id);
        };
        if (kind != "步骤") return row;
        // A step can be ticked to compare it with others.
        bool Same(JsonElement e) => Str(e, "repo") == repo && Str(e, "id") == id;
        var tick = new CheckBox { MinWidth = 0, IsChecked = picked.Any(Same), VerticalAlignment = VerticalAlignment.Center };
        AutomationProperties.SetName(tick, Tr.T("library-tick", ("repo", repo), ("id", id), ("title", title)));
        // Checked and Unchecked, not Click: a screen reader toggles it without clicking.
        void Ticked()
        {
            picked.RemoveAll(Same);
            if (tick.IsChecked == true) picked.Add(r.Clone());
            changed();
        }
        tick.Checked += (_, _) => Ticked();
        tick.Unchecked += (_, _) => Ticked();
        var grid = new Grid { ColumnSpacing = 4 };
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        Grid.SetColumn(row, 1);
        grid.Children.Add(tick);
        grid.Children.Add(row);
        return grid;
    }

    ContentDialog? compareDialog;

    /// <summary>Two to four steps side by side, one column each: size, interfaces, what each takes from, tests, callers
    /// and the last change. Counts by name are approximate, and the page says so.</summary>
    async Task CompareSteps(List<JsonElement> picked)
    {
        JsonElement reply;
        try { reply = await Host.CallAsync("compareSteps", new { items = picked.Select(p => new { repo = Str(p, "repo"), step = Str(p, "id") }).ToArray() }); }
        catch (HostClient.HostError e) { ShowMessage(e.Message, error: true); return; }
        var items = reply.GetProperty("items").EnumerateArray().ToList();
        static string Listed(JsonElement e, string name) =>
            e.TryGetProperty(name, out var v) && v.ValueKind == JsonValueKind.Array && v.GetArrayLength() > 0
                ? string.Join(Tr.T("list-sep"), v.EnumerateArray().Select(x => x.GetString())) : "—";
        static int Count(JsonElement e, string name) =>
            !e.TryGetProperty(name, out var v) ? 0 : v.ValueKind switch
            {
                JsonValueKind.Number => v.GetInt32(),
                JsonValueKind.Array => v.GetArrayLength(),
                _ => 0,
            };
        var said = new (string Label, Func<JsonElement, string> Say)[]
        {
            (Tr.T("compare-size"), e => Tr.T("compare-size-said", ("files", Count(e, "files")), ("functions", Count(e, "functions")), ("lines", Count(e, "lines")))),
            (Tr.T("compare-interfaces"), e => Listed(e, "interfaces")),
            (Tr.T("compare-takes-from"), e => Listed(e, "dependsOn")),
            (Tr.T("compare-tests"), e => Count(e, "tests") > 0 ? Tr.T("compare-tests-said", ("count", Count(e, "tests"))) : Tr.T("compare-no-tests")),
            (Tr.T("compare-callers"), e => Tr.T("compare-callers-said", ("count", Count(e, "callers")))),
            (Tr.T("compare-changed"), e => Str(e, "changed") is { Length: > 0 } d ? d : "—"),
            (Tr.T("compare-license"), e => !e.TryGetProperty("license", out var l) || l.ValueKind != JsonValueKind.Object ? Tr.T("compare-no-license")
                : Str(l, "id") is { Length: > 0 } id ? id + (l.TryGetProperty("shareAlike", out var s) && s.GetBoolean() ? Tr.T("compare-share-alike") : "") : Tr.T("compare-unknown-license")),
        };
        var table = new Grid { ColumnSpacing = 16, RowSpacing = 10 };
        table.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        foreach (var _ in items) table.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star), MinWidth = 150 });
        for (int i = 0; i <= said.Length + 1; i++) table.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        void Put(FrameworkElement el, int row, int col) { Grid.SetRow(el, row); Grid.SetColumn(el, col); table.Children.Add(el); }
        for (int r = 0; r < said.Length; r++) Put(Kit.Hint(said[r].Label, wrap: false), r + 1, 0);
        for (int c = 0; c < items.Count; c++)
        {
            var e = items[c];
            var dot = new FontIcon { Glyph = "\uE91F", FontSize = 10, Foreground = RepoBrush(Str(e, "color")), VerticalAlignment = VerticalAlignment.Top, Margin = new Thickness(0, 5, 0, 0) };
            Put(Kit.Row(6, dot, Kit.Column(2, Kit.Strong($"{Str(e, "step")} {Str(e, "title")}"), Kit.Hint(Str(e, "repo"), wrap: false))), 0, c + 1);
            for (int r = 0; r < said.Length; r++)
                Put(Res.Text(said[r].Say(e)), r + 1, c + 1);
            var source = picked.FirstOrDefault(p => Str(p, "repo") == Str(e, "repo") && Str(p, "id") == Str(e, "step"));
            var (map, repoPath, id) = (Str(source, "map"), Str(source, "repoPath"), Str(e, "step"));
            var open = Kit.Ghost(null, Tr.T("compare-open"), async () =>
            {
                compareDialog?.Hide();
                if (map.Length == 0) return false;
                await OpenMap(map, repoPath.Length > 0 ? repoPath : null);
                if (Data?.Has(id) == true) Reveal(id);
                return true;
            }, Tr.T("compare-open-tip"));
            AutomationProperties.SetName(open, Tr.T("compare-open-name", ("repo", Str(e, "repo")), ("id", id)));
            Put(open, said.Length + 1, c + 1);
        }
        var dialog = new ContentDialog
        {
            Title = Tr.T("compare-title"), CloseButtonText = Tr.T("library-close"), DefaultButton = ContentDialogButton.Close,
            Content = Kit.Column(12, new ScrollViewer { Content = table, HorizontalScrollBarVisibility = ScrollBarVisibility.Auto, MaxHeight = 520 },
                Kit.Hint(Tr.T("compare-approximate"))),
        };
        dialog.Resources["ContentDialogMaxWidth"] = 1100.0;
        compareDialog = dialog;
        await ShowDialog(dialog);
        compareDialog = null;
    }
}
