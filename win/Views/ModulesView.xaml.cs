using System.Collections.ObjectModel;
using System.ComponentModel;
using System.Text.RegularExpressions;
using ArchMap.Model;
using ArchMap.Ui;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Automation.Peers;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Input;
using Microsoft.UI.Xaml.Media;

namespace ArchMap.Views;

public sealed class ModuleItem : INotifyPropertyChanged
{
    /// <summary>What a screen reader says for the row.</summary>
    public override string ToString() => $"{Name}，{Kind}";

    public string Id { get; init; } = "";
    public string Name { get; init; } = "";
    public string Kind { get; init; } = "";
    public string What { get; init; } = "";
    public Visibility WhatVisibility => What.Length > 0 ? Visibility.Visible : Visibility.Collapsed;
    public string Glyph { get; init; } = "";
    public string Facts { get; init; } = "";
    public Visibility FactsVisibility => Facts.Length > 0 ? Visibility.Visible : Visibility.Collapsed;
    public string UsedBy { get; init; } = "";

    double opacity = 1;
    public double Opacity { get => opacity; set { if (opacity != value) { opacity = value; Raise(nameof(Opacity)); } } }
    string hops = "";
    public string Hops { get => hops; set { if (hops != value) { hops = value; Raise(nameof(Hops)); Raise(nameof(HopsVisibility)); } } }
    public Visibility HopsVisibility => hops.Length > 0 ? Visibility.Visible : Visibility.Collapsed;
    // the run evidence kept on this module (logs, call traces, serial and CAN captures), from the overlay
    string evidence = "";
    public string Evidence { get => evidence; set { if (evidence != value) { evidence = value; Raise(nameof(Evidence)); Raise(nameof(EvidenceVisibility)); } } }
    public Visibility EvidenceVisibility => evidence.Length > 0 ? Visibility.Visible : Visibility.Collapsed;
    Visibility previewVisibility = Visibility.Collapsed;
    public Visibility PreviewVisibility { get => previewVisibility; set { if (previewVisibility != value) { previewVisibility = value; Raise(nameof(PreviewVisibility)); } } }
    public event PropertyChangedEventHandler? PropertyChanged;
    void Raise(string n) => PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(n));
}

public sealed class ModuleGroup : ObservableCollection<ModuleItem>
{
    public string Name { get; init; } = "";
    public string CountText => $"{Count} 个";
}

public sealed class PinItem
{
    /// <summary>What a screen reader says for the row.</summary>
    public override string ToString() => $"{Pin} {Signal}";

    public string Pin { get; init; } = "";
    public string Signal { get; init; } = "";
    public string Mode { get; init; } = "";
    public string ModuleName { get; init; } = "";
    public string ModuleId { get; init; } = "";
}

/// <summary>The 接口 view: interface modules grouped by kind, and a pin table for firmware.</summary>
public sealed partial class ModulesView : UserControl
{
    readonly IShell host;
    readonly Dictionary<string, ModuleItem> items = new();
    List<PinItem> pins = new();
    string sortKey = "pin";
    bool sortDesc, syncing;
    int settling;
    readonly ListRows listRows;
    // A row asked for before the list had settled. Scrolling to it then is undone, so it waits.
    (string Id, bool Focus)? waiting;
    // the open 添加模块 dialog, the map it was opened for, and whether a map switch has made it stale
    ContentDialog? addDialog;
    string? addMap;
    bool addStale;
    MapData? bound;
    string? evidenceDetailFor;
    string evidenceDetailKey = "";

    public ModulesView(IShell host)
    {
        this.host = host;
        InitializeComponent();
        List.Loaded += (_, _) => Settle();
        listRows = new(List, () => host.FocusId is { } id ? items.GetValueOrDefault(id) : null);
        RunOverlay.Changed += OnPreviewChanged;
        ActualThemeChanged += (_, _) => { evidenceDetailFor = null; evidenceDetailKey = ""; UpdateEvidenceDetail(); };
    }

    void OnPreviewChanged()
    {
        var preview = RunOverlay.Preview;
        var hl = preview ?? host.Highlight;
        foreach (var (id, item) in items)
        {
            item.PreviewVisibility = preview?.Contains(id) == true ? Visibility.Visible : Visibility.Collapsed;
            item.Opacity = hl == null || hl.Contains(id) || (preview == null && host.SelSet.Contains(id)) ? 1 : 0.38;
        }
        ShowEvidence();
    }

    void OnOverlayChanged(object? sender, EventArgs e) => ShowEvidence();

    void ShowEvidence()
    {
        var d = bound;
        foreach (var (id, item) in items)
        {
            var rows = d == null ? new List<(ActivityEvent Row, TaskActivity? Task)>() : RunOverlay.Evidence(d, id);
            item.Evidence = rows.Count > 0
                ? $"运行证据 {rows.Count} 份 · 最近 {RunPanels.FormatLabel(RunOverlay.Text(rows[0].Row.Data, "format"))} {RunPanels.Time(rows[0].Row.At)}"
                : "";
        }
        UpdateEvidenceDetail();
    }

    void UpdateEvidenceDetail()
    {
        var d = bound;
        var picked = d == null || Tabs.SelectedItem == TabPins ? new List<string>() : host.Sel.Where(d.IsMod).ToList();
        if (picked.Count != 1)
        {
            EvidenceDetail.Visibility = Visibility.Collapsed;
            evidenceDetailFor = null;
            evidenceDetailKey = "";
            return;
        }
        var id = picked[0];
        var rows = RunOverlay.Evidence(d!, id);
        EvidenceDetail.Visibility = Visibility.Visible;
        var heading = $"{d!.Title(id)}（{id}）· 运行证据（{rows.Count} 份）";
        EvidenceExpander.Header = heading;
        // The control takes the name a screen reader reads from its first heading only.
        AutomationProperties.SetName(EvidenceExpander, heading);
        if (evidenceDetailFor != id)
        {
            evidenceDetailFor = id;
            evidenceDetailKey = "";
            EvidenceAttachHost.Child = RunPanels.AttachEvidence(() => host.Data, id, ActualTheme);
        }
        var key = string.Join("|", rows.Select(r => $"{r.Task?.Id}:{r.Row.Id}"));
        if (key != evidenceDetailKey || EvidenceListHost.Child == null)
        {
            evidenceDetailKey = key;
            EvidenceListHost.Child = RunPanels.EvidenceList(rows, ActualTheme);
        }
    }

    /// <summary>挂上证据: a log, call trace, serial or CAN capture from the workspace, on the module picked in the list.</summary>
    async void OnAttachEvidence(object sender, RoutedEventArgs e)
    {
        var d = host.Data;
        if (d == null || XamlRoot == null) return;
        var picked = host.Sel.Where(d.IsMod).ToList();
        var body = new StackPanel { Spacing = 12, MinWidth = 340 };
        EventHandler? refresh = null;
        Action? filterRefresh = null;
        if (picked.Count != 1)
            body.Children.Add(new TextBlock { Text = "先在列表里选一个模块，再查看或挂上证据。", TextWrapping = TextWrapping.Wrap });
        else
        {
            var id = picked[0];
            var listHost = new Border();
            void Fill() => listHost.Child = RunPanels.EvidenceList(RunOverlay.Evidence(d, id), ActualTheme);
            Fill();
            refresh = (_, _) => Fill();
            filterRefresh = Fill;
            d.Overlay.Changed += refresh;
            RunOverlay.Changed += filterRefresh;
            body.Children.Add(new TextBlock { Text = $"{d.Title(id)}（{id}）的运行证据：按时间和对应提交留存，点开可看文本内容。", TextWrapping = TextWrapping.Wrap });
            body.Children.Add(listHost);
            body.Children.Add(RunPanels.AttachEvidence(() => host.Data, id, ActualTheme));
        }
        var dialog = new ContentDialog
        {
            XamlRoot = XamlRoot, Title = "模块运行证据",
            Content = new ScrollViewer { Content = body, MaxHeight = 520, HorizontalScrollMode = ScrollMode.Disabled, VerticalScrollBarVisibility = ScrollBarVisibility.Auto },
            CloseButtonText = "关闭", DefaultButton = ContentDialogButton.Close,
        };
        try { await dialog.ShowAsync(); }
        catch (Exception) { }   // another dialog is already open on this window
        finally
        {
            if (refresh != null) d.Overlay.Changed -= refresh;
            if (filterRefresh != null) RunOverlay.Changed -= filterRefresh;
        }
    }

    public static string GlyphFor(Module m)
    {
        var k = (m.Kind ?? "") + " " + (m.Group ?? "");
        Symbol s =
            k.Contains("邮件") ? Symbol.Mail :
            k.Contains("数据库") || k.Contains("数据") ? Symbol.Library :
            k.Contains("窗口") || k.Contains("桌面") ? Symbol.NewWindow :
            k.Contains("网页") || k.Contains("对外") ? Symbol.Globe :
            k.Contains("API") || k.Contains("服务") ? Symbol.World :
            k.Contains("电机") ? Symbol.Sync :
            k.Contains("遥控") ? Symbol.Remote :
            k.Contains("惯性") || k.Contains("IMU") ? Symbol.Rotate :
            k.Contains("上位机") || k.Contains("视觉") ? Symbol.Camera :
            k.Contains("时钟") || k.Contains("时基") || k.Contains("定时") ? Symbol.Clock :
            k.Contains("RTOS") || k.Contains("中间件") ? Symbol.Library :
            k.Contains("看门狗") || k.Contains("中断") || k.Contains("系统") ? Symbol.Setting :
            k.Contains("板外") ? Symbol.Remote :
            Symbol.Link;
        return ((char)(int)s).ToString();
    }

    public void SetData(MapData d)
    {
        var switched = !SameMap(bound?.MapPath, d.MapPath);
        if (bound != null) bound.Overlay.Changed -= OnOverlayChanged;
        bound = d;
        d.Overlay.Changed += OnOverlayChanged;
        if (switched) { evidenceDetailFor = null; evidenceDetailKey = ""; }
        if (addDialog != null && !SameMap(addMap, d.MapPath))
        {
            addStale = true;
            addDialog.Hide();
        }
        items.Clear();
        var groups = new List<ModuleGroup>();
        foreach (var grp in d.Modules.GroupBy(m => string.IsNullOrEmpty(m.Group) ? "其他" : m.Group!))
        {
            var g = new ModuleGroup { Name = grp.Key };
            foreach (var m in grp)
            {
                var facts = new List<string>();
                if (m.Pins.Count > 0) facts.Add($"{m.Pins.Count} 个引脚");
                if (m.Irq.Count > 0) facts.Add($"中断 {string.Join("、", m.Irq.Select(q => MapData.Get(q, "name") + " " + MapData.Get(q, "priority")))}");
                if (m.Dma.Count > 0) facts.Add($"DMA {string.Join("、", m.Dma.Select(x => MapData.Get(x, "stream")).Where(x => x.Length > 0))}");
                if (m.Via.Count > 0) facts.Add($"经由 {string.Join("、", m.Via.Select(d.Title))}");
                if (m.Config.Count > 0 && facts.Count < 2) facts.Add(string.Join("；", m.Config.Take(3).Select(kv => $"{kv.Key}={MapData.Str(kv.Value)}")));
                var users = d.Users[m.Id];
                var item = new ModuleItem
                {
                    Id = m.Id, Name = m.Name, Kind = m.Kind ?? "", What = m.What ?? "", Glyph = GlyphFor(m),
                    Facts = string.Join(" · ", facts),
                    UsedBy = users.Count == 0 ? "没有步骤用到" : $"{users.Count} 个步骤：{string.Join("、", users.Take(4).Select(u => u.Step))}{(users.Count > 4 ? " 等" : "")}",
                };
                items[m.Id] = item;
                g.Add(item);
            }
            groups.Add(g);
        }
        Settle();
        Source.Source = groups;
        pins = d.Modules.SelectMany(m => m.Pins.Select(p => new PinItem
        {
            Pin = MapData.Get(p, "pin"), Signal = MapData.Get(p, "signal"), Mode = MapData.Get(p, "mode"), ModuleName = m.Name, ModuleId = m.Id,
        })).ToList();
        TabPins.Visibility = pins.Count > 0 ? Visibility.Visible : Visibility.Collapsed;
        Empty.Visibility = d.Modules.Count == 0 ? Visibility.Visible : Visibility.Collapsed;
        // An empty page offers adding a module in its middle; the header does not offer it a second time.
        AddButton.Visibility = d.Modules.Count == 0 || TabPins.IsSelected ? Visibility.Collapsed : Visibility.Visible;
        EvidenceButton.Visibility = d.Modules.Count == 0 ? Visibility.Collapsed : AddButton.Visibility;
        SortPins();
        ShowEvidence();
        Refresh();
    }

    static string PinKey(string pin)
    {
        var m = Regex.Match(pin, @"^P([A-Z])(\d+)");
        return m.Success ? $"{m.Groups[1].Value}{int.Parse(m.Groups[2].Value):D3}" : pin;
    }

    void SortPins()
    {
        Func<PinItem, string> key = sortKey switch
        {
            "signal" => p => p.Signal,
            "mode" => p => p.Mode,
            "module" => p => p.ModuleName,
            _ => p => PinKey(p.Pin),
        };
        Pins.ItemsSource = (sortDesc ? pins.OrderByDescending(key) : pins.OrderBy(key)).ThenBy(p => PinKey(p.Pin)).ToList();
    }

    void OnSort(object sender, RoutedEventArgs e)
    {
        var k = (string)((FrameworkElement)sender).Tag;
        sortDesc = k == sortKey && !sortDesc;
        sortKey = k;
        SortPins();
    }

    void OnTab(SelectorBar sender, SelectorBarSelectionChangedEventArgs args)
    {
        var p = sender.SelectedItem == TabPins;
        PinsPanel.Visibility = p ? Visibility.Visible : Visibility.Collapsed;
        List.Visibility = p ? Visibility.Collapsed : Visibility.Visible;
        AddButton.Visibility = p || host.Data?.Modules.Count is null or 0 ? Visibility.Collapsed : Visibility.Visible;
        EvidenceButton.Visibility = p || host.Data?.Modules.Count is null or 0 ? Visibility.Collapsed : Visibility.Visible;
        UpdateEvidenceDetail();
    }

    /// <summary>
    /// The list drops its old rows some time after new ones are set or it is shown, and reports that as a selection change.
    /// Until it has settled, its reports are ignored, and then it is set to the window's selection.
    /// </summary>
    void Settle()
    {
        var turn = ++settling;
        DispatcherQueue.TryEnqueue(Microsoft.UI.Dispatching.DispatcherQueuePriority.Low, () => App.Guard(() =>
        {
            List.UpdateLayout();
            if (turn != settling) return;
            settling = 0;
            Refresh();
            if (waiting is { } row) Reveal(row.Id, row.Focus);
        }));
    }

    public void Refresh()
    {
        OnPreviewChanged();
        foreach (var (id, item) in items)
            item.Hops = host.Traced.TryGetValue(id, out var h) ? (host.TraceDir == "up" ? $"↑{h}" : $"↓{h}") : "";
        UpdateEvidenceDetail();
        // the list only takes selection changes while it is on screen; SetView calls Refresh again when it is shown
        if (Visibility != Visibility.Visible || !List.IsLoaded) return;
        var want = host.SelSet;
        var have = List.SelectedItems.OfType<ModuleItem>().Select(i => i.Id).ToHashSet();
        if (have.SetEquals(want.Where(items.ContainsKey))) return;
        syncing = true;
        try
        {
            if (want.Count == 0) List.SelectedItems.Clear();
            else
            {
                foreach (var it in List.SelectedItems.OfType<ModuleItem>().Where(i => !want.Contains(i.Id)).ToList()) List.SelectedItems.Remove(it);
                foreach (var id in host.Sel) if (items.TryGetValue(id, out var it) && !have.Contains(id)) List.SelectedItems.Add(it);
            }
        }
        catch (Exception) { }
        finally { syncing = false; }
    }

    public void Reveal(string id, bool focus = true)
    {
        if (!items.TryGetValue(id, out var item)) return;
        if (Tabs.SelectedItem != TabModules) Tabs.SelectedItem = TabModules;
        waiting = settling != 0 || !List.IsLoaded ? (id, focus) : null;
        if (waiting != null) return;
        // A page that was just shown has no rows on screen until it is laid out.
        List.UpdateLayout();
        listRows.Show(item);
        if (focus) DispatcherQueue.TryEnqueue(() => App.Guard(() => (List.ContainerFromItem(item) as ListViewItem)?.Focus(FocusState.Programmatic)));
    }

    void OnSelectionChanged(object sender, SelectionChangedEventArgs e)
    {
        if (syncing || settling != 0) return;
        var ids = List.SelectedItems.OfType<ModuleItem>().Select(i => i.Id).ToList();
        var focus = e.AddedItems.OfType<ModuleItem>().LastOrDefault()?.Id ?? ids.LastOrDefault();
        var keepSteps = host.Sel.Where(i => host.Data?.IsStep(i) == true);
        host.Select(keepSteps.Concat(ids), focus: focus);
    }

    void OnPinSelected(object sender, SelectionChangedEventArgs e)
    {
        if (Pins.SelectedItem is PinItem p) host.Select(new[] { p.ModuleId }, focus: p.ModuleId);
    }

    static ModuleItem? ItemOf(object source) => (source as FrameworkElement)?.DataContext as ModuleItem;

    void OnRightTapped(object sender, RightTappedRoutedEventArgs e)
    {
        var item = ItemOf(e.OriginalSource);
        if (item == null) return;
        if (!host.SelSet.Contains(item.Id)) host.Select(new[] { item.Id }, focus: item.Id);
        host.OpenMenu(item.Id, List, e.GetPosition(List));
        e.Handled = true;
    }

    void OnDoubleTapped(object sender, DoubleTappedRoutedEventArgs e)
    {
        var item = ItemOf(e.OriginalSource);
        if (item != null) host.Reveal(item.Id, "graph");
    }

    // ---------------------------------------------------------------- 添加模块

    static bool SameMap(string? a, string? b) => a != null && b != null && string.Equals(a, b, StringComparison.OrdinalIgnoreCase);

    void OnAddModule(object sender, RoutedEventArgs e) => _ = ShowAddModuleAsync();

    public async Task ShowAddModuleAsync()
    {
        var d = host.Data;
        if (d == null || addDialog != null || XamlRoot == null) return;
        // everything below writes to the map that was open when the dialog appeared, never to whatever is open later
        var mapPath = d.MapPath;

        TextBox Box(string header, string placeholder, string name)
        {
            var b = new TextBox { Header = header, PlaceholderText = placeholder, HorizontalAlignment = HorizontalAlignment.Stretch };
            AutomationProperties.SetName(b, name);
            return b;
        }

        var idBox = Box("ID（必填）", "如 uart-debug、payment-api", "模块 ID，必填");
        var nameBox = Box("名称（必填）", "如 调试串口、支付接口", "模块名称，必填");
        var kindBox = Box("类型（可选）", "如 串口、API 服务、数据库", "模块类型，可选");
        var groups = d.Modules.Select(m => m.Group).Where(g => !string.IsNullOrEmpty(g)).Distinct().Take(3).ToList();
        var groupBox = Box("分组（可选）", groups.Count > 0 ? $"如 {string.Join("、", groups)}；留空归入“其他”" : "留空归入“其他”", "模块分组，可选");
        var whatBox = Box("说明（可选）", "这个模块对外提供什么、谁在用它", "模块说明，可选");
        whatBox.AcceptsReturn = true;
        whatBox.TextWrapping = TextWrapping.Wrap;
        whatBox.MinHeight = 60;
        whatBox.MaxHeight = 120;
        // code locations are read against the map's source root ("root"), which is not always the repository
        var atRepo = d.Root is "" or ".";
        var codeBox = Box("代码位置（可选，每行一个）", "drivers/uart.c\napi/pay.ts:createOrder", "代码位置，可选，每行一个相对地图源码根的路径或 文件:符号");
        codeBox.AcceptsReturn = true;
        codeBox.TextWrapping = TextWrapping.NoWrap;
        codeBox.FontFamily = new FontFamily("Cascadia Mono, Consolas");
        codeBox.MinHeight = 72;
        codeBox.MaxHeight = 140;
        ScrollViewer.SetHorizontalScrollBarVisibility(codeBox, ScrollBarVisibility.Auto);
        var codeHint = new TextBlock
        {
            Text = atRepo ? "相对地图源码根（这张地图就是仓库根目录）的路径，可写成 文件 或 文件:符号。"
                : $"相对地图源码根 {d.Root}/ 的路径，可写成 文件 或 文件:符号；如 drivers/uart.c 指 {d.Root}/drivers/uart.c。",
            Style = (Style)Application.Current.Resources["AppCaptionTextBlockStyle"],
            Foreground = (Brush)Application.Current.Resources["TextFillColorSecondaryBrush"], TextWrapping = TextWrapping.Wrap, Margin = new Thickness(0, -8, 0, 0),
        };

        // related steps, preselecting the steps that are selected in the map right now
        var preset = host.Sel.Where(d.IsStep).ToHashSet();
        var stepsHeader = new TextBlock { Text = "相关步骤（可选）" };
        var stepList = new ListView
        {
            SelectionMode = ListViewSelectionMode.Multiple, MaxHeight = 220, BorderThickness = new Thickness(1),
            BorderBrush = (Brush)Application.Current.Resources["ControlStrokeColorDefaultBrush"], CornerRadius = new CornerRadius(4),
        };
        AutomationProperties.SetName(stepList, "相关步骤，可多选");
        foreach (var n in d.Nodes)
        {
            var stage = d.StageOf.TryGetValue(n.Id, out var s) ? s.Name : "";
            var row = new StackPanel { Padding = new Thickness(0, 4, 0, 4) };
            row.Children.Add(new TextBlock { Text = n.Title.Length > 0 ? n.Title : n.Id, TextTrimming = TextTrimming.CharacterEllipsis });
            row.Children.Add(new TextBlock
            {
                Text = stage.Length > 0 ? $"{stage} · {n.Id}" : n.Id, Style = (Style)Application.Current.Resources["AppCaptionTextBlockStyle"],
                Foreground = (Brush)Application.Current.Resources["TextFillColorSecondaryBrush"], TextTrimming = TextTrimming.CharacterEllipsis,
            });
            var li = new ListViewItem { Content = row, Tag = n.Id, IsSelected = preset.Contains(n.Id) };
            AutomationProperties.SetName(li, n.Title.Length > 0 ? n.Title : n.Id);
            stepList.Items.Add(li);
        }
        void CountSteps() => stepsHeader.Text = stepList.SelectedItems.Count > 0 ? $"相关步骤（可选，已选 {stepList.SelectedItems.Count} 个）" : "相关步骤（可选）";
        stepList.SelectionChanged += (_, _) => CountSteps();
        CountSteps();
        UIElement steps = d.Nodes.Count > 0 ? stepList : new TextBlock
        {
            Text = "地图里还没有步骤。", Foreground = (Brush)Application.Current.Resources["TextFillColorSecondaryBrush"],
        };

        var error = new TextBlock
        {
            Visibility = Visibility.Collapsed, TextWrapping = TextWrapping.Wrap,
            Foreground = (Brush)Application.Current.Resources["SystemFillColorCriticalBrush"],
        };
        AutomationProperties.SetLiveSetting(error, AutomationLiveSetting.Assertive);
        var progress = new ProgressBar { IsIndeterminate = true, Visibility = Visibility.Collapsed };

        var form = new StackPanel { Spacing = 12, MinWidth = 280, Padding = new Thickness(0, 0, 16, 0) };
        foreach (var c in new UIElement[] { idBox, nameBox, kindBox, groupBox, whatBox, codeBox, codeHint, stepsHeader, steps, error, progress }) form.Children.Add(c);
        Control[] inputs = { idBox, nameBox, kindBox, groupBox, whatBox, codeBox, stepList };

        // the dialog does not scroll its content itself: on a short window the step list and the error would be cut off
        var dialog = new ContentDialog
        {
            XamlRoot = XamlRoot, Title = "添加模块",
            Content = new ScrollViewer { Content = form, HorizontalScrollMode = ScrollMode.Disabled, VerticalScrollBarVisibility = ScrollBarVisibility.Auto },
            PrimaryButtonText = "添加", CloseButtonText = "取消", DefaultButton = ContentDialogButton.Primary,
        };

        void ShowError(string message, Control? field = null)
        {
            error.Text = message;
            error.Visibility = Visibility.Visible;
            AutomationProperties.SetName(error, message);
            FrameworkElementAutomationPeer.FromElement(error)?.RaiseAutomationEvent(AutomationEvents.LiveRegionChanged);
            if (field != null) field.Focus(FocusState.Programmatic);
            else error.StartBringIntoView();
        }

        var busy = false;
        void SetBusy(bool on)
        {
            busy = on;
            foreach (var c in inputs) c.IsEnabled = !on;
            progress.Visibility = on ? Visibility.Visible : Visibility.Collapsed;
            dialog.IsPrimaryButtonEnabled = !on;
            dialog.PrimaryButtonText = on ? "正在添加…" : "添加";
        }

        dialog.PrimaryButtonClick += async (_, args) =>
        {
            // the dialog only closes after the map is written, so the form keeps its input on any failure
            args.Cancel = true;
            if (busy) return;
            if (addStale || !SameMap(host.Data?.MapPath, mapPath))
            {
                dialog.IsPrimaryButtonEnabled = false;
                ShowError("当前打开的地图已经换了，这个表单不会再写入。请关闭后在新地图里重新添加。");
                return;
            }
            var id = idBox.Text.Trim();
            var name = nameBox.Text.Trim();
            if (id.Length == 0) { ShowError("请填写模块 ID。", idBox); return; }
            if (id.Any(char.IsWhiteSpace)) { ShowError("模块 ID 不能包含空格。", idBox); return; }
            if (host.Data?.Has(id) == true) { ShowError($"地图里已经有 ID 为 {id} 的模块或步骤，请换一个。", idBox); return; }
            if (name.Length == 0) { ShowError("请填写模块名称。", nameBox); return; }
            var code = new List<string>();
            foreach (var raw in codeBox.Text.Split('\r', '\n'))
            {
                var line = raw.Trim().Replace('\\', '/');
                if (line.Length == 0) continue;
                var file = Regex.Replace(line, @":[^:/]*$", "");
                if (Regex.IsMatch(line, @"^([A-Za-z]:|/|~)") || file.Split('/').Contains(".."))
                {
                    ShowError($"代码位置要写相对地图源码根的路径，不能是绝对路径或带 ..：{raw.Trim()}", codeBox);
                    return;
                }
                if (!code.Contains(line)) code.Add(line);
            }
            var stepIds = stepList.SelectedItems.OfType<ListViewItem>().Select(i => (string)i.Tag).ToArray();

            error.Visibility = Visibility.Collapsed;
            SetBusy(true);
            try
            {
                await Engine.AddModuleAsync(mapPath, id, name, kindBox.Text.Trim(), groupBox.Text.Trim(), whatBox.Text.Trim(), code.ToArray(), stepIds);
            }
            catch (Exception ex)
            {
                SetBusy(false);
                ShowError($"没有添加：{ex.Message}");
                return;
            }
            SetBusy(false);
            var current = !addStale && SameMap(host.Data?.MapPath, mapPath);
            dialog.Hide();
            if (!current) return;
            // the host reloads the map and reports its own failures; a throw here would only take the window down
            try { await host.ModuleAdded(mapPath, id); }
            catch (Exception) { }
        };
        // no closing mid-write unless the map switched underneath
        dialog.Closing += (_, args) => { if (busy && !addStale) args.Cancel = true; };

        addDialog = dialog;
        addMap = mapPath;
        addStale = false;
        try { await dialog.ShowAsync(); }
        catch (Exception) { }   // another dialog is already open on this window
        finally
        {
            if (addDialog == dialog) { addDialog = null; addMap = null; }
        }
    }
}
