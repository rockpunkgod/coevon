using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;

namespace ArchMap;

/// <summary>
/// A first map made from the code says so until the person has looked at it: a note above the map with how much code it
/// reaches and what it leaves out, "这一段看过了" for each stage in the side pane, and "全部看过了" for the whole map.
/// Looking at it is the person's own check; going below the map to the functions is how they check.
/// </summary>
public sealed partial class MainWindow
{
    readonly Border draftBar = new() { Visibility = Visibility.Collapsed, Margin = new Thickness(0, 8, 0, 0) };
    string? draftKey;
    HashSet<string> unreviewed = [];

    DraftInfo? Draft => Data != null ? Host.Get<ProjectState>("project")?.MapState?.Draft : null;

    public IReadOnlySet<string> Unreviewed => unreviewed;

    public async Task ReviewDraft(params string[] stages)
    {
        if (!await Ask("reviewDraft", new { stages })) return;
        ShowMessage(stages.Length == 0 ? Tr.T("draft-whole-map-marked-as") : Tr.T("draft-stages-marked-as-reviewed", ("join", string.Join(Tr.T("list-sep"), stages))));
    }

    void InitDraft()
    {
        MapHeader.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        MapHeader.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        Grid.SetRow(draftBar, 1);
        Grid.SetColumnSpan(draftBar, 2);
        MapHeader.Children.Add(draftBar);
    }

    /// <summary>The note above the map, and which stages carry "草图" on the map; again whenever the project changes.</summary>
    void ShowDraft()
    {
        var draft = Draft;
        var now = draft?.Unreviewed is { Count: > 0 } u ? u.ToHashSet() : [];
        if (!now.SetEquals(unreviewed))
        {
            unreviewed = now;
            graph.Refresh();
        }
        var on = draft != null && (view == "flow" || view == "graph" && !Drilling) && EmptyHost.Visibility != Visibility.Visible;
        if (!on)
        {
            draftBar.Visibility = Visibility.Collapsed;
            return;
        }
        var c = draft!.Coverage;
        var key = KeyedStack.Version(Tr.Current, Data?.MapPath, string.Join(",", unreviewed.Order()), c?.Files, c?.Covered, c?.LeftDirs, c?.Unreadable?.Count, Host.Connected);
        draftBar.Visibility = Visibility.Visible;
        if (key == draftKey && draftBar.Child != null) return;
        draftKey = key;
        var reach = c is { Files: > 0 }
            ? Tr.T("draft-map-s-steps-reach", ("files", c.Files), ("covered", c.Covered), ("files2", c.Covered * 100 / c.Files))
            : "";
        // Files the code reader stopped on were left out: say so here, and name them under "Where it doesn't reach".
        if (c?.Unreadable is { Count: > 0 } skipped) reach += Tr.T("draft-unreadable", ("count", skipped.Count));
        var left = unreviewed.Count > 0 ? Tr.T("draft-not-reviewed-yet", ("count", unreviewed.Count)) : "";
        var text = Kit.Column(2,
            Kit.Strong(Tr.T("draft-draft-worked-out-from")),
            Kit.Hint(Tr.T("draft-open-step-see-its", ("left", left), ("reach", reach))));
        Button? outside = null;
        outside = Kit.Ghost("\uE946", Tr.T("draft-where-doesn-t-reach"), () => ShowLeftOut(outside!, Draft?.Coverage), Tr.T("draft-see-which-code-map"));
        var improve = Kit.Secondary("\uE70F", Tr.T("draft-have-agent-improve"), CopyImproveOrder, Tr.T("draft-copy-order-for-your"));
        improve.IsEnabled = Host.Connected;
        var all = Kit.Secondary("\uE73E", Tr.T("draft-all-reviewed"), () => _ = ReviewDraft(), Tr.T("draft-mark-whole-map-as"));
        all.IsEnabled = Host.Connected;
        // The words wrap on a narrow window; the icon stays by the first line and the buttons at the right.
        var words = new Grid { ColumnSpacing = 12 };
        words.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        words.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        var icon = Kit.Icon("\uE7BA", 16);
        icon.VerticalAlignment = VerticalAlignment.Top;
        icon.Margin = new Thickness(0, 2, 0, 0);
        Grid.SetColumn(text, 1);
        words.Children.Add(icon);
        words.Children.Add(text);
        var row = Kit.Split(words, Kit.Row(8, outside, improve, all));
        draftBar.Child = Kit.Card(row);
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(draftBar, Tr.T("draft-about-draft"));
    }

    static string AsideLabel(string why) => why switch
    {
        "测试" => Tr.T("draft-aside-tests"),
        "示例" => Tr.T("draft-aside-examples"),
        "第三方" => Tr.T("draft-aside-others"),
        "文档" => Tr.T("draft-aside-docs"),
        "生成的" => Tr.T("draft-aside-generated"),
        "构建脚本" => Tr.T("draft-aside-build"),
        _ => why
    };

    /// <summary>Folders the map does not reach yet, most files first, and what was set aside on purpose.</summary>
    static void ShowLeftOut(FrameworkElement anchor, DraftCoverage? c)
    {
        var list = new StackPanel { Spacing = 6 };
        var left = c?.Left ?? [];
        if (left.Count == 0) list.Children.Add(Kit.Hint(Tr.T("draft-map-s-steps-reach-2")));
        else
        {
            list.Children.Add(Kit.Strong(Tr.T("draft-files-calls-don-t")));
            foreach (var l in left) list.Children.Add(Kit.Hint(Tr.T("draft-text", ("dir", l.Dir == "（仓库根目录）" ? Tr.T("draft-left-root") : l.Dir), ("files", l.Files))));
            if (c!.LeftDirs > left.Count) list.Children.Add(Kit.Hint(Tr.T("draft-not-listed", ("count", c.LeftDirs - left.Count))));
        }
        if (c?.Aside is { Count: > 0 } aside)
        {
            list.Children.Add(new Border { Height = 4 });
            list.Children.Add(Kit.Strong(Tr.T("draft-not-drawn-into-map")));
            list.Children.Add(Kit.Hint(string.Join(Tr.T("kit-duty-sep"), aside.Select(a => Tr.T("draft-text-2", ("why", AsideLabel(a.Why)), ("files", a.Files)))) + Tr.T("group-drawn-end")));
        }
        if (c?.Unreadable is { Count: > 0 } skipped)
        {
            list.Children.Add(new Border { Height = 4 });
            list.Children.Add(Kit.Strong(Tr.T("draft-unreadable-title")));
            foreach (var file in skipped.Take(8)) list.Children.Add(Kit.Hint(file));
            list.Children.Add(Kit.Hint(Tr.T("draft-unreadable-why")));
        }
        list.Children.Add(new Border { Height = 4 });
        list.Children.Add(Kit.Hint(Tr.T("draft-draw-them-in-add")));
        var flyout = new Flyout { Content = new Border { Width = 360, Child = list }, Placement = FlyoutPlacementMode.BottomEdgeAlignedRight };
        flyout.ShowAt(anchor);
    }
}
