using System.Numerics;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Media;

namespace ArchMap.Views;

/// <summary>Floats over the map while something is selected and keeps what can be done with it in one place.</summary>
public sealed partial class SelectionBar : UserControl
{
    readonly IShell shell;
    readonly TextBlock label = Kit.Strong("", wrap: false);
    readonly TextBlock count = Kit.Hint("", wrap: false);
    readonly ToggleButton down, up;
    readonly Button require;

    public SelectionBar(IShell shell)
    {
        this.shell = shell;
        Visibility = Visibility.Collapsed;
        label.MaxWidth = 160;
        label.Margin = new Thickness(8, 0, 4, 0);
        count.Margin = new Thickness(0, 0, 8, 0);
        label.VerticalAlignment = count.VerticalAlignment = VerticalAlignment.Center;
        down = Trace("", "下游", "down", "改这里会波及哪里（D）");
        // Asking is read-only and creates nothing. A requirement leads to a proposal that can be sent out as work.
        var ask = Kit.Secondary("", "问一问", () => _ = shell.AskAbout("Ask"), "就选中的部分提问，只读，不会产生任务");
        require = Kit.Secondary("", "提需求", () => _ = shell.AskAbout("Business"), "就选中的部分提一条需求，Agent 会给出可以派工的方案");
        up = Trace("", "上游", "up", "这里依赖什么（U）");
        var add = Kit.Secondary("", "加入待办", () => _ = shell.AddToTodo(), "加入待办清单（Ctrl+Enter）");
        var copy = Kit.IconButton("", "复制改动单（Ctrl+C）", shell.CopyBrief);
        var clear = Kit.IconButton("", "清除选择", shell.ClearSelection);
        Content = new Border
        {
            Style = Res.Style("FloatingStyle"), Padding = new Thickness(8), Child = Kit.Row(4, label, count, down, up, ask, require, add, copy, clear),
            Shadow = new ThemeShadow(), Translation = new Vector3(0, 0, 32),
        };
        AutomationProperties.SetName(this, "选中内容的操作");
    }

    ToggleButton Trace(string glyph, string text, string direction, string tip)
    {
        var button = new ToggleButton { Content = Kit.Label(glyph, text), Padding = new Thickness(8, 4, 8, 4) };
        AutomationProperties.SetName(button, $"追踪{text}");
        ToolTipService.SetToolTip(button, tip);
        button.Click += (_, _) => shell.SetTrace(direction);
        return button;
    }

    public void Refresh(bool onMap)
    {
        // A requirement leads to dispatch: it belongs to the strict workflow, an extension.
        require.Visibility = shell.Strict ? Visibility.Visible : Visibility.Collapsed;
        var open = onMap && shell.Sel.Count > 0;
        if (open)
        {
            label.Text = shell.Data?.Label(shell.Sel) ?? "";
            count.Text = shell.Sel.Count > 1 ? $"{shell.Sel.Count} 项" : "";
            down.IsChecked = shell.TraceDir == "down";
            up.IsChecked = shell.TraceDir == "up";
        }
        if (open == (Visibility == Visibility.Visible)) return;
        Visibility = open ? Visibility.Visible : Visibility.Collapsed;
        if (open) Moves.Enter(this, y: 20, milliseconds: 220);
    }
}
