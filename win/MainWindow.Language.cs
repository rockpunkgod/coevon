using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;

namespace ArchMap;

/// <summary>
/// The interface language (v4.0). The person picks it under More › Language; the window and the background service
/// both say their words in it, from the same Fluent files, and it is kept with the window's other choices. The words in
/// a map are the project's own and stay as written. The frame (navigation, title bar, the More menu) is said again here;
/// XAML names its other fixed words by id (<see cref="Words"/>); the panes that keep words of their own say them again
/// themselves, and every page is drawn again in the new language.
/// </summary>
public sealed partial class MainWindow
{
    /// <summary>The project the title bar names, so it can be said again in another language.</summary>
    string? shownProject;

    void InitLanguage()
    {
        // The language itself was set before the window was made (EarlyLanguage).
        followWindows = Choice("", Tr.T("menu-language-system"));
        foreach (var (code, name) in Tr.Languages)
            // Each language is named in itself, so whoever can't read the current one still finds theirs.
            Choice(code, name);
        Tr.Changed += ApplyLanguage;
        if (Tr.Current != "zh-CN") ApplyLanguage();
        TeamItem.Text = Tr.T("menu-team");
        TeamNav.Content = Tr.T("nav-team");
        ToolTipService.SetToolTip(TeamNav, Tr.T("nav-team-tip"));
    }

    RadioMenuFlyoutItem? followWindows;

    RadioMenuFlyoutItem Choice(string choice, string name)
    {
        var item = new RadioMenuFlyoutItem { Text = name, GroupName = "language", IsChecked = choice == Tr.Choice };
        AutomationProperties.SetName(item, name);
        item.Click += (_, _) =>
        {
            Tr.Choose(choice);
            SaveWindow();
            _ = Quietly("setLanguage", new { code = Tr.Current });
        };
        LanguageMenu.Items.Add(item);
        return item;
    }

    void ApplyLanguage()
    {
        // Arabic reads right to left, so the whole window turns round; the map canvases keep left to right (see
        // GraphView and DrillView), since the order things run in reads left to right in every language.
        Root.FlowDirection = Tr.Direction;
        if (followWindows != null)
        {
            followWindows.Text = Tr.T("menu-language-system");
            AutomationProperties.SetName(followWindows, followWindows.Text);
        }
        ExploreHeader.Content = Tr.T("nav-explore");
        WorkHeader.Content = Tr.T("nav-work");
        foreach (var item in Nav.MenuItems.OfType<NavigationViewItem>())
            if (item.Tag is string tag)
            {
                item.Content = Tr.T("nav-" + tag);
                ToolTipService.SetToolTip(item, Tr.T("nav-" + tag + "-tip"));
            }

        var waiting = Host.Get<Model.DecisionsState>("decisions")?.Items.Count ?? 0;
        AutomationProperties.SetName(DecisionsBtn, Tr.T("title-decisions-count", ("count", waiting)));
        ToolTipService.SetToolTip(DecisionsBtn, Tr.T("title-decisions-tip"));
        DecisionsText.Text = Tr.T("title-decisions");
        Say(BusinessBtn, "title-business", "title-business-tip");
        BusinessText.Text = Tr.T("title-business");
        Say(PaneToggle, "title-pane", "title-pane-tip");
        Say(MoreBtn, "menu-more", "menu-more");
        Search.PlaceholderText = Tr.T("title-search");
        ShowProject(shownProject);
        changes.Refresh();
        todo.Refresh();
        tasks.Refresh();
        team.LanguageChanged();
        strip.Refresh();
        ShowDecisions();
        RefreshAll();
        if (Drilling) OnDrillState();
        _ = RefreshTray();
        AllEdgesText.Text = Tr.T("header-all-edges");
        Say(AllEdgesBtn, "header-all-edges", "header-all-edges-tip");
        RequirementsText.Text = Tr.T("header-requirements");
        Say(RequirementsBtn, "header-requirements", "header-requirements-tip");
        AddModuleText.Text = Tr.T("header-add-module");
        Say(AddModuleBtn, "header-add-module-name", "header-add-module-name");
        UpdateHeader();

        foreach (var (item, id, tip) in new (MenuFlyoutItemBase, string, string?)[]
        {
            (OpenProjectItem, "menu-open-project", "menu-open-project-tip"),
            (OpenMapItem, "menu-open-map", "menu-open-map-tip"),
            (ReloadItem, "menu-reload", null),
            (RepoItem, "menu-choose-repo", "menu-choose-repo-tip"),
            (RevealItem, "menu-reveal", null),
            (RolesItem, "menu-roles", null),
            (AgentsItem, "menu-agents", null),
            (ActivityItem, "menu-activity", null),
            (ExtensionsMenu, "menu-extensions", null),
            (StrictItem, "menu-strict", "menu-strict-tip"),
            (TeamItem, "menu-team", "nav-team-tip"),
            (AppearanceMenu, "menu-appearance", null),
            (ThemeSystem, "menu-theme-system", null),
            (ThemeLight, "menu-theme-light", null),
            (ThemeDark, "menu-theme-dark", null),
            (MotionMenu, "menu-motion", null),
            (MotionSystem, "menu-motion-system", null),
            (MotionOn, "menu-motion-on", null),
            (MotionReduced, "menu-motion-reduced", null),
            (LanguageMenu, "menu-language", "menu-language-tip"),
            (KeysItem, "menu-keys", null),
        })
        {
            var text = Tr.T(id);
            if (item is MenuFlyoutItem m) m.Text = text;
            else if (item is MenuFlyoutSubItem s) s.Text = text;
            if (tip != null) ToolTipService.SetToolTip(item, Tr.T(tip));
        }
    }

    static void Say(FrameworkElement element, string name, string tip)
    {
        AutomationProperties.SetName(element, Tr.T(name));
        ToolTipService.SetToolTip(element, Tr.T(tip));
    }
}
