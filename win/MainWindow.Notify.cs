using ArchMap.Model;
using ArchMap.Ui;
using ArchMap.Views;
using Microsoft.UI.Windowing;
using Microsoft.UI.Xaml;
using Microsoft.Windows.AppNotifications;
using Microsoft.Windows.AppNotifications.Builder;

namespace ArchMap;

/// <summary>
/// 待你决定 reaches the person when they are not looking: the count badge moves when something new arrives, a screen reader
/// hears every change of the count, and a Windows notification appears while the window is in the background. Each item is
/// announced once per project; what was already waiting when the project opened is not news.
/// </summary>
public sealed partial class MainWindow
{
    bool windowActive = true, closed;
    int? decisionsSeen;
    readonly HashSet<string> notified = [];

    // Windows has one notification registration per process, however many windows it opens.
    static bool notificationsRegistered;
    static MainWindow? notifying;

    void SetUpNotifications()
    {
        Activated += (_, e) => windowActive = e.WindowActivationState != WindowActivationState.Deactivated;
        Closed += (_, _) =>
        {
            closed = true;
            if (notifying == this) notifying = null;
        };
        // Window tests run many windows the person is not using; they turn notifications off.
        if (Environment.GetEnvironmentVariable("ARCHMAP_NOTIFY") == "0") return;
        notifying = this;
        if (notificationsRegistered) return;
        try
        {
            AppNotificationManager.Default.NotificationInvoked += OnNotificationInvoked;
            AppNotificationManager.Default.Register();
            notificationsRegistered = true;
        }
        catch (Exception) { AppNotificationManager.Default.NotificationInvoked -= OnNotificationInvoked; }
    }

    /// <summary>Arrives on a background thread, and may arrive after the window that sent it has closed.</summary>
    static void OnNotificationInvoked(AppNotificationManager sender, AppNotificationActivatedEventArgs args)
    {
        if (notifying is not { closed: false } window) return;
        window.DispatcherQueue.TryEnqueue(() => App.Guard(window.OpenFromNotification));
    }

    void OpenFromNotification()
    {
        if (closed) return;
        // Activate alone leaves a minimised window where it is.
        if (AppWindow.Presenter is OverlappedPresenter { State: OverlappedPresenterState.Minimized } presenter) presenter.Restore();
        Activate();
        // The list opens once the window has been laid out again, never over a dialog.
        DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, () => App.Guard(() =>
        {
            if (closed || DecisionsBtn.Visibility != Visibility.Visible || dialogs.CurrentCount == 0) return;
            ShowDecisions();
            decisionsFlyout.ShowAt(DecisionsBtn);
        }));
    }

    /// <summary>Called whenever the list is read.</summary>
    void DecisionsChanged(List<DecisionItem> items)
    {
        var count = items.Count;
        var before = decisionsSeen;
        decisionsSeen = count;
        if (before == null)
        {
            // What was waiting when the project opened is not news.
            foreach (var item in items) notified.Add(item.Key);
            return;
        }
        // Anything not seen before is news, even when other items were dealt with in the same moment.
        var fresh = items.Where(i => notified.Add(i.Key)).ToList();
        // Every change is said: a new count, or new items in place of ones that were dealt with.
        if (fresh.Count > 0) Kit.Announce(DecisionsBtn, Tr.T("notify-waiting-for-you-new", ("count", fresh.Count), ("count2", count)));
        else if (count != before) Kit.Announce(DecisionsBtn, count > 0 ? Tr.T("notify-waiting-for-you", ("count", count)) : Tr.T("notify-waiting-for-you-nothing"));
        if (fresh.Count == 0) return;
        Moves.Pulse(DecisionsBadge);
        if (!notificationsRegistered || notifying != this || windowActive) return;
        var first = fresh[0];
        var about = string.Join(Tr.T("graph-text-3"), new[] { first.Title, first.Why }.Where(s => !string.IsNullOrWhiteSpace(s)));
        try
        {
            var note = new AppNotificationBuilder()
                .AddText(fresh.Count == 1 ? Tr.T("notify-something-new-waiting-for", ("count", count)) : Tr.T("notify-new-things-are-waiting", ("count", fresh.Count), ("count2", count)))
                .AddText(about.Length > 0 ? about : Tr.T("notify-open-archmap-see"))
                .AddArgument("open", "decisions")
                .BuildNotification();
            AppNotificationManager.Default.Show(note);
        }
        catch (Exception) { }
    }
}
