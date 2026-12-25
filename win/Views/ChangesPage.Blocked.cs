using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using System.Text.Json;

namespace ArchMap.Views;

/// <summary>
/// The edits the guard refused the connected coding tools: what they reached for, whether the map or the code joins it to
/// what they may change, and letting such a file in.
/// </summary>
public sealed partial class ChangesPage
{
    sealed record BlockedFile(string File, int Count, string[] Ops, string? Via, bool CanAllow);
    sealed record BlockedEdits(int Count, List<BlockedFile> Connected, List<BlockedFile> Other);

    // What the guard refused, on the map it was asked for, and what it was last asked about.
    BlockedEdits? blocked;
    string? blockedMap, blockedAsked;

    /// <summary>The page is turned to: the guard may have refused something since.</summary>
    public void Opened()
    {
        blockedAsked = null;
        Refresh();
    }

    /// <summary>Asks the engine, which leaves out what has been allowed since.</summary>
    static async Task<BlockedEdits?> ReadBlocked(MapData map, params string[] more)
    {
        var raw = await Engine.QueryAsync(map.MapPath, ["--repo", map.Repo, "blocked", .. more]);
        return raw.GetProperty("blocked").Deserialize<BlockedEdits>(HostClient.Json);
    }

    /// <summary>Asks once for each state of the map and the code. A limit that can't be read says so where it is set.</summary>
    async Task LookForBlocked(MapData map, string about)
    {
        if (blockedAsked == about) return;
        blockedAsked = about;
        BlockedEdits? found = null;
        try { found = await ReadBlocked(map); }
        catch (Exception e) when (IsEngineProblem(e)) { }
        SetBlocked(map, found);
    }

    static bool IsEngineProblem(Exception e) =>
        e is Engine.LoadError or JsonException or IOException or System.ComponentModel.Win32Exception;

    void SetBlocked(MapData map, BlockedEdits? found)
    {
        var same = found == null ? blocked == null : blockedMap == map.MapPath && KeyedStack.Version(blocked) == KeyedStack.Version(found);
        if (same) return;
        (blocked, blockedMap) = (found, map.MapPath);
        Refresh();
    }

    /// <summary>All of them, with a button on each file that can be let in.</summary>
    UIElement BlockedCard(MapData map, BlockedEdits found)
    {
        var clear = Kit.Ghost("\uE75C", Tr.T("blocked-clear"), () => ChangeBlocked(map, null, "--clear"), Tr.T("blocked-clear-tip"));
        var all = Kit.Column(10, Kit.Split(Kit.Column(2, Kit.Strong(Tr.T("blocked-title")),
            Kit.Hint(Tr.T("blocked-files", ("count", found.Count), ("connected", found.Connected.Count)))), clear));
        foreach (var (tone, title, files) in new[] {
            ("warn", "viewer-blocked-connected", found.Connected), ((string?)null, "viewer-blocked-other", found.Other) })
        {
            if (files.Count == 0) continue;
            all.Children.Add(Kit.Tone(tone, Tr.T(title)));
            foreach (var f in files) all.Children.Add(BlockedRow(map, f));
        }
        all.Children.Add(Kit.Hint(Tr.T("viewer-blocked-note")));
        return Kit.Card(all);
    }

    UIElement BlockedRow(MapData map, BlockedFile f)
    {
        var said = string.Join(Tr.T("list-sep"), f.Ops.Select(OpName)) + " · " + Tr.T("viewer-blocked-times", ("count", f.Count));
        if (f.Via != null) said += " · " + Tr.T("viewer-blocked-via", ("name", f.Via));
        var words = Kit.Column(2, Kit.Selectable(Kit.Mono(f.File)), Kit.Hint(said));
        if (!f.CanAllow) return words;
        var allow = Kit.Secondary("\uE710", Tr.T("blocked-allow"), () => ChangeBlocked(map, f.File, "--allow", f.File), Tr.T("blocked-allow-tip"));
        AutomationProperties.SetAutomationId(allow, "BlockedAllow");
        return Kit.Split(words, Kit.Row(4, Kit.Ghost("\uE8A7", Tr.T("changes-open-file"), () => shell.OpenCodeAt(f.File, 1)), allow));
    }

    /// <summary>Changes the limit or the records, and shows what is left.</summary>
    async Task<bool> ChangeBlocked(MapData map, string? allowed, params string[] what)
    {
        try
        {
            var left = await ReadBlocked(map, what);
            if (allowed != null) shell.ShowMessage(Tr.T("blocked-allowed", ("file", allowed)));
            SetBlocked(map, left);
            return true;
        }
        catch (Exception e) when (IsEngineProblem(e))
        {
            shell.ShowMessage(e.Message, error: true);
            return false;
        }
    }

    static string OpName(string op) => op switch
    {
        "create" => Tr.T("viewer-blocked-create"),
        "delete" => Tr.T("viewer-blocked-delete"),
        "move" => Tr.T("viewer-blocked-move"),
        _ => Tr.T("viewer-blocked-edit"),
    };
}
