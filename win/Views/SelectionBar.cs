using System.Numerics;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Media;
using Windows.Foundation;

namespace ArchMap.Views;

/// <summary>Floats over the map while something is selected and keeps what can be done with it in one place.</summary>
public sealed partial class SelectionBar : UserControl
{
    readonly IShell shell;
    TextBlock label = null!, count = null!;
    ToggleButton down = null!, up = null!;
    Button require = null!;
    StackPanel row = null!;
    TextBlock[] secondaryLabels = [];
    readonly FrameworkElement mapArea;
    static readonly Size Unbounded = new(double.PositiveInfinity, double.PositiveInfinity);

    public SelectionBar(IShell shell, FrameworkElement mapArea)
    {
        this.shell = shell;
        this.mapArea = mapArea;
        mapArea.SizeChanged += (_, _) => Fit();
        Visibility = Visibility.Collapsed;
        Build();
        Tr.Changed += () =>
        {
            Build();
            require.Visibility = shell.Strict ? Visibility.Visible : Visibility.Collapsed;
            down.IsChecked = shell.TraceDir == "down";
            up.IsChecked = shell.TraceDir == "up";
            Fit();
        };
    }

    /// <summary>The bar's buttons, in the interface language; made again when it changes.</summary>
    void Build()
    {
        // The label and the count keep what they said; everything else is said anew.
        label = Kit.Strong(label?.Text ?? "", wrap: false);
        count = Kit.Hint(count?.Text ?? "", wrap: false);
        // The selection itself is either shown in full or hidden, not ellipsized.
        label.TextTrimming = count.TextTrimming = TextTrimming.None;
        label.Margin = new Thickness(8, 0, 4, 0);
        count.Margin = new Thickness(0, 0, 8, 0);
        label.VerticalAlignment = count.VerticalAlignment = VerticalAlignment.Center;
        down = Trace("", Tr.T("details-downstream"), "down", Tr.T("details-what-changing-would-reach"));
        // Asking is read-only and creates nothing. A requirement leads to a proposal that can be sent out as work.
        var ask = Kit.Secondary("", Tr.T("selection-ask-button"), () => _ = shell.AskAbout("Ask"), Tr.T("selection-ask-about-selection-read"));
        AutomationProperties.SetAutomationId(ask, "SelectionAsk");
        var boundary = Kit.Secondary("\uE9D9", Tr.T("boundary-title"), () =>
        {
            if (shell.Data is { } map) _ = SignalPanel.Show(shell, map, boundaries: true);
        }, Tr.T("boundary-select"));
        AutomationProperties.SetAutomationId(boundary, "SelectionBoundary");
        require = Kit.Secondary("", Tr.T("selection-raise-requirement"), () => _ = shell.AskAbout("Business"), Tr.T("selection-raise-requirement-about-selection"));
        up = Trace("", Tr.T("details-upstream"), "up", Tr.T("details-what-depends-on-u"));
        var add = Kit.Secondary("", Tr.T("details-add-do"), () => _ = shell.AddToTodo(), Tr.T("selection-add-do-list-ctrl"));
        var copy = Kit.IconButton("", Tr.T("selection-copy-change-order-ctrl"), shell.CopyBrief);
        var clear = Kit.IconButton("", Tr.T("selection-clear-selection"), shell.ClearSelection);
        // Keep the actual buttons, their automation names, tooltip and click handlers even in compact mode.
        secondaryLabels = new ButtonBase[] { down, up, ask, boundary, require, add }
            .Select(b => (TextBlock)((StackPanel)b.Content).Children[1]).ToArray();
        row = Kit.Row(4, label, count, down, up, boundary, ask, require, add, copy, clear);
        Content = new Border
        {
            Style = Res.Style("FloatingStyle"), Padding = new Thickness(8), Child = row,
            Shadow = new ThemeShadow(), Translation = new Vector3(0, 0, 32),
        };
        AutomationProperties.SetName(this, Tr.T("selection-actions-on-selection"));
    }

    void Fit()
    {
        if (Visibility != Visibility.Visible || mapArea.ActualWidth <= 0) return;
        // The host is centered in the map's column, with 16 DIP margins on both sides.
        // Account for the border's padding and stroke too. Measure unconstrained so no clipped
        // DesiredSize (or RTL offset) can masquerade as a fit.
        var available = Math.Max(0, mapArea.ActualWidth - 32 - 18);
        label.Visibility = count.Visibility = Visibility.Visible;
        foreach (var text in secondaryLabels) text.Visibility = Visibility.Visible;
        row.Measure(Unbounded);
        if (row.DesiredSize.Width <= available) return;
        foreach (var text in secondaryLabels) text.Visibility = Visibility.Collapsed;
        row.Measure(Unbounded);
        if (row.DesiredSize.Width <= available) return;
        label.Visibility = count.Visibility = Visibility.Collapsed;
    }

    ToggleButton Trace(string glyph, string text, string direction, string tip)
    {
        var button = new ToggleButton { Content = Kit.Label(glyph, text), Padding = new Thickness(8, 4, 8, 4) };
        AutomationProperties.SetAutomationId(button, direction == "down" ? "TraceDownstream" : "TraceUpstream");
        AutomationProperties.SetName(button, Tr.T(direction == "down" ? "main-trace-downstream" : "main-trace-upstream"));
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
        var wasOpen = Visibility == Visibility.Visible;
        Visibility = open ? Visibility.Visible : Visibility.Collapsed;
        if (open)
        {
            Fit();
            if (!wasOpen) Moves.Enter(this, y: 20, milliseconds: 220);
        }
    }
}
