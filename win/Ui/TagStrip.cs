using System.Numerics;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Automation.Peers;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Controls.Primitives;
using Microsoft.UI.Xaml.Hosting;
using Windows.Foundation;

namespace ArchMap.Ui;

/// <param name="Count">A short live value, such as a number or 5/6.</param>
/// <param name="Problem">Opens by itself the first time it appears, so a failure is never left hidden.</param>
/// <param name="Version">Content is rebuilt only when this changes.</param>
/// <param name="Group">The heading a <see cref="SectionList"/> row sits under.</param>
public sealed record TagItem(string Id, string Glyph, string Name, string Count, string Tone, bool Problem, string Version, Func<UIElement> Build,
    string? Group = null, string? PinTip = null);

/// <summary>
/// The one way detail is folded away: named tags with a live count. One tag is open at a time, pinned ones stay open, and
/// pressing an open tag closes it. The same control is used for properties, proposals, dispatch review and task stages.
/// </summary>
public sealed partial class TagStrip : UserControl
{
    const string Open = "", Closed = "", PinGlyph = "", Unpin = "";

    sealed class Parts
    {
        public required ToggleButton Button;
        public required FontIcon Icon, Arrow;
        public required TextBlock Name;
        public Border? Count;
        public string CountKey = "";
    }

    readonly WrapPanel bar = new() { HorizontalSpacing = 8, VerticalSpacing = 8 };
    readonly KeyedStack sections = new(12, animate: false) { Folds = true };
    readonly Grid head = new();
    readonly Border cursor;
    readonly Dictionary<string, Parts> parts = [];
    readonly HashSet<string> pinned = [];
    // Problems the user has already been shown. Closing one must not make it spring open on the next update.
    readonly HashSet<string> shown = [];
    IReadOnlyList<TagItem> tags = [];
    string? current;
    string scope = "";
    Point? cursorAt;

    public event Action<string>? Opened;

    /// <param name="columns">Open tags sit side by side when there is room for this many columns.</param>
    /// <param name="pinnedFirst">Tags that start pinned, so a wide page shows more than one thing at once.</param>
    public TagStrip(int columns = 1, params string[] pinnedFirst)
    {
        sections.Columns = columns;
        pinned.UnionWith(pinnedFirst);
        cursor = new Border
        {
            Style = Res.Style("TagCursorStyle"), Width = 16, Height = 3, CornerRadius = new CornerRadius(1.5),
            HorizontalAlignment = HorizontalAlignment.Left, VerticalAlignment = VerticalAlignment.Top, Opacity = 0, IsHitTestVisible = false,
        };
        Kit.Fill(head, bar, cursor);
        Content = Kit.Column(0, head, sections);
        bar.SizeChanged += (_, _) => MoveCursor(animate: false);
    }

    /// <param name="subject">What the tags describe. A different subject starts with everything closed except pinned tags.</param>
    public void Show(string subject, IReadOnlyList<TagItem> next, string? first = null)
    {
        if (scope != subject)
        {
            scope = subject;
            current = first;
            shown.Clear();
        }
        tags = next;
        if (current != null && next.All(tag => tag.Id != current)) current = null;
        foreach (var tag in next)
            if (tag.Problem && shown.Add(tag.Id + "|" + tag.Count) && !pinned.Contains(tag.Id)) current = tag.Id;
        Draw();
    }

    public void OpenTag(string id)
    {
        if (tags.All(tag => tag.Id != id) || pinned.Contains(id) || current == id) return;
        current = id;
        Draw();
        Opened?.Invoke(id);
    }

    /// <summary>Alt+1…6: opens the numbered tag, or closes it when it is already open.</summary>
    public bool Toggle(int index)
    {
        if (index < 0 || index >= tags.Count) return false;
        Press(tags[index].Id);
        return true;
    }

    void Press(string id)
    {
        var opening = !pinned.Contains(id) && current != id;
        if (!opening) { pinned.Remove(id); if (current == id) current = null; }
        else current = id;
        Draw();
        if (opening) Opened?.Invoke(id);
    }

    void Pin(string id)
    {
        if (!pinned.Remove(id))
        {
            pinned.Add(id);
            if (current == id) current = null;
        }
        else current = id;
        Draw();
    }

    bool IsOpen(string id) => id == current || pinned.Contains(id);

    void Draw()
    {
        for (var i = 0; i < tags.Count; i++)
        {
            var tag = tags[i];
            if (!parts.TryGetValue(tag.Id, out var p)) parts[tag.Id] = p = Create(tag.Id);
            var at = bar.Children.IndexOf(p.Button);
            if (at != i)
            {
                if (at >= 0) bar.Children.RemoveAt(at);
                bar.Children.Insert(i, p.Button);
            }
            Fill(p, tag, i);
        }
        while (bar.Children.Count > tags.Count) bar.Children.RemoveAt(bar.Children.Count - 1);
        sections.Show(tags.Where(tag => IsOpen(tag.Id)).Select(tag =>
            (tag.Id, KeyedStack.Version(tag.Version, pinned.Contains(tag.Id)), (Func<UIElement>)(() => Section(tag)))));
        // Collapsing this panel would cut off the last section as it closes, so only its gap goes away.
        sections.Margin = new Thickness(0, tags.Any(tag => IsOpen(tag.Id)) ? 12 : 0, 0, 0);
        DispatcherQueue.TryEnqueue(() => App.Guard(() => MoveCursor(animate: true)));
    }

    Parts Create(string id)
    {
        var name = new TextBlock { VerticalAlignment = VerticalAlignment.Center };
        var icon = new FontIcon { FontSize = 14 };
        var arrow = new FontIcon { FontSize = 12 };
        var button = new ToggleButton
        {
            Content = Kit.Row(8, icon, name, arrow), Padding = new Thickness(10, 5, 10, 6), CornerRadius = new CornerRadius(16),
            MinHeight = 32,
        };
        button.Click += (_, _) => Press(id);
        return new Parts { Button = button, Icon = icon, Name = name, Arrow = arrow };
    }

    void Fill(Parts p, TagItem tag, int index)
    {
        var open = IsOpen(tag.Id);
        p.Icon.Glyph = tag.Glyph;
        p.Icon.MirroredWhenRightToLeft = tag.Glyph == "\uE724";
        p.Name.Text = tag.Name;
        p.Arrow.Glyph = open ? Open : Closed;
        p.Button.IsChecked = open;
        var key = $"{tag.Tone}|{tag.Count}";
        if (key != p.CountKey)
        {
            p.CountKey = key;
            var row = (StackPanel)p.Button.Content;
            if (p.Count != null) row.Children.Remove(p.Count);
            p.Count = null;
            if (tag.Count.Length > 0)
            {
                p.Count = Kit.Pill(tag.Tone, tag.Count);
                p.Count.Padding = new Thickness(6, 0, 6, 1);
                row.Children.Insert(2, p.Count);
            }
        }
        AutomationProperties.SetName(p.Button, tag.Count.Length > 0 ? $"{tag.Name} {tag.Count}" : tag.Name);
        AutomationProperties.SetItemStatus(p.Button, pinned.Contains(tag.Id) ? Tr.T("tags-pinned") : open ? Tr.T("tags-open") : Tr.T("tags-closed"));
        ToolTipService.SetToolTip(p.Button, index < 6 ? Tr.T("tags-alt", ("open", (open ? Tr.T("tags-close") : Tr.T("tags-open-2"))), ("index", index + 1)) : open ? Tr.T("tags-close") : Tr.T("tags-open-2"));
    }

    UIElement Section(TagItem tag)
    {
        var isPinned = pinned.Contains(tag.Id);
        var title = Kit.Strong(tag.Name, wrap: false);
        title.VerticalAlignment = VerticalAlignment.Center;
        var pin = Kit.IconButton(isPinned ? Unpin : PinGlyph, isPinned ? Tr.T("tags-unpin", ("name", tag.Name)) : tag.PinTip ?? Tr.T("tags-pin-so-stays-open", ("name", tag.Name)), () => Pin(tag.Id));
        var section = Kit.Inset(Kit.Column(8, Kit.Split(title, pin), tag.Build()));
        section.Padding = new Thickness(16, 8, 12, 16);
        section.Loaded += (_, _) => Moves.Enter(section, y: -8, milliseconds: 167);
        AutomationProperties.SetLandmarkType(section, AutomationLandmarkType.Custom);
        AutomationProperties.SetLocalizedLandmarkType(section, tag.Name);
        return section;
    }

    /// <summary>Glides the marker to the open tag, the way Windows moves its own selection indicator.</summary>
    void MoveCursor(bool animate)
    {
        var target = current != null && parts.TryGetValue(current, out var p) && p.Button.IsLoaded ? p.Button : null;
        var visual = ElementCompositionPreview.GetElementVisual(cursor);
        if (target == null || target.ActualWidth <= 0)
        {
            cursor.Opacity = 0;
            cursorAt = null;
            return;
        }
        ElementCompositionPreview.SetIsTranslationEnabled(cursor, true);
        var at = target.TransformToVisual(head).TransformPoint(new Point((target.ActualWidth - cursor.Width) / 2, target.ActualHeight - cursor.Height));
        var to = new Vector3((float)at.X, (float)at.Y, 0);
        cursor.Opacity = 1;
        if (cursorAt == at) return;
        if (animate && Motion.Enabled && cursorAt is { } from)
        {
            var c = visual.Compositor;
            var glide = c.CreateVector3KeyFrameAnimation();
            glide.InsertKeyFrame(0, new Vector3((float)from.X, (float)from.Y, 0));
            glide.InsertKeyFrame(1, to, Moves.Ease(c));
            glide.Duration = TimeSpan.FromMilliseconds(200);
            visual.StartAnimation("Translation", glide);
        }
        else
        {
            visual.StopAnimation("Translation");
            visual.Properties.InsertVector3("Translation", to);
        }
        cursorAt = at;
    }
}
