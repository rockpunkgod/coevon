using ArchMap.Ui;

namespace ArchMap.Model;

// The projection is disposable. The host resolves the selection independently before
// it shows a review, and once more before creating a checkout.
public sealed record GuideRoute(string Kind, string Path, string Method, string File, int Line)
{
    public string Label => Method.Length == 0 ? Path : Method + " " + Path;
}
public sealed record GuideLink(int From, int To, string Kind, string Label, string File, int Line, string TargetFile, int TargetLine);
public sealed record GuideCoverage(int Parsed, int Skipped, int Unmatched, bool Limited);
public sealed record GuideSite(string File, int Line);
public sealed record GuideTypeMismatch(string Field, string Expected, string Actual);
public sealed record GuideCheck(string Code, string Subject, GuideSite At, string? Caller = null,
    GuideSite? Receiver = null, GuideSite? Handler = null, GuideSite? Schema = null,
    string[]? Missing = null, string[]? Extra = null, GuideSite[]? Candidates = null, string[]? Methods = null,
    GuideTypeMismatch[]? Types = null)
{
    public bool IsTranslation => At.File.EndsWith(".ftl", StringComparison.OrdinalIgnoreCase);

    public bool Matches(string query)
    {
        bool Match(string? text) => text?.Contains(query, StringComparison.OrdinalIgnoreCase) == true;
        return query.Length == 0 || Match(Subject) || Match(Caller) || Match(At.File) || Match(Receiver?.File)
            || Match(Schema?.File) || Match(Handler?.File) || Candidates?.Any(c => Match(c.File)) == true
            || Missing?.Any(Match) == true || Extra?.Any(Match) == true || Methods?.Any(Match) == true
            || Types?.Any(t => Match(t.Field)) == true;
    }
}
public sealed record GuideDiagnostics(int Passed, int Errors, int Review, int MatchedHttp, bool Truncated,
    List<GuideCheck> Entries, int ReceiverMethods = 0, int ObservedMethods = 0, List<GuideCheck>? Unobserved = null,
    int DraftGapCount = 0, List<GuideCheck>? DraftGaps = null,
    int TranslationFiles = 0, int TranslationMessages = 0);
public sealed record GuideGroup(string Id, string Name, List<string> Ids, List<string> Files,
    List<string> Tests, List<int> Shared, List<GuideRoute> Routes, string Topic, List<int> Affected,
    string? ReadOnlyFile = null, bool AffectedLimited = false, bool EvidenceOnly = false)
{
    public bool Automatic => Id.StartsWith("file:", StringComparison.Ordinal);
    public string Title
    {
        get
        {
            if (Id.StartsWith("module:", StringComparison.Ordinal)) return Name;
            var topic = Topic.Length == 0 ? Name : Tr.T("guide-topic-" + Topic);
            if (Automatic && Page.Length > 0) return Tr.T("guide-page-name", ("name", topic));
            if (Automatic && IsApi) return Tr.T("guide-api-name", ("name", topic));
            return Name.Contains(topic, StringComparison.CurrentCultureIgnoreCase) ? Name : topic;
        }
    }
    public string Page => Routes.FirstOrDefault(r => r.Kind == "page")?.Path ?? "";
    public bool IsApi => Routes.Any(r => r.Kind == "api");
    public string Drill => Id.StartsWith("stage:", StringComparison.Ordinal) ? Id : Ids.FirstOrDefault() ?? "";
}

public sealed record GuideScope(List<string> Files, List<string> Shared, List<int> LockedBy, HashSet<int> Blocked)
{
    public bool EmptyGroup => Blocked.Count != 0;
}
public sealed record Guide(string Revision, List<GuideGroup> Groups, List<GuideLink> Links, GuideCoverage Coverage,
    GuideDiagnostics? Diagnostics = null)
{
    string nameLanguage = "";
    string[] names = [];
    readonly ILookup<int, GuideLink> outgoing = BySource(Links);
    readonly ILookup<int, GuideLink> incoming = Links.Where(e => e.From != e.To && e.Kind != "reexport").ToLookup(e => e.To);

    static ILookup<int, GuideLink> BySource(List<GuideLink> links)
    {
        // Keep page → action → request together ahead of leaf UI elements.
        // No ranking ever adds a link or changes which files can be selected.
        var actions = links.Where(e => e.Kind is "http" or "message" or "call").Select(e => e.From).ToHashSet();
        return links.Where(e => e.From != e.To && e.Kind != "reexport")
            .OrderByDescending(e => e.Kind is "http" or "message" || (e.Kind is "component" or "call") && actions.Contains(e.To))
            .ToLookup(e => e.From);
    }

    // Follow actual dependencies, keeping branches, cycles and unconnected nodes
    // visible once each. A gap between neighbours always means no arrow.
    public IEnumerable<int> Diagram(IReadOnlySet<int> visible)
    {
        var left = visible.ToHashSet();
        foreach (var start in visible.OrderBy(i => incoming[i].Any(e => visible.Contains(e.From)))
                     .ThenByDescending(i => Groups[i].Page.Length > 0).ThenBy(i => i))
        {
            for (var at = start; left.Remove(at); at = Next(at).FirstOrDefault(left.Contains, -1))
                yield return at;
        }
    }

    public IEnumerable<int> Next(int i) => outgoing[i].Select(e => e.To).Distinct();

    public string Description(int i, IReadOnlySet<int>? context)
    {
        var group = Groups[i];
        var action = outgoing[i].FirstOrDefault(e => (e.Kind is "component" or "http" or "message") && context?.Contains(e.To) != false);
        if (action != null)
            return Tr.T(action.Kind == "component" ? "guide-shows" : "guide-requests", ("names", Name(action.To)));
        var request = incoming[i].FirstOrDefault(e => (e.Kind is "http" or "message") && context?.Contains(e.From) != false);
        if (request != null) return Tr.T("guide-handles", ("names", Name(request.From)));
        var others = group.Affected.Where(j => context?.Contains(j) != false).Take(2).Select(Name).ToList();
        if (others.Count > 0)
            return Tr.T("guide-affects", ("names", string.Join(Tr.T("list-sep"), others)));
        return group.Page;
    }

    // A shared file stays locked until every group using it is selected.
    public GuideScope Scope(IReadOnlySet<int> chosen)
    {
        var locked = chosen.SelectMany(i => Groups[i].Shared).Where(i => !chosen.Contains(i)).Distinct().ToList();
        var exclude = locked.SelectMany(i => Groups[i].Files).ToHashSet(StringComparer.OrdinalIgnoreCase);
        var files = chosen.SelectMany(i => Groups[i].Files).Distinct(StringComparer.OrdinalIgnoreCase).Order().ToList();
        return new(files.Where(f => !exclude.Contains(f)).ToList(), files.Where(exclude.Contains).ToList(), locked,
            chosen.Where(i => Groups[i].Files.All(exclude.Contains)).ToHashSet());
    }

    public string Name(int i)
    {
        if (nameLanguage == Tr.Current) return names[i];
        // Two different permissions must never appear to have the same name.
        // Prefer the page or request over a filename when it distinguishes them.
        names = Groups.Select(g => g.Title).ToArray();
        IEnumerable<IGrouping<string, int>> Duplicates() => Enumerable.Range(0, Groups.Count)
            .GroupBy(index => names[index], StringComparer.CurrentCultureIgnoreCase).Where(x => x.Count() > 1);
        foreach (var same in Duplicates())
            foreach (var index in same)
            {
                var g = Groups[index];
                var route = g.Routes.FirstOrDefault(r => r.Kind is "page" or "api");
                var label = route?.Label ?? (g.Automatic && g.Name == names[index] ? g.ReadOnlyFile ?? g.Files.FirstOrDefault() : g.Name);
                if (!string.IsNullOrEmpty(label) && label != names[index]) names[index] += " · " + label;
            }
        foreach (var same in Duplicates())
            foreach (var index in same) names[index] += " · " + Groups[index].Id;
        nameLanguage = Tr.Current;
        return names[i];
    }

    public List<int> Affected(IReadOnlySet<int> selected) =>
        selected.SelectMany(i => Groups[i].Affected).Distinct().Where(i => !selected.Contains(i))
            .OrderByDescending(i => Groups[i].Page.Length > 0).ThenBy(i => i).ToList();
}
