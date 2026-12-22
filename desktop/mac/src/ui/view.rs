//! What every part of the window is made of: an AppKit view, how it wants to be placed, and what it does when it is used.
//!
//! Places are worked out here rather than with constraints: a page is mostly words that wrap, so a height follows from a
//! width, from the outside in.

use super::run::later;
use super::style::{self, Hue, Ink, Look, mtm};
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{DefinedClass, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::*;
use objc2_foundation::{NSArray, NSPoint, NSRect, NSSize, NSString, NSURL};
use std::any::Any;
use std::cell::{Cell, OnceCell, RefCell};
use std::ops::Deref;
use std::rc::{Rc, Weak as RcWeak};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Align {
    #[default]
    Fill,
    Start,
    Center,
    End,
}
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Area {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}
pub fn area(x: f64, y: f64, w: f64, h: f64) -> Area {
    Area { x, y, w, h }
}
pub fn frame(a: Area) -> NSRect {
    NSRect::new(
        NSPoint::new(a.x, a.y),
        NSSize::new(a.w.max(0.0), a.h.max(0.0)),
    )
}

/// How a view measures and places what is in it. Sizes are of the content alone, without padding or margins.
pub trait Layout: Any {
    /// The least width it can do with, and the one it would like.
    fn width(&self, v: &View) -> (f64, f64);
    /// How tall it is at that width.
    fn height(&self, v: &View, width: f64) -> f64;
    /// Puts what is in it in its place.
    fn place(&self, v: &View, at: Area);
}
/// Something with a size of its own and nothing in it.
pub struct Leaf;
impl Layout for Leaf {
    fn width(&self, _: &View) -> (f64, f64) {
        (0.0, 0.0)
    }
    fn height(&self, _: &View, _: f64) -> f64 {
        0.0
    }
    fn place(&self, _: &View, _: Area) {}
}

/// The keys held during a click or a key press.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Mods {
    pub shift: bool,
    /// The command key: what adds to a selection on a Mac.
    pub command: bool,
    pub option: bool,
    pub control: bool,
}
impl From<NSEventModifierFlags> for Mods {
    fn from(f: NSEventModifierFlags) -> Self {
        Mods {
            shift: f.contains(NSEventModifierFlags::Shift),
            command: f.contains(NSEventModifierFlags::Command),
            option: f.contains(NSEventModifierFlags::Option),
            control: f.contains(NSEventModifierFlags::Control),
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    Return,
    Space,
    Escape,
    Tab,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    Delete,
    Char(char),
    Other,
}
pub fn key(e: &NSEvent) -> Key {
    let Some(c) = e
        .charactersIgnoringModifiers()
        .and_then(|s| s.to_string().chars().next())
    else {
        return Key::Other;
    };
    match c as u32 {
        0x0d | 0x03 => Key::Return,
        0x20 => Key::Space,
        0x1b => Key::Escape,
        0x09 | 0x19 => Key::Tab,
        0x7f | 0xf728 => Key::Delete,
        0xf700 => Key::Up,
        0xf701 => Key::Down,
        0xf702 => Key::Left,
        0xf703 => Key::Right,
        0xf729 => Key::Home,
        0xf72b => Key::End,
        0xf704..=0xf8ff => Key::Other,
        _ => Key::Char(c.to_ascii_lowercase()),
    }
}
/// A press that moves: where it is now, and whether it goes on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    Down,
    Move,
    Up,
}

type Call<A> = RefCell<Vec<Rc<dyn Fn(A)>>>;
type Ask<A> = RefCell<Option<Rc<dyn Fn(A) -> bool>>>;
#[derive(Default)]
pub struct Acts {
    pub click: Call<(Mods, i32)>,
    pub press: Ask<(Stage, f64, f64, Mods)>,
    pub menu: Ask<(f64, f64)>,
    pub key: Ask<(Key, Mods)>,
    pub focus: Call<bool>,
    pub hover: Call<bool>,
    pub moved: Call<(f64, f64)>,
    pub scroll: Ask<(f64, f64, f64, f64, Mods, bool)>,
    pub zoom: Call<(f64, f64, f64)>,
    pub gone: Call<()>,
    pub shown: Call<()>,
    pub drop: RefCell<Option<Rc<dyn Fn(Vec<String>) -> bool>>>,
    pub placed: Call<(f64, f64)>,
    #[allow(clippy::type_complexity)]
    pub draw: RefCell<Option<Rc<dyn Fn(&View, f64, f64)>>>,
}
fn tell<A: Copy>(to: &Call<A>, what: A) {
    let all = to.borrow().clone();
    for act in all {
        act(what);
    }
}
fn ask<A>(to: &Ask<A>, what: A) -> bool {
    let act = to.borrow().clone();
    act.is_some_and(|act| act(what))
}

pub struct Node {
    ns: Retained<NSView>,
    layout: Box<dyn Layout>,
    kind: &'static str,
    parent: RefCell<RcWeak<Node>>,
    kids: RefCell<Vec<View>>,
    margin: Cell<[f64; 4]>,
    halign: Cell<Align>,
    valign: Cell<Align>,
    hexpand: Cell<Option<bool>>,
    vexpand: Cell<Option<bool>>,
    visible: Cell<bool>,
    sensitive: Cell<bool>,
    target: Cell<bool>,
    focusable: Cell<bool>,
    least: Cell<(f64, f64)>,
    classes: RefCell<Vec<String>>,
    look: Cell<Look>,
    hovered: Cell<bool>,
    pressed: Cell<bool>,
    focused: Cell<bool>,
    width: Cell<Option<(f64, f64)>>,
    heights: RefCell<Vec<(f64, f64)>>,
    given: Cell<Option<Area>>,
    changed: Cell<bool>,
    root: RefCell<Option<Rc<dyn Fn()>>>,
    pub acts: Acts,
    /// Kept for as long as the view: what listens to its control.
    pub(super) kept: RefCell<Vec<Rc<dyn Any>>>,
    pub(super) worn: RefCell<Option<Rc<dyn Fn(&View)>>>,
    words: RefCell<String>,
    tag: OnceCell<Rc<dyn Any>>,
}

/// A part of the window. Copies are the same part.
#[derive(Clone)]
pub struct View(Rc<Node>);
impl Deref for View {
    type Target = Node;
    fn deref(&self) -> &Node {
        &self.0
    }
}
impl PartialEq for View {
    fn eq(&self, other: &View) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}
pub struct WeakView<T: Part>(RcWeak<Node>, std::marker::PhantomData<T>);
impl<T: Part> Clone for WeakView<T> {
    fn clone(&self) -> Self {
        WeakView(self.0.clone(), std::marker::PhantomData)
    }
}
impl<T: Part> Default for WeakView<T> {
    fn default() -> Self {
        WeakView(RcWeak::new(), std::marker::PhantomData)
    }
}
impl<T: Part> WeakView<T> {
    pub fn upgrade(&self) -> Option<T> {
        self.0.upgrade().map(|n| T::from_view(View(n)))
    }
}

/// Everything in there takes up its look again, as when light turns to dark.
pub fn dress_under(v: &NSView) {
    match v.downcast_ref::<Host>().and_then(Host::node) {
        Some(n) => n.dress(),
        None => v.subviews().iter().for_each(|s| dress_under(&s)),
    }
}

/// Anything that is a part of the window: the plain view, or one of the kinds made from it.
pub trait Part: Clone + 'static {
    const KIND: &'static str;
    fn view(&self) -> &View;
    fn from_view(v: View) -> Self;
    fn upcast(self) -> View {
        self.view().clone()
    }
    fn downgrade(&self) -> WeakView<Self> {
        WeakView(Rc::downgrade(&self.view().0), std::marker::PhantomData)
    }
}
impl Part for View {
    const KIND: &'static str = "";
    fn view(&self) -> &View {
        self
    }
    fn from_view(v: View) -> Self {
        v
    }
}
/// A kind of view with a name of its own, which is still a view.
#[macro_export]
macro_rules! part {
    ($($name:ident)*) => {$(
        #[derive(Clone, PartialEq)]
        pub struct $name($crate::ui::view::View);
        impl std::ops::Deref for $name {
            type Target = $crate::ui::view::View;
            fn deref(&self) -> &$crate::ui::view::View {
                &self.0
            }
        }
        impl $crate::ui::view::Part for $name {
            const KIND: &'static str = stringify!($name);
            fn view(&self) -> &$crate::ui::view::View {
                &self.0
            }
            fn from_view(v: $crate::ui::view::View) -> Self {
                $name(v)
            }
        }
        impl $crate::ui::kit::Kid for $name {
            fn put(self, to: &impl $crate::ui::widgets::Holds) {
                to.append(&self);
            }
        }
    )*};
}

// ---------------------------------------------------------------- the AppKit side

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "CoevonHostView"]
    #[ivars = RefCell<RcWeak<Node>>]
    pub struct Host;

    impl Host {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }
        #[unsafe(method(drawRect:))]
        fn draw_rect(&self, _: NSRect) {
            if let Some(v) = self.node() {
                v.paint();
            }
        }
        #[unsafe(method(setFrameSize:))]
        fn set_frame_size(&self, size: NSSize) {
            let before = self.frame().size;
            let _: () = unsafe { msg_send![super(self), setFrameSize: size] };
            if before == size {
                return;
            }
            let Some(v) = self.node() else { return };
            let act = v.root.borrow().clone();
            if let Some(act) = act {
                act();
            }
        }
        #[unsafe(method_id(hitTest:))]
        fn hit_test(&self, at: NSPoint) -> Option<Retained<NSView>> {
            let found: Option<Retained<NSView>> = unsafe { msg_send![super(self), hitTest: at] };
            let own = found.as_ref().is_some_and(|f| {
                let own: &NSView = self;
                std::ptr::eq(&**f, own)
            });
            match self.node() {
                Some(v) if !v.target.get() || !v.sensitive.get() => None,
                // An empty part lets what is behind it have the click.
                Some(v) if own && !v.listens() => None,
                _ => found,
            }
        }
        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _: Option<&NSEvent>) -> bool {
            false
        }
        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, e: &NSEvent) {
            let Some(v) = self.node() else { return };
            let (at, mods) = (self.at(e), Mods::from(e.modifierFlags()));
            if mods.control && ask(&v.acts.menu, (at.x, at.y)) {
                return;
            }
            if v.focusable.get() && !v.acts.press.borrow().is_none() {
                v.grab_focus();
            }
            if ask(&v.acts.press, (Stage::Down, at.x, at.y, mods)) || !v.acts.click.borrow().is_empty() {
                v.pressed.set(true);
                self.setNeedsDisplay(true);
            } else {
                let _: () = unsafe { msg_send![super(self), mouseDown: e] };
            }
        }
        #[unsafe(method(mouseDragged:))]
        fn mouse_dragged(&self, e: &NSEvent) {
            let Some(v) = self.node() else { return };
            let at = self.at(e);
            ask(&v.acts.press, (Stage::Move, at.x, at.y, Mods::from(e.modifierFlags())));
        }
        #[unsafe(method(mouseUp:))]
        fn mouse_up(&self, e: &NSEvent) {
            let Some(v) = self.node() else { return };
            if !v.pressed.replace(false) {
                let _: () = unsafe { msg_send![super(self), mouseUp: e] };
                return;
            }
            self.setNeedsDisplay(true);
            let (at, mods) = (self.at(e), Mods::from(e.modifierFlags()));
            ask(&v.acts.press, (Stage::Up, at.x, at.y, mods));
            let size = self.bounds().size;
            if at.x >= 0.0 && at.y >= 0.0 && at.x <= size.width && at.y <= size.height {
                tell(&v.acts.click, (mods, e.clickCount() as i32));
            }
        }
        #[unsafe(method(rightMouseDown:))]
        fn right_mouse_down(&self, e: &NSEvent) {
            let Some(v) = self.node() else { return };
            let at = self.at(e);
            if !ask(&v.acts.menu, (at.x, at.y)) {
                let _: () = unsafe { msg_send![super(self), rightMouseDown: e] };
            }
        }
        #[unsafe(method(scrollWheel:))]
        fn scroll_wheel(&self, e: &NSEvent) {
            let Some(v) = self.node() else { return };
            let at = self.at(e);
            let what = (e.scrollingDeltaX(), e.scrollingDeltaY(), at.x, at.y, Mods::from(e.modifierFlags()), e.hasPreciseScrollingDeltas());
            if !ask(&v.acts.scroll, what) {
                let _: () = unsafe { msg_send![super(self), scrollWheel: e] };
            }
        }
        #[unsafe(method(magnifyWithEvent:))]
        fn magnify(&self, e: &NSEvent) {
            let Some(v) = self.node() else { return };
            let at = self.at(e);
            tell(&v.acts.zoom, (e.magnification(), at.x, at.y));
        }
        #[unsafe(method(updateTrackingAreas))]
        fn update_tracking_areas(&self) {
            let _: () = unsafe { msg_send![super(self), updateTrackingAreas] };
            for old in self.trackingAreas().iter() {
                self.removeTrackingArea(&old);
            }
            let Some(v) = self.node() else { return };
            let (hover, moves) = (v.look.get().hover.is_some() || !v.acts.hover.borrow().is_empty(), !v.acts.moved.borrow().is_empty());
            if !hover && !moves {
                return;
            }
            let mut what = NSTrackingAreaOptions::MouseEnteredAndExited | NSTrackingAreaOptions::ActiveInKeyWindow | NSTrackingAreaOptions::InVisibleRect;
            if moves {
                what |= NSTrackingAreaOptions::MouseMoved;
            }
            let own: &NSView = self;
            let t = unsafe {
                NSTrackingArea::initWithRect_options_owner_userInfo(self.mtm().alloc(), self.bounds(), what, Some(own.as_ref()), None)
            };
            self.addTrackingArea(&t);
        }
        #[unsafe(method(mouseEntered:))]
        fn mouse_entered(&self, _: &NSEvent) {
            self.over(true);
        }
        #[unsafe(method(mouseExited:))]
        fn mouse_exited(&self, _: &NSEvent) {
            self.over(false);
        }
        #[unsafe(method(mouseMoved:))]
        fn mouse_moved(&self, e: &NSEvent) {
            if let Some(v) = self.node() {
                let at = self.at(e);
                tell(&v.acts.moved, (at.x, at.y));
            }
        }
        #[unsafe(method(acceptsFirstResponder))]
        fn accepts_first_responder(&self) -> bool {
            self.node().is_some_and(|v| v.focusable.get() && v.sensitive.get())
        }
        #[unsafe(method(canBecomeKeyView))]
        fn can_become_key_view(&self) -> bool {
            self.node().is_some_and(|v| {
            // Things that are only clicked are stepped through when the person has full keyboard access on, as in other programs.
            let own = !v.acts.key.borrow().is_none();
            v.focusable.get() && v.sensitive.get() && !self.isHiddenOrHasHiddenAncestor()
                && (own || NSApplication::sharedApplication(self.mtm()).isFullKeyboardAccessEnabled())
            })
        }
        #[unsafe(method(becomeFirstResponder))]
        fn become_first_responder(&self) -> bool {
            self.focus(true);
            true
        }
        #[unsafe(method(resignFirstResponder))]
        fn resign_first_responder(&self) -> bool {
            self.focus(false);
            true
        }
        #[unsafe(method(keyDown:))]
        fn key_down(&self, e: &NSEvent) {
            let Some(v) = self.node() else { return };
            let (k, mods) = (key(e), Mods::from(e.modifierFlags()));
            if ask(&v.acts.key, (k, mods)) {
                return;
            }
            if k == Key::Space && !v.acts.click.borrow().is_empty() {
                tell(&v.acts.click, (mods, 1));
                return;
            }
            let _: () = unsafe { msg_send![super(self), keyDown: e] };
        }
        #[unsafe(method(focusRingMaskBounds))]
        fn focus_ring_mask_bounds(&self) -> NSRect {
            self.bounds()
        }
        #[unsafe(method(drawFocusRingMask))]
        fn draw_focus_ring_mask(&self) {
            let r = self.node().map_or(0.0, |v| v.look.get().radius);
            rounded(self.bounds(), r).fill();
        }
        #[unsafe(method(viewDidMoveToWindow))]
        fn moved_to_window(&self) {
            let Some(v) = self.node() else { return };
            if self.window().is_none() {
                v.hovered.set(false);
                tell(&v.acts.gone, ());
            } else {
                tell(&v.acts.shown, ());
            }
        }
        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.setNeedsDisplay(true);
            thread_local!(static WAS: Cell<Option<bool>> = const { Cell::new(None) });
            let now = super::style::dark();
            if WAS.replace(Some(now)) != Some(now) {
                super::run::later(|| {
                    if crate::app::started() {
                        crate::app::app().looks_changed();
                    }
                });
            }
        }
        #[unsafe(method(accessibilityPerformPress))]
        fn accessibility_press(&self) -> bool {
            let v = self.node().filter(|v| v.sensitive.get() && !v.acts.click.borrow().is_empty());
            if let Some(v) = &v {
                tell(&v.acts.click, (Mods::default(), 1));
            }
            v.is_some()
        }
    }

    unsafe impl NSObjectProtocol for Host {}
    unsafe impl NSDraggingDestination for Host {
        #[unsafe(method(draggingEntered:))]
        fn dragging_entered(&self, _: &ProtocolObject<dyn NSDraggingInfo>) -> NSDragOperation {
            if self.node().is_some_and(|v| v.acts.drop.borrow().is_some()) { NSDragOperation::Copy } else { NSDragOperation::None }
        }
        #[unsafe(method(performDragOperation:))]
        fn perform_drag(&self, info: &ProtocolObject<dyn NSDraggingInfo>) -> bool {
            let act = self.node().and_then(|v| v.acts.drop.borrow().clone());
            let files = files_on(&info.draggingPasteboard());
            act.is_some_and(|act| !files.is_empty() && act(files))
        }
    }
);
use objc2_foundation::NSObjectProtocol;
/// The files put on a pasteboard by a drag or a copy.
pub fn files_on(board: &NSPasteboard) -> Vec<String> {
    let Some(items) = board.pasteboardItems() else {
        return Vec::new();
    };
    let kind = unsafe { NSPasteboardTypeFileURL };
    items
        .iter()
        .filter_map(|i| i.stringForType(kind))
        .filter_map(|s| NSURL::URLWithString(&s))
        .filter_map(|u| u.path())
        .map(|p| p.to_string())
        .collect()
}
pub fn rounded(r: NSRect, radius: f64) -> Retained<NSBezierPath> {
    let k = radius
        .min(r.size.width / 2.0)
        .min(r.size.height / 2.0)
        .max(0.0);
    NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(r, k, k)
}
impl Host {
    fn new() -> Retained<Self> {
        let this = Self::alloc(mtm()).set_ivars(Default::default());
        unsafe { msg_send![super(this), init] }
    }
    fn node(&self) -> Option<View> {
        self.ivars().borrow().upgrade().map(View)
    }
    fn at(&self, e: &NSEvent) -> NSPoint {
        self.convertPoint_fromView(e.locationInWindow(), None)
    }
    fn over(&self, on: bool) {
        let Some(v) = self.node() else { return };
        v.hovered.set(on);
        if v.look.get().hover.is_some() {
            self.setNeedsDisplay(true);
        }
        tell(&v.acts.hover, on);
    }
    fn focus(&self, on: bool) {
        let Some(v) = self.node() else { return };
        v.focused.set(on);
        self.noteFocusRingMaskChanged();
        tell(&v.acts.focus, on);
    }
}

// ---------------------------------------------------------------- making and joining

impl View {
    /// A view with things in it, placed as the layout says.
    pub fn new(kind: &'static str, layout: impl Layout) -> View {
        let host = Host::new();
        let own = host.clone();
        let v = Self::around(kind, host.into_super(), layout);
        *own.ivars().borrow_mut() = Rc::downgrade(&v.0);
        v
    }
    /// One of AppKit's own controls.
    pub fn around(kind: &'static str, ns: Retained<NSView>, layout: impl Layout) -> View {
        View(Rc::new(Node {
            ns,
            layout: Box::new(layout),
            kind,
            parent: Default::default(),
            kids: Default::default(),
            margin: Cell::new([0.0; 4]),
            halign: Default::default(),
            valign: Default::default(),
            hexpand: Default::default(),
            vexpand: Default::default(),
            visible: Cell::new(true),
            sensitive: Cell::new(true),
            target: Cell::new(true),
            focusable: Cell::new(false),
            least: Default::default(),
            classes: Default::default(),
            look: Default::default(),
            hovered: Default::default(),
            pressed: Default::default(),
            focused: Default::default(),
            width: Default::default(),
            heights: Default::default(),
            given: Default::default(),
            changed: Cell::new(true),
            root: Default::default(),
            acts: Default::default(),
            kept: Default::default(),
            worn: Default::default(),
            words: Default::default(),
            tag: OnceCell::new(),
        }))
    }
    pub fn ns(&self) -> &NSView {
        &self.0.ns
    }
    /// The layout this view was made with.
    pub fn how<L: Layout>(&self) -> &L {
        let l: &dyn Any = &*self.0.layout;
        l.downcast_ref().expect("made with this layout")
    }
    pub fn downcast<T: Part>(self) -> Result<T, View> {
        if T::KIND.is_empty() || self.kind == T::KIND {
            Ok(T::from_view(self))
        } else {
            Err(self)
        }
    }
    pub fn downcast_ref<T: Part>(&self) -> Option<T> {
        self.clone().downcast().ok()
    }
    pub fn is<T: Part>(&self) -> bool {
        self.kind == T::KIND
    }
    pub fn upcast_ref(&self) -> &View {
        self
    }
    pub fn keep(&self, what: impl Any) {
        self.kept.borrow_mut().push(Rc::new(what));
    }
    /// Something a page wants to find again on this view.
    pub fn mark<T: Any>(&self, what: T) {
        let _ = self.tag.set(Rc::new(what));
    }

    pub fn kids(&self) -> Vec<View> {
        self.kids.borrow().clone()
    }
    pub fn shown_kids(&self) -> Vec<View> {
        self.kids
            .borrow()
            .iter()
            .filter(|k| k.visible.get())
            .cloned()
            .collect()
    }
    pub fn first_child(&self) -> Option<View> {
        self.kids.borrow().first().cloned()
    }
    pub fn last_child(&self) -> Option<View> {
        self.kids.borrow().last().cloned()
    }
    pub fn next_sibling(&self) -> Option<View> {
        let p = self.parent()?;
        let kids = p.kids.borrow();
        kids.iter()
            .position(|k| k == self)
            .and_then(|i| kids.get(i + 1).cloned())
    }
    pub fn prev_sibling(&self) -> Option<View> {
        let p = self.parent()?;
        let kids = p.kids.borrow();
        kids.iter()
            .position(|k| k == self)
            .filter(|i| *i > 0)
            .and_then(|i| kids.get(i - 1).cloned())
    }
    pub fn parent(&self) -> Option<View> {
        self.0.parent.borrow().upgrade().map(View)
    }
    /// The nearest part of that kind around this one.
    pub fn around_me<T: Part>(&self) -> Option<T> {
        let mut up = self.parent();
        while let Some(v) = up {
            if v.is::<T>() {
                return Some(T::from_view(v));
            }
            up = v.parent();
        }
        None
    }
    /// Puts a view in this one, inside `into` when the control keeps its content in a view of its own.
    pub fn insert(&self, kid: &View, at: usize, into: &NSView) {
        kid.unparent();
        *kid.0.parent.borrow_mut() = Rc::downgrade(&self.0);
        let before = {
            let mut kids = self.kids.borrow_mut();
            let at = at.min(kids.len());
            kids.insert(at, kid.clone());
            kids.get(at + 1).cloned()
        };
        match before {
            Some(b) => into.addSubview_positioned_relativeTo(
                kid.ns(),
                NSWindowOrderingMode::Below,
                Some(b.ns()),
            ),
            None => into.addSubview(kid.ns()),
        }
        kid.dress();
        kid.set_enabled(self.usable());
        kid.resize();
    }
    pub fn add(&self, kid: &impl Part) {
        self.insert(kid.view(), usize::MAX, self.ns());
    }
    pub fn unparent(&self) {
        let Some(p) = self.parent() else { return };
        p.kids.borrow_mut().retain(|k| k != self);
        *self.0.parent.borrow_mut() = RcWeak::new();
        self.ns.removeFromSuperview();
        self.given.set(None);
        p.resize();
    }
    pub fn remove(&self, kid: &impl Part) {
        if kid.view().parent().as_ref() == Some(self) {
            kid.view().unparent();
        }
    }
    pub fn clear_kids(&self) {
        for k in self.kids() {
            k.unparent();
        }
    }
    pub fn in_window(&self) -> bool {
        self.ns.window().is_some()
    }
    /// In a window and not behind another page.
    pub fn is_mapped(&self) -> bool {
        self.in_window() && !self.ns.isHiddenOrHasHiddenAncestor()
    }

    // ------------------------------------------------------------ how it is placed

    pub fn set_visible(&self, on: bool) {
        if self.visible.replace(on) != on {
            self.ns.setHidden(!on);
            self.resize();
        }
    }
    pub fn is_visible(&self) -> bool {
        self.visible.get()
    }
    pub fn set_halign(&self, a: Align) {
        self.halign.set(a);
        self.resize();
    }
    pub fn set_valign(&self, a: Align) {
        self.valign.set(a);
        self.resize();
    }
    pub fn set_hexpand(&self, on: bool) {
        self.hexpand.set(Some(on));
        self.resize();
    }
    pub fn set_vexpand(&self, on: bool) {
        self.vexpand.set(Some(on));
        self.resize();
    }
    /// Wants what is left over, by its own word or because something in it does.
    pub fn hexpand(&self) -> bool {
        self.hexpand.get().unwrap_or_else(|| {
            self.kids
                .borrow()
                .iter()
                .any(|k| k.visible.get() && k.hexpand())
        })
    }
    pub fn vexpand(&self) -> bool {
        self.vexpand.get().unwrap_or_else(|| {
            self.kids
                .borrow()
                .iter()
                .any(|k| k.visible.get() && k.vexpand())
        })
    }
    fn margin(&self, side: usize, by: i32) {
        let mut m = self.margin.get();
        m[side] = by as f64;
        self.margin.set(m);
        self.resize();
    }
    pub fn set_margin_top(&self, by: i32) {
        self.margin(0, by);
    }
    pub fn set_margin_end(&self, by: i32) {
        self.margin(1, by);
    }
    pub fn set_margin_bottom(&self, by: i32) {
        self.margin(2, by);
    }
    pub fn set_margin_start(&self, by: i32) {
        self.margin(3, by);
    }
    /// The least size, in points; below zero leaves that side to the content.
    pub fn set_size_request(&self, w: i32, h: i32) {
        self.least.set((w.max(0) as f64, h.max(0) as f64));
        self.resize();
    }
    pub fn set_width_request(&self, w: i32) {
        self.set_size_request(w, self.least.get().1 as i32);
    }
    /// The size it was last given.
    pub fn width_now(&self) -> f64 {
        self.ns.frame().size.width
    }
    pub fn height_now(&self) -> f64 {
        self.ns.frame().size.height
    }
    /// Where it is in another part it is somewhere inside of.
    pub fn place_in(&self, outer: &View) -> Area {
        let r = self
            .ns
            .convertRect_toView(self.ns.bounds(), Some(outer.ns()));
        area(r.origin.x, r.origin.y, r.size.width, r.size.height)
    }

    /// Something in it changed, so it and all around it are measured again.
    pub fn resize(&self) {
        let mut at = Some(self.clone());
        while let Some(v) = at {
            v.0.width.set(None);
            v.heights.borrow_mut().clear();
            v.changed.set(true);
            at = v.parent();
            if at.is_none() {
                let act = v.root.borrow().clone();
                if let Some(act) = act {
                    act();
                }
            }
        }
    }
    /// Makes this the outermost part of a window: it is as large as its AppKit view, and placed again when anything changes.
    pub fn be_root(&self) {
        let own = self.downgrade();
        let due = Rc::new(Cell::new(false));
        *self.root.borrow_mut() = Some(Rc::new(move || {
            if due.replace(true) {
                return;
            }
            let (own, due) = (own.clone(), due.clone());
            later(move || {
                due.set(false);
                if let Some(v) = own.upgrade() {
                    v.settle();
                }
            });
        }));
        self.resize();
    }
    /// Places everything in a root now.
    pub fn settle(&self) {
        let s = self.ns.bounds().size;
        self.fill(area(0.0, 0.0, s.width, s.height), false);
    }

    fn outside(&self) -> (f64, f64) {
        let m = self.margin.get();
        (m[1] + m[3], m[0] + m[2])
    }
    /// The least and the liked width, with margins.
    pub fn widths(&self) -> (f64, f64) {
        if let Some(w) = self.0.width.get() {
            return w;
        }
        let (look, (least, _)) = (self.look.get(), self.least.get());
        let (min, nat) = self.layout.width(self);
        let more = look.pad[1] + look.pad[3];
        let min = (min + more).max(least).max(look.least.0);
        let nat = (nat + more).max(min);
        let out = self.outside().0;
        let w = ((min + out).ceil(), (nat + out).ceil());
        self.0.width.set(Some(w));
        w
    }
    /// How tall it is at a width, both with margins.
    pub fn height_at(&self, width: f64) -> f64 {
        if let Some(h) = self.heights.borrow().iter().find(|h| h.0 == width) {
            return h.1;
        }
        let look = self.look.get();
        let (across, down) = self.outside();
        let mut inner = width - across;
        if self.halign.get() != Align::Fill {
            inner = inner.min(self.widths().1 - across);
        }
        let h = self
            .layout
            .height(self, (inner - look.pad[1] - look.pad[3]).max(0.0))
            + look.pad[0]
            + look.pad[2];
        let h = (h.max(self.least.get().1).max(look.least.1) + down).ceil();
        self.heights.borrow_mut().push((width, h));
        h
    }
    /// Gives it a place, in which it takes the part its alignment asks for.
    pub fn allocate(&self, a: Area) {
        let m = self.margin.get();
        let mut to = area(a.x + m[3], a.y + m[0], a.w - m[1] - m[3], a.h - m[0] - m[2]);
        if self.halign.get() != Align::Fill {
            let w = (self.widths().1 - m[1] - m[3]).min(to.w);
            to.x += match self.halign.get() {
                Align::Center => (to.w - w) / 2.0,
                Align::End => to.w - w,
                _ => 0.0,
            };
            to.w = w;
        }
        if self.valign.get() != Align::Fill {
            let h = (self.height_at(a.w) - m[0] - m[2]).min(to.h.max(0.0));
            to.y += match self.valign.get() {
                Align::Center => (to.h - h) / 2.0,
                Align::End => to.h - h,
                _ => 0.0,
            };
            to.h = h;
        }
        self.fill(
            area(
                to.x.round(),
                to.y.round(),
                to.w.max(0.0).round(),
                to.h.max(0.0).round(),
            ),
            true,
        );
    }
    fn fill(&self, to: Area, moves: bool) {
        let before = self.given.replace(Some(to));
        let same = before.is_some_and(|b| b.w == to.w && b.h == to.h);
        if moves && before != Some(to) {
            self.ns.setFrame(self.ns.frameForAlignmentRect(frame(to)));
        }
        if same && !self.changed.replace(false) {
            return;
        }
        self.changed.set(false);
        if !same {
            self.ns.setNeedsDisplay(true);
        }
        let p = self.look.get().pad;
        self.layout.place(
            self,
            area(
                p[3],
                p[0],
                (to.w - p[1] - p[3]).max(0.0),
                (to.h - p[0] - p[2]).max(0.0),
            ),
        );
        if !same {
            tell(&self.acts.placed, (to.w, to.h));
        }
    }

    // ------------------------------------------------------------ how it looks

    pub fn look(&self) -> Look {
        self.look.get()
    }
    pub fn add_class(&self, class: &str) {
        if !self.has_class(class) {
            self.classes.borrow_mut().push(class.into());
            self.restyle();
        }
    }
    pub fn remove_class(&self, class: &str) {
        if self.has_class(class) {
            self.classes.borrow_mut().retain(|c| c != class);
            self.restyle();
        }
    }
    pub fn set_class(&self, class: &str, on: bool) {
        if on {
            self.add_class(class)
        } else {
            self.remove_class(class)
        }
    }
    pub fn has_class(&self, class: &str) -> bool {
        self.classes.borrow().iter().any(|c| c == class)
    }
    fn restyle(&self) {
        let mut l = Look::default();
        for c in self.classes.borrow().iter() {
            style::wear(&mut l, c);
        }
        self.look.set(l);
        self.ns.updateTrackingAreas();
        self.ns.setNeedsDisplay(true);
        self.dress();
        self.resize();
    }
    /// What it says is written in: its own look, or else the nearest one around it.
    pub fn written(&self) -> (Ink, f64, i32, bool) {
        let own = self.look.get();
        let (mut ink, mut size, mut weight, mut mono) = (own.ink, own.size, own.weight, own.mono);
        let mut up = self.parent();
        while let Some(v) = up {
            let l = v.look.get();
            (ink, size, weight, mono) = (
                ink.or(l.ink),
                size.or(l.size),
                weight.or(l.weight),
                mono || l.mono,
            );
            up = v.parent();
        }
        (
            ink.unwrap_or(Ink(Hue::Text, 1.0)),
            size.unwrap_or(13.0),
            weight.unwrap_or(400),
            mono,
        )
    }
    /// Words in it take up its look again.
    pub fn dress(&self) {
        let act = self.worn.borrow().clone();
        if let Some(act) = act {
            act(self);
        }
        for k in self.kids() {
            k.dress();
        }
    }
    pub fn set_opacity(&self, k: f64) {
        self.ns.setAlphaValue(k);
    }
    pub fn queue_draw(&self) {
        self.ns.setNeedsDisplay(true);
    }
    fn paint(&self) {
        let l = self.look.get();
        let r = self.ns.bounds();
        if l.shadow {
            let s = NSShadow::new();
            s.setShadowBlurRadius(6.0);
            s.setShadowOffset(NSSize::new(0.0, -1.0));
            s.setShadowColor(Some(&NSColor::blackColor().colorWithAlphaComponent(0.25)));
            NSGraphicsContext::saveGraphicsState_class();
            s.set();
            Ink(Hue::Window, 1.0).color().setFill();
            rounded(r.inset_by(1.0), l.radius).fill();
            NSGraphicsContext::restoreGraphicsState_class();
        }
        if let Some(f) = l.fill {
            f.color().setFill();
            rounded(r, l.radius).fill();
        }
        let over = l
            .hover
            .filter(|_| self.usable() && (self.hovered.get() || self.pressed.get()));
        if let Some(h) = over {
            Ink(h.0, if self.pressed.get() { h.1 * 1.8 } else { h.1 })
                .color()
                .setFill();
            rounded(r, l.radius).fill();
        }
        if let Some((c, w)) = l.line {
            c.color().setStroke();
            let path = rounded(r.inset_by(w / 2.0), l.radius - w / 2.0);
            path.setLineWidth(w);
            path.stroke();
        }
        let act = self.acts.draw.borrow().clone();
        if let Some(act) = act {
            act(self, r.size.width, r.size.height);
        }
    }
    pub fn set_draw(&self, act: impl Fn(&View, f64, f64) + 'static) {
        *self.acts.draw.borrow_mut() = Some(Rc::new(act));
        self.ns.setClipsToBounds(true);
    }

    // ------------------------------------------------------------ how it is used

    pub fn set_sensitive(&self, on: bool) {
        if self.sensitive.replace(on) != on {
            self.set_enabled(self.parent().is_none_or(|p| p.usable()));
        }
    }
    fn usable(&self) -> bool {
        self.sensitive.get() && self.parent().is_none_or(|p| p.usable())
    }
    /// Controls grey themselves; anything drawn here is dimmed.
    fn set_enabled(&self, around: bool) {
        let on = around && self.sensitive.get();
        if let Some(c) = self.ns.downcast_ref::<NSControl>() {
            c.setEnabled(on);
        } else if !self.acts.click.borrow().is_empty() {
            self.ns.setAlphaValue(if on { 1.0 } else { 0.45 });
        }
        for k in self.kids() {
            k.set_enabled(on);
        }
    }
    fn listens(&self) -> bool {
        let a = &self.acts;
        a.press.borrow().is_some()
            || !a.click.borrow().is_empty()
            || a.menu.borrow().is_some()
            || a.scroll.borrow().is_some()
            || a.drop.borrow().is_some()
            || !a.hover.borrow().is_empty()
            || !a.moved.borrow().is_empty()
            || self.ns.toolTip().is_some()
            || self.focusable.get()
            || self.look.get().shadow
    }
    pub fn set_can_target(&self, on: bool) {
        self.target.set(on);
    }
    pub fn set_focusable(&self, on: bool) {
        self.focusable.set(on);
    }
    pub fn is_focusable(&self) -> bool {
        self.focusable.get()
    }
    pub fn grab_focus(&self) -> bool {
        self.ns
            .window()
            .is_some_and(|w| w.makeFirstResponder(Some(self.ns())))
    }
    /// The keyboard goes to it or to something in it.
    pub fn has_focus(&self) -> bool {
        let Some(r) = self.ns.window().and_then(|w| w.firstResponder()) else {
            return false;
        };
        let Ok(mut v) = r.downcast::<NSView>() else {
            return false;
        };
        // While a field is edited the keyboard goes to an editor that stands inside of it.
        loop {
            if std::ptr::eq(&*v, self.ns()) {
                return true;
            }
            let Some(up) = (unsafe { v.superview() }) else {
                return false;
            };
            v = up;
        }
    }
    pub fn set_tooltip_text(&self, words: Option<&str>) {
        self.ns.setToolTip(words.map(NSString::from_str).as_deref());
    }
    /// What it is called when it is read out.
    pub fn set_name(&self, words: &str) {
        *self.words.borrow_mut() = words.into();
        self.ns
            .setAccessibilityLabel(Some(&NSString::from_str(words)));
    }
    pub fn said_name(&self) -> String {
        self.words.borrow().clone()
    }
    pub fn set_help(&self, words: &str) {
        self.ns
            .setAccessibilityHelp(Some(&NSString::from_str(words)));
    }
    pub fn set_role(&self, role: &NSAccessibilityRole) {
        self.ns.setAccessibilityElement(true);
        self.ns.setAccessibilityRole(Some(role));
    }
    pub fn on_click(&self, act: impl Fn(Mods, i32) + 'static) {
        self.acts
            .click
            .borrow_mut()
            .push(Rc::new(move |(m, n)| act(m, n)));
        self.set_enabled(self.parent().is_none_or(|p| p.usable()));
    }
    pub fn click(&self) {
        if self.usable() {
            tell(&self.acts.click, (Mods::default(), 1));
        }
    }
    pub fn on_press(&self, act: impl Fn(Stage, f64, f64, Mods) -> bool + 'static) {
        *self.acts.press.borrow_mut() = Some(Rc::new(move |(s, x, y, m)| act(s, x, y, m)));
    }
    /// A right click, or a click with the control key held.
    pub fn on_menu(&self, act: impl Fn(f64, f64) -> bool + 'static) {
        *self.acts.menu.borrow_mut() = Some(Rc::new(move |(x, y)| act(x, y)));
    }
    pub fn on_key(&self, act: impl Fn(Key, Mods) -> bool + 'static) {
        *self.acts.key.borrow_mut() = Some(Rc::new(move |(k, m)| act(k, m)));
        self.focusable.set(true);
    }
    pub fn on_focus(&self, act: impl Fn(bool) + 'static) {
        self.acts.focus.borrow_mut().push(Rc::new(act));
    }
    pub fn on_hover(&self, act: impl Fn(bool) + 'static) {
        self.acts.hover.borrow_mut().push(Rc::new(act));
        self.ns.updateTrackingAreas();
    }
    pub fn on_move(&self, act: impl Fn(f64, f64) + 'static) {
        self.acts
            .moved
            .borrow_mut()
            .push(Rc::new(move |(x, y)| act(x, y)));
        self.ns.updateTrackingAreas();
    }
    /// Told how far, where, the keys held, and whether the distance is in points rather than lines.
    pub fn on_scroll(&self, act: impl Fn(f64, f64, f64, f64, Mods, bool) -> bool + 'static) {
        *self.acts.scroll.borrow_mut() = Some(Rc::new(move |(dx, dy, x, y, m, fine)| {
            act(dx, dy, x, y, m, fine)
        }));
    }
    pub fn on_zoom(&self, act: impl Fn(f64, f64, f64) + 'static) {
        self.acts
            .zoom
            .borrow_mut()
            .push(Rc::new(move |(by, x, y)| act(by, x, y)));
    }
    /// Taken out of its window.
    pub fn on_gone(&self, act: impl Fn() + 'static) {
        self.acts.gone.borrow_mut().push(Rc::new(move |()| act()));
    }
    pub fn on_shown(&self, act: impl Fn() + 'static) {
        self.acts.shown.borrow_mut().push(Rc::new(move |()| act()));
    }
    /// Told its size each time it gets another one.
    pub fn on_size(&self, act: impl Fn(f64, f64) + 'static) {
        self.acts
            .placed
            .borrow_mut()
            .push(Rc::new(move |(w, h)| act(w, h)));
    }
    pub fn on_drop_files(&self, act: impl Fn(Vec<String>) -> bool + 'static) {
        *self.acts.drop.borrow_mut() = Some(Rc::new(act));
        self.ns
            .registerForDraggedTypes(&NSArray::from_slice(&[unsafe { NSPasteboardTypeFileURL }]));
    }
}
trait Inset {
    fn inset_by(&self, by: f64) -> NSRect;
}
impl Inset for NSRect {
    fn inset_by(&self, by: f64) -> NSRect {
        frame(area(
            self.origin.x + by,
            self.origin.y + by,
            self.size.width - by * 2.0,
            self.size.height - by * 2.0,
        ))
    }
}
