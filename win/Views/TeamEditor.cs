using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using System.Text.Json.Nodes;

namespace ArchMap.Views;

public sealed partial class TeamPage
{
    StackPanel editor = Kit.Column(8);
    StackPanel problem = Kit.Column(4);
    readonly Dictionary<string, TextBlock> fieldErrors = new();
    static readonly string[] Clients = ["codex", "claude", "antigravity"];

    static string Effort(string value)
    {
        var key = "effort-" + value;
        var label = Tr.T(key);
        return label == key ? value : label;
    }

    static string[] Lines(string s) => s.Split(['\r', '\n'], StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries);

    void Mark(bool redraw = false)
    {
        dirty = true;
        if (redraw)
        {
            Draw();
            Edit();
            ShowIssues();
        }
        validateTimer.Restart();
    }

    void Field(string path, UIElement control)
    {
        editor.Children.Add(control);
        var error = Kit.Tone("danger", "");
        error.Visibility = Visibility.Collapsed;
        fieldErrors[path] = error;
        editor.Children.Add(error);
    }

    void Edit()
    {
        editor.Children.Clear();
        fieldErrors.Clear();
        if (member >= 0 && member < Members.Count) EditMember(Members[member]!);
        else if (edge >= 0 && edge < Edges.Count) EditRelation(Edges[edge]!);
    }

    void EditMember(JsonNode m)
    {
        var prefix = $"members[{member}].";
        editor.Children.Add(Head(T("member")));

        void Text(string key, string text, Action<string> set, bool multi = false)
        {
            var box = new TextBox
            {
                Header = T(key), Text = text, AcceptsReturn = multi,
                TextWrapping = multi ? TextWrapping.Wrap : TextWrapping.NoWrap,
            };
            AutomationProperties.SetName(box, T(key));
            box.TextChanged += (_, _) =>
            {
                set(box.Text);
                Mark();
            };
            Field(prefix + key, box);
        }

        void Pick(string key, string[] values, Func<string, string> label, Action<string> set, bool locked = false)
        {
            var value = V(m, key);
            var choices = values.Contains(value) ? values : [.. values, value];
            var box = new ComboBox { Header = T(key), HorizontalAlignment = HorizontalAlignment.Stretch };
            foreach (var choice in choices)
                box.Items.Add(new ComboBoxItem { Content = label(choice), IsEnabled = !(locked && choice == "ws") });
            box.SelectedIndex = Array.IndexOf(choices, value);
            AutomationProperties.SetName(box, T(key));
            box.SelectionChanged += (_, _) =>
            {
                if (box.SelectedIndex < 0) return;
                set(choices[box.SelectedIndex]);
                Mark(true);
            };
            Field(prefix + key, box);
        }

        Text("name", DisplayName(m), s => m["name"] = s);
        Text("role", Role(m), s => m["role"] = s, true);
        Pick("client", Clients, Provider, s =>
        {
            m["client"] = s;
            // A client switch cannot leave a writable permission on a read-only member.
            m["permission"] = s == "codex" ? V(m, "permission") : "ro";
            m["model"] = s switch
            {
                "claude" => "claude-opus-5-5",
                "antigravity" => "gemini-4-neon-high",
                _ => "default",
            };
            m["effort"] = "default";
        });
        var client = V(m, "client");
        var catalog = client == "antigravity" ? "gemini" : client;
        var models = A(state?["models"]?[catalog]).Select(S).Append(V(m, "model")).Distinct().ToArray();
        Pick("model", models, s => s == "default" ? T("default") : s, s =>
        {
            m["model"] = s;
            m["effort"] = "default";
        });
        var efforts = A(state?["modelEfforts"]?[catalog]?[V(m, "model")]).Select(S)
            .Select(s => s == "" ? "default" : s).ToArray();
        Pick("effort", efforts.Length > 0 ? efforts : ["default", "low", "medium", "high", "xhigh"],
            s => s == "default" ? T("default") : Effort(s), s => m["effort"] = s);
        Pick("permission", ["ro", "ws"], T, s => m["permission"] = s, client != "codex");
        if (client != "codex") editor.Children.Add(Kit.Hint(T("read-only-reason")));

        foreach (var key in new[] { "allow", "deny" })
            Text(key, string.Join("\n", A(m[key]).Select(S)),
                s => m[key] = new JsonArray(Lines(s).Select(x => (JsonNode?)JsonValue.Create(x)).ToArray()), true);
        var scope = Btn("map-scope", () =>
        {
            m["allow"] = new JsonArray(shell.Data!.ScopeFiles(shell.Sel)
                .Select(x => (JsonNode?)JsonValue.Create(x.Replace('\\', '/'))).ToArray());
            Mark(true);
        });
        scope.IsEnabled = shell.Data != null && shell.Sel.Count > 0;
        editor.Children.Add(scope);
        foreach (var key in new[] { "maxSeconds", "maxTokens", "maxActions" })
            Text(key, m[key]?.ToString() ?? "", s =>
            {
                m[key] = ulong.TryParse(s, out var number) ? JsonValue.Create(number)
                    : s.Length == 0 && key != "maxSeconds" ? null : JsonValue.Create(0);
            });
        var review = new CheckBox { Content = T("require-review"), IsChecked = m["requireReview"]?.GetValue<bool>() == true };
        review.Click += (_, _) =>
        {
            m["requireReview"] = review.IsChecked == true;
            Mark();
        };
        Field(prefix + "requireReview", review);
        editor.Children.Add(Kit.Wrap(Btn("set-entry", () =>
        {
            draft!["entry"] = V(m, "id");
            Mark(true);
        }), Btn("delete-member", () =>
        {
            var id = V(m, "id");
            for (var i = Edges.Count - 1; i >= 0; i--)
                if (V(Edges[i], "from") == id || V(Edges[i], "to") == id) Edges.RemoveAt(i);
            Members.RemoveAt(member);
            member = Math.Min(member, Members.Count - 1);
            Mark(true);
        })));
    }

    void EditRelation(JsonNode n)
    {
        editor.Children.Add(Head(T("relation")));
        foreach (var key in new[] { "from", "to" })
        {
            var ids = A(Members).Select(m => V(m, "id")).ToArray();
            var box = new ComboBox
            {
                Header = T(key), ItemsSource = A(Members).Select(DisplayName).ToList(),
                SelectedIndex = Array.IndexOf(ids, V(n, key)), HorizontalAlignment = HorizontalAlignment.Stretch,
            };
            box.SelectionChanged += (_, _) =>
            {
                if (box.SelectedIndex < 0) return;
                n[key] = ids[box.SelectedIndex];
                Mark(true);
            };
            Field($"edges[{edge}].{key}", box);
        }
        var kind = new ComboBox
        {
            Header = T("relation"), ItemsSource = Kinds.Select(T).ToList(),
            SelectedIndex = Array.IndexOf(Kinds, V(n, "kind")),
        };
        kind.SelectionChanged += (_, _) =>
        {
            if (kind.SelectedIndex < 0) return;
            n["kind"] = Kinds[kind.SelectedIndex];
            Mark(true);
        };
        Field($"edges[{edge}].kind", kind);
        editor.Children.Add(Kit.Wrap(Btn("reverse", () =>
        {
            var from = V(n, "from");
            n["from"] = V(n, "to");
            n["to"] = from;
            Mark(true);
        }), Btn("delete-edge", () =>
        {
            Edges.RemoveAt(edge);
            edge = -1;
            Mark(true);
        })));
    }

    void AddMember()
    {
        var m = new JsonObject
        {
            ["id"] = Guid.NewGuid().ToString("N"), ["name"] = T("member"), ["role"] = T("member"),
            ["client"] = "codex", ["model"] = "default", ["effort"] = "default", ["permission"] = "ro",
            ["allow"] = new JsonArray(), ["deny"] = new JsonArray(),
            ["includeDiff"] = true, ["resumeRework"] = true, ["requireReview"] = false,
            ["maxSeconds"] = 600, ["maxActions"] = null,
        };
        Members.Add(m);
        member = Members.Count - 1;
        edge = -1;
        Mark(true);
    }

    void AddEdge()
    {
        if (Members.Count < 2) return;
        Edges.Add(new JsonObject { ["from"] = V(Members[0], "id"), ["to"] = V(Members[1], "id"), ["kind"] = "assign" });
        edge = Edges.Count - 1;
        member = -1;
        Mark(true);
    }

    // The engine owns stable reason codes. The prose behind a diagnostic can change independently.
    static string IssueMessage(JsonNode issue) => T(V(issue, "reason") switch
    {
        "read-only-client" => "read-only-reason",
        "empty" => "issue-empty",
        "no-writable-scope" => "issue-scope",
        "not-positive" => "issue-positive",
        "bad-pattern" => "issue-path",
        "unreachable" => "issue-unreachable",
        "unknown-member" => "issue-member",
        "no-writer" => "issue-writer",
        "bad-edge" => "issue-edge",
        "missing-review" => "issue-review",
        "bad-member-id" => "issue-member-id",
        "bad-version" => "issue-version",
        "worktree-required" => "issue-worktree",
        "confirmation-required" => "issue-confirmation",
        "bad-json" => "issue-file",
        "bad-field" => "issue-field",
        _ => "issue-invalid",
    });

    string MemberIssue(int index) => string.Join("\n", A(issues)
        .Where(i => V(i, "path").StartsWith($"members[{index}]")).Select(IssueMessage));

    void ShowIssues()
    {
        problem.Children.Clear();
        foreach (var text in fieldErrors.Values.Concat(cardErrors.Values))
        {
            text.Text = "";
            text.Visibility = Visibility.Collapsed;
        }
        if (S(state?["error"]) is { Length: > 0 } error)
            problem.Children.Add(Kit.Tone("danger", TeamWords.Error(error)));
        foreach (var issue in A(issues))
        {
            var path = V(issue, "path");
            var message = IssueMessage(issue);
            var loc = path.StartsWith("members[") && int.TryParse(path.Split('[', ']')[1], out var i)
                && draft != null && i >= 0 && i < Members.Count ? DisplayName(Members[i]) : T("config");
            problem.Children.Add(Kit.Tone("danger", loc + " · " + message));
            foreach (var (p, text) in fieldErrors)
            {
                if (path != p && !path.StartsWith(p + "[") && path != p.Split('.')[0]) continue;
                text.Text = message;
                text.Visibility = Visibility.Visible;
            }
            foreach (var (index, text) in cardErrors)
            {
                if (!path.StartsWith($"members[{index}]")) continue;
                text.Text = message;
                text.Visibility = Visibility.Visible;
            }
        }
    }

    async Task Validate(bool save)
    {
        if (draft == null || loading || !shell.TeamEnabled || Visibility != Visibility.Visible) return;
        validateTimer.Stop();
        var snapshot = draft.DeepClone();
        var before = project;
        try
        {
            var reply = await shell.Host.CallAsync("teamValidate", new { config = snapshot });
            // An asynchronous validation of the previous draft must never overwrite the latest edit.
            if (before != project || draft?.ToJsonString() != snapshot.ToJsonString()) return;
            issues = JsonNode.Parse(reply.GetRawText())?["issues"];
            if (tabs.SelectedItem == configTab && canvas.Parent != null)
            {
                Draw();
                ShowIssues();
            }
            if (save && !A(issues).Any()) await Replace("teamSave", new { config = snapshot });
        }
        catch (HostClient.HostError e)
        {
            shell.ShowMessage(e.Message, true);
        }
    }

    async Task Replace(string method, object args)
    {
        if (loading) return;
        loading = true;
        try
        {
            var before = project;
            var reply = JsonNode.Parse((await shell.Host.CallAsync(method, args)).GetRawText());
            if (before != project || reply?["config"] is not JsonObject c) return;
            draft = c.DeepClone().AsObject();
            saved = c.ToJsonString();
            dirty = false;
            issues = reply["issues"];
            member = 0;
            edge = -1;
            Render();
            if (method == "teamSave") shell.ShowMessage(T("saved"));
        }
        catch (HostClient.HostError e)
        {
            shell.ShowMessage(e.Message, true);
            issues = JsonNode.Parse(shell.Host.Raw("team").GetRawText())?["issues"];
            ShowIssues();
        }
        finally
        {
            loading = false;
        }
    }

    async Task Import()
    {
        try
        {
            if (await shell.PickTeamFile(false) is { } path && await shell.Confirm(T("replace"), T("replace-said"), T("import")))
                await Replace("teamImport", new { text = await File.ReadAllTextAsync(path) });
        }
        catch (Exception)
        {
            shell.ShowMessage(T("file-error"), true);
        }
    }

    async Task Export()
    {
        if (dirty)
        {
            shell.ShowMessage(T("save-before-export"), true);
            return;
        }
        try
        {
            if (await shell.PickTeamFile(true) is not { } path) return;
            var text = (await shell.Host.CallAsync("teamExport")).GetString() ?? "";
            await File.WriteAllTextAsync(path, text);
        }
        catch (Exception)
        {
            shell.ShowMessage(T("file-error"), true);
        }
    }
}
