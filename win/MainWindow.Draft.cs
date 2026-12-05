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
        ShowMessage(stages.Length == 0 ? "整张地图标为看过了，不再标草图。" : $"{string.Join("、", stages)} 段标为看过了。");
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
        var key = KeyedStack.Version(Data?.MapPath, string.Join(",", unreviewed.Order()), c?.Files, c?.Covered, c?.LeftDirs, Host.Connected);
        draftBar.Visibility = Visibility.Visible;
        if (key == draftKey && draftBar.Child != null) return;
        draftKey = key;
        var reach = c is { Files: > 0 }
            ? $"从地图上的步骤能走到 {c.Files} 个源文件中的 {c.Covered} 个（{c.Covered * 100 / c.Files}%）。"
            : "";
        var left = unreviewed.Count > 0 ? $"还有 {unreviewed.Count} 段没看过。" : "";
        var text = Kit.Column(2,
            Kit.Strong("草图：由代码推出，还没有人审过"),
            Kit.Hint($"{left}{reach}点进步骤能看到它的函数和源码。"));
        Button? outside = null;
        outside = Kit.Ghost("\uE946", "没走到的地方", () => ShowLeftOut(outside!, Draft?.Coverage), "看哪些代码地图没走到，哪些作为测试和示例放在了地图外");
        var improve = Kit.Secondary("\uE70F", "让 Agent 改好", CopyImproveOrder, "复制一张单子给你的 Agent：起中文名、写说明、调整分段；改完一条条给你审");
        improve.IsEnabled = Host.Connected;
        var all = Kit.Secondary("\uE73E", "全部看过了", () => _ = ReviewDraft(), "整张地图标为看过了，不再标草图");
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
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(draftBar, "草图说明");
    }

    /// <summary>Folders the map does not reach yet, most files first, and what was set aside on purpose.</summary>
    static void ShowLeftOut(FrameworkElement anchor, DraftCoverage? c)
    {
        var list = new StackPanel { Spacing = 6 };
        var left = c?.Left ?? [];
        if (left.Count == 0) list.Children.Add(Kit.Hint("地图上的步骤能走到全部源文件。"));
        else
        {
            list.Children.Add(Kit.Strong("顺着调用走不到的文件"));
            foreach (var l in left) list.Children.Add(Kit.Hint($"{l.Dir} · {l.Files} 个文件"));
            if (c!.LeftDirs > left.Count) list.Children.Add(Kit.Hint($"还有 {c.LeftDirs - left.Count} 个文件夹没列出。"));
        }
        if (c?.Aside is { Count: > 0 } aside)
        {
            list.Children.Add(new Border { Height = 4 });
            list.Children.Add(Kit.Strong("没画进地图的"));
            list.Children.Add(Kit.Hint(string.Join("，", aside.Select(a => $"{a.Why} {a.Files} 个文件")) + "。"));
        }
        list.Children.Add(new Border { Height = 4 });
        list.Children.Add(Kit.Hint("要把它们画进来，可以在地图上加步骤，或者让 Agent 改好这张图。"));
        var flyout = new Flyout { Content = new Border { Width = 360, Child = list }, Placement = FlyoutPlacementMode.BottomEdgeAlignedRight };
        flyout.ShowAt(anchor);
    }
}
