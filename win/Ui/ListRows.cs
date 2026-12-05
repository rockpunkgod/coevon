using Microsoft.UI.Dispatching;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;

namespace ArchMap.Ui;

/// <summary>Brings a row of a list into view with all of it showing, and keeps the chosen row in view when the list gets shorter.</summary>
public sealed class ListRows
{
    readonly ListViewBase list;
    readonly DispatcherQueueTimer timer;
    object? shown;
    int checks;

    public ListRows(ListViewBase list, Func<object?> chosen)
    {
        this.list = list;
        timer = list.DispatcherQueue.CreateTimer();
        timer.Interval = TimeSpan.FromMilliseconds(100);
        timer.Tick += (_, _) => App.Guard(Check);
        list.SizeChanged += (_, e) =>
        {
            // A row that was already scrolled away is left alone.
            if (e.NewSize.Height < e.PreviousSize.Height && chosen() is { } item && Place(item) is var (top, bottom)
                && bottom > 0 && top < e.PreviousSize.Height && bottom > e.NewSize.Height)
                Show(item);
        };
    }

    /// <summary>
    /// A list estimates the rows it has not made yet. Correcting that while it scrolls can leave the row cut off, so it is
    /// checked for half a second.
    /// </summary>
    public void Show(object item)
    {
        shown = item;
        checks = 5;
        list.ScrollIntoView(item);
        timer.Start();
    }

    void Check()
    {
        if (--checks <= 0) timer.Stop();
        // A row that is wholly out of view was scrolled away meanwhile.
        if (shown != null && Place(shown) is var (top, bottom) && bottom > 0 && top < list.ActualHeight && (top < -1 || bottom > list.ActualHeight + 1))
            list.ScrollIntoView(shown);
    }

    (double Top, double Bottom)? Place(object item)
    {
        if (list.ContainerFromItem(item) is not FrameworkElement row) return null;
        var top = row.TransformToVisual(list).TransformPoint(default).Y;
        return (top, top + row.ActualHeight);
    }
}
