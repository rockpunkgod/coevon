using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Automation.Peers;
using Microsoft.UI.Xaml.Controls;

namespace ArchMap.Views;

/// <summary>
/// The 36-pixel strip under the title bar: what is running, for how long and what it is doing, with stop and open one click
/// away. It also says when tasks need a decision or the host is gone, and takes no space when there is nothing to say.
/// </summary>
public sealed partial class ActivityStrip : UserControl
{
    readonly IShell shell;
    readonly Grid bar = new() { Height = 36, Padding = new Thickness(16, 0, 12, 0), ColumnSpacing = 12 };
    readonly DispatcherTimer tick = new() { Interval = TimeSpan.FromSeconds(1) };
    TextBlock? clock;
    long startedAt;
    string? picked, lost;
    /// <summary>What the agent is doing. It changes with every action, and the button to stop it beside it must not.</summary>
    TextBlock? doing;
    static string Doing(RunningTask t) => t.Current ?? Tr.T("tasks-no-new-action-yet");
    string key = "";
    long dismissed, draftPickedFor;
    public CreatingState? Result { get; private set; }

    public void ShowDraftResult(CreatingState result)
    {
        Result = result;
        picked = null;
        Refresh();
        var announcement = result.State switch
        {
            "done" => Tr.T("entry-draft-ready-announce", ("name", result.Name)),
            "empty" => Tr.T("entry-draft-empty-what", ("name", result.Name)),
            _ => result.Problem
        };
        if (announcement != null) Kit.Announce(this, announcement);
    }

    public void DismissDraft(long asked)
    {
        dismissed = asked;
        if (Result?.Asked == asked) Result = null;
        Refresh();
    }

    public event Action? Reconnect;

    public ActivityStrip(IShell shell)
    {
        this.shell = shell;
        Content = bar;
        FontFamily = (Microsoft.UI.Xaml.Media.FontFamily)Application.Current.Resources["UiFont"];
        Visibility = Visibility.Collapsed;
        bar.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        bar.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        bar.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        AutomationProperties.SetLandmarkType(this, AutomationLandmarkType.Custom);
        Tr.Keep(() =>
        {
            AutomationProperties.SetName(this, Tr.T("strip-task-activity"));
            AutomationProperties.SetLocalizedLandmarkType(this, Tr.T("strip-task-activity"));
        });
        tick.Tick += (_, _) => ShowClock();
    }

    public void ShowLost(string? reason)
    {
        if (reason != null) { Result = null; dismissed = draftPickedFor = 0; }
        lost = reason;
        Refresh();
    }

    void ShowClock() { if (clock != null) clock.Text = Kit.Since(startedAt); }

    void Fill(FrameworkElement left, FrameworkElement middle, FrameworkElement right)
    {
        bar.Children.Clear();
        Grid.SetColumn(middle, 1);
        Grid.SetColumn(right, 2);
        left.VerticalAlignment = middle.VerticalAlignment = right.VerticalAlignment = VerticalAlignment.Center;
        bar.Children.Add(left);
        bar.Children.Add(middle);
        bar.Children.Add(right);
        if (Visibility == Visibility.Visible) return;
        Visibility = Visibility.Visible;
        Moves.Enter(this, y: -12, milliseconds: 200);
    }

    public void Refresh()
    {
        var running = lost == null ? shell.Host.Get<RunningState>("running")?.Tasks ?? [] : [];
        var cards = lost == null ? shell.Host.Get<TasksState>("tasks")?.Cards ?? [] : [];
        var waiting = cards.Where(c => c.Group == "waiting").ToList();
        // Only a real change rebuilds the strip, so an open menu or a focused button survives each update.
        var current = shell.Host.Get<CreatingState>("creating");
        var project = shell.Host.Get<ProjectState>("project");
        var draft = current is { Aside: true, State: "reading" or "stopping" } ? current
            : Result != null && Result.Asked == current?.Asked && Result.Asked != dismissed ? Result : null;
        if (draft is { State: "done" or "empty", Map: { } map } &&
            MainWindow.SamePath(map, project?.Map) && MainWindow.SamePath(map, shell.Data?.MapPath))
        {
            dismissed = draft.Asked;
            Result = null;
            draft = null;
        }
        if (doing != null && (running.FirstOrDefault(t => t.Id == picked) ?? running.FirstOrDefault()) is { } shown) doing.Text = Doing(shown);
        var now = KeyedStack.Version(Tr.Current, lost, running.Select(t => t with { Current = null }).ToList(), waiting, picked, draftPickedFor, draft, project?.Map, project?.Roles, dismissed);
        if (now == key) return;
        key = now;
        tick.Stop();
        clock = null;
        doing = null;
        if (lost != null)
        {
            Fill(Kit.Pill("danger", Tr.T("strip-background-service-disconnected")), Kit.Hint(lost, wrap: false),
                Kit.Secondary("", Tr.T("strip-reconnect"), () => Reconnect?.Invoke(), Tr.T("strip-reconnect-then-check-tasks")));
            return;
        }
        var rows = running.Select(t => (t.Id, $"{Tr.Data(TaskNames.Of(t.Id))} · {Tr.Data(t.Label)}")).ToList();
        var draftPill = draft?.State switch
        {
            "reading" or "stopping" => Tr.T("entry-drafting-pill"),
            "failed" => Tr.T("entry-draft-failed-pill"),
            "done" or "empty" => Tr.T("entry-draft-ready-pill"),
            _ => null
        };
        if (draft != null && draftPill != null &&
            (draftPickedFor != draft.Asked || !running.Any(t => t.Id == picked)))
        {
            var busy = draft.State is "reading" or "stopping";
            var actions = Kit.Row(4);
            string message;
            if (busy)
            {
                message = draft.State == "stopping" ? Tr.T("entry-stopping") :
                    Tr.T("entry-drafting-what", ("name", draft.Name), ("stage", Tr.T("entry-stage-" + draft.Stage)));
                actions.Children.Add(StartClock(draft.Started));
                actions.Children.Add(Kit.Ghost("\uE70D", Tr.T("entry-show-progress"), shell.ExpandDraft));
                var stop = Kit.Ghost("\uE71A", Tr.T("chat-stop"), shell.StopDraft);
                stop.IsEnabled = draft.State != "stopping";
                actions.Children.Add(stop);
            }
            else
            {
                if (draft.State == "failed")
                {
                    message = draft.Problem ?? Tr.T("entry-map-wasn-t-made");
                    if (draft.Retry) actions.Children.Add(Kit.Primary("\uE72C", Tr.T("entry-read-again"), shell.RetryDraft));
                }
                else
                {
                    message = draft.Summary is { } summary
                        ? Tr.T("entry-draft-ready-what", ("name", draft.Name), ("stages", summary.Stages), ("steps", summary.Steps))
                        : Tr.T("entry-draft-empty-what", ("name", draft.Name));
                    actions.Children.Add(Kit.Primary("\uE8A7", Tr.T("entry-open-map"), () => _ = shell.OpenDraft()));
                }
                actions.Children.Add(Kit.Ghost("\uE711", Tr.T("library-close"), () => DismissDraft(draft.Asked)));
            }
            var tone = busy ? "accent" : draft.State == "failed" ? "danger" : "success";
            Fill(Switcher(tone, draftPill, rows, waiting, draft), Kit.Hint(message, wrap: false), actions);
            return;
        }
        if (running.Count > 0)
        {
            var task = running.FirstOrDefault(t => t.Id == picked) ?? running[0];
            var taskClock = StartClock(task.StartedAt);
            // The stage goes by the name of its role, as on the task page.
            var title = Kit.Strong(task.Stage is { Length: > 0 } stage ? $"{Tr.Data(task.Label)} · {Tr.Data(shell.Host.Get<ProjectState>("project")?.RoleName(stage) ?? stage)}" : task.Label, wrap: false, ui: !string.IsNullOrEmpty(task.Stage));
            title.MaxWidth = 320;
            var what = doing = Kit.Hint(Doing(task), wrap: false);
            title.VerticalAlignment = what.VerticalAlignment = VerticalAlignment.Center;
            var middle = new Grid { ColumnSpacing = 12 };
            for (var i = 0; i < 3; i++)
                middle.ColumnDefinitions.Add(new ColumnDefinition { Width = i == 1 ? new GridLength(1, GridUnitType.Star) : GridLength.Auto });
            Grid.SetColumn(what, 1);
            Grid.SetColumn(taskClock, 2);
            Kit.Fill(middle, title, what, taskClock);
            var buttons = Kit.Row(4);
            if (task.Stoppable)
            {
                var stop = Kit.Ghost("", task.Stopping ? Tr.T("tasks-stopping") : Tr.T("strip-stop-keep"),
                    () => _ = shell.Ask("stopTask", new { task = task.Id }), Tr.T("strip-stop-round-changes-so"));
                stop.IsEnabled = !task.Stopping;
                buttons.Children.Add(stop);
            }
            buttons.Children.Add(Kit.Ghost("", Tr.T("details-view-task"), () => shell.OpenTask(task.Id)));
            Fill(Switcher("accent", Tr.T("strip-running", ("count", running.Count)), rows, waiting, draft, draftPill), middle, buttons);
            return;
        }
        if (waiting.Count > 0)
        {
            var first = waiting[0];
            Fill(Switcher("warn", Tr.T("strip-waiting-for-you", ("count", waiting.Count)), [], waiting), Kit.Hint($"{Tr.Data(first.Title ?? first.Id)} · {first.Phase}", wrap: false, ui: true),
                Kit.Ghost("", Tr.T("details-view-task"), () => shell.OpenTask(first.Id)));
            return;
        }
        bar.Children.Clear();
        Visibility = Visibility.Collapsed;
    }

    TextBlock StartClock(long started)
    {
        startedAt = started;
        clock = Kit.Mono("", wrap: false);
        clock.VerticalAlignment = VerticalAlignment.Center;
        clock.IsTextSelectionEnabled = false;
        ShowClock();
        tick.Start();
        return clock;
    }

    FrameworkElement Switcher(string tone, string text, List<(string Id, string Text)> running, List<TaskCard> waiting,
        CreatingState? draft = null, string? draftPill = null)
    {
        var pill = Kit.Pill(tone, text);
        if (running.Count + waiting.Count < (draft == null ? 2 : 1)) return pill;
        var menu = new MenuFlyout();
        if (draftPill != null)
        {
            var item = new MenuFlyoutItem { Text = draftPill };
            item.Click += (_, _) => { picked = null; Refresh(); };
            menu.Items.Add(item);
        }
        foreach (var (id, label) in running)
        {
            var item = new MenuFlyoutItem { Text = label, Icon = Kit.Icon("") };
            item.Click += (_, _) => { picked = id; draftPickedFor = draft?.Asked ?? 0; Refresh(); };
            menu.Items.Add(item);
        }
        if (running.Count > 0 && waiting.Count > 0) menu.Items.Add(new MenuFlyoutSeparator());
        foreach (var card in waiting.Take(12))
        {
            var item = new MenuFlyoutItem { Text = $"{Tr.Data(card.Title ?? card.Id)} · {card.Phase}", Icon = Kit.Icon("") };
            item.Click += (_, _) => shell.OpenTask(card.Id);
            menu.Items.Add(item);
        }
        var button = new DropDownButton
        {
            Content = pill, Flyout = menu, Padding = new Thickness(4, 4, 8, 4), MinHeight = 28, BorderThickness = new Thickness(0),
            Background = new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.Transparent),
        };
        AutomationProperties.SetName(button, Tr.T("strip-switch-task", ("text", text)));
        return button;
    }
}
