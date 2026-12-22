// The part of the Windows notification API the window uses, shown through macOS or the Linux desktop.
using System.Diagnostics;

namespace Microsoft.Windows.AppNotifications
{
    public sealed class AppNotificationActivatedEventArgs : EventArgs;

    public sealed class AppNotification
    {
        internal List<string> Texts = [];
    }

    public sealed class AppNotificationManager
    {
        public static AppNotificationManager Default { get; } = new();
        public event Action<AppNotificationManager, AppNotificationActivatedEventArgs>? NotificationInvoked;
        public void Register() { }

        public void Show(AppNotification note)
        {
            var title = note.Texts.FirstOrDefault() ?? "Coevon";
            var body = string.Join("\n", note.Texts.Skip(1));
            var mac = OperatingSystem.IsMacOS();
            var info = new ProcessStartInfo(mac ? "/usr/bin/osascript" : "notify-send") { UseShellExecute = false, RedirectStandardOutput = true };
            // The words are arguments, never part of the script.
            foreach (var arg in mac
                ? new[] { "-e", "on run argv", "-e", "display notification (item 2 of argv) with title (item 1 of argv)", "-e", "end run", title, body }
                : ["--app-name=Coevon", "--icon=coevon", "--action=default=Coevon", "--wait", "--", title, body])
                info.ArgumentList.Add(arg);
            _ = Task.Run(async () =>
            {
                try
                {
                    using var shown = Process.Start(info);
                    if (shown == null) return;
                    var chosen = await shown.StandardOutput.ReadToEndAsync();
                    if (!mac && chosen.Trim() == "default") NotificationInvoked?.Invoke(this, new());
                }
                catch (Exception e) when (e is System.ComponentModel.Win32Exception or IOException or InvalidOperationException) { }
            });
        }
    }
}

namespace Microsoft.Windows.AppNotifications.Builder
{
    public sealed class AppNotificationBuilder
    {
        readonly AppNotification note = new();
        public AppNotificationBuilder AddText(string text) { note.Texts.Add(text); return this; }
        public AppNotificationBuilder AddArgument(string name, string value) => this;
        public AppNotification BuildNotification() => note;
    }
}
