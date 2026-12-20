using ArchMap.Ui;
using System.Diagnostics;
using System.Text;
using System.Text.Encodings.Web;
using System.Text.Json;
using Microsoft.UI.Dispatching;

namespace ArchMap.Model;

/// <summary>
/// Talks to archmap-host, which owns projects, the to-do list, dispatch, tasks and conversations. Every rule lives there;
/// the window only shows what it sends and passes on what the user decides. Closing its input ends the process, and it
/// stops running agents first. All events are raised on the UI thread.
/// </summary>
public sealed class HostClient : IDisposable
{
    const int Protocol = 1;

    public static readonly JsonSerializerOptions Json = new()
    {
        PropertyNamingPolicy = JsonNamingPolicy.CamelCase,
        PropertyNameCaseInsensitive = true,
        Encoder = JavaScriptEncoder.UnsafeRelaxedJsonEscaping,
    };

    public sealed class HostError(string message) : Exception(message);

    readonly DispatcherQueue queue;
    readonly Dictionary<string, JsonElement> state = [];
    readonly Dictionary<long, TaskCompletionSource<JsonElement>> waiting = [];
    readonly object gate = new();
    Process? process;
    long nextId;
    bool closing;

    /// <summary>One scope changed. Read it with <see cref="Get{T}"/>.</summary>
    public event Action<string>? Changed;
    public event Action<string, string>? Message;
    public event Action<string>? Copy;
    public event Action<string, bool>? Navigate;
    /// <summary>The process ended on its own. Running work has been stopped and recorded by then.</summary>
    public event Action<string>? Lost;

    public bool Connected { get; private set; }

    public HostClient(DispatcherQueue queue) => this.queue = queue;

    static string FindExecutable()
    {
        var chosen = Environment.GetEnvironmentVariable("ARCHMAP_HOST");
        if (!string.IsNullOrWhiteSpace(chosen) && Path.IsPathFullyQualified(chosen) && File.Exists(chosen)) return chosen;
        var bundled = Path.Combine(AppContext.BaseDirectory, "coevon-host.exe");
        return File.Exists(bundled) ? bundled : throw new HostError(Tr.T("host-installation-incomplete-archmap-host"));
    }

    /// <summary>Starts the process and waits until it speaks the expected protocol.</summary>
    public async Task StartAsync()
    {
        if (Connected) return;
        var info = new ProcessStartInfo(FindExecutable())
        {
            UseShellExecute = false, CreateNoWindow = true, WorkingDirectory = AppContext.BaseDirectory,
            RedirectStandardInput = true, RedirectStandardOutput = true, RedirectStandardError = true,
            StandardInputEncoding = new UTF8Encoding(false), StandardOutputEncoding = Encoding.UTF8,
            StandardErrorEncoding = Encoding.UTF8,
        };
        var started = Process.Start(info) ?? throw new HostError(Tr.T("host-background-service-can-t"));
        process = started;
        state.Clear();
        var ready = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);
        _ = Task.Run(() => ReadAsync(started, ready));
        try { await ready.Task.WaitAsync(TimeSpan.FromSeconds(15)); }
        catch (Exception e) when (e is TimeoutException or HostError)
        {
            Kill(started);
            throw e is HostError ? e : new HostError(Tr.T("host-background-service-isn-t"));
        }
        Connected = true;
    }

    async Task ReadAsync(Process source, TaskCompletionSource ready)
    {
        // Diagnostics go to stderr. Reading them keeps the pipe from filling up and blocking the host.
        var errors = source.StandardError.ReadToEndAsync();
        try
        {
            while (await source.StandardOutput.ReadLineAsync() is { } line)
            {
                JsonElement message;
                try { message = JsonSerializer.Deserialize<JsonElement>(line); }
                catch (JsonException) { continue; }
                if (message.TryGetProperty("event", out var kind) && kind.GetString() == "ready")
                {
                    if (message.GetProperty("protocol").GetInt32() == Protocol) ready.TrySetResult();
                    else ready.TrySetException(new HostError(Tr.T("host-window-background-service-are")));
                }
                else queue.TryEnqueue(() => App.Guard(() => { if (ReferenceEquals(process, source)) Receive(message); }));
            }
        }
        catch (Exception e) when (e is IOException or ObjectDisposedException or InvalidOperationException) { }
        var detail = "";
        try { detail = (await errors).Trim(); } catch (Exception e) when (e is IOException or ObjectDisposedException) { }
        ready.TrySetException(new HostError(detail.Length > 0 ? detail : Tr.T("host-background-service-quit-as")));
        queue.TryEnqueue(() => App.Guard(() => Ended(source, detail)));
    }

    void Ended(Process source, string detail)
    {
        if (!ReferenceEquals(process, source)) return;
        process = null;
        var wasConnected = Connected;
        Connected = false;
        List<TaskCompletionSource<JsonElement>> pending;
        lock (gate) { pending = [.. waiting.Values]; waiting.Clear(); }
        // Nobody should wait for an answer that can no longer come.
        foreach (var call in pending) call.TrySetException(new HostError(Tr.T("host-background-service-disconnected-s")));
        if (wasConnected && !closing)
            Lost?.Invoke(detail.Length > 0 ? Tr.T("host-background-service-quit", ("detail", detail)) : Tr.T("host-background-service-quit-2"));
    }

    void Receive(JsonElement message)
    {
        if (message.TryGetProperty("event", out var kind))
        {
            switch (kind.GetString())
            {
                case "state":
                    var scope = message.GetProperty("scope").GetString()!;
                    state[scope] = message.GetProperty("data");
                    Changed?.Invoke(scope);
                    break;
                case "message":
                    Message?.Invoke(message.GetProperty("tone").GetString()!, message.GetProperty("text").GetString()!);
                    break;
                case "copy":
                    Copy?.Invoke(message.GetProperty("text").GetString()!);
                    break;
                case "navigate":
                    Navigate?.Invoke(message.GetProperty("page").GetString()!,
                        message.TryGetProperty("trial", out var trial) && trial.ValueKind == JsonValueKind.True);
                    break;
            }
            return;
        }
        TaskCompletionSource<JsonElement>? call;
        lock (gate)
        {
            if (!message.TryGetProperty("id", out var id) || id.ValueKind != JsonValueKind.Number ||
                !waiting.Remove(id.GetInt64(), out call)) return;
        }
        if (message.TryGetProperty("error", out var error)) call.TrySetException(new HostError(TeamWords.Error(error.GetString()!)));
        else call.TrySetResult(message.TryGetProperty("result", out var result) ? result : default);
    }

    public JsonElement Raw(string scope) => state.GetValueOrDefault(scope);

    public T? Get<T>(string scope) where T : class =>
        state.TryGetValue(scope, out var data) && data.ValueKind == JsonValueKind.Object ? data.Deserialize<T>(Json) : null;

    /// <summary>Sends one request. The state it changes arrives before this completes.</summary>
    public async Task<JsonElement> CallAsync(string method, object? parameters = null)
    {
        var target = process;
        if (!Connected || target == null) throw new HostError(Tr.T("host-background-service-isn-t-2"));
        var answer = new TaskCompletionSource<JsonElement>(TaskCreationOptions.RunContinuationsAsynchronously);
        string line;
        lock (gate)
        {
            var id = ++nextId;
            waiting[id] = answer;
            line = JsonSerializer.Serialize(new { id, method, @params = parameters ?? new { } }, Json);
            try
            {
                // Written inside the lock, so requests keep the order the user made them in.
                target.StandardInput.WriteLine(line);
                target.StandardInput.Flush();
            }
            catch (Exception e) when (e is IOException or ObjectDisposedException or InvalidOperationException)
            {
                waiting.Remove(id);
                throw new HostError(Tr.T("host-background-service-disconnected-so"));
            }
        }
        return await answer.Task;
    }

    static void Kill(Process target)
    {
        try { target.Kill(entireProcessTree: true); }
        catch (Exception e) when (e is InvalidOperationException or System.ComponentModel.Win32Exception) { }
    }

    /// <summary>Lets the host stop its agents and record it. It keeps running just long enough to do so.</summary>
    public void Dispose()
    {
        closing = true;
        Connected = false;
        try { process?.StandardInput.Close(); }
        catch (Exception e) when (e is IOException or InvalidOperationException) { }
    }
}
