using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;

namespace ArchMap;

/// <summary>
/// Letting an agent improve the map, and the person deciding what of it to keep. "让 Agent 改好" copies an order for any
/// agent; the agent hands in a whole new map beside this one. A bar above the map says when it arrives, and the update
/// comes apart into items the person takes or leaves one by one, each showing what was there and what it would become.
/// Nothing reaches the map without them, and nothing that would break the map check reaches it at all.
/// </summary>
public sealed partial class MainWindow
{
    readonly Border updateBar = new() { Visibility = Visibility.Collapsed, Margin = new Thickness(0, 8, 0, 0) };
    string? updateKey;
    ContentDialog? updateDialog;
    StackPanel? updateList;
    TextBlock? updateError;
    bool updateActed, updateTaking;

    void InitMapUpdate()
    {
        MapHeader.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        Grid.SetRow(updateBar, 2);
        Grid.SetColumnSpan(updateBar, 2);
        MapHeader.Children.Add(updateBar);
    }

    /// <summary>When the code moved on: the order that asks an agent to bring the map up to date, handed in as an update.</summary>
    public Task<bool> CopyMapFollowOrder() => CopyImproveOrder();

    /// <summary>Copies the order that asks any agent to improve this map and hand the result in beside it.</summary>
    async Task<bool> CopyImproveOrder()
    {
        try
        {
            var reply = await Host.CallAsync("improveOrder");
            if (reply.ValueKind != System.Text.Json.JsonValueKind.String) return false;
            CopyText(reply.GetString() ?? "", "已复制给 Agent 的单子。Agent 改好交来以后，改动会一条条列在地图上方，由你决定要哪些。");
            return true;
        }
        catch (HostClient.HostError e)
        {
            ShowMessage(e.Message, error: true);
            return false;
        }
    }

    MapUpdateState? Update => Data != null ? Host.Get<MapUpdateState>("mapUpdate") : null;

    /// <summary>The bar above the map while an update waits, and the open list kept in step with it.</summary>
    void ShowMapUpdate()
    {
        var update = Update;
        var items = update?.Items ?? [];
        var waiting = update != null && (items.Count > 0 || update.Problem is { Length: > 0 });
        RefreshUpdateList(update);
        if (!waiting || !OnMap)
        {
            updateBar.Visibility = Visibility.Collapsed;
            if (!waiting) updateKey = null;
            return;
        }
        updateBar.Visibility = Visibility.Visible;
        var refused = items.Where(i => i.Refused is { Length: > 0 }).ToList();
        var key = KeyedStack.Version(Data?.MapPath, items.Count, update!.Problem, refused.Count, refused.FirstOrDefault()?.Refused, Host.Connected);
        if (key == updateKey && updateBar.Child != null) return;
        updateKey = key;
        FrameworkElement words, actions;
        if (update.Problem is { Length: > 0 } problem)
        {
            words = Kit.Column(2, Kit.Strong("Agent 交来的地图更新没有通过核对"), Kit.Hint(problem));
            var drop = Kit.Ghost("\uE711", "不要它", () => Ask("leaveUpdate", new { keys = Array.Empty<string>() }), "删掉这份地图更新，地图不变");
            drop.IsEnabled = Host.Connected;
            actions = drop;
        }
        else
        {
            var column = Kit.Column(2, Kit.Strong($"Agent 交来了地图更新：{items.Count} 处改动"),
                Kit.Hint("看过再决定要哪些；不接受的不会改到地图上。接受以后地图仍要能通过核对。"));
            // What could not be taken says so here, not only in the list.
            if (refused.Count > 0) column.Children.Add(Kit.Tone("warn", $"有 {refused.Count} 处接受不了：{refused[0].Refused}"));
            words = column;
            var buttons = new[]
            {
                Kit.Primary("\uE8FD", "逐条看", OpenUpdateList),
                Kit.Secondary("\uE73E", "全部接受", () => Decide("takeUpdate", []), "接受全部改动"),
                Kit.Ghost("\uE711", "全部不要", () => Decide("leaveUpdate", []), "一处都不要，地图不变"),
            };
            foreach (var b in buttons.Skip(1)) b.IsEnabled = Host.Connected;
            actions = Kit.Row(8, buttons);
        }
        var grid = new Grid { ColumnSpacing = 12 };
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        var icon = Kit.Icon("\uE70F", 16);
        icon.VerticalAlignment = VerticalAlignment.Top;
        icon.Margin = new Thickness(0, 2, 0, 0);
        Grid.SetColumn(words, 1);
        grid.Children.Add(icon);
        grid.Children.Add(words);
        updateBar.Child = Kit.Card(Kit.Split(grid, actions));
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(updateBar, "地图更新");
    }

    /// <summary>Every item with what was there and what it would become; the person takes or leaves each one.</summary>
    async Task<bool> OpenUpdateList()
    {
        if (updateDialog != null) return false;
        updateActed = false;
        updateError = Kit.Tone("warn", "");
        updateError.Visibility = Visibility.Collapsed;
        updateList = new StackPanel { Spacing = 12 };
        var dialog = new ContentDialog
        {
            Title = "地图更新", PrimaryButtonText = "全部接受", CloseButtonText = "关闭", DefaultButton = ContentDialogButton.Close,
            Content = Kit.Column(8, updateError, new ScrollViewer { Content = updateList, MaxHeight = 560, Padding = new Thickness(0, 0, 16, 0) }),
        };
        dialog.PrimaryButtonClick += (sender, args) =>
        {
            // The dialog stays open while the items are taken; it closes by itself when none are left.
            args.Cancel = true;
            _ = Decide("takeUpdate", []);
        };
        updateDialog = dialog;
        RefreshUpdateList(Update);
        try { await ShowDialog(dialog); }
        finally { updateDialog = null; updateList = null; updateError = null; }
        return true;
    }

    /// Takes or leaves items. One at a time: a second click while one is under way does nothing. What goes wrong is said in
    /// the list when it is open, since the window's own messages are behind it.
    async Task<bool> Decide(string method, string[] keys)
    {
        if (updateTaking) return false;
        updateTaking = true;
        if (updateDialog != null) updateDialog.IsPrimaryButtonEnabled = false;
        try
        {
            await Host.CallAsync(method, new { keys });
            updateActed = true;
            if (updateError != null) updateError.Visibility = Visibility.Collapsed;
            return true;
        }
        catch (HostClient.HostError e)
        {
            if (updateError != null)
            {
                updateError.Text = e.Message;
                updateError.Visibility = Visibility.Visible;
            }
            else ShowMessage(e.Message, error: true);
            return false;
        }
        finally
        {
            updateTaking = false;
            if (updateDialog != null) updateDialog.IsPrimaryButtonEnabled = Host.Connected;
        }
    }

    void RefreshUpdateList(MapUpdateState? update)
    {
        if (updateDialog == null || updateList == null) return;
        var items = update?.Items ?? [];
        if (items.Count == 0)
        {
            // Said as it happened: all decided, the agent handed in one that does not pass, or the agent took it back.
            updateDialog.Hide();
            if (update?.Problem is { Length: > 0 } problem) ShowMessage(problem, error: true);
            else if (updateActed) ShowMessage("地图更新都处理完了。");
            else ShowMessage("Agent 收回了这份地图更新。");
            return;
        }
        updateDialog.IsPrimaryButtonEnabled = Host.Connected && !updateTaking;
        updateList.Children.Clear();
        foreach (var item in items) updateList.Children.Add(UpdateCard(item));
    }

    FrameworkElement UpdateCard(MapUpdateItem item)
    {
        FrameworkElement Side(string label, List<string> lines)
        {
            var col = new StackPanel { Spacing = 2 };
            col.Children.Add(Kit.Hint(label));
            if (lines.Count == 0) col.Children.Add(Kit.Hint("（没有）"));
            foreach (var line in lines) col.Children.Add(Kit.Selectable(Res.Text(line)));
            return col;
        }
        var sides = new Grid { ColumnSpacing = 16 };
        sides.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        sides.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        var before = Side("原来", item.Before ?? []);
        var after = Side("改成", item.After ?? []);
        Grid.SetColumn(after, 1);
        sides.Children.Add(before);
        sides.Children.Add(after);
        var take = Kit.Secondary("\uE73E", "接受", () => Decide("takeUpdate", [item.Key]), $"接受：{item.Title}");
        var leave = Kit.Ghost("\uE711", "不要", () => Decide("leaveUpdate", [item.Key]), $"不要：{item.Title}");
        take.IsEnabled = leave.IsEnabled = Host.Connected;
        var column = Kit.Column(8, Kit.Strong(item.Title), sides);
        if (item.Refused is { Length: > 0 } why) column.Children.Add(Kit.Tone("warn", why));
        column.Children.Add(Kit.Row(8, take, leave));
        Microsoft.UI.Xaml.Automation.AutomationProperties.SetName(column, item.Title);
        return Kit.Card(column);
    }
}
