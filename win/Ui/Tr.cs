using System.Globalization;
using Linguini.Bundle;
using Linguini.Bundle.Builder;
using Linguini.Bundle.Errors;
using Linguini.Shared.Types.Bundle;

namespace ArchMap.Ui;

/// <summary>The window's words in the person's language. The same Fluent files as the background service
/// (<c>i18n\*.ftl</c> beside the program, Chinese the original), read with Linguini, so plural forms follow each
/// language. A word missing in a language falls back to Chinese, then to its id, so nothing is ever blank.</summary>
public static class Tr
{
    /// <summary>The languages there are, each named in itself, Chinese first (the original).</summary>
    public static readonly (string Code, string Name)[] Languages = [("zh-CN", "中文"), ("en", "English")];
    static readonly Dictionary<string, FluentBundle?> bundles = new();

    public static string Current { get; private set; } = "zh-CN";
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

    /// <summary>The words for an id in the current language. Arguments are name, value pairs: numbers pick the
    /// plural form, anything else is put in as text.</summary>
    public static string T(string id, params (string Name, object Value)[] args)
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
        string[] order = Current == "zh-CN" ? ["zh-CN"] : [Current, "zh-CN"];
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
                bundle = LinguiniBuilder.Builder()
                    .CultureInfo(new CultureInfo(code))
                    .AddResource(File.ReadAllText(file), code + ".ftl")
                    .SetUseIsolating(false)
                    .UncheckedBuild();
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException or CultureNotFoundException) { }
        bundles[code] = bundle;
        return bundle;
    }
}
