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
public sealed record GuideGroup(string Id, string Name, List<string> Ids, List<string> Files,
    List<string> Tests, List<int> Shared, List<GuideRoute> Routes, string Topic, List<int> Affected, string? ReadOnlyFile = null)
{
    public bool Automatic => Id.StartsWith("file:", StringComparison.Ordinal);
    public string Title
    {
        get
        {
            if (Id.StartsWith("module:", StringComparison.Ordinal)) return Name;
            var topic = Topic.Length == 0 ? Name : Tr.T("guide-topic-" + Topic);
            if (Automatic && Page.Length > 0) return Tr.T("guide-page-name", ("name", topic));
            if (Automatic && Routes.Any(r => r.Kind == "api")) return Tr.T("guide-api-name", ("name", topic));
            return Name.Contains(topic, StringComparison.CurrentCultureIgnoreCase) ? Name : topic;
        }
    }
    public string Page => Routes.FirstOrDefault(r => r.Kind == "page")?.Path ?? "";
    public string Drill => Id.StartsWith("stage:", StringComparison.Ordinal) ? Id : Ids.FirstOrDefault() ?? "";
}

public sealed record GuideScope(List<string> Files, List<string> Shared, List<int> LockedBy, bool EmptyGroup);
public sealed record Guide(string Revision, List<GuideGroup> Groups, List<GuideLink> Links, GuideCoverage Coverage)
{
    string nameLanguage = "";
    string[] names = [];
    readonly ILookup<int, int> next = Links.Where(e => e.From != e.To)
        .Select(e => (e.From, e.To)).Distinct().ToLookup(e => e.From, e => e.To);

    // Follow actual dependencies, keeping branches, cycles and unconnected nodes
    // visible once each. A gap between neighbours always means no arrow.
    public IEnumerable<int> Diagram(IReadOnlySet<int> visible)
    {
        var left = visible.ToHashSet();
        var incoming = Links.Where(e => visible.Contains(e.From) && e.From != e.To).Select(e => e.To).ToHashSet();
        foreach (var start in visible.OrderBy(i => incoming.Contains(i)).ThenBy(i => i))
        {
            for (var at = start; left.Remove(at); at = next[at].FirstOrDefault(left.Contains, -1))
                yield return at;
        }
    }

    public IEnumerable<int> Next(int i) => next[i];

    public string Description(int i)
    {
        var group = Groups[i];
        var outgoing = Links.FirstOrDefault(e => e.From == i && e.To != i && e.Kind is "component" or "http");
        if (outgoing != null)
            return Tr.T(outgoing.Kind == "component" ? "guide-shows" : "guide-requests", ("names", Name(outgoing.To)));
        var incoming = Links.FirstOrDefault(e => e.To == i && e.From != i && e.Kind == "http");
        if (incoming != null) return Tr.T("guide-handles", ("names", Name(incoming.From)));
        if (group.Affected.Count > 0)
            return Tr.T("guide-affects", ("names", string.Join(Tr.T("list-sep"), group.Affected.Take(2).Select(Name))));
        return group.Page;
    }

    // A shared file stays locked until every group using it is selected.
    public GuideScope Scope(IReadOnlySet<int> chosen)
    {
        var locked = chosen.SelectMany(i => Groups[i].Shared).Where(i => !chosen.Contains(i)).Distinct().ToList();
        var exclude = locked.SelectMany(i => Groups[i].Files).ToHashSet(StringComparer.OrdinalIgnoreCase);
        var files = chosen.SelectMany(i => Groups[i].Files).Distinct(StringComparer.OrdinalIgnoreCase).Order().ToList();
        return new(files.Where(f => !exclude.Contains(f)).ToList(), files.Where(exclude.Contains).ToList(), locked,
            chosen.Any(i => Groups[i].Files.All(exclude.Contains)));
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
                var label = route?.Label ?? (g.Automatic ? g.ReadOnlyFile ?? g.Files.FirstOrDefault() : g.Name);
                if (!string.IsNullOrEmpty(label) && label != names[index]) names[index] += " · " + label;
            }
        foreach (var same in Duplicates())
            foreach (var index in same) names[index] += " · " + Groups[index].Id;
        nameLanguage = Tr.Current;
        return names[i];
    }

    public List<int> Affected(IReadOnlySet<int> selected) =>
        selected.SelectMany(i => Groups[i].Affected).Distinct().Where(i => !selected.Contains(i)).Order().ToList();
}
