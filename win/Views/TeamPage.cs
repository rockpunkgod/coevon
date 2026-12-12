using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using System.Text.Json.Nodes;

namespace ArchMap.Views;

/// <summary>Project-local team drafts and the run journal, with separate canvas, editor and run views.</summary>
public sealed partial class TeamPage : UserControl
{
    readonly IShell shell;
    readonly StackPanel root = Kit.Column(12);
    readonly SelectorBar tabs = new();
    readonly SelectorBarItem configTab = new(), runsTab = new();
    JsonObject? draft;
    JsonNode? state, issues;
    string project = "", saved = "", runVersion = "";
    int member, edge = -1;
    bool dirty, loading;
    readonly DispatcherQueueTimerWrapper validateTimer;

    internal static string T(string key) => Tr.T("collab-" + key.ToLowerInvariant());
    internal static string S(JsonNode? n) => n is JsonValue v && v.TryGetValue<string>(out var s) ? s : "";
    static JsonNode? P(JsonNode? n, string key) => n is JsonObject obj ? obj[key] : null;
    internal static string V(JsonNode? n, string key) => S(P(n, key));
    internal static IEnumerable<JsonNode> A(JsonNode? n) => n is JsonArray a ? a.OfType<JsonNode>() : [];
    static readonly string[] Kinds = ["assign", "handoff", "review", "rework"];
    JsonArray Members => (JsonArray)draft!["members"]!;
    JsonArray Edges => (JsonArray)draft!["edges"]!;

    internal static string Provider(string c) => c switch
    {
        "codex" => "Codex",
        "claude" => "Claude",
        _ => "Antigravity",
    };

    static string Role(JsonNode? m) => V(m, "role") switch
    {
        "Plan and summarize" => T("role-plan"),
        "Implement" => T("role-implement"),
        "Review" => T("role-review"),
        "Implement second task" => T("role-second"),
        var s => TeamWords.Error(s),
    };

    internal static string DisplayName(JsonNode? m) => V(m, "name") is { Length: > 0 } name ? TeamWords.Error(name) : V(m, "id") switch
    {
        "lead" => T("name-lead"),
        "implement" => T("name-implement"),
        "review" => T("name-review"),
        "second" => T("name-second"),
        _ => Role(m) is { Length: > 0 } role ? role : T("member"),
    };

    internal static string ModelName(JsonNode? m) => V(m, "model") == "default" ? T("default") : V(m, "model");
    static TextBlock Head(string text) => Res.Text(text, "AppSubtitleTextBlockStyle");
    Button Btn(string key, Action action) => Kit.Secondary(null, T(key), action);

    public TeamPage(IShell shell)
    {
        this.shell = shell;
        configTab.Text = T("config");
        runsTab.Text = T("runs");
        tabs.Items.Add(configTab);
        tabs.Items.Add(runsTab);
        tabs.SelectedItem = configTab;
        tabs.SelectionChanged += (_, _) =>
        {
            runVersion = "";
            Render();
        };
        var layout = new Grid { RowSpacing = 8, Padding = new Thickness(20, 12, 20, 12) };
        layout.RowDefinitions.Add(new() { Height = GridLength.Auto });
        layout.RowDefinitions.Add(new() { Height = new GridLength(1, GridUnitType.Star) });
        var scroll = Kit.Scroll(root);
        Grid.SetRow(scroll, 1);
        Kit.Fill(layout, tabs, scroll);
        Content = layout;
        validateTimer = new(DispatcherQueue, TimeSpan.FromMilliseconds(350), () => _ = Validate(false));
        ActualThemeChanged += (_, _) =>
        {
            if (Visibility != Visibility.Visible) return;
            if (tabs.SelectedItem == runsTab)
            {
                runVersion = "";
                RenderRuns();
            }
            else if (draft != null)
            {
                Draw();
                ShowIssues();
            }
        };
    }

    public void Opened()
    {
        Refresh();
        if (tabs.SelectedItem == configTab) Render();
    }

    public void ShowRuns()
    {
        tabs.SelectedItem = runsTab;
        runVersion = "";
        Refresh();
    }

    public void LanguageChanged()
    {
        configTab.Text = T("config");
        runsTab.Text = T("runs");
        runVersion = "";
        Render();
    }

    public void Refresh()
    {
        var now = shell.Host.Get<ProjectState>("project")?.Repo ?? "";
        var raw = shell.Host.Raw("team");
        if (now != project)
        {
            project = now;
            draft = null;
            saved = "";
            dirty = false;
            member = 0;
            edge = -1;
            issues = null;
            runVersion = "";
        }
        state = raw.ValueKind == System.Text.Json.JsonValueKind.Object ? JsonNode.Parse(raw.GetRawText()) : null;
        if (!shell.TeamEnabled || Visibility != Visibility.Visible) return;
        var config = state?["config"] as JsonObject;
        if (!dirty && config?.ToJsonString() != saved)
        {
            draft = config?.DeepClone().AsObject();
            saved = config?.ToJsonString() ?? "";
            issues = state?["issues"];
            Render();
            return;
        }
        if (tabs.SelectedItem == runsTab) RenderRuns();
        else if (root.Children.Count == 0 || editor.Parent == null) Render();
    }

    // The probe recognizes the actual team canvas without changing its UI Automation name.
    internal bool IsLayoutCanvas(FrameworkElement element) => ReferenceEquals(element, canvas);

    void Render()
    {
        if (tabs.SelectedItem == runsTab)
        {
            RenderRuns();
            return;
        }
        runVersion = "";
        root.Children.Clear();
        editor = Kit.Column(8);
        problem = Kit.Column(4);
        canvas = new Canvas { FlowDirection = FlowDirection.LeftToRight };
        fieldErrors.Clear();
        cardErrors.Clear();
        root.Children.Add(Kit.Hint(T("project-storage")));
        var templates = Kit.Wrap();
        foreach (var (key, label) in new[]
        {
            ("planImplementReview", "template-plan"), ("leadTwoWorkers", "template-lead"),
            ("crossReview", "template-cross"), ("solo", "template-solo"),
        })
        {
            templates.Children.Add(Btn(label, async () =>
            {
                if (await shell.Confirm(T("replace"), T("replace-said"), T("apply")))
                    await Replace("teamTemplate", new { template = key });
            }));
        }
        root.Children.Add(Kit.Hint(T("template")));
        root.Children.Add(templates);
        root.Children.Add(Kit.Wrap(Btn("import", () => _ = Import()), Btn("export", () => _ = Export()),
            Btn("save", () => _ = Validate(true)), Btn("validate", () => _ = Validate(false))));
        root.Children.Add(problem);
        if (draft == null)
        {
            ShowIssues();
            return;
        }

        var columns = new Grid { ColumnSpacing = 16 };
        columns.ColumnDefinitions.Add(new() { Width = new GridLength(1, GridUnitType.Star) });
        columns.ColumnDefinitions.Add(new() { Width = new GridLength(310) });
        var graphScroll = new ScrollViewer
        {
            HorizontalScrollMode = ScrollMode.Enabled,
            HorizontalScrollBarVisibility = ScrollBarVisibility.Auto,
            VerticalScrollMode = ScrollMode.Disabled,
            VerticalScrollBarVisibility = ScrollBarVisibility.Disabled,
            Content = canvas,
        };
        var left = Kit.Column(10, Kit.Wrap(Btn("add-member", AddMember), Btn("add-edge", AddEdge)), graphScroll);
        Grid.SetColumn(editor, 1);
        Kit.Fill(columns, left, editor);
        root.Children.Add(columns);
        Draw();
        Edit();
        ShowIssues();
    }
}
