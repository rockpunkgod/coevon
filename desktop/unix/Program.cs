using Uno.UI.Hosting;

namespace ArchMap;

static class Program
{
    [STAThread]
    static void Main(string[] args) =>
        UnoPlatformHostBuilder.Create().App(() => new App()).UseX11().UseMacOS().Build().Run();
}
