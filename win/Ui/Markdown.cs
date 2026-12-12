using System.Text.RegularExpressions;
using ArchMap.Views;
using Microsoft.UI.Text;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Automation.Peers;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Documents;
using Microsoft.UI.Xaml.Media;

namespace ArchMap.Ui;

/// <summary>
/// Shows agent replies with native text controls. The text is untrusted: nothing is downloaded, images stay as their
/// description, raw HTML stays text, and a web link opens only after its full address has been confirmed.
/// </summary>
public static partial class Markdown
{
    const int MaxLines = 4000;

    [GeneratedRegex(@"^(#{1,6})\s+(.*?)\s*#*$")] private static partial Regex Heading();
    [GeneratedRegex(@"^(\s*)([-*+]|\d{1,9}[.)])\s+(.*)$")] private static partial Regex Item();
    [GeneratedRegex(@"^\s*\|?\s*:?-{3,}:?\s*(\|\s*:?-{3,}:?\s*)*\|?\s*$")] private static partial Regex TableRule();
    [GeneratedRegex(@"^\s*([-*_])(\s*\1){2,}\s*$")] private static partial Regex Rule();
    [GeneratedRegex(@"`(?<code>[^`\n]+)`|!\[(?<alt>[^\]\n]*)\]\([^)\n]*\)|\[(?<text>[^\]\n]+)\]\((?<url>[^)\s]+)[^)\n]*\)|\*\*(?<bold>[^*\n]+)\*\*|(?<![\*\w])\*(?<em>[^*\s][^*\n]*)\*(?![\*\w])|~~(?<gone>[^~\n]+)~~")]
    private static partial Regex Inline();

    public static StackPanel View(string source, IShell shell)
    {
        var panel = new StackPanel { Spacing = 8 };
        var lines = source.Replace("\r\n", "\n").Replace('\r', '\n').Split('\n');
        var cut = lines.Length > MaxLines;
        if (cut) lines = lines[..MaxLines];
        var i = 0;
        while (i < lines.Length)
        {
            var line = lines[i];
            var trimmed = line.TrimStart();
            if (trimmed.Length == 0) { i++; continue; }
            if (trimmed.StartsWith("```") || trimmed.StartsWith("~~~"))
            {
                var fence = trimmed[..3];
                var language = trimmed[3..].Trim();
                var code = new List<string>();
                for (i++; i < lines.Length && !lines[i].TrimStart().StartsWith(fence); i++) code.Add(lines[i]);
                i++;
                panel.Children.Add(Code(string.Join("\n", code), language, shell));
                continue;
            }
            if (Heading().Match(trimmed) is { Success: true } h)
            {
                // In a reply, a top heading is 16 and the rest are body text in semibold: the reply sits inside a pane.
                var text = Text(h.Groups[2].Value, shell, h.Groups[1].Length <= 2 ? "AppHeadingTextBlockStyle" : "AppBodyStrongTextBlockStyle");
                AutomationProperties.SetHeadingLevel(text, AutomationHeadingLevel.Level3);
                panel.Children.Add(text);
                i++;
                continue;
            }
            if (Rule().IsMatch(line))
            {
                panel.Children.Add(new Border { Height = 1, Style = Res.Style("DividerStyle"), Margin = new Thickness(0, 4, 0, 4) });
                i++;
                continue;
            }
            if (line.Contains('|') && i + 1 < lines.Length && lines[i + 1].Contains('-') && TableRule().IsMatch(lines[i + 1]))
            {
                var rows = new List<string[]> { Cells(line) };
                for (i += 2; i < lines.Length && lines[i].Contains('|') && lines[i].Trim().Length > 0; i++) rows.Add(Cells(lines[i]));
                panel.Children.Add(Table(rows, shell));
                continue;
            }
            if (trimmed.StartsWith('>'))
            {
                var quote = new List<string>();
                for (; i < lines.Length && lines[i].TrimStart().StartsWith('>'); i++) quote.Add(lines[i].TrimStart()[1..].TrimStart());
                panel.Children.Add(Kit.Inset(Text(string.Join("\n", quote), shell, "SecondaryTextStyle")));
                continue;
            }
            if (Item().Match(line) is { Success: true } item)
            {
                var depth = Math.Min(item.Groups[1].Value.Replace("\t", "    ").Length / 2, 6);
                var mark = item.Groups[2].Value.Length > 1 ? item.Groups[2].Value : "•";
                var body = new List<string> { item.Groups[3].Value };
                for (i++; i < lines.Length && lines[i].StartsWith("  ") && lines[i].Trim().Length > 0 && !Item().IsMatch(lines[i]) &&
                     !lines[i].TrimStart().StartsWith("```"); i++) body.Add(lines[i].Trim());
                var row = new Grid { ColumnSpacing = 8, Margin = new Thickness(depth * 16, 0, 0, 0) };
                row.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto, MinWidth = 12 });
                row.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
                var text = Text(string.Join(" ", body), shell);
                Grid.SetColumn(text, 1);
                row.Children.Add(Res.Text(mark, "SecondaryTextStyle"));
                row.Children.Add(text);
                panel.Children.Add(row);
                continue;
            }
            var paragraph = new List<string>();
            for (; i < lines.Length && lines[i].Trim().Length > 0 && (paragraph.Count == 0 || !Starts(lines[i])); i++) paragraph.Add(lines[i].Trim());
            panel.Children.Add(Text(string.Join("\n", paragraph), shell));
        }
        if (cut) panel.Children.Add(Kit.Hint(Tr.T("markdown-long-so-only-first", ("maxLines", MaxLines))));
        return panel;
    }

    static bool Starts(string line)
    {
        var t = line.TrimStart();
        return t.StartsWith("```") || t.StartsWith("~~~") || t.StartsWith('>') || Heading().IsMatch(t) || Item().IsMatch(line);
    }

    static TextBlock Text(string source, IShell shell, string style = "AppBodyTextBlockStyle")
    {
        var block = Res.Text("", style);
        block.IsTextSelectionEnabled = true;
        // The paragraph is authored content. A localized image placeholder carries its own RTL direction.
        block.TextReadingOrder = TextReadingOrder.DetectFromContent;
        var at = 0;
        void Plain(string text) { if (text.Length > 0) block.Inlines.Add(new Run { Text = text }); }
        foreach (Match m in Inline().Matches(source))
        {
            Plain(source[at..m.Index]);
            at = m.Index + m.Length;
            if (m.Groups["code"] is { Success: true } code)
                block.Inlines.Add(new Run { FlowDirection = FlowDirection.LeftToRight, Text = code.Value, FontFamily = (FontFamily)Application.Current.Resources["MonoFont"] });
            else if (m.Groups["alt"] is { Success: true } alt)
                block.Inlines.Add(new Run
                {
                    Text = Tr.T("markdown-image-not-loaded", ("alt", alt.Value.Length > 0 ? alt.Value : Tr.T("markdown-no-description"))),
                    FlowDirection = Tr.Direction,
                });
            else if (m.Groups["url"] is { Success: true } url)
                Link(block, m.Groups["text"].Value, url.Value, shell);
            else if (m.Groups["bold"] is { Success: true } bold)
                block.Inlines.Add(new Run { Text = bold.Value, FontWeight = FontWeights.SemiBold });
            else if (m.Groups["em"] is { Success: true } em)
                block.Inlines.Add(new Run { Text = em.Value, FontStyle = Windows.UI.Text.FontStyle.Italic });
            else if (m.Groups["gone"] is { Success: true } gone)
                block.Inlines.Add(new Run { Text = gone.Value, TextDecorations = Windows.UI.Text.TextDecorations.Strikethrough });
        }
        Plain(source[at..]);
        return block;
    }

    static void Link(TextBlock block, string text, string target, IShell shell)
    {
        if (!Uri.TryCreate(target, UriKind.Absolute, out var uri) || uri.Scheme is not ("https" or "http"))
        {
            // Not a web address: shown in full and never opened.
            block.Inlines.Add(new Run { Text = text == target ? text : Tr.T("markdown-text", ("text", text), ("target", target)) });
            return;
        }
        var link = new Hyperlink();
        link.Inlines.Add(new Run { Text = text });
        ToolTipService.SetToolTip(link, uri.AbsoluteUri);
        link.Click += async (_, _) =>
        {
            if (await shell.Confirm(Tr.T("markdown-open-link-in-browser"), uri.AbsoluteUri, Tr.T("tray-open"))) await Windows.System.Launcher.LaunchUriAsync(uri);
        };
        block.Inlines.Add(link);
    }

    static Border Code(string code, string language, IShell shell)
    {
        var text = Kit.Code(code, wrap: false);
        var label = Kit.Hint(language.Length is > 0 and <= 24 ? language : Tr.T("details-code-2"), wrap: false);
        label.VerticalAlignment = VerticalAlignment.Center;
        var copy = Kit.IconButton("", Tr.T("markdown-copy-code"), () => shell.CopyText(code, Tr.T("markdown-code-copied")));
        var scroll = new ScrollViewer
        {
            FlowDirection = FlowDirection.LeftToRight, Content = text, HorizontalScrollMode = ScrollMode.Auto, HorizontalScrollBarVisibility = ScrollBarVisibility.Auto,
            VerticalScrollMode = ScrollMode.Disabled, VerticalScrollBarVisibility = ScrollBarVisibility.Disabled, Padding = new Thickness(0, 0, 0, 12),
        };
        var box = Kit.Inset(Kit.Column(4, Kit.Split(label, copy), scroll));
        box.Padding = new Thickness(12, 4, 4, 4);
        return box;
    }

    static string[] Cells(string line) => line.Trim().Trim('|').Split('|').Select(cell => cell.Trim()).ToArray();

    static ScrollViewer Table(List<string[]> rows, IShell shell)
    {
        var columns = Math.Min(rows[0].Length, 12);
        var grid = new Grid();
        for (var c = 0; c < columns; c++) grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto, MaxWidth = 320 });
        var headerBack = new Border { Style = Res.Style("TableHeaderBackStyle") };
        if (rows.Count == 1) headerBack.CornerRadius = new CornerRadius(7);
        Grid.SetColumnSpan(headerBack, columns);
        grid.Children.Add(headerBack);
        for (var r = 0; r < rows.Count; r++)
        {
            grid.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            // Every column gets a cell, so the header shading and the hairlines run the full width of the table.
            for (var c = 0; c < columns; c++)
            {
                var text = c < rows[r].Length ? rows[r][c] : "";
                var cell = new Border
                {
                    Style = Res.Style(r == rows.Count - 1 ? "TableLastCellStyle" : r == 0 ? "TableHeaderCellStyle" : "TableCellStyle"),
                    Child = Text(text, shell, r == 0 ? "AppBodyStrongTextBlockStyle" : "AppBodyTextBlockStyle"),
                };
                Grid.SetRow(cell, r);
                Grid.SetColumn(cell, c);
                grid.Children.Add(cell);
            }
        }
        // A wide table scrolls on its own and never widens the pane.
        return new ScrollViewer
        {
            Content = new Border { Style = Res.Style("TableStyle"), Child = grid, HorizontalAlignment = HorizontalAlignment.Left },
            HorizontalScrollMode = ScrollMode.Auto, HorizontalScrollBarVisibility = ScrollBarVisibility.Auto,
            VerticalScrollMode = ScrollMode.Disabled, VerticalScrollBarVisibility = ScrollBarVisibility.Disabled, Padding = new Thickness(0, 0, 0, 12),
        };
    }
}
