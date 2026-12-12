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

    readonly record struct Line(string Text, char Kind, string Note = "", string? RenameFrom = null);
    readonly Line[] lines;
    readonly StackPanel body = new();
    readonly TextBlock where = Kit.Hint("", wrap: false);
    readonly Button previous, next;
    int page;

    public DiffView(string diff, bool truncated)
    {
        lines = Readable(diff);
        previous = Kit.IconButton("", Tr.T("diff-previous-page-changes"), () => Turn(-1));
        next = Kit.IconButton("", Tr.T("diff-next-page-changes"), () => Turn(1));
        where.VerticalAlignment = VerticalAlignment.Center;
        var pager = Kit.Row(4, previous, where, next);
        pager.Visibility = Pages > 1 ? Visibility.Visible : Visibility.Collapsed;
        var scroll = new ScrollViewer
        {
            Content = body, HorizontalScrollMode = ScrollMode.Disabled, HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled,
            VerticalScrollBarVisibility = ScrollBarVisibility.Auto, MaxHeight = 520,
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
    static Line[] Readable(string diff)
    {
        var rows = new List<Line>();
        var header = false;
        void Mark(string note)
        {
            if (rows.Count > 0 && rows[^1].Kind == 'f') rows[^1] = rows[^1] with { Note = rows[^1].Note + note };
        }
        var fullDiff = Tr.T("tv-every-change-since-dispatch", ("from_utf8_lossy", "")).TrimEnd();
        var stageDiff = Tr.T("tv-changes-when-phase-delivered", ("body", "")).TrimEnd();
        var external = Tr.T("tv-candidate-changes-external-map").Trim();
        foreach (var line in diff.Replace("\r\n", "\n").TrimEnd('\n').Split('\n'))
        {
            if ((rows.Count == 0 && (line == fullDiff || line == stageDiff)) || line == external)
                rows.Add(new(line, 'h'));
            else if (line.StartsWith("diff --git "))
            {
                var at = line.LastIndexOf(" b/", StringComparison.Ordinal);
                if (rows.Count > 0) rows.Add(new("", ' '));
                rows.Add(new(at >= 0 ? line[(at + 3)..] : line["diff --git ".Length..], 'f'));
                header = true;
            }
            else if (line.StartsWith("@@"))
            {
                header = false;
                var part = Part.Match(line);
                rows.Add(part.Success
                    ? new(Tr.T("diff-from-line", ("value", part.Groups[1].Value)), 'h', part.Groups[2].Value.Trim())
                    : new(line, ' '));
            }
            else if (header)
            {
                // Between a file's name and its first part there is only bookkeeping, except what happened to the file.
                if (line.StartsWith("new file mode")) Mark(Tr.T("diff-new-file"));
                else if (line.StartsWith("deleted file mode")) Mark(Tr.T("diff-deleted"));
                else if (line.StartsWith("rename from ") && rows.Count > 0 && rows[^1].Kind == 'f')
                    rows[^1] = rows[^1] with { RenameFrom = line["rename from ".Length..] };
                else if (line.StartsWith("Binary files")) rows.Add(new(Tr.T("diff-binary-file-content-not"), 'h'));
            }
            else rows.Add(new(line, line.StartsWith('+') ? '+' : line.StartsWith('-') ? '-' : ' '));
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
        body.Children.Clear();
        var added = Res.Brush("SystemFillColorSuccessBrush", ActualTheme);
        var removed = Res.Brush("SystemFillColorCriticalBrush", ActualTheme);
        var quiet = Res.Brush("TextFillColorSecondaryBrush", ActualTheme);
        RichTextBlock? code = null;
        foreach (var line in lines.Skip(page * PageLines).Take(PageLines))
        {
            if (line.Kind is 'f' or 'h')
            {
                code = null;
                var caption = Kit.Hint("");
                caption.FlowDirection = Tr.Direction;
                caption.TextReadingOrder = TextReadingOrder.UseFlowDirection;
                caption.IsTextSelectionEnabled = true;
                if (line.Kind == 'f')
                    caption.Inlines.Add(new Run { Text = line.Text, FlowDirection = FlowDirection.LeftToRight, FontFamily = (Microsoft.UI.Xaml.Media.FontFamily)Application.Current.Resources["MonoFont"], FontWeight = FontWeights.SemiBold });
                caption.Inlines.Add(new Run { Text = line.Kind == 'f' ? line.Note : line.Text, Foreground = quiet });
                if (line.RenameFrom is { } path)
                {
                    const string slot = "{path}";
                    var parts = Tr.T("diff-was", ("line", slot)).Split(slot, StringSplitOptions.None);
                    caption.Inlines.Add(new Run { Text = parts[0], Foreground = quiet });
                    if (parts.Length > 1)
                    {
                        caption.Inlines.Add(new Run { Text = path, FlowDirection = FlowDirection.LeftToRight, Foreground = quiet });
                        caption.Inlines.Add(new Run { Text = parts[1], Foreground = quiet });
                    }
                }
                if (line.Kind == 'h' && line.Note.Length > 0)
                {
                    caption.Inlines.Add(new Run { Text = " · " });
                    caption.Inlines.Add(new Run { Text = line.Note, FlowDirection = FlowDirection.LeftToRight, FontFamily = (Microsoft.UI.Xaml.Media.FontFamily)Application.Current.Resources["MonoFont"] });
                }
                body.Children.Add(caption);
                continue;
            }

            if (code == null)
            {
                code = Kit.CodeBlock(wrap: false);
                body.Children.Add(new ScrollViewer
                {
                    FlowDirection = FlowDirection.LeftToRight, Content = code, Padding = new Thickness(0, 0, 0, 12),
                    HorizontalScrollMode = ScrollMode.Auto, HorizontalScrollBarVisibility = ScrollBarVisibility.Auto,
                    VerticalScrollMode = ScrollMode.Disabled, VerticalScrollBarVisibility = ScrollBarVisibility.Disabled,
                });
            }
            Kit.CodeLine(code, line.Text, line.Kind == '+' ? added : line.Kind == '-' ? removed : null);
        }
    }
}
