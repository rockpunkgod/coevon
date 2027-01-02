using ArchMap.Model;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Windows.Foundation;

namespace ArchMap.Views;

/// <summary>What the views need from the window: the shared selection, trace and search, the commands, and the task host.</summary>
public interface IShell
{
    MapData? Data { get; }
    HostClient Host { get; }
    IReadOnlyList<string> Sel { get; }
    HashSet<string> SelSet { get; }
    string? FocusId { get; }
    string? TraceDir { get; }
    Dictionary<string, int> Traced { get; }
    HashSet<string>? Matches { get; }
    /// <summary>Items that stay bright while tracing or searching; null when nothing is dimmed.</summary>
    HashSet<string>? Highlight { get; }
    AppState State { get; }

    void Select(IEnumerable<string> ids, string? focus = null, bool keepAnchor = false);
    void ClickItem(string id, bool shift, bool ctrl);
    void SetFocusId(string id);
    void ClearSelection();
    void SetTrace(string direction);
    void ShowDetails();
    void Reveal(string id, string? view = null);
    void OpenMenu(string id, UIElement target, Point at);
    void CopyBrief();
    void CopyText(string text, string message);
    /// <summary>Copies an order for an agent and remembers which files it covers (its 【范围】).</summary>
    void CopyOrder(string text, IEnumerable<string> ids, string label, string message, IEnumerable<string>? files = null);
    /// <summary>Whether the strict workflow extension is on: requirements, dispatch, tasks and review on top of the core.</summary>
    bool Strict { get; }
    bool TeamEnabled { get; }
    void OpenTeamRuns();
    Task<string?> PickTeamFile(bool save);
    Task<string?> PickSignalFile(bool runtime);
    /// <summary>Whether modules are being taken between repositories (a repo group, or a new project being put
    /// together): then a step says what it would take along.</summary>
    bool ShowsTakeAlong { get; }
    /// <summary>What a step would take along: of the open project, or of another repository of the group (read in the
    /// background). Null when it could not be worked out in time.</summary>
    Task<TakePreviewState?> TakeAlong(string? repo, string step);
    /// <summary>The changes page, with a step's changes first.</summary>
    void ShowChanges(string? step);
    /// <summary>Into a function inside a step, from the map.</summary>
    void DrillToFunction(string step, string file, string name, int line);
    /// <summary>Copies the order that asks an agent to bring the map up to date with the code.</summary>
    Task<bool> CopyMapFollowOrder();
    void OpenCode(string anchor);
    void SaveStateLater();
    void ShowMessage(string text, bool error = false);
    /// <summary>A module was written to <paramref name="mapPath"/>; reload that map and select the new module.</summary>
    Task ModuleAdded(string mapPath, string id);

    /// <summary>Sends a request and shows a refusal. Returns whether the host accepted it.</summary>
    Task<bool> Ask(string method, object? parameters = null);
    /// <summary>Adds what is selected, with the note being written, to the to-do list.</summary>
    Task AddToTodo();
    Task<bool> AddBaskets(IReadOnlyList<Basket> items);
    void GoTo(string page);
    void ExpandDraft();
    void StopDraft();
    void RebuildMap(MapData map);
    Task OpenDraft();
    void RetryDraft();
    void OpenTask(string id);
    void OpenChat(string? mode = null);
    Task<bool> PrepareQuestion(MapData map, IReadOnlyList<string> steps, string text, string? file = null);
    /// <summary>Opens the conversation about exactly what is selected: "Ask" for a read-only question, "Business" for a new requirement.</summary>
    Task AskAbout(string mode);
    /// <summary>Goes to where a waiting decision is made: its task, its step's questions and proposals, or the conversation.</summary>
    void OpenDecision(DecisionItem item);
    /// <summary>Asks before something that cannot be taken back. The safe choice is the default.</summary>
    Task<bool> Confirm(string title, string text, string action);
    Task<ContentDialogResult> ShowDialog(ContentDialog dialog);
    /// <summary>A one-time tip pointing at <paramref name="target"/>; nothing happens once it has been seen or while another is open.</summary>
    void Tip(string key, FrameworkElement target, string title, string text);

    /// <summary>Goes below the map into a step, a stage ("stage:A") or an interface: a new path, or one layer further.</summary>
    void Enter(string id, bool further = false);
    /// <summary>Asks about a function below the map: its steps and file go with the question.</summary>
    Task AskAboutFunction(System.Text.Json.JsonElement function);
    /// <summary>Copies a change order for a function, for any agent.</summary>
    void CopyFunctionBrief(System.Text.Json.JsonElement layer);
    /// <summary>Adds a function to the to-do list, on the steps it belongs to.</summary>
    Task AddFunctionTodo(System.Text.Json.JsonElement function);
    /// <summary>One layer further down: a function, or a file a step names.</summary>
    void DrillInto(System.Text.Json.Nodes.JsonObject target);
    /// <summary>Back to a place on the path; 0 is the map itself.</summary>
    void DrillTo(int depth);
    void DrillUp();
    /// <summary>From inside a step to the step before or after it, at the same depth.</summary>
    void DrillSibling(string step);
    /// <summary>The layer on screen below the map, if any.</summary>
    System.Text.Json.JsonElement? DrillLayer { get; }
    /// <summary>The stages of a first map that nobody has looked at yet; empty for a map people made or reviewed.</summary>
    IReadOnlySet<string> Unreviewed { get; }
    /// <summary>Marks stages of a first map as looked at; with none named, all of it.</summary>
    Task ReviewDraft(params string[] stages);
    /// <summary>Whether the page below the map is inside this step or interface now.</summary>
    bool Inside(string id);
    /// <summary>Opens a file named relative to the repository at a line.</summary>
    void OpenCodeAt(string repoFile, int line);
}
