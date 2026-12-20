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
        ApplyLanguage();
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
        AppTitleBar.FlowDirection = Tr.Direction;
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
        Say(PaneToggle, "pane-toggle-name", "pane-toggle-tip");
        Say(MoreBtn, "menu-more", "menu-more");
        FitSearch();
        ZoomText.Content = ZoomLabel(graph.Zoom);
        AutomationProperties.SetName(ZoomText, Tr.T("main-zoom-fit-window-2", ("text", ZoomText.Content)));
        MoreBtn.Flyout.Placement = Tr.Current == "ar" ? Microsoft.UI.Xaml.Controls.Primitives.FlyoutPlacementMode.BottomEdgeAlignedLeft
            : Microsoft.UI.Xaml.Controls.Primitives.FlyoutPlacementMode.BottomEdgeAlignedRight;
        DispatcherQueue.TryEnqueue(FitCaptionGap);
        ShowProject(shownProject);
        if (Data is { } map)
        {
            flow.SetData(map);
            graph.Relayout();
        }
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
        SignalsText.Text = Tr.T("signals-title");
        Say(SignalsBtn, "signals-title", "signals-input");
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

    void FitCaptionGap()
    {
        if (Tr.Current != "ar" || AppWindow.TitleBar.RightInset == 0)
        {
            CaptionFrame.Padding = new Thickness(0);
            return;
        }
        var toggle = FindPart<Button>(AppTitleBar, "PART_PaneToggleButton");
        if (toggle is not { ActualWidth: > 0 } || !AppTitleBar.IsLoaded) return;
        // Measure inside the title bar, excluding any space already reserved by its RTL template.
        // The LTR template leaves its minimum drag column and the right header's margin before the native buttons.
        var bar = AppTitleBar.TransformToVisual(CaptionFrame).TransformBounds(
            new Windows.Foundation.Rect(0, 0, AppTitleBar.ActualWidth, AppTitleBar.ActualHeight));
        var button = toggle.TransformToVisual(CaptionFrame).TransformBounds(
            new Windows.Foundation.Rect(0, 0, toggle.ActualWidth, toggle.ActualHeight));
        var minDrag = Application.Current.Resources.TryGetValue("TitleBarMinDragRegionWidth", out var resource) && resource is double width ? width : 48;
        var wanted = AppWindow.TitleBar.RightInset / Scale + minDrag + 4;
        var padding = Math.Max(0, Math.Ceiling(wanted - (bar.Right - button.Right)));
        if (Math.Abs(CaptionFrame.Padding.Right - padding) >= 1)
            CaptionFrame.Padding = new Thickness(0, 0, padding, 0);
    }

    Grid? searchSlot;

    void FitSearch()
    {
        var full = Tr.T(view == "guide" ? "guide-search" : "title-search");
        var query = FindPart<Button>(Search, "QueryButton");
        if (query != null) Kit.Name(query, Tr.T("search-short"));
        var placeholder = FindPart<ContentControl>(Search, "PlaceholderTextContentPresenter");
        var sample = new TextBlock
        {
            Text = full, FontFamily = placeholder?.FontFamily ?? Search.FontFamily, FontSize = placeholder?.FontSize ?? Search.FontSize,
            FontWeight = placeholder?.FontWeight ?? Search.FontWeight, CharacterSpacing = placeholder?.CharacterSpacing ?? Search.CharacterSpacing,
        };
        sample.Measure(new Windows.Foundation.Size(double.PositiveInfinity, double.PositiveInfinity));
        var natural = Math.Ceiling(sample.DesiredSize.Width);
        var padding = placeholder?.Padding ?? new Thickness(10, 0, 6, 0);
        var border = placeholder?.Margin ?? Search.BorderThickness;
        // The placeholder spans columns 0 and 1. The query button and end gutter occupy the last two columns.
        var last = query != null && Microsoft.UI.Xaml.Media.VisualTreeHelper.GetParent(query) is Grid grid
            && grid.ColumnDefinitions.Count > 3 ? grid.ColumnDefinitions[3].ActualWidth : 4;
        var chrome = (query is { ActualWidth: > 0 } ? query.ActualWidth : 32) + (query?.Margin.Left ?? 2)
            + (query?.Margin.Right ?? 0) + last + border.Left + border.Right + padding.Left + padding.Right;
        var width = Search.ActualWidth;
        if (searchSlot is { ActualWidth: > 0 } slot)
        {
            width = Math.Clamp(Math.Min(slot.ActualWidth, natural + chrome + 2), Search.MinWidth, Search.MaxWidth);
            Search.Width = width;
        }
        Search.PlaceholderText = width > 0 && natural > width - chrome + 1 ? Tr.T("search-short") : full;
    }

    static T? FindPart<T>(DependencyObject parent, string name) where T : FrameworkElement
    {
        for (int i = 0; i < Microsoft.UI.Xaml.Media.VisualTreeHelper.GetChildrenCount(parent); i++)
        {
            var child = Microsoft.UI.Xaml.Media.VisualTreeHelper.GetChild(parent, i);
            if (child is T part && part.Name == name) return part;
            if (FindPart<T>(child, name) is { } nested) return nested;
        }
        return null;
    }

    void FitHeader()
    {
        if (MapHeader.ActualWidth <= 0 || GraphCommands.Visibility != Visibility.Visible) return;
        var labels = new[] { SignalsText, AllEdgesText, RequirementsText, AddModuleText };
        foreach (var label in labels) label.Visibility = Visibility.Visible;
        var size = new Windows.Foundation.Size(double.PositiveInfinity, double.PositiveInfinity);
        GraphCommands.Measure(size);
        PageSub.Measure(size);
        if (GraphCommands.DesiredSize.Width + PageSub.DesiredSize.Width + MapHeader.ColumnSpacing
            + MapHeader.Padding.Left + MapHeader.Padding.Right > MapHeader.ActualWidth)
            foreach (var label in labels) label.Visibility = Visibility.Collapsed;
    }

    void FitSelectionSpace()
    {
        var selected = selection.Visibility == Visibility.Visible;
        var gap = selected ? selection.ActualHeight + 28 : 0;
        flow.Margin = new Thickness(0, 0, 0, gap);
        // Both the graph legend and selection bar are anchored to the bottom of PageHost.
        SelectionHost.Margin = new Thickness(16, 0, 16, view == "graph" && selected ? graph.LegendHeight + 6 : 16);
    }

    static void Say(FrameworkElement element, string name, string tip)
    {
        AutomationProperties.SetName(element, Tr.T(name));
        ToolTipService.SetToolTip(element, Tr.T(tip));
    }
}
