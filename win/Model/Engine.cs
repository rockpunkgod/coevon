using ArchMap.Ui;
using System.Diagnostics;
using System.Text;
using System.Text.Json;

namespace ArchMap.Model;

/// <summary>Runs map commands through the bundled Rust engine. No Python or separate .NET install is involved.</summary>
public static class Engine
{
    static string Local => Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);

    /// <summary>
    /// This window's own data, beside the host's workspace file. The installed version's folder is never written, so going
    /// back to it finds everything as it was.
    /// </summary>
    public static string LocalBase { get; } = Path.Combine(
        Environment.GetEnvironmentVariable("ARCHMAP_DESKTOP_STATE") is { Length: > 0 } file && Path.IsPathFullyQualified(file)
            ? Path.GetDirectoryName(file)! : Path.Combine(Local, "ArchMap-v31"), "window");

    /// <summary>Where earlier versions kept each map's view. It is only read, by the same rule the host uses.</summary>
    public static string LegacyBase { get; } = FindLegacyBase();

    static string FindLegacyBase()
    {
        if (Environment.GetEnvironmentVariable("ARCHMAP_LEGACY_DATA_DIR") is { Length: > 0 } chosen && Path.IsPathFullyQualified(chosen))
            return chosen;
        try
        {
            using var doc = JsonDocument.Parse(File.ReadAllText(Path.Combine(Local, "Programs", "ArchMap", "engine.json"), Encoding.UTF8));
            if (doc.RootElement.ValueKind == JsonValueKind.Object && doc.RootElement.TryGetProperty("data_dir", out var setting) &&
                setting.ValueKind == JsonValueKind.String && setting.GetString() is { } path && Path.IsPathFullyQualified(path))
                return path;
        }
        catch (Exception error) when (error is IOException or UnauthorizedAccessException or JsonException) { }
        return Path.Combine(Local, "arch-map");
    }

    static string FindExecutable()
    {
        var chosen = Environment.GetEnvironmentVariable("ARCHMAP_CLI");
        if (!string.IsNullOrWhiteSpace(chosen) && Path.IsPathFullyQualified(chosen) && File.Exists(chosen)) return chosen;
        var bundled = Path.Combine(AppContext.BaseDirectory, "coevon.exe");
        return File.Exists(bundled) ? bundled : throw new LoadError(Tr.T("engine-installation-incomplete-archmap-exe"));
    }

    public sealed class LoadError(string message) : Exception(message);

    /// <summary>Exports and parses a map. Runs off the UI thread.</summary>
    public static async Task<MapData> LoadAsync(string mapPath, CancellationToken cancel = default, string? repo = null)
    {
        var args = new List<string> { "export" };
        if (repo != null) args.AddRange(new[] { "--repo", repo });
        var json = await RunAsync(mapPath, args, cancel);
        if (string.IsNullOrWhiteSpace(json)) throw new LoadError(Tr.T("engine-reading-map-failed-engine"));
        try { return MapData.Parse(json, mapPath); }
        catch (JsonException e) { throw new LoadError(Tr.T("engine-map-data-can-t", ("message", e.Message))); }
    }

    public static async Task AddModuleAsync(string mapPath, string id, string name, string kind, string group,
        string what, string[] code, string[] steps)
    {
        // Each option and its value occupy one argv element, including free text beginning with '-'.
        var args = new List<string> { "add-module", $"--id={id}", $"--name={name}", $"--kind={kind}",
            $"--group={group}", $"--what={what}" };
        args.AddRange(code.Select(reference => $"--code={reference}"));
        args.AddRange(steps.Select(step => $"--step={step}"));
        await RunAsync(mapPath, args, CancellationToken.None);
    }

    public static async Task<JsonElement> QueryAsync(string mapPath, IList<string> args, CancellationToken cancel = default)
    {
        using var doc = JsonDocument.Parse(await RunAsync(mapPath, args, cancel));
        return doc.RootElement.Clone();
    }

    // Large maps can carry thousands of source locations. Decode the typed
    // view off the UI thread without cloning a second JSON document.
    public static async Task<Guide?> ReadGuideAsync(MapData map, CancellationToken cancel)
    {
        var text = await RunAsync(map.MapPath, ["--repo", map.Repo, "guide"], cancel).ConfigureAwait(false);
        cancel.ThrowIfCancellationRequested();
        return JsonSerializer.Deserialize<Guide>(text, HostClient.Json);
    }

    public static Task<JsonElement> PreviewAsync(MapData map, IEnumerable<string> ids, CancellationToken cancel = default,
        IEnumerable<string>? approvals = null) =>
        QueryAsync(map.MapPath, ["--repo", map.Repo, "preview", .. ids,
            .. (approvals ?? []).Distinct().Select(id => "--approval=" + id)], cancel);

    static bool SameMap(MapData opened, string mapPath)
    {
        if (string.IsNullOrWhiteSpace(mapPath)) return false;
        var candidate = Path.GetFullPath(mapPath);
        return string.Equals(Path.GetFullPath(opened.MapPath), candidate, StringComparison.OrdinalIgnoreCase) ||
            (!string.IsNullOrWhiteSpace(opened.Doc.Map) &&
             string.Equals(Path.GetFullPath(opened.Doc.Map), candidate, StringComparison.OrdinalIgnoreCase));
    }

    public static Task<string> EditAsync(MapData opened, string currentMap, string action, object data, CancellationToken cancel = default)
    {
        if (!SameMap(opened, currentMap))
            throw new LoadError(Tr.T("engine-map-switched"));
        if (action is not ("set-criteria" or "bind-tests" or "include-function" or "exclude-function" or "decision"))
            throw new ArgumentException(Tr.T("engine-unknown-map-edit"), nameof(action));
        return RunAsync(currentMap, ["--repo", opened.Repo, action, "--expected", opened.Doc.Revision,
            "--data", JsonSerializer.Serialize(data, MapData.JsonOptions)], cancel);
    }

    public static async Task<MapDifference> DifferenceAsync(string taskMap, string repo, string baseCommit, CancellationToken cancel = default)
    {
        var value = await QueryAsync(taskMap, ["--repo", repo, "map-diff", "--since", baseCommit], cancel);
        return value.Deserialize<MapDifference>(MapData.JsonOptions)!;
    }

    public static async Task<MapDifference> ClassifyAsync(TaskActivity task, MapData opened, string code, string? step,
        CancellationToken cancel = default)
    {
        await EditAsync(opened, task.Map, step == null ? "exclude-function" : "include-function", new { step, code }, cancel);
        return await DifferenceAsync(task.Map, task.Repo, task.Base, cancel);
    }

    public static Task<JsonElement> AnswerAsync(MapData opened, ActivityEvent question, string answer, CancellationToken cancel = default)
    {
        if (!SameMap(opened, question.Map))
            throw new LoadError(Tr.T("engine-open-map-workspace-question"));
        return QueryAsync(opened.MapPath, ["--repo", opened.Repo, "answer", "--question", question.Id,
            "--answer", answer, "--expected", opened.Doc.Revision], cancel);
    }

    public static async Task<List<Basket>> ReviewProposalAsync(MapData opened, ActivityEvent proposal, bool approve,
        IReadOnlyList<ProposalItem> items, CancellationToken cancel = default)
    {
        if (!SameMap(opened, proposal.Map))
            throw new LoadError(Tr.T("engine-open-map-workspace-proposal"));
        var value = await QueryAsync(opened.MapPath, ["--repo", opened.Repo, "review-proposal", "--data",
            JsonSerializer.Serialize(new { action = approve ? "approve" : "reject", expected = proposal.Id,
                proposal = proposal.Data.GetProperty("proposal").GetString(), items }, MapData.JsonOptions)], cancel);
        var approval = value.GetProperty("id").GetString();
        var mounted = proposal.Data.GetProperty("steps").Deserialize<List<string>>() ?? [];
        return approve ? items.Select(i => new Basket { Difference = i, Approval = approval, Action = "change",
            Ids = mounted.Concat(i.Id is null ? [] : new[] { i.Id }).Distinct().ToList(),
            Note = JsonSerializer.Serialize(i, MapData.JsonOptions) }).ToList() : [];
    }

    internal static async Task<string> RunAsync(string mapPath, IList<string> args, CancellationToken cancel, string? input = null)
    {
        mapPath = Path.GetFullPath(mapPath);
        if (!File.Exists(mapPath)) throw new LoadError(Tr.T("engine-map-file-not-found", ("mapPath", mapPath)));
        var psi = new ProcessStartInfo
        {
            FileName = FindExecutable(),
            UseShellExecute = false,
            CreateNoWindow = true,
            RedirectStandardOutput = true,
            RedirectStandardError = true,
            StandardOutputEncoding = Encoding.UTF8,
            StandardErrorEncoding = Encoding.UTF8,
            WorkingDirectory = Path.GetDirectoryName(mapPath) ?? AppContext.BaseDirectory,
        };
        // The engine says its problems in the interface language.
        psi.Environment["ARCHMAP_LANGUAGE"] = Tr.Current;
        if (input != null)
        {
            // Pasted text never belongs on a command line or in a temp file.
            psi.RedirectStandardInput = true;
            psi.StandardInputEncoding = new UTF8Encoding(false);
        }
        psi.ArgumentList.Add("--map");
        psi.ArgumentList.Add(mapPath);
        foreach (var arg in args) psi.ArgumentList.Add(arg);
        using var proc = Process.Start(psi) ?? throw new LoadError(Tr.T("engine-map-engine-can-t"));
        var stdout = proc.StandardOutput.ReadToEndAsync(cancel);
        var stderr = proc.StandardError.ReadToEndAsync(cancel);
        try
        {
            if (input != null)
            {
                await proc.StandardInput.WriteAsync(input.AsMemory(), cancel);
                proc.StandardInput.Close();
            }
            await proc.WaitForExitAsync(cancel);
        }
        catch (OperationCanceledException) { try { proc.Kill(true); } catch { } throw; }
        var output = await stdout;
        var err = (await stderr).Trim();
        if (proc.ExitCode != 0)
            throw new LoadError(string.IsNullOrEmpty(err) ? Tr.T("engine-map-operation-failed-exit", ("exitCode", proc.ExitCode)) : LastLine(err));
        return output;
    }

    static string LastLine(string text)
    {
        var lines = text.Split('\n', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries);
        return lines.Length == 0 ? text : lines[^1];
    }
}
