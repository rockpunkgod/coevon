//! What opens over the window: sheets, questions, popovers and menus.

use super::kit::{self, LabelExt};
use super::run::later;
use super::style::mtm;
use super::view::{Align, Part, View, area, frame};
use super::widgets::{Label, Overlay, Scroller, Stack, ns, symbol};
use crate::{col, tr};
use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{DefinedClass, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::*;
use objc2_foundation::*;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

type Act = Rc<dyn Fn()>;

/// The view that fills a window or a popover, told to place what is in it.
pub fn surface(child: &impl Part) -> View {
    let root = Overlay::new();
    root.set_child(child);
    let v = root.view().clone();
    v.be_root();
    v
}

// ---------------------------------------------------------------- sheets

define_class!(
    #[unsafe(super(NSPanel))]
    #[thread_kind = MainThreadOnly]
    #[name = "CoevonSheet"]
    #[ivars = RefCell<Weak<Inner>>]
    struct SheetWindow;

    impl SheetWindow {
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key(&self) -> bool {
            true
        }
        /// Escape, and the command key with a full stop.
        #[unsafe(method(cancelOperation:))]
        fn cancel(&self, _: Option<&AnyObject>) {
            if let Some(d) = self.ivars().borrow().upgrade() {
                Dialog(d).close();
            }
        }
    }
);
struct Inner {
    window: Retained<SheetWindow>,
    root: View,
    body: Stack,
    title: Label,
    width: Cell<f64>,
    height: Cell<f64>,
    can_close: Cell<bool>,
    closed: RefCell<Vec<Act>>,
    refused: RefCell<Vec<Act>>,
    open: Cell<bool>,
}
/// A panel that hangs from the window until it is done with.
#[derive(Clone)]
pub struct Dialog(Rc<Inner>);
impl PartialEq for Dialog {
    fn eq(&self, other: &Dialog) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}
#[derive(Clone)]
pub struct WeakDialog(Weak<Inner>);
impl WeakDialog {
    pub fn upgrade(&self) -> Option<Dialog> {
        self.0.upgrade().map(Dialog)
    }
}
impl Default for Dialog {
    fn default() -> Self {
        Self::new()
    }
}
impl Dialog {
    pub fn new() -> Self {
        let title = kit::title("").one_line();
        kit::margins(&title, 16, 20, 10);
        title.set_visible(false);
        let body = col![0; &title];
        let root = surface(&body);
        let window: Retained<SheetWindow> = unsafe {
            msg_send![super(SheetWindow::alloc(mtm()).set_ivars(Default::default())),
                initWithContentRect: frame(area(0.0, 0.0, 480.0, 320.0)),
                styleMask: NSWindowStyleMask::Titled | NSWindowStyleMask::Resizable | NSWindowStyleMask::FullSizeContentView,
                backing: NSBackingStoreType::Buffered,
                defer: false]
        };
        unsafe { window.setReleasedWhenClosed(false) };
        window.setContentView(Some(root.ns()));
        window.setAutorecalculatesKeyViewLoop(true);
        let d = Dialog(Rc::new(Inner {
            window,
            root,
            body,
            title,
            width: Cell::new(480.0),
            height: Cell::new(0.0),
            can_close: Cell::new(true),
            closed: Default::default(),
            refused: Default::default(),
            open: Cell::new(false),
        }));
        *d.0.window.ivars().borrow_mut() = Rc::downgrade(&d.0);
        // As tall as what is in it, also when that changes.
        let own = Rc::downgrade(&d.0);
        d.0.body.on_size(move |_, _| {
            let own = own.clone();
            later(move || {
                if let Some(d) = own.upgrade().map(Dialog).filter(|d| d.0.open.get()) {
                    d.fit();
                }
            });
        });
        d
    }
    pub fn downgrade(&self) -> WeakDialog {
        WeakDialog(Rc::downgrade(&self.0))
    }
    pub fn set_title(&self, words: &str) {
        self.0.title.set_text(words);
        self.0.title.set_visible(!words.is_empty());
        self.0.window.setTitle(&ns(words));
    }
    pub fn set_child(&self, kid: &impl Part) {
        for k in self.0.body.kids().into_iter().skip(1) {
            k.unparent();
        }
        kid.view().set_vexpand(true);
        self.0.body.append(kid);
    }
    pub fn set_content_width(&self, w: i32) {
        self.0.width.set(w as f64);
    }
    /// A height of its own; without one it is as tall as its content.
    pub fn set_content_height(&self, h: i32) {
        self.0.height.set(h as f64);
    }
    pub fn set_can_close(&self, on: bool) {
        self.0.can_close.set(on);
    }
    pub fn connect_closed(&self, act: impl Fn() + 'static) {
        self.0.closed.borrow_mut().push(Rc::new(act));
    }
    fn size(&self) -> NSSize {
        let room = crate::app::app().window.frame().size;
        let w = self.0.width.get().min(room.width - 40.0).max(280.0);
        let most = (room.height - 90.0).max(240.0);
        let h = if self.0.height.get() > 0.0 {
            self.0.height.get()
        } else {
            self.0.body.height_at(w)
        };
        NSSize::new(w, h.min(most))
    }
    fn fit(&self) {
        let now = self.0.root.ns().frame().size;
        let size = NSSize::new(now.width, self.size().height);
        if self.0.height.get() > 0.0 || (size.height - now.height).abs() < 1.0 {
            return;
        }
        // The upper edge stays where it hangs.
        let mut r = self.0.window.frame();
        let new = self
            .0
            .window
            .frameRectForContentRect(NSRect::new(NSPoint::ZERO, size))
            .size;
        r.origin.y += r.size.height - new.height;
        r.size = new;
        self.0.window.setFrame_display(r, true);
    }
    pub fn present(&self) {
        if self.0.open.replace(true) {
            return;
        }
        self.0.window.setContentSize(self.size());
        self.0.root.settle();
        top_window().beginSheet_completionHandler(&self.0.window, None);
        // Kept until it is closed.
        SHEETS.with(|s| s.borrow_mut().push(self.clone()));
    }
    pub fn close(&self) -> bool {
        if self.0.can_close.get() {
            self.force_close();
            return true;
        }
        let all = self.0.refused.borrow().clone();
        all.iter().for_each(|act| act());
        false
    }
    pub fn force_close(&self) {
        if !self.0.open.replace(false) {
            return;
        }
        match self.0.window.sheetParent() {
            Some(p) => p.endSheet(&self.0.window),
            None => self.0.window.orderOut(None),
        }
        SHEETS.with(|s| s.borrow_mut().retain(|d| d != self));
        let all = self.0.closed.take();
        all.iter().for_each(|act| act());
    }
}
thread_local!(static SHEETS: RefCell<Vec<Dialog>> = const { RefCell::new(Vec::new()) });
/// The panel opened last.
pub fn dialog_open() -> Option<Dialog> {
    SHEETS.with(|s| s.borrow().last().cloned())
}
/// The window, or the sheet that hangs lowest from it.
pub fn top_window() -> Retained<NSWindow> {
    let mut w: Retained<NSWindow> = crate::app::app().window.clone();
    while let Some(s) = w.attachedSheet() {
        w = s;
    }
    w
}

/// A sheet with a title, content that scrolls, and buttons below it. The last one closes it.
#[derive(Clone)]
pub struct Panel {
    pub dialog: Dialog,
    pub body: Stack,
    pub buttons: super::widgets::Flow,
    done: super::widgets::Button,
}
impl Panel {
    pub fn new(title: &str, width: i32) -> Self {
        let body = Stack::down(12);
        kit::margins(&body, 4, 20, 16);
        let buttons = super::widgets::Flow::new(8, 8);
        kit::margins(&buttons, 10, 20, 16);
        buttons.set_halign(Align::End);
        let dialog = Dialog::new();
        let own = dialog.downgrade();
        let done = kit::secondary("", &tr!("library-close"), move || {
            if let Some(d) = own.upgrade() {
                d.close();
            }
        });
        buttons.append(&done);
        let s = Scroller::new(false, true);
        s.set_child(&body);
        s.set_natural(true);
        s.set_vexpand(true);
        dialog.set_title(title);
        dialog.set_content_width(width);
        dialog.set_child(&col![0; s, kit::separator(), &buttons]);
        Panel {
            dialog,
            body,
            buttons,
            done,
        }
    }
    /// Its way out is called Cancel, where something is filled in.
    pub fn cancels(&self) {
        self.done.set_label(&tr!("group-cancel"));
    }
    pub fn button(&self, b: &impl Part) {
        self.buttons.append(b);
    }
    pub fn close(&self) {
        self.dialog.force_close();
    }
}

// ---------------------------------------------------------------- questions

/// A question with fields of its own whose answers can be used only when the fields allow it.
#[derive(Clone)]
pub struct Question {
    alert: Retained<NSAlert>,
    answers: Rc<RefCell<Vec<(String, String, bool)>>>,
    off: Rc<RefCell<Vec<String>>>,
    fields: Option<View>,
    root: Rc<RefCell<Option<View>>>,
    sure: Rc<Cell<bool>>,
}
const ASKED: f64 = 420.0;
impl Question {
    pub fn new(title: &str, text: &str, fields: &impl Part) -> Self {
        Self::make(title, text, Some(fields.view().clone()))
    }
    pub fn make(title: &str, text: &str, fields: Option<View>) -> Self {
        let alert = NSAlert::new(mtm());
        alert.setMessageText(&ns(title));
        alert.setInformativeText(&ns(text));
        Question {
            alert,
            answers: Default::default(),
            off: Default::default(),
            fields,
            root: Default::default(),
            sure: Rc::new(Cell::new(true)),
        }
    }
    pub fn answer(self, id: &str, words: &str, main: bool) -> Self {
        self.answers
            .borrow_mut()
            .push((id.into(), words.into(), main));
        self
    }
    /// Return does nothing until the person has looked: the main answer is only clicked.
    pub fn careful(self) -> Self {
        self.sure.set(false);
        self
    }
    pub fn enable(&self, id: &str, on: bool) {
        self.off.borrow_mut().retain(|o| o != id);
        if !on {
            self.off.borrow_mut().push(id.into());
        }
        let order = self.order();
        for (b, (i, ..)) in self.alert.buttons().iter().zip(order) {
            if i == id {
                b.setEnabled(on);
            }
        }
    }
    /// The main answer comes first, which is where a Mac puts it.
    fn order(&self) -> Vec<(String, String, bool)> {
        let mut all = self.answers.borrow().clone();
        all.sort_by_key(|a| !a.2);
        all.push(("no".into(), tr!("group-cancel"), false));
        all
    }
    /// The answer picked, or "no".
    pub async fn ask(&self) -> String {
        let order = self.order();
        for (id, words, main) in &order {
            let b = self.alert.addButtonWithTitle(&ns(words));
            b.setEnabled(!self.off.borrow().contains(id));
            b.setKeyEquivalent(&ns(match id.as_str() {
                "no" => "\u{1b}",
                _ if *main && self.sure.get() => "\r",
                _ => "",
            }));
        }
        if let Some(f) = &self.fields {
            let root = surface(f);
            let place = {
                let (alert, own, f) = (self.alert.clone(), root.downgrade(), f.downgrade());
                move || {
                    let (Some(root), Some(f)) = (own.upgrade(), f.upgrade()) else {
                        return;
                    };
                    let h = f.height_at(ASKED).min(460.0);
                    if (root.ns().frame().size.height - h).abs() >= 1.0 {
                        root.ns().setFrame(frame(area(0.0, 0.0, ASKED, h)));
                        root.settle();
                        alert.layout();
                    }
                }
            };
            place();
            f.on_size(move |_, _| later(place.clone()));
            self.alert.setAccessoryView(Some(root.ns()));
            *self.root.borrow_mut() = Some(root);
        }
        let (done, waiting) = futures_channel::oneshot::channel();
        let done = Cell::new(Some(done));
        let answered = RcBlock::new(move |r: NSModalResponse| {
            if let Some(done) = done.take() {
                let _ = done.send(r);
            }
        });
        OPEN.with(|o| o.set(o.get() + 1));
        self.alert
            .beginSheetModalForWindow_completionHandler(&top_window(), Some(&answered));
        if let Some(f) = self.root.borrow().as_ref() {
            focus_first(f);
        }
        let r = waiting.await.unwrap_or(NSAlertFirstButtonReturn);
        OPEN.with(|o| o.set(o.get() - 1));
        self.root.borrow_mut().take();
        usize::try_from(r - NSAlertFirstButtonReturn)
            .ok()
            .and_then(|i| order.get(i))
            .map_or("no".into(), |o| o.0.clone())
    }
}
thread_local!(static OPEN: Cell<i32> = const { Cell::new(0) });
/// The keyboard goes to the first thing that is typed in.
pub fn focus_first(v: &View) -> bool {
    v.kids().iter().any(|k| {
        if let Some(e) = k.downcast_ref::<super::widgets::Entry>() {
            e.focus();
            return true;
        }
        if let Some(e) = k.downcast_ref::<super::widgets::TextView>() {
            e.focus();
            return true;
        }
        focus_first(k)
    })
}

// ---------------------------------------------------------------- popovers

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "CoevonPopoverListener"]
    #[ivars = RefCell<Weak<Bubble>>]
    struct Watcher;

    unsafe impl NSObjectProtocol for Watcher {}
    unsafe impl NSPopoverDelegate for Watcher {
        #[unsafe(method(popoverDidClose:))]
        fn closed(&self, _: &NSNotification) {
            let Some(b) = self.ivars().borrow().upgrade() else { return };
            let all = b.closed.borrow().clone();
            all.iter().for_each(|act| act());
        }
    }
);
struct Bubble {
    own: Retained<NSPopover>,
    root: RefCell<Option<View>>,
    closed: RefCell<Vec<Act>>,
    _watcher: Retained<Watcher>,
    width: Cell<f64>,
    most: Cell<f64>,
}
/// Something shown beside a part of the window until the person looks elsewhere.
#[derive(Clone)]
pub struct Popover(Rc<Bubble>);
#[derive(Clone)]
pub struct WeakPopover(Weak<Bubble>);
impl WeakPopover {
    pub fn upgrade(&self) -> Option<Popover> {
        self.0.upgrade().map(Popover)
    }
}
impl Default for Popover {
    fn default() -> Self {
        Self::new()
    }
}
impl Popover {
    pub fn new() -> Self {
        let own = NSPopover::new(mtm());
        own.setBehavior(NSPopoverBehavior::Transient);
        own.setAnimates(kit::motion());
        let watcher: Retained<Watcher> = unsafe {
            msg_send![
                super(Watcher::alloc(mtm()).set_ivars(Default::default())),
                init
            ]
        };
        own.setDelegate(Some(ProtocolObject::from_ref(&*watcher)));
        let b = Rc::new(Bubble {
            own,
            root: Default::default(),
            closed: Default::default(),
            _watcher: watcher,
            width: Cell::new(0.0),
            most: Cell::new(560.0),
        });
        *b._watcher.ivars().borrow_mut() = Rc::downgrade(&b);
        Popover(b)
    }
    pub fn downgrade(&self) -> WeakPopover {
        WeakPopover(Rc::downgrade(&self.0))
    }
    /// Stays while the person does something else, until it is closed.
    pub fn set_stays(&self) {
        self.0
            .own
            .setBehavior(NSPopoverBehavior::ApplicationDefined);
    }
    pub fn set_width_request(&self, w: i32) {
        self.0.width.set(w as f64);
    }
    pub fn set_max_height(&self, h: f64) {
        self.0.most.set(h);
    }
    pub fn child(&self) -> Option<View> {
        self.0.root.borrow().as_ref()?.first_child()?.first_child()
    }
    pub fn set_child(&self, kid: &impl Part) {
        let s = Scroller::new(false, true);
        kit::margins(&s, 12, 12, 12);
        s.set_child(kid);
        s.set_natural(true);
        let root = surface(&s);
        let c = NSViewController::new(mtm());
        c.setView(root.ns());
        self.0.own.setContentViewController(Some(&c));
        *self.0.root.borrow_mut() = Some(root);
        let own = self.downgrade();
        kid.view().on_size(move |_, _| {
            let own = own.clone();
            later(move || {
                if let Some(p) = own.upgrade() {
                    p.fit();
                }
            });
        });
        self.fit();
    }
    fn fit(&self) {
        let Some(root) = self.0.root.borrow().clone() else {
            return;
        };
        let Some(s) = root.first_child() else { return };
        let asked = self.0.width.get();
        let w = if asked > 0.0 {
            asked
        } else {
            s.widths().1.clamp(120.0, 460.0)
        };
        let size = NSSize::new(w, s.height_at(w).min(self.0.most.get()));
        if self.0.own.contentSize() != size {
            self.0.own.setContentSize(size);
        }
    }
    pub fn popup(&self, beside: &impl Part) {
        let v = beside.view().ns();
        if v.window().is_none() {
            return;
        }
        self.0
            .own
            .showRelativeToRect_ofView_preferredEdge(v.bounds(), v, NSRectEdge::MaxY);
        // Kept while it is shown.
        let keep = Cell::new(Some(self.clone()));
        self.connect_closed(move || drop(keep.take()));
    }
    /// At a place in a part of the window rather than beside the whole of it.
    pub fn popup_in(&self, part: &impl Part, at: (f64, f64)) {
        let v = part.view().ns();
        if v.window().is_none() {
            return;
        }
        self.0.own.showRelativeToRect_ofView_preferredEdge(
            frame(area(at.0, at.1, 1.0, 1.0)),
            v,
            NSRectEdge::MaxY,
        );
        let keep = Cell::new(Some(self.clone()));
        self.connect_closed(move || drop(keep.take()));
    }
    pub fn popup_at(&self, ns_view: &NSView) {
        self.0.own.showRelativeToRect_ofView_preferredEdge(
            ns_view.bounds(),
            ns_view,
            NSRectEdge::MinY,
        );
    }
    pub fn popdown(&self) {
        if self.is_visible() {
            self.0.own.close();
        }
    }
    pub fn is_visible(&self) -> bool {
        self.0.own.isShown()
    }
    pub fn connect_closed(&self, act: impl Fn() + 'static) {
        self.0.closed.borrow_mut().push(Rc::new(act));
    }
}

// ---------------------------------------------------------------- menus

pub enum Entry {
    Item {
        icon: &'static str,
        text: String,
        tip: String,
        on: bool,
        act: Rc<dyn Fn()>,
    },
    /// The keys that do the same, shown at the end of the line above.
    Keys(&'static str),
    Line,
    More {
        text: String,
        items: Vec<Entry>,
    },
}
/// In place of a picture: this one is the one in use.
pub const CHECK: &str = "checkmark";
impl Entry {
    pub fn with_tip(self, words: &str) -> Entry {
        match self {
            Entry::Item {
                icon,
                text,
                on,
                act,
                ..
            } => Entry::Item {
                icon,
                text,
                tip: words.into(),
                on,
                act,
            },
            other => other,
        }
    }
    /// Shown, but only for use while it can be.
    pub fn when(self, can: bool) -> Entry {
        match self {
            Entry::Item {
                icon,
                text,
                tip,
                act,
                ..
            } => Entry::Item {
                icon,
                text,
                tip,
                on: can,
                act,
            },
            other => other,
        }
    }
}
pub fn item(icon: &'static str, words: impl Into<String>, act: impl Fn() + 'static) -> Entry {
    Entry::Item {
        icon,
        text: words.into(),
        tip: String::new(),
        on: true,
        act: Rc::new(act),
    }
}
define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "CoevonOrder"]
    #[ivars = Rc<dyn Fn()>]
    pub struct Order;

    impl Order {
        #[unsafe(method(chosen:))]
        fn chosen(&self, _: Option<&AnyObject>) {
            // The menu has closed by then.
            let act = self.ivars().clone();
            later(move || act());
        }
    }
);
/// "Ctrl+Shift+F" as a Mac has it: the key itself and what is held with it.
pub fn keys(words: &str) -> Option<(String, NSEventModifierFlags)> {
    let mut held = NSEventModifierFlags::empty();
    let mut last = "";
    for part in words.split('+') {
        match part.trim() {
            "Ctrl" => held |= NSEventModifierFlags::Command,
            "Shift" => held |= NSEventModifierFlags::Shift,
            "Alt" => held |= NSEventModifierFlags::Option,
            other => last = other,
        }
    }
    let key = match last {
        "Enter" => "\r".to_owned(),
        "F1" => {
            return Some((
                "/".into(),
                NSEventModifierFlags::Command | NSEventModifierFlags::Shift,
            ));
        }
        "F5" => return Some(("r".into(), NSEventModifierFlags::Command)),
        k if k.chars().count() == 1 => k.to_lowercase(),
        _ => return None,
    };
    Some((key, held))
}
pub fn menu_of(entries: Vec<Entry>) -> Retained<NSMenu> {
    let m = NSMenu::new(mtm());
    m.setAutoenablesItems(false);
    add_to(&m, entries);
    m
}
pub fn add_to(m: &NSMenu, entries: Vec<Entry>) {
    let mut last: Option<Retained<NSMenuItem>> = None;
    for e in entries {
        match e {
            Entry::Item {
                icon,
                text,
                tip,
                on,
                act,
            } => {
                let i = line(&text, act);
                i.setEnabled(on);
                if icon == CHECK {
                    i.setState(NSControlStateValueOn);
                } else if !icon.is_empty() {
                    i.setImage(symbol(icon, 13.0, 400).as_deref());
                }
                if !tip.is_empty() {
                    i.setToolTip(Some(&ns(&tip)));
                }
                m.addItem(&i);
                last = Some(i);
            }
            Entry::Keys(words) => {
                if let (Some(i), Some((key, held))) = (&last, keys(words)) {
                    i.setKeyEquivalent(&ns(&key));
                    i.setKeyEquivalentModifierMask(held);
                }
            }
            Entry::Line => m.addItem(&NSMenuItem::separatorItem(mtm())),
            Entry::More { text, items } => {
                let i = NSMenuItem::new(mtm());
                i.setTitle(&ns(&text));
                i.setSubmenu(Some(&menu_of(items)));
                m.addItem(&i);
            }
        }
    }
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "CoevonMenuFiller"]
    #[ivars = Box<dyn Fn() -> Vec<Entry>>]
    pub struct Filler;

    unsafe impl NSObjectProtocol for Filler {}
    unsafe impl NSMenuDelegate for Filler {
        #[unsafe(method(menuNeedsUpdate:))]
        fn needs_update(&self, m: &NSMenu) {
            m.removeAllItems();
            add_to(m, self.ivars()());
        }
    }
);
/// A menu whose lines are worked out each time it opens. The filler has to be kept as long as the menu.
pub fn live_menu(
    title: &str,
    fill: impl Fn() -> Vec<Entry> + 'static,
) -> (Retained<NSMenu>, Retained<Filler>) {
    let f: Retained<Filler> =
        unsafe { msg_send![super(Filler::alloc(mtm()).set_ivars(Box::new(fill))), init] };
    let m = NSMenu::new(mtm());
    m.setTitle(&ns(title));
    m.setAutoenablesItems(false);
    // SAFETY: the caller keeps the filler.
    m.setDelegate(Some(ProtocolObject::from_ref(&*f)));
    (m, f)
}

// ---------------------------------------------------------------- what a search may mean

/// A short list under a field that never takes the keyboard from it.
pub struct Hints {
    panel: Retained<NSPanel>,
    root: View,
    body: Stack,
}
impl Default for Hints {
    fn default() -> Self {
        Self::new()
    }
}
impl Hints {
    pub fn new() -> Self {
        let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
            NSPanel::alloc(mtm()),
            frame(area(0.0, 0.0, 320.0, 100.0)),
            NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
            NSBackingStoreType::Buffered,
            true,
        );
        // SAFETY: it is kept here.
        unsafe { panel.setReleasedWhenClosed(false) };
        panel.setOpaque(false);
        panel.setBackgroundColor(Some(&NSColor::clearColor()));
        panel.setHasShadow(true);
        let body = Stack::down(0);
        kit::margins(&body, 6, 6, 6);
        let root = surface(&body);
        let back = NSVisualEffectView::new(mtm());
        back.setMaterial(NSVisualEffectMaterial::Menu);
        back.setState(NSVisualEffectState::Active);
        back.setWantsLayer(true);
        if let Some(l) = back.layer() {
            l.setCornerRadius(10.0);
            l.setMasksToBounds(true);
        }
        root.ns().setAutoresizingMask(
            NSAutoresizingMaskOptions::ViewWidthSizable
                | NSAutoresizingMaskOptions::ViewHeightSizable,
        );
        root.ns().setFrame(back.bounds());
        back.addSubview(root.ns());
        panel.setContentView(Some(&back));
        Hints { panel, root, body }
    }
    pub fn show(&self, under: &NSView, lines: Vec<View>, least: f64) {
        let Some(w) = under.window() else { return };
        self.body.clear_kids();
        lines.iter().for_each(|l| self.body.append(l));
        let r = w.convertRectToScreen(under.convertRect_toView(under.bounds(), None));
        let width = r.size.width.max(least);
        let height = self.root.height_at(width).min(420.0);
        let x = r.origin.x + r.size.width - width;
        self.panel.setFrame_display(
            frame(area(x, r.origin.y - height - 4.0, width, height)),
            true,
        );
        self.root.settle();
        if !self.is_shown() {
            // SAFETY: it is taken off again when it is hidden.
            unsafe { w.addChildWindow_ordered(&self.panel, NSWindowOrderingMode::Above) };
        }
    }
    pub fn hide(&self) {
        if let Some(w) = self.panel.parentWindow() {
            w.removeChildWindow(&self.panel);
        }
        self.panel.orderOut(None);
    }
    pub fn is_shown(&self) -> bool {
        self.panel.parentWindow().is_some()
    }
}
/// A line of a menu that does something. It keeps what it does.
pub fn line(words: &str, act: Rc<dyn Fn()>) -> Retained<NSMenuItem> {
    let to: Retained<Order> = unsafe { msg_send![super(Order::alloc(mtm()).set_ivars(act)), init] };
    let i = NSMenuItem::new(mtm());
    i.setTitle(&ns(words));
    let own: &AnyObject = &to;
    // SAFETY: a menu item does not keep its target, so the target is kept as what it stands for.
    unsafe {
        i.setTarget(Some(own));
        i.setAction(Some(sel!(chosen:)));
        i.setRepresentedObject(Some(own));
    }
    i
}
/// A menu at a place in a part of the window, or just below it.
pub fn menu(on: &impl Part, at: Option<(f64, f64)>, entries: Vec<Entry>) {
    let v = on.view().clone();
    // A menu goes on until something is picked, so it is not opened in the middle of something else.
    later(move || {
        let (x, y) = at.unwrap_or((0.0, v.height_now() + 4.0));
        menu_of(entries).popUpMenuPositioningItem_atLocation_inView(
            None,
            NSPoint::new(x, y),
            Some(v.ns()),
        );
    });
}
