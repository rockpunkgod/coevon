using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;

namespace ArchMap.Views;

/// <summary>
/// What is being changed in the open checkout, whoever changes it: the person, Claude Code in a terminal, the Codex app,
/// Cursor. By step and function; then what no step owns; and when an order was copied, what falls outside what it covers,
/// so the person reviews the order's part and glances at the rest. Shown in light mode.
/// </summary>
public sealed partial class ChangesPage : UserControl
{
    readonly IShell shell;
    readonly KeyedStack rows = new(12, animate: false);
    readonly Border empty = new();
    readonly TextBlock sub = Kit.Hint("", wrap: false);
    readonly TextBlock title = Res.Text(Tr.T("changes-title"), "AppSubtitleTextBlockStyle");
    readonly ScrollViewer scroll;
    string? focus;

    public ChangesPage(IShell shell)
    {
        this.shell = shell;
        IsTabStop = true;
        UseSystemFocusVisuals = false;
        var head = Kit.Column(0, title, sub);
        head.Padding = new Thickness(24, 12, 12, 0);
        rows.MaxWidth = 960;
        rows.HorizontalAlignment = HorizontalAlignment.Left;
        scroll = Kit.Scroll(rows, new Thickness(24, 8, 24, 16));
        var grid = new Grid();
        grid.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        grid.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) });
        Grid.SetRow(scroll, 1);
        Grid.SetRow(empty, 1);
        Kit.Fill(grid, head, scroll, empty);
        Content = grid;
    }

    /// <summary>Shows a step's changes first, as when its "有改动" mark was clicked.</summary>
    public void Show(string? step)
    {
        focus = step;
        Refresh();
    }

    public void Refresh()
    {
        var d = shell.Data;
        title.Text = Tr.T("changes-title");
        var w = shell.Host.Get<WorkspaceState>("workspace");
        var map = shell.Host.Get<ProjectState>("project")?.MapState;
        var problems = map?.Problems ?? 0;
        empty.Child = null;
        sub.Text = "";
        sub.Visibility = Visibility.Collapsed;
        if (d == null) { rows.Clear(); return; }
        _ = LookForBlocked(d, KeyedStack.Version(d.MapPath, d.Doc.Revision, w));
        var cards = new List<(string Key, string Version, Func<UIElement> Build)>();
        // First: a file let in now is there for the tool's next edit.
        if (blocked is { } refused && blockedMap == d.MapPath)
            cards.Add(("blocked", KeyedStack.Version(d.MapPath, refused), () => BlockedCard(d, refused)));
        // With nothing else to say, the middle of the page says why, or a line below what was refused.
        void Nothing(string glyph, string words, string more)
        {
            if (cards.Count == 0) empty.Child = Kit.Empty(glyph, words, more);
            else cards.Add(("none", KeyedStack.Version(words, more), () => Kit.Card(Kit.Column(4, Kit.Strong(words), Kit.Hint(more)))));
            rows.Show(cards);
        }
        if (w == null || w.Problem != null)
        {
            if (w == null) Nothing("\uE895", Tr.T("changes-reading"), Tr.T("changes-reading-said"));
            else Nothing("\uE7BA", Tr.T("changes-unseen"), w.Problem!);
            return;
        }
        var steps = w.Steps ?? [];
        var outside = w.Outside ?? [];
        var incomplete = map?.CheckIncomplete == true || d.Doc.Resolved.CheckIncomplete;
        if (!incomplete && w.Files == 0 && w.Pulled == null && (problems == 0 || d.Nodes.Count == 0))
        {
            Nothing("\uE73E", Tr.T("changes-none"), Tr.T("changes-none-said"));
            return;
        }
        if (w.Files > 0)
        {
            sub.Text = Tr.T("changes-sub", ("files", w.Files), ("steps", steps.Count)) + (outside.Count > 0 ? Tr.T("changes-sub-outside", ("count", outside.Count)) : "");
            sub.Visibility = Visibility.Visible;
        }
        if (w.Pulled is { } pulled)
            cards.Add(("pulled", KeyedStack.Version(pulled.From, pulled.To, pulled.Files, pulled.Steps, d.MapPath), () => PulledCard(d, pulled)));
        if (w.Scope is { } scope && w.Files > 0)
            cards.Add(("scope", KeyedStack.Version(scope, w.OutOfScope), () => ScopeCard(scope, w.OutOfScope ?? 0)));
        var order = d.Nodes.Where(n => steps.ContainsKey(n.Id)).OrderBy(n => n.Id == focus ? 0 : 1).ToList();
        foreach (var n in order)
        {
            var list = steps[n.Id];
            var focused = n.Id == focus;
            cards.Add(("step:" + n.Id, KeyedStack.Version(n.Title, list, focused), () => StepCard(n.Id, n.Title, list, focused)));
        }
        if (outside.Count > 0)
            cards.Add(("outside", KeyedStack.Version(outside), () => OutsideCard(outside)));
        if (incomplete)
            cards.Add(("incomplete", Tr.T("check-incomplete"), () => Kit.Card(Kit.Hint(Tr.T("check-incomplete")))));
        else if (problems > 0 && d.Nodes.Count > 0)
            cards.Add(("follow", KeyedStack.Version(problems), () => FollowCard(problems)));
        rows.Show(cards);
    }

    /// <summary>What the last pull brought in: the steps it touched and their functions, until the person says they've
    /// seen it. Not uncommitted work, so it is apart from the rest.</summary>
    UIElement PulledCard(MapData d, WorkspacePulled pulled)
    {
        var steps = pulled.Steps ?? [];
        var said = Tr.T("changes-pulled-said", ("files", pulled.Files), ("steps", steps.Count)) + (pulled.Outside > 0 ? Tr.T("changes-pulled-outside", ("count", pulled.Outside)) : "");
        var col = Kit.Column(8, Kit.Split(Kit.Column(2, Kit.Strong(Tr.T("changes-pulled")), Kit.Hint(said)),
            Kit.Ghost("\uE73E", Tr.T("changes-seen"), async () =>
            {
                try { await shell.Host.CallAsync("seenPulled"); return true; }
                catch (HostClient.HostError) { return false; }
            }, Tr.T("changes-seen-tip"))));
        foreach (var n in d.Nodes.Where(n => steps.ContainsKey(n.Id)))
        {
            var names = string.Join(Tr.T("list-sep"), steps[n.Id].Select(t => t.Name).Where(x => x.Length > 0).Distinct());
            col.Children.Add(Kit.Split(Kit.Column(2, Res.Text($"{n.Id} {n.Title}"), names.Length > 0 ? Kit.Mono(names, wrap: false) : null),
                Kit.Ghost("\uE707", Tr.T("changes-on-map"), () => shell.Reveal(n.Id, "graph"), Tr.T("changes-on-map-tip"))));
        }
        return Kit.Card(col);
    }

    UIElement ScopeCard(WorkspaceScope scope, int outside)
    {
        var col = Kit.Column(6, Kit.Strong(Tr.T("changes-last-order", ("label", scope.Label))),
            Kit.Hint(Tr.T("changes-order-scope", ("files", scope.Files))),
            outside > 0
                ? Kit.Pill("warn", Tr.T("changes-out-of-scope", ("count", outside)), Tr.T("changes-out-of-scope-tip"))
                : Kit.Pill("success", Tr.T("changes-in-scope")));
        return Kit.Card(col);
    }

    UIElement StepCard(string id, string title, List<WorkspaceTouch> list, bool focused)
    {
        var col = Kit.Column(8, Kit.Split(Kit.Strong($"{id} {title}"),
            Kit.Ghost("\uE707", Tr.T("changes-on-map"), () => shell.Reveal(id, "graph"), Tr.T("changes-on-map-tip"))));
        foreach (var t in list)
        {
            var named = t.Name.Length > 0;
            var text = Kit.Column(2,
                named ? Kit.Mono(t.Name, wrap: false) : Kit.Hint(Tr.T("changes-no-function")),
                Kit.Hint(named ? Tr.T("changes-lines", ("file", t.File), ("from", t.Line.ToString()), ("to", t.EndLine.ToString())) : t.File, wrap: false));
            var actions = Kit.Row(4,
                t.InScope == false ? Kit.Pill("warn", Tr.T("changes-outside-order")) : null,
                named
                    ? Kit.Ghost("\uE8A7", Tr.T("changes-see-code"), () => shell.DrillToFunction(id, t.File, t.Name, t.Line), Tr.T("changes-see-code-tip"))
                    : Kit.Ghost("\uE8A7", Tr.T("changes-open-file"), () => shell.OpenCodeAt(t.File, 1)));
            col.Children.Add(Kit.Split(text, actions));
        }
        var card = Kit.Card(col);
        if (focused) Moves.WhenShown(card, () => card.StartBringIntoView());
        return card;
    }

    UIElement OutsideCard(List<WorkspaceFile> outside)
    {
        var col = Kit.Column(8, Kit.Strong(Tr.T("changes-off-map")), Kit.Hint(Tr.T("changes-off-map-said")));
        foreach (var f in outside)
            col.Children.Add(Kit.Split(Kit.Mono(f.File, wrap: false),
                Kit.Row(4, f.InScope == false ? Kit.Pill("warn", Tr.T("changes-outside-order")) : null,
                    Kit.Ghost("\uE8A7", Tr.T("changes-open-file"), () => shell.OpenCodeAt(f.File, 1)))));
        return Kit.Card(col);
    }

    UIElement FollowCard(int problems)
    {
        var col = Kit.Column(8, Kit.Strong(Tr.T("changes-check-problems", ("count", problems))),
            Kit.Hint(Tr.T("changes-check-said")),
            Kit.Secondary("\uE8C8", Tr.T("changes-copy-follow"), () => shell.CopyMapFollowOrder(), Tr.T("changes-copy-follow-tip")));
        return Kit.Card(col);
    }
}
