using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Controls;

namespace ArchMap.Ui;

/// <summary>
/// Words for XAML. An element names the id of its words instead of the words themselves
/// (<c>ui:Words.Text="nav-graph"</c>) and gets them in the interface language, said again whenever the language changes.
/// Only for words nothing else sets: an element whose words code changes later keeps them in code.
/// </summary>
public sealed class Words : DependencyObject
{
    // Every element that was given words, weakly, with which words and how to put them; pruned as elements go.
    static readonly List<(WeakReference<DependencyObject> Element, DependencyProperty Property, Action<DependencyObject, string> Put)> said = [];
    static int prunedAt = 64;

    public static readonly DependencyProperty TextProperty = Attach("Text", (e, w) =>
    {
        switch (e)
        {
            case TextBlock t: t.Text = w; break;
            case MenuFlyoutItem m: m.Text = w; break;
            case MenuFlyoutSubItem s: s.Text = w; break;
            case SelectorBarItem b: b.Text = w; break;
        }
    });
    public static readonly DependencyProperty ContentProperty = Attach("Content", (e, w) => { if (e is ContentControl c) c.Content = w; });
    public static readonly DependencyProperty NameProperty = Attach("Name", (e, w) => AutomationProperties.SetName(e, w));
    public static readonly DependencyProperty TipProperty = Attach("Tip", (e, w) => ToolTipService.SetToolTip(e, w));
    public static readonly DependencyProperty PlaceholderProperty = Attach("Placeholder", (e, w) =>
    {
        switch (e)
        {
            case AutoSuggestBox a: a.PlaceholderText = w; break;
            case TextBox t: t.PlaceholderText = w; break;
        }
    });

    public static string GetText(DependencyObject e) => (string)e.GetValue(TextProperty);
    public static void SetText(DependencyObject e, string id) => e.SetValue(TextProperty, id);
    public static string GetContent(DependencyObject e) => (string)e.GetValue(ContentProperty);
    public static void SetContent(DependencyObject e, string id) => e.SetValue(ContentProperty, id);
    public static string GetName(DependencyObject e) => (string)e.GetValue(NameProperty);
    public static void SetName(DependencyObject e, string id) => e.SetValue(NameProperty, id);
    public static string GetTip(DependencyObject e) => (string)e.GetValue(TipProperty);
    public static void SetTip(DependencyObject e, string id) => e.SetValue(TipProperty, id);
    public static string GetPlaceholder(DependencyObject e) => (string)e.GetValue(PlaceholderProperty);
    public static void SetPlaceholder(DependencyObject e, string id) => e.SetValue(PlaceholderProperty, id);

    static Words() => Tr.Changed += SayAgain;

    static DependencyProperty Attach(string name, Action<DependencyObject, string> put)
    {
        DependencyProperty? property = null;
        property = DependencyProperty.RegisterAttached(name, typeof(string), typeof(Words), new PropertyMetadata(null, (d, e) =>
        {
            if (e.NewValue is not string id) return;
            put(d, Tr.T(id));
            said.Add((new WeakReference<DependencyObject>(d), property!, put));
            // A list's items come and go; the ones gone are dropped now and then rather than on every change.
            if (said.Count > prunedAt * 2)
            {
                said.RemoveAll(s => !s.Element.TryGetTarget(out _));
                prunedAt = Math.Max(64, said.Count);
            }
        }));
        return property;
    }

    static void SayAgain()
    {
        said.RemoveAll(s => !s.Element.TryGetTarget(out _));
        foreach (var (element, property, put) in said.ToArray())
            if (element.TryGetTarget(out var e) && e.GetValue(property) is string id) put(e, Tr.T(id));
    }
}
