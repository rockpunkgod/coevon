using System.Runtime.InteropServices;

namespace ArchMap.Model;

/// <summary>
/// Shortcuts to the installed program take their icon from one file beside the launcher (Coevon.ico). The installer
/// writes the selected release's icon there; the release that runs writes its own too, so a shortcut shows the icon of
/// what it opens after any install or rollback, whichever launcher did it. Outside an installation this does nothing.
/// </summary>
public static class InstallIcon
{
    [DllImport("shell32.dll")]
    static extern void SHChangeNotify(int eventId, uint flags, IntPtr item1, IntPtr item2);

    const int ShcneAssocChanged = 0x0800_0000;
    const uint ShcnfIdList = 0;

    /// <summary>Writes this release's icon beside the launcher when it is not there already. Never throws.</summary>
    public static void Keep()
    {
        try
        {
            var release = new DirectoryInfo(AppContext.BaseDirectory.TrimEnd('\\', '/'));
            var root = release.Parent?.Parent;
            if (release.Parent?.Name != "releases" || root == null || !File.Exists(Path.Combine(root.FullName, "archmap-rust.root")))
                return;
            var own = Path.Combine(release.FullName, "Assets", "archmap.ico");
            if (!File.Exists(own)) return;
            var bytes = File.ReadAllBytes(own);
            var shared = Path.Combine(root.FullName, "Coevon.ico");
            if (File.Exists(shared) && File.ReadAllBytes(shared).AsSpan().SequenceEqual(bytes)) return;
            var temp = Path.Combine(root.FullName, $".icon-{Environment.ProcessId}.tmp");
            File.WriteAllBytes(temp, bytes);
            File.Move(temp, shared, overwrite: true);
            SHChangeNotify(ShcneAssocChanged, ShcnfIdList, IntPtr.Zero, IntPtr.Zero);
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException) { }
    }
}
