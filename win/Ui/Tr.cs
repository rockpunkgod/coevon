using System.Globalization;
using Linguini.Bundle;
using Linguini.Bundle.Builder;
using Linguini.Bundle.Errors;
using Linguini.Shared.Types.Bundle;

namespace ArchMap.Ui;

/// <summary>The window's words in the person's language. The same Fluent files as the background service
/// (<c>i18n\*.ftl</c> beside the program, Chinese the original), read with Linguini, so plural forms follow each
/// language. A word missing in a language falls back to English, then Chinese, then to its id, so nothing is ever
/// blank.</summary>
public static class Tr
{
    // Stored map categories are also used by the scanner. Translate only their display labels.
    public static string ModuleKindLabel(string? value) => value switch
    {
        "环境变量" => T("modules-kind-environment-variable"),
        "外部 HTTP" => T("modules-kind-external-http"),
        "外部地址" => T("modules-kind-external-address"),
        "外部服务" => T("modules-kind-external-service"),
        "HTTP 客户端" => T("modules-kind-http-client"),
        "对外接口" => T("modules-kind-public-interface"),
        "HTTP 服务" => T("modules-kind-http-service"),
        "数据库" => T("modules-kind-database"),
        "数据表" => T("modules-kind-database-table"),
        "数据" => T("modules-kind-data"),
        "外设" => T("modules-kind-peripheral"),
        "宿主扩展点" => T("modules-kind-host-extension"),
        "MCP 服务" => T("modules-kind-mcp"),
        "命令行入口" => T("modules-kind-cli"),
        "脚本" => T("modules-kind-script"),
        "开发流程" => T("modules-kind-workflow"),
        "插件入口点" => T("modules-kind-plugin-entry"),
        "设备树节点" => T("modules-kind-device-tree"),
        "服务" => T("modules-kind-service"),
        "进程" => T("modules-kind-process"),
        "后台上下文" => T("modules-kind-background"),
        "扩展上下文" => T("modules-kind-extension-context"),
        "内容脚本" => T("modules-kind-content-script"),
        "扩展页面" => T("modules-kind-extension-page"),
        "浏览器 API" => T("modules-kind-browser-api"),
        "宿主 API" => T("modules-kind-host-api"),
        "站点访问" => T("modules-kind-site-access"),
        "命令" => T("modules-kind-command"),
        "扩展宿主" => T("modules-kind-extension-host"),
        "视图" => T("modules-kind-view"),
        "自定义编辑器" => T("modules-kind-custom-editor"),
        "设置" => T("modules-kind-settings"),
        "配置" => T("modules-kind-config"),
        "语言" => T("modules-kind-language"),
        "快捷键" => T("modules-kind-shortcut"),
        "插件主类" => T("modules-kind-plugin-class"),
        "主线程" => T("modules-kind-main-thread"),
        "界面" => T("modules-kind-ui"),
        "Agent 扩展" => T("modules-kind-agent-extension"),
        "斜杠命令" => T("modules-kind-slash-command"),
        "子 Agent" => T("modules-kind-subagent"),
        "钩子" => T("modules-kind-hook"),
        "时钟" => T("modules-kind-clock"),
        "系统" => T("modules-kind-system"),
        "中断控制器" => T("modules-kind-interrupt-controller"),
        "串口" => T("modules-kind-serial"),
        "外部 Flash" => T("modules-kind-flash"),
        "存储" => T("modules-kind-storage"),
        "定时器" => T("modules-kind-timer"),
        "以太网" => T("modules-kind-ethernet"),
        "存储卡" => T("modules-kind-memory-card"),
        "外部存储" => T("modules-kind-external-memory"),
        "音频" => T("modules-kind-audio"),
        "显示" => T("modules-kind-display"),
        "摄像头" => T("modules-kind-camera"),
        "看门狗" => T("modules-kind-watchdog"),
        "实时时钟" => T("modules-kind-rtc"),
        "计算单元" => T("modules-kind-compute"),
        "中间件" => T("modules-kind-middleware"),
        "调试与时基" => T("modules-kind-debug-timebase"),
        _ => value ?? "",
    };

    /// <summary>The languages there are: the six official languages of the United Nations, in the UN's order, each named
    /// in itself.</summary>
    public static readonly (string Code, string Name)[] Languages =
        [("ar", "العربية"), ("zh-CN", "中文"), ("en", "English"), ("fr", "Français"), ("ru", "Русский"), ("es", "Español")];
    static readonly Dictionary<string, FluentBundle?> bundles = new();

    public static string Current { get; private set; } = "zh-CN";
    /// <summary>Which way the current language reads: Arabic right to left, the others left to right.</summary>
    public static Microsoft.UI.Xaml.FlowDirection Direction =>
        Current == "ar" ? Microsoft.UI.Xaml.FlowDirection.RightToLeft : Microsoft.UI.Xaml.FlowDirection.LeftToRight;
    /// <summary>The current language's way of writing dates and numbers (.NET's own regional formats).</summary>
    public static CultureInfo Culture => cultures.TryGetValue(Current, out var c) ? c : cultures[Current] = new CultureInfo(Current);
    static readonly Dictionary<string, CultureInfo> cultures = new();

    /// <summary>A moment as people write it in the current language: the day and month (no year), then the time, with
    /// seconds when asked. "12月5日 17:58" in Chinese, "December 5 5:58 PM" in English, "5 décembre 17:58" in French.</summary>
    public static string When(DateTimeOffset at, bool seconds = false) =>
        $"{at.ToString("M", Culture)} {at.ToString(seconds ? "T" : "t", Culture)}";

    public static string Data(string? value) => Current == "ar" && !string.IsNullOrEmpty(value) ? $"\u2068{value}\u2069" : value ?? "";
    public static string RtlPhrase(string value) => Current == "ar" ? $"\u2067{value}\u2069" : value;
    public static string PlainDisplay(string text) => Current == "ar"
        ? text.Replace("\u2066", "").Replace("\u2067", "").Replace("\u2068", "").Replace("\u2069", "").Replace("\u061c", "") : text;
    public static string Clock(DateTimeOffset at) => at.ToString(Current == "zh-CN" ? "HH:mm:ss" : "T", Culture);

    /// <summary>What the person chose: a language, or "" to follow Windows (the default).</summary>
    public static string Choice { get; private set; } = "";
    /// <summary>The language changed: everything showing words says them again.</summary>
    public static event Action? Changed;

    /// <summary>The person's choice: a language, or "" to follow Windows' display language (English when Windows
    /// uses none of these). An unknown one is taken as following Windows.</summary>
    public static void Choose(string choice)
    {
        if (!Languages.Any(l => l.Code == choice)) choice = "";
        Choice = choice;
        Set(choice == "" ? OfWindows() : choice);
    }

    static string OfWindows()
    {
        var ui = CultureInfo.CurrentUICulture.TwoLetterISOLanguageName;
        foreach (var (code, _) in Languages)
            if (code.Split('-')[0] == ui) return code;
        return "en";
    }

    /// <summary>WinUI-owned strings follow the resolved interface language, not the content's font locale.</summary>
    public static void ApplyFrameworkLanguage() =>
        Microsoft.Windows.Globalization.ApplicationLanguages.PrimaryLanguageOverride = Current;

    /// <summary>Says words in this language from now on, without changing the person's choice (a test or a
    /// screenshot may ask for one); an unknown one leaves the language as it was.</summary>
    public static bool Set(string code)
    {
        if (!Languages.Any(l => l.Code == code)) return false;
        if (code == Current) return true;
        Current = code;
        Changed?.Invoke();
        return true;
    }

    /// <summary>The one line a change order gets when the interface isn't in Chinese: the order is written for an agent in
    /// Chinese, and asks it to reply, and to name things on the map, in the person's language. Empty in Chinese. The
    /// background service adds the same line to its prompts.</summary>
    public static string ReplyLine()
    {
        string? name = Current switch
        {
            "en" => "英语（English）",
            "fr" => "法语（Français）",
            "es" => "西班牙语（Español）",
            "ru" => "俄语（Русский）",
            "ar" => "阿拉伯语（العربية）",
            _ => null,
        };
        return name == null ? "" : $"\n【回复语言】用{name}写你的回复、方案、交付单和退回单；写进地图的名字和说明也用{name}。代码、文件名和命令保持原样。";
    }

    /// <summary>Says something now and again whenever the language changes: for the fixed words of a part of the window
    /// that lives as long as the window.</summary>
    public static void Keep(Action say)
    {
        say();
        Changed += say;
    }

    /// <summary>The words for an id in the current language. Arguments are name, value pairs: numbers pick the
    /// plural form, anything else is put in as text.</summary>
    public static string T(string id, params (string Name, object? Value)[] args)
    {
        Dictionary<string, IFluentType>? fluent = null;
        if (args.Length > 0)
        {
            fluent = new();
            foreach (var (name, value) in args)
                fluent[name] = value switch
                {
                    int i => (FluentNumber)(double)i,
                    long l => (FluentNumber)(double)l,
                    double d => (FluentNumber)d,
                    _ => new FluentString(value?.ToString() ?? ""),
                };
        }
        string[] order = Current switch { "zh-CN" => ["zh-CN"], "en" => ["en", "zh-CN"], _ => [Current, "en", "zh-CN"] };
        foreach (var code in order)
            if (Bundle(code) is { } bundle && bundle.TryGetMessage(id, fluent, out _, out string? said) && said != null)
                return said;
        return id;
    }

    static FluentBundle? Bundle(string code)
    {
        if (bundles.TryGetValue(code, out var known)) return known;
        FluentBundle? bundle = null;
        try
        {
            var file = Path.Combine(AppContext.BaseDirectory, "i18n", code + ".ftl");
            if (File.Exists(file))
            {
                bundle = LinguiniBuilder.Builder()
                    .CultureInfo(new CultureInfo(code))
                    .AddResource("", code + ".ftl")
                    .SetUseIsolating(false)
                    .UncheckedBuild();
                // A broken entry is left out and the rest still says its words (the background service's tests name it).
                bundle.AddResource(File.ReadAllText(file), out _);
            }
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException or CultureNotFoundException or LinguiniException) { }
        bundles[code] = bundle;
        return bundle;
    }
}
