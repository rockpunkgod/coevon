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
    TextBlock label = null!, count = null!;
    ToggleButton down = null!, up = null!;
    Button require = null!;

    public SelectionBar(IShell shell)
    {
        this.shell = shell;
        Visibility = Visibility.Collapsed;
        Build();
        Tr.Changed += () =>
        {
            Build();
            require.Visibility = shell.Strict ? Visibility.Visible : Visibility.Collapsed;
            down.IsChecked = shell.TraceDir == "down";
            up.IsChecked = shell.TraceDir == "up";
        };
    }

    /// <summary>The bar's buttons, in the interface language; made again when it changes.</summary>
    void Build()
    {
        // The label and the count keep what they said; everything else is said anew.
        label = Kit.Strong(label?.Text ?? "", wrap: false);
        count = Kit.Hint(count?.Text ?? "", wrap: false);
        label.MaxWidth = 160;
        label.Margin = new Thickness(8, 0, 4, 0);
        count.Margin = new Thickness(0, 0, 8, 0);
        label.VerticalAlignment = count.VerticalAlignment = VerticalAlignment.Center;
        down = Trace("", Tr.T("details-downstream"), "down", Tr.T("details-what-changing-would-reach"));
        // Asking is read-only and creates nothing. A requirement leads to a proposal that can be sent out as work.
        var ask = Kit.Secondary("", Tr.T("details-ask"), () => _ = shell.AskAbout("Ask"), Tr.T("selection-ask-about-selection-read"));
        require = Kit.Secondary("", Tr.T("selection-raise-requirement"), () => _ = shell.AskAbout("Business"), Tr.T("selection-raise-requirement-about-selection"));
        up = Trace("", Tr.T("details-upstream"), "up", Tr.T("details-what-depends-on-u"));
        var add = Kit.Secondary("", Tr.T("details-add-do"), () => _ = shell.AddToTodo(), Tr.T("selection-add-do-list-ctrl"));
        var copy = Kit.IconButton("", Tr.T("selection-copy-change-order-ctrl"), shell.CopyBrief);
        var clear = Kit.IconButton("", Tr.T("selection-clear-selection"), shell.ClearSelection);
        Content = new Border
        {
            Style = Res.Style("FloatingStyle"), Padding = new Thickness(8), Child = Kit.Row(4, label, count, down, up, ask, require, add, copy, clear),
            Shadow = new ThemeShadow(), Translation = new Vector3(0, 0, 32),
        };
        AutomationProperties.SetName(this, Tr.T("selection-actions-on-selection"));
    }

    ToggleButton Trace(string glyph, string text, string direction, string tip)
    {
        var button = new ToggleButton { Content = Kit.Label(glyph, text), Padding = new Thickness(8, 4, 8, 4) };
        AutomationProperties.SetName(button, Tr.T("selection-trace", ("text", text)));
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
            count.Text = shell.Sel.Count > 1 ? Tr.T("tasks-text-9", ("count", shell.Sel.Count)) : "";
            down.IsChecked = shell.TraceDir == "down";
            up.IsChecked = shell.TraceDir == "up";
        }
        if (open == (Visibility == Visibility.Visible)) return;
        Visibility = open ? Visibility.Visible : Visibility.Collapsed;
        if (open) Moves.Enter(this, y: 20, milliseconds: 220);
    }
}
