using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using System.Text.Json;

namespace ArchMap.Views;

public sealed partial class GuideView
{
    sealed record Editor(string Key, string Name, bool Detected, string? Config);
    sealed record Setup(bool Changed, string? Backup);

    async Task<bool> OpenEditors()
    {
        if (project is not { } map) return false;
        try
        {
            var raw = await Engine.QueryAsync(map.MapPath, ["--repo", map.Repo, "connect"]);
            if (project != map) return false;
            var editors = raw.GetProperty("clients").Deserialize<List<Editor>>(HostClient.Json)!;
            var available = editors.Where(e => e.Detected).ToList();
            var pick = new ComboBox { ItemsSource = available.Select(e => e.Name).ToList(), SelectedIndex = available.Count > 0 ? 0 : -1,
                HorizontalAlignment = HorizontalAlignment.Stretch, Header = Tr.T("guide-editor-pick") };
            var note = Kit.Hint("");
            var path = Kit.Selectable(Kit.Mono(""));
            var prompt = new ContentDialog
            {
                Title = Tr.T("guide-connect"), CloseButtonText = Tr.T("group-cancel"),
                DefaultButton = ContentDialogButton.Close,
            };
            void Describe()
            {
                if (pick.SelectedIndex < 0) return;
                var editor = available[pick.SelectedIndex];
                var manual = editor.Config == null;
                prompt.PrimaryButtonText = Tr.T(manual ? "guide-details" : "guide-editor-save");
                note.Text = Tr.T(manual ? "guide-editor-claude" : "guide-global");
                path.Text = editor.Config ?? @"coevon --repo … --map … mcp-config --agent ""Claude Code"" --read-only";
            }
            pick.SelectionChanged += (_, _) => Describe();
            Describe();
            prompt.Content = available.Count > 0
                ? Kit.Column(12, pick, Kit.Selectable(Kit.Mono(map.Repo)), note, Kit.Disclosure(Tr.T("guide-details"), () => path))
                : Kit.Column(8, Kit.Hint(Tr.T("guide-editor-none")));
            if (await shell.ShowDialog(prompt) != ContentDialogResult.Primary || pick.SelectedIndex < 0 || project != map) return false;
            var editor = available[pick.SelectedIndex];
            if (editor.Config == null)
            {
                var config = await Engine.QueryAsync(map.MapPath, ["--repo", map.Repo, "mcp-config", "--agent", "Claude Code", "--read-only"]);
                if (project != map) return false;
                var text = JsonSerializer.Serialize(config, new JsonSerializerOptions { WriteIndented = true });
                await shell.ShowDialog(new ContentDialog
                {
                    Title = Tr.T("guide-connect"),
                    Content = Kit.Scroll(Kit.Selectable(Kit.Mono(text))),
                    CloseButtonText = Tr.T("group-cancel"),
                });
                return true;
            }
            var result = await Engine.QueryAsync(map.MapPath, ["--repo", map.Repo, "connect", "--client", editor.Key, "--apply"]);
            var setup = result.Deserialize<Setup>(HostClient.Json)!;
            var message = Tr.T(setup.Changed ? "guide-editor-saved" : "guide-editor-same");
            if (setup.Backup != null) message += "\n" + Tr.T("guide-backup", ("file", setup.Backup));
            shell.ShowMessage(message);
            return true;
        }
        catch (Exception e) when (e is Engine.LoadError or JsonException or IOException or System.ComponentModel.Win32Exception)
        {
            shell.ShowMessage(e.Message, error: true);
            return false;
        }
    }
}
