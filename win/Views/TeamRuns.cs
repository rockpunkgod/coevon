using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;
using System.Text.Json.Nodes;
using System.Text.RegularExpressions;

namespace ArchMap.Views;

public sealed partial class TeamPage
{
    bool confirmingMerge;
    Button? mergeButton;

    static string Phase(JsonNode? n) => n is JsonObject obj ? T(obj.First().Key) : T(S(n));
    static string Reason(JsonNode? phase) => phase is JsonObject obj && obj.Count > 0 ? TeamWords.Error(S(obj.First().Value)) : "";
    static int RoundNumber(JsonNode? n) => n is JsonValue v && v.TryGetValue<int>(out var i) ? i : 0;
    static string MemberName(JsonNode? members, string id) => DisplayName(A(members).FirstOrDefault(m => V(m, "id") == id));

    internal static string SafeText(string s) => Regex.Replace(s,
        @"(?:[A-Za-z]:[\\/]|\\\\|(?<!\S)/)[^\s]+|\b[0-9a-fA-F]{32,64}\b|\b[0-9a-fA-F]{8}(?:-[0-9a-fA-F]{4}){3}-[0-9a-fA-F]{12}\b|TEAM_[A-Z_]+",
        m => m.Value.StartsWith("TEAM_") ? TeamWords.Error(m.Value) : T("hidden"));

    static string Files(JsonNode? n) => string.Join("\n", A(n).Select(S)
        .Where(x => x.Length > 0 && !System.IO.Path.IsPathRooted(x) && !x.Contains(':')).Select(TeamWords.Error));

    void RenderRuns()
    {
        if (tabs.SelectedItem != runsTab) return;
        var version = (state?.ToJsonString() ?? "") + Tr.Current;
        if (version == runVersion) return;
        runVersion = version;
        root.Children.Clear();
        root.Children.Add(Head(T("runs")));
        var rows = A(state?["runs"]).ToList();
        foreach (var row in rows)
        {
            var id = V(row, "id");
            var when = row["startedAtMs"] is JsonValue time && time.TryGetValue<long>(out var ms)
                ? DateTimeOffset.FromUnixTimeMilliseconds(ms).ToLocalTime().ToString("g", Tr.Culture) : "";
            var brief = SafeText(V(row, "brief"));
            var heading = string.Join(" · ", new[] { Phase(row["phase"]), when }.Where(s => s.Length > 0));
            var button = Kit.Secondary(null, heading, () => shell.Ask("teamOpenRun", new { run = id }));
            button.Content = Kit.Column(3, Kit.Strong(heading), brief.Length > 0 ? Kit.Hint(brief) : null);
            button.HorizontalContentAlignment = HorizontalAlignment.Left;
            AutomationProperties.SetName(button, string.Join(" · ", new[] { heading, brief }.Where(s => s.Length > 0)));
            if (id == V(state?["current"], "id"))
            {
                AutomationProperties.SetItemStatus(button, T("selected-run"));
                button.BorderBrush = Res.Brush("TeamSelectionBrush", ActualTheme);
                button.BorderThickness = new Thickness(2);
            }
            root.Children.Add(button);
        }
        if (S(state?["error"]) is { Length: > 0 } error) root.Children.Add(Kit.Tone("danger", TeamWords.Error(error)));
        if (state?["current"] is not JsonObject run)
        {
            root.Children.Add(Kit.Hint(T("no-runs")));
            return;
        }

        var idOfRun = V(run, "id");
        var phase = run["phase"] is JsonObject outcome ? outcome.First().Key : S(run["phase"]);
        root.Children.Add(Kit.Strong(Phase(run["phase"])));
        if (Reason(run["phase"]) is { Length: > 0 } reason) root.Children.Add(Kit.Tone("danger", reason));
        if (phase is "Ready" or "Running") root.Children.Add(Btn("stop", () => _ = shell.Ask("teamStop", new { run = idOfRun })));
        if (phase is "Failed" or "Stopped" or "AwaitingConfirmation")
        {
            mergeButton = null;
            if (phase == "AwaitingConfirmation")
            {
                root.Children.Add(run["summary"] is JsonObject ? Summary(run["summary"]) : Kit.Tone("warn", T("team-candidate-moved")));
                mergeButton = Btn("merge", () => _ = Merge(idOfRun));
                mergeButton.IsEnabled = !confirmingMerge;
            }
            root.Children.Add(Kit.Row(8, mergeButton, Btn("discard", () => _ = Discard(idOfRun))));
        }

        // A round is the unit of work people follow. Older journal events without a round number
        // (for example a terminal dispatch event) belong to the most recent numbered round.
        var groups = new SortedDictionary<int, List<JsonNode>>();
        var last = 0;
        foreach (var e in A(run["events"]))
        {
            var number = RoundNumber(P(P(e, "body"), "round"));
            if (number > 0) last = number;
            if (!groups.TryGetValue(last, out var events)) groups[last] = events = [];
            events.Add(e);
        }
        var currentRound = RoundNumber(run["round"]);
        var selectedBrief = V(rows.FirstOrDefault(row => V(row, "id") == idOfRun), "brief");
        foreach (var (number, events) in groups)
        {
            if (number == 0)
            {
                foreach (var e in events)
                    if (EventWarning(e) is { Length: > 0 } warning) root.Children.Add(Kit.Tone("warn", warning));
                continue;
            }
            var next = groups.TryGetValue(number + 1, out var following) ? following : [];
            root.Children.Add(RoundCard(number, events, next, run["members"],
                phase == "Running" && number == currentRound, selectedBrief,
                number == currentRound ? V(run["current"], "member") : ""));
        }
    }

    Border RoundCard(int number, List<JsonNode> events, List<JsonNode> next, JsonNode? members, bool active, string brief, string currentMember)
    {
        JsonNode? Body(string kind) => P(events.FirstOrDefault(e => V(e, "kind") == kind), "body");
        var dispatched = Body("dispatched");
        var memberId = V(dispatched, "member");
        if (memberId.Length == 0) memberId = V(Body("memberBlocked"), "member");
        if (memberId.Length == 0) memberId = V(Body("roundEnded"), "member");
        if (memberId.Length == 0) memberId = currentMember;
        var person = A(members).FirstOrDefault(m => V(m, "id") == memberId);
        var title = Tr.T("collab-round-title", ("number", number), ("name", DisplayName(person)), ("agent", person != null ? Provider(V(person, "client")) : T("unknown")));
        var panel = Kit.Column(8, Kit.Strong(title), active ? Kit.Pill("accent", T("running")) : null);

        void Add(string label, string content)
        {
            if (string.IsNullOrWhiteSpace(content)) return;
            panel.Children.Add(Kit.Column(2, Kit.Strong(T(label)), Kit.Hint(content)));
        }

        var task = V(dispatched, "task");
        if (V(dispatched, "returnReason") == "TEAM_PAIR_LIMIT") task = T("round-return-task");
        if (string.IsNullOrWhiteSpace(task)) task = number == 1 && brief.Length > 0 ? brief : Role(person);
        Add("round-task", SafeText(task));

        var receipt = P(Body("handoff"), "receipt");
        var deliveries = A(P(receipt, "next")).Select(n =>
            string.Join(" · ", new[] { MemberName(members, V(n, "to")), T(V(n, "kind")), SafeText(V(n, "task")) }.Where(s => s.Length > 0))).ToList();
        // The engine may add a required review or return automatically. Its actual next dispatch
        // is authoritative when the member's receipt did not name a destination.
        var following = P(next.FirstOrDefault(e => V(e, "kind") == "dispatched"), "body");
        if (deliveries.Count == 0 && V(following, "from") == memberId && V(following, "member").Length > 0)
        {
            var relation = V(following, "kind");
            var why = V(following, "returnReason");
            deliveries.Add(string.Join(" · ", new[] { MemberName(members, V(following, "member")),
                relation.Length > 0 ? T(relation) : "", why.Length > 0 ? TeamWords.Error(why) : SafeText(V(following, "task")) }
                .Where(s => s.Length > 0)));
        }
        var summary = SafeText(V(receipt, "summary"));
        if (deliveries.Count > 0 && summary.Length > 0) deliveries.Add(summary);
        Add("round-handoff", string.Join("\n", deliveries));
        if (deliveries.Count == 0) Add("round-result", summary);

        var accepted = Body("roundAccepted");
        Add("accepted", Files(P(accepted, "files")));
        if (P(accepted, "rejected") is JsonObject rejected)
            panel.Children.Add(Kit.Tone("warn", T("rejected") + "\n" + Files(rejected["paths"])));

        // Use the last cumulative round usage (including correction attempts); don't sum cumulative events.
        var usage = P(events.LastOrDefault(e => V(e, "kind") == "usage"), "body");
        var counts = P(usage, "roundUsage") ?? P(usage, "usage");
        if (V(counts, "short") is { Length: > 0 } shortText)
        {
            var line = Kit.Hint(shortText);
            ToolTipService.SetToolTip(line, V(counts, "text"));
            panel.Children.Add(Kit.Column(2, Kit.Strong(T("usage")), line));
        }

        foreach (var warning in events.Select(EventWarning).Where(s => s.Length > 0).Distinct())
            panel.Children.Add(Kit.Tone("warn", warning));
        return Kit.Card(panel);
    }

    static string EventWarning(JsonNode e)
    {
        var body = P(e, "body");
        switch (V(e, "kind"))
        {
            case "originalCheckoutChanged":
                return T("directory-changed");
            case "dispatched":
                if (V(body, "returnReason") is { Length: > 0 } reason)
                    return reason == "TEAM_PAIR_LIMIT" ? T("pair-limit") : TeamWords.Error(reason);
                return P(body, "returned")?.ToString() == "true" ? T("returned") : "";
            case "memberBlocked":
            case "invalidHandoff":
            case "roundEnded":
            case "dispatchEnded":
                var code = V(body, "code");
                if (code.Length == 0) code = V(body, "reason");
                return code.Length > 0 ? TeamWords.Error(code) : Reason(P(body, "phase") ?? body);
            case "interrupted":
                return T("team-interrupted");
            case "discarded":
                return body?["hadUncommittedChanges"]?.GetValue<bool>() == true ? T("discard-dirty") : "";
            default:
                return "";
        }
    }

    UIElement Summary(JsonNode? summary)
    {
        var files = Files(summary?["files"]);
        var set = files.Split('\n').ToHashSet(StringComparer.OrdinalIgnoreCase);
        var data = shell.Data;
        var steps = data?.Nodes.Where(n => data.ScopeFiles(new[] { n.Id }).Any(f => set.Contains(f.Replace('\\', '/'))))
            .Select(n => n.Title) ?? [];
        return Kit.Card(Kit.Column(8, Kit.Strong(T("summary")), Kit.Hint(files),
            Kit.Strong(T("map-steps")), Kit.Hint(string.Join("\n", steps)),
            summary?["original_checkout_changed"]?.ToString() == "true" ? Kit.Tone("warn", T("directory-changed")) : null));
    }

    async Task Discard(string run)
    {
        if (confirmingMerge) return;
        var dialog = new ContentDialog
        {
            Title = T("discard-confirm"), Content = Kit.Hint(T("discard-details")),
            PrimaryButtonText = Tr.T("group-cancel"), DefaultButton = ContentDialogButton.Primary,
            SecondaryButtonText = T("discard-accept"),
        };
        AutomationProperties.SetAutomationId(dialog, "TeamDiscardDialog");
        if (await shell.ShowDialog(dialog) == ContentDialogResult.Secondary)
            await shell.Ask("teamDiscardRun", new { run });
    }

    async Task Merge(string run)
    {
        // Preparing another sheet while the first dialog is open could cancel the first confirmation.
        if (confirmingMerge) return;
        confirmingMerge = true;
        if (mergeButton != null) mergeButton.IsEnabled = false;
        try
        {
            var sheet = await shell.Host.CallAsync("teamPrepareMerge", new { run });
            var dialog = new ContentDialog
            {
                Title = T("merge-confirm"), PrimaryButtonText = T("merge-accept"),
                CloseButtonText = Tr.T("group-cancel"), DefaultButton = ContentDialogButton.Close,
                Content = new Border
                {
                    MaxHeight = 480,
                    Child = Kit.Scroll(Kit.Column(12, Kit.Hint(T("merge-said")), Summary(JsonNode.Parse(sheet.GetRawText())))),
                },
            };
            AutomationProperties.SetAutomationId(dialog, "TeamMergeDialog");
            // Never reconstruct this sheet: return exactly the one displayed.
            if (await shell.ShowDialog(dialog) == ContentDialogResult.Primary)
                await shell.Ask("teamConfirmMerge", new { confirmation = sheet });
            else
                await shell.Ask("teamCancelMerge", new { run });
        }
        catch (HostClient.HostError e)
        {
            shell.ShowMessage(e.Message, true);
        }
        finally
        {
            confirmingMerge = false;
            if (mergeButton != null) mergeButton.IsEnabled = true;
        }
    }
}
