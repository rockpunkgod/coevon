using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;

namespace ArchMap.Views;

/// <summary>
/// What waits on the person, in the host's words and order: one row per thing, saying what it is, why it is their turn and which
/// steps it concerns. A row only takes the person to the place where that thing is decided. Nothing is approved, answered or
/// merged from here.
/// </summary>
public static class DecisionsList
{
    public static string KindLabel(string kind) => kind switch
    {
        "task" => Tr.T("decisions-task"),
        "question" => Tr.T("decisions-agent-question"),
        "proposal" => Tr.T("decisions-map-proposal"),
        "requirement" => Tr.T("decisions-plan"),
        "limit" => Tr.T("decisions-limit-reached"),
        _ => Tr.T("decisions-deal-with"),
    };

    /// <summary>The steps a decision concerns, by number and title, for reading and for the screen reader.</summary>
    public static string Steps(IShell shell, DecisionItem item)
    {
        if (item.Steps.Count == 0) return "";
        var data = shell.Data;
        var names = item.Steps.Take(4).Select(id => data != null && data.Has(id) ? $"{id} {data.Title(id)}" : id);
        return Tr.T("decisions-involves") + string.Join(Tr.T("list-sep"), names) + (item.Steps.Count > 4 ? Tr.T("decisions-more", ("count", item.Steps.Count)) : "");
    }

    /// <summary>A version of the list, so a holder rebuilds it only when what it says changed.</summary>
    public static string Version(IReadOnlyList<DecisionItem> items) => KeyedStack.Version(items);

    /// <param name="fresh">Items that were not in the list last time it was shown; they light up once.</param>
    public static StackPanel Build(IShell shell, IReadOnlyList<DecisionItem> items, Action? opened = null, IReadOnlySet<string>? fresh = null)
    {
        var panel = new StackPanel { Spacing = 4 };
        foreach (var item in items)
        {
            var row = Row(shell, item, opened);
            if (fresh?.Contains(item.Key) == true) Moves.WhenShown(row, () => Moves.Changed(row));
            panel.Children.Add(row);
        }
        return panel;
    }

    /// <summary>A row on its own border, so a row whose content changed can light up without changing the button.</summary>
    public static Border Row(IShell shell, DecisionItem item, Action? opened = null) =>
        new() { CornerRadius = new CornerRadius(4), Child = Button(shell, item, opened) };

    static Button Button(IShell shell, DecisionItem item, Action? opened)
    {
        var head = Kit.Wrap(Kit.Pill(item.Tone, KindLabel(item.Kind)), Kit.Strong(item.Title));
        foreach (var child in head.Children.OfType<FrameworkElement>()) child.VerticalAlignment = VerticalAlignment.Center;
        var steps = Steps(shell, item);
        var button = new Button
        {
            Content = Kit.Column(4, head, item.Why.Length > 0 ? Kit.Hint(item.Why) : null, steps.Length > 0 ? Kit.Hint(steps) : null),
            Style = Res.Style("GhostButtonStyle"), HorizontalAlignment = HorizontalAlignment.Stretch,
            HorizontalContentAlignment = HorizontalAlignment.Left, Padding = new Thickness(12, 8, 12, 8),
        };
        AutomationProperties.SetName(button, string.Join(Tr.T("kit-duty-sep"), new[] { KindLabel(item.Kind), item.Title, item.Why, steps }.Where(s => s.Length > 0)));
        button.Click += (_, _) =>
        {
            opened?.Invoke();
            shell.OpenDecision(item);
        };
        return button;
    }
}
