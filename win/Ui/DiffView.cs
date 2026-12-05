using System.Text.RegularExpressions;
using Microsoft.UI.Text;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Documents;

namespace ArchMap.Ui;

/// <summary>A read-only Git difference. Long ones are shown a page at a time, so ten thousand lines stay quick.</summary>
public sealed partial class DiffView : UserControl
{
    const int PageLines = 300;

    static readonly Regex Part = new(@"^@@ -\d+(?:,\d+)? \+(\d+)(?:,\d+)? @@(.*)$", RegexOptions.Compiled);

    readonly (string Text, char Kind)[] lines;
    readonly TextBlock text;
    readonly TextBlock where = Kit.Hint("", wrap: false);
    readonly Button previous, next;
    int page;

    public DiffView(string diff, bool truncated)
    {
        lines = Readable(diff);
        text = Kit.Mono("", wrap: false);
        text.TextTrimming = TextTrimming.None;
        previous = Kit.IconButton("", Tr.T("diff-previous-page-changes"), () => Turn(-1));
        next = Kit.IconButton("", Tr.T("diff-next-page-changes"), () => Turn(1));
        where.VerticalAlignment = VerticalAlignment.Center;
        var pager = Kit.Row(4, previous, where, next);
        pager.Visibility = Pages > 1 ? Visibility.Visible : Visibility.Collapsed;
        var scroll = new ScrollViewer
        {
            Content = text, HorizontalScrollMode = ScrollMode.Auto, HorizontalScrollBarVisibility = ScrollBarVisibility.Auto,
            VerticalScrollBarVisibility = ScrollBarVisibility.Auto, MaxHeight = 520, Padding = new Thickness(0, 0, 0, 12),
        };
        Content = Kit.Column(8, pager, scroll, truncated ? Kit.Hint(Tr.T("diff-only-first-48-kib")) : null);
        ActualThemeChanged += (_, _) => Draw();
        Loaded += (_, _) => Draw();
    }

    int Pages => Math.Max(1, (lines.Length + PageLines - 1) / PageLines);

    /// <summary>
    /// Git's own header lines are for programs. Each file is headed by its name and each part by the line it starts at,
    /// and the lines that only name stored objects are left out. Added and removed lines are shown as they are.
    /// </summary>
    static (string Text, char Kind)[] Readable(string diff)
    {
        var rows = new List<(string Text, char Kind)>();
        var header = false;
        void Mark(string note)
        {
            if (rows.Count > 0 && rows[^1].Kind == 'f') rows[^1] = (rows[^1].Text + note, 'f');
        }
        foreach (var line in diff.Replace("\r\n", "\n").TrimEnd('\n').Split('\n'))
        {
            if (line.StartsWith("diff --git "))
            {
                var at = line.LastIndexOf(" b/", StringComparison.Ordinal);
                if (rows.Count > 0) rows.Add(("", ' '));
                rows.Add((at >= 0 ? line[(at + 3)..] : line["diff --git ".Length..], 'f'));
                header = true;
            }
            else if (line.StartsWith("@@"))
            {
                header = false;
                var part = Part.Match(line);
                rows.Add((part.Success ? Tr.T("diff-from-line", ("value", part.Groups[1].Value)) + (part.Groups[2].Value.Trim() is { Length: > 0 } inside ? $" · {inside}" : "") : line, 'h'));
            }
            else if (header)
            {
                // Between a file's name and its first part there is only bookkeeping, except what happened to the file.
                if (line.StartsWith("new file mode")) Mark(Tr.T("diff-new-file"));
                else if (line.StartsWith("deleted file mode")) Mark(Tr.T("diff-deleted"));
                else if (line.StartsWith("rename from ")) Mark(Tr.T("diff-was", ("line", line["rename from ".Length..])));
                else if (line.StartsWith("Binary files")) rows.Add((Tr.T("diff-binary-file-content-not"), 'h'));
            }
            else rows.Add((line, line.StartsWith('+') ? '+' : line.StartsWith('-') ? '-' : ' '));
        }
        return [.. rows];
    }

    void Turn(int by)
    {
        page = Math.Clamp(page + by, 0, Pages - 1);
        Draw();
    }

    void Draw()
    {
        previous.IsEnabled = page > 0;
        next.IsEnabled = page < Pages - 1;
        where.Text = $"{page + 1} / {Pages}";
        text.Inlines.Clear();
        var added = Res.Brush("SystemFillColorSuccessBrush", ActualTheme);
        var removed = Res.Brush("SystemFillColorCriticalBrush", ActualTheme);
        var quiet = Res.Brush("TextFillColorSecondaryBrush", ActualTheme);
        foreach (var (line, kind) in lines.Skip(page * PageLines).Take(PageLines))
        {
            var run = new Run { Text = line + "\n" };
            if (kind == 'h') run.Foreground = quiet;
            else if (kind == 'f') run.FontWeight = FontWeights.SemiBold;
            else if (kind == '+') run.Foreground = added;
            else if (kind == '-') run.Foreground = removed;
            text.Inlines.Add(run);
        }
    }
}
