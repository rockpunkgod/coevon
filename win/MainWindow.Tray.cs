using System.Text.Json;
using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;

namespace ArchMap;

/// <summary>
/// The assembly tray: while a new project is being put together, a bar under the page that stays as the person moves
/// between repositories. It says how many steps were taken and how many have landed, goes to the next one that has
/// not, undoes and redoes (Ctrl+Z / Ctrl+Y while it shows), and copies the assembly order.
/// </summary>
public sealed partial class MainWindow
{
    bool TrayShown => TrayHost.Visibility == Visibility.Visible;
    int trayAsked;

    async Task RefreshTray()
    {
        var mine = ++trayAsked;
        var target = assemblyTarget is { } t && File.Exists(t) ? t : null;
        JsonElement p = default;
        var ok = false;
        if (target != null && Host.Connected)
        {
            try { p = await Host.CallAsync("assemblyProgress", new { map = target }); ok = true; }
            catch (HostClient.HostError) { }
        }
        if (mine != trayAsked) return;
        if (!ok || target == null) { TrayHost.Child = null; TrayHost.Visibility = Visibility.Collapsed; return; }
        var project = Str(p, "project") is { Length: > 0 } named ? named : FolderName(target, null);
        var steps = p.GetProperty("steps").GetInt32();
        var landed = p.GetProperty("landed").GetInt32();
        var next = p.TryGetProperty("next", out var n) && n.ValueKind == JsonValueKind.String ? n.GetString() : null;
        var here = SamePath(mapPath, target);
        var said = Kit.Hint(steps == 0 ? Tr.T("tray-empty") : Tr.T("tray-count", ("steps", steps), ("landed", landed)), wrap: false);
        AutomationLive(said);
        var title = Kit.Strong(Tr.T("tray-project", ("name", project)), wrap: false);
        Button? go = null;
        if (!here)
            go = Kit.Ghost("\uE8A7", Tr.T("tray-open"), async () => { await OpenMap(target); return true; }, Tr.T("tray-open-tip"));
        else if (next != null && Data?.Has(next) == true)
            go = Kit.Ghost("\uE7C3", Tr.T("tray-next", ("id", next)), () => Reveal(next), Tr.T("tray-next-tip"));
        var undo = Kit.Ghost("\uE7A7", Tr.T("tray-undo"), () => _ = TrayUndo(true), Tr.T("tray-undo-tip"));
        undo.IsEnabled = p.GetProperty("canUndo").GetBoolean();
        var redo = Kit.Ghost("\uE7A6", Tr.T("tray-redo"), () => _ = TrayUndo(false), Tr.T("tray-redo-tip"));
        redo.IsEnabled = p.GetProperty("canRedo").GetBoolean();
        var copy = Kit.Secondary("\uE8C8", Tr.T("tray-copy"), async () =>
        {
            if (!here) await OpenMap(target);
            await CopyAssemblyOrder();
            return true;
        }, Tr.T("tray-copy-tip"));
        copy.IsEnabled = steps > 0;
        var bar = Kit.Split(Kit.Row(10, new FontIcon { Glyph = "\uE7B8", FontSize = 14 }, title, said), Kit.Row(4, go, undo, redo, copy));
        var card = Kit.Card(bar);
        card.Margin = new Thickness(8, 4, 8, 8);
        AutomationProperties.SetName(card, Tr.T("tray-name"));
        TrayHost.Child = card;
        TrayHost.Visibility = Visibility.Visible;
    }

    async Task TrayUndo(bool undo)
    {
        try
        {
            var r = await Host.CallAsync(undo ? "assemblyUndo" : "assemblyRedo");
            ShowMessage(Tr.T(undo ? "tray-undone" : "tray-redone", ("what", Str(r, undo ? "undone" : "redone"))));
        }
        catch (HostClient.HostError e) { ShowMessage(e.Message, error: true); }
        // The map file changed; an open new project reloads by itself when its file changes.
        await RefreshTray();
    }
}
