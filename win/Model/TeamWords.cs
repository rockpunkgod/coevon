using ArchMap.Ui;
namespace ArchMap.Model;
public static class TeamWords
{
    public static string Error(string text)
    {
        if (!text.StartsWith("TEAM_")) return text;
        var code = text.Split(':')[0].Trim().ToLowerInvariant().Replace('_','-');
        var id = "collab-" + code;
        var result = Tr.T(id);
        return result == id ? Tr.T("collab-issue-invalid") : result;
    }
}
