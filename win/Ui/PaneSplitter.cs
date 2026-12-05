using Microsoft.UI.Input;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Automation;
using Microsoft.UI.Xaml.Automation.Peers;
using Microsoft.UI.Xaml.Automation.Provider;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Input;
using Windows.System;

namespace ArchMap.Ui;

/// <summary>Drags the edge of the right pane. The arrow keys and assistive tools can move it too. Nothing else changes the width.</summary>
public sealed partial class PaneSplitter : UserControl
{
    public const double Min = 340, Max = 640, Step = 16;

    readonly Border line;
    double startX, startWidth;
    bool dragging;

    public double Value { get; private set; } = 400;
    /// <summary>The second value is true when the user has finished.</summary>
    public event Action<double, bool>? Moved;

    public PaneSplitter()
    {
        Width = 12;
        IsTabStop = true;
        UseSystemFocusVisuals = true;
        ProtectedCursor = InputSystemCursor.Create(InputSystemCursorShape.SizeWestEast);
        line = new Border { Width = 3, Height = 32, CornerRadius = new CornerRadius(1.5), Opacity = 0.6, Style = Res.Style("SplitterGripStyle") };
        Content = new Grid { Background = new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.Transparent), Children = { line } };
        Tr.Keep(() => AutomationProperties.SetName(this, Tr.T("splitter-resize-right-pane")));
        PointerEntered += (_, _) => line.Opacity = 1;
        PointerExited += (_, _) => { if (!dragging) line.Opacity = 0.6; };
        PointerPressed += (_, e) =>
        {
            if (!CapturePointer(e.Pointer)) return;
            dragging = true;
            startX = e.GetCurrentPoint(null).Position.X;
            startWidth = Value;
            e.Handled = true;
        };
        PointerMoved += (_, e) => { if (dragging) Move(startWidth - (e.GetCurrentPoint(null).Position.X - startX), done: false); };
        PointerReleased += (_, e) => { ReleasePointerCapture(e.Pointer); Finish(); };
        PointerCaptureLost += (_, _) => Finish();
        KeyDown += OnKey;
    }

    /// <summary>Restores a saved width without reporting it as a change.</summary>
    public void Set(double value) => Value = Math.Clamp(value, Min, Max);

    public void Move(double value, bool done)
    {
        var next = Math.Clamp(Math.Round(value), Min, Max);
        if (next == Value && !done) return;
        var old = Value;
        Value = next;
        Moved?.Invoke(next, done);
        if (FrameworkElementAutomationPeer.FromElement(this) is { } peer)
            peer.RaisePropertyChangedEvent(RangeValuePatternIdentifiers.ValueProperty, old, next);
    }

    void Finish()
    {
        if (!dragging) return;
        dragging = false;
        line.Opacity = 0.6;
        Move(Value, done: true);
    }

    void OnKey(object sender, KeyRoutedEventArgs e)
    {
        var to = e.Key switch
        {
            VirtualKey.Left => Value + Step, VirtualKey.Right => Value - Step, VirtualKey.Home => Max, VirtualKey.End => Min, _ => double.NaN,
        };
        if (double.IsNaN(to)) return;
        Move(to, done: true);
        e.Handled = true;
    }

    protected override AutomationPeer OnCreateAutomationPeer() => new Peer(this);

    sealed partial class Peer(PaneSplitter owner) : FrameworkElementAutomationPeer(owner), IRangeValueProvider
    {
        protected override AutomationControlType GetAutomationControlTypeCore() => AutomationControlType.Thumb;
        protected override string GetClassNameCore() => nameof(PaneSplitter);
        protected override object GetPatternCore(PatternInterface pattern) =>
            pattern == PatternInterface.RangeValue ? this : base.GetPatternCore(pattern);
        public bool IsReadOnly => false;
        public double Minimum => Min;
        public double Maximum => Max;
        public double SmallChange => Step;
        public double LargeChange => Step * 4;
        public double Value => owner.Value;
        public void SetValue(double value) => owner.Move(value, done: true);
    }
}
