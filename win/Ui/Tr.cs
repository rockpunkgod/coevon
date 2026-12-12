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
