//! AppKit's controls, and the ways of putting parts together that pages are made with.

use super::run::after;
use super::style::{self, mtm};
use super::view::{Align, Area, Key, Layout, Leaf, Mods, Part, View, area, frame};
use crate::part;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject, Sel};
use objc2::{AnyThread, DefinedClass, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::*;
use objc2_foundation::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

part! { Master Segments Label Image Button ToggleButton CheckButton Stack Flow Columns Grid Overlay Fixed Clamp Bin Pages Scroller Expander Entry SearchEntry TextView
DropDown SpinButton Spinner Separator Revealer Canvas Beside Rows }

pub fn ns(words: &str) -> Retained<NSString> {
    NSString::from_str(words)
}

// ---------------------------------------------------------------- what listens to controls

type Act = Rc<dyn Fn()>;
type Order = Rc<dyn Fn(Sel) -> bool>;
#[derive(Default)]
pub struct Ears {
    pressed: RefCell<Vec<Act>>,
    changed: RefCell<Vec<Act>>,
    left: RefCell<Vec<Act>>,
    entered: RefCell<Vec<Act>>,
    order: RefCell<Option<Order>>,
    link: RefCell<Option<Rc<dyn Fn(String)>>>,
}
define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "CoevonListener"]
    #[ivars = Rc<Ears>]
    pub struct Listener;

    impl Listener {
        #[unsafe(method(pressed:))]
        fn pressed(&self, _: Option<&AnyObject>) {
            tell(&self.ivars().pressed);
        }
    }
    unsafe impl NSObjectProtocol for Listener {}
    unsafe impl NSControlTextEditingDelegate for Listener {
        #[unsafe(method(controlTextDidChange:))]
        fn control_changed(&self, _: &NSNotification) {
            tell(&self.ivars().changed);
        }
        #[unsafe(method(controlTextDidBeginEditing:))]
        fn control_entered(&self, _: &NSNotification) {
            tell(&self.ivars().entered);
        }
        #[unsafe(method(controlTextDidEndEditing:))]
        fn control_left(&self, _: &NSNotification) {
            tell(&self.ivars().left);
        }
        #[unsafe(method(control:textView:doCommandBySelector:))]
        fn control_order(&self, _: &NSControl, _: &NSTextView, what: Sel) -> bool {
            self.order(what)
        }
    }
    unsafe impl NSTextFieldDelegate for Listener {}
    unsafe impl NSSearchFieldDelegate for Listener {}
    unsafe impl NSTextDelegate for Listener {
        #[unsafe(method(textDidChange:))]
        fn text_changed(&self, _: &NSNotification) {
            tell(&self.ivars().changed);
        }
        #[unsafe(method(textDidEndEditing:))]
        fn text_left(&self, _: &NSNotification) {
            tell(&self.ivars().left);
        }
    }
    unsafe impl NSTextViewDelegate for Listener {
        #[unsafe(method(textView:doCommandBySelector:))]
        fn text_order(&self, _: &NSTextView, what: Sel) -> bool {
            self.order(what)
        }
        #[unsafe(method(textView:clickedOnLink:atIndex:))]
        fn text_link(&self, _: &NSTextView, link: &AnyObject, _: NSUInteger) -> bool {
            let to = link.downcast_ref::<NSURL>().and_then(|u| u.absoluteString()).or_else(|| link.downcast_ref::<NSString>().map(|s| s.copy()));
            let act = self.ivars().link.borrow().clone();
            if let (Some(act), Some(to)) = (act, to) {
                act(to.to_string());
            }
            // Never opened without being asked about.
            true
        }
    }
);
fn tell(to: &RefCell<Vec<Act>>) {
    let all = to.borrow().clone();
    for act in all {
        act();
    }
}
impl Listener {
    fn new(ears: Rc<Ears>) -> Retained<Self> {
        let this = Self::alloc(mtm()).set_ivars(ears);
        unsafe { msg_send![super(this), init] }
    }
    fn order(&self, what: Sel) -> bool {
        let act = self.ivars().order.borrow().clone();
        act.is_some_and(|act| act(what))
    }
}
/// Has a control tell its listener when it is used. The listener lives as long as the view.
fn listen(v: &View, control: &NSControl, ears: &Rc<Ears>) -> Retained<Listener> {
    let l = Listener::new(ears.clone());
    let own: &AnyObject = &l;
    // SAFETY: the target is kept by the same view as the control, and has the method.
    unsafe {
        control.setTarget(Some(own));
        control.setAction(Some(sel!(pressed:)));
    }
    v.keep(l.clone());
    l
}

// ---------------------------------------------------------------- words

define_class!(
    #[unsafe(super(NSTextField))]
    #[thread_kind = MainThreadOnly]
    #[name = "CoevonWords"]
    #[ivars = RefCell<Option<Rc<dyn Fn(String)>>>]
    struct Words;

    impl Words {
        /// A link in words that can be picked out: asked about by whoever wrote the words here, never just opened.
        #[unsafe(method(textView:clickedOnLink:atIndex:))]
        fn link(&self, _: &NSTextView, link: &AnyObject, _: NSUInteger) -> bool {
            let to = link.downcast_ref::<NSURL>().and_then(|u| u.absoluteString()).or_else(|| link.downcast_ref::<NSString>().map(|s| s.copy()));
            let act = self.ivars().borrow().clone();
            if let (Some(act), Some(to)) = (act, to) {
                act(to.to_string());
            }
            true
        }
        /// Words nobody can pick out leave the click to what they stand on.
        #[unsafe(method_id(hitTest:))]
        fn hit_test(&self, at: NSPoint) -> Option<Retained<NSView>> {
            if self.isSelectable() { unsafe { msg_send![super(self), hitTest: at] } } else { None }
        }
        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _: Option<&NSEvent>) -> bool {
            false
        }
    }
);
/// Part of a line that looks different from the rest.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Run {
    pub words: String,
    pub bold: bool,
    pub italic: bool,
    pub mono: bool,
    pub gone: bool,
    pub link: Option<String>,
    pub ink: Option<style::Ink>,
    pub back: Option<style::Ink>,
}
impl Run {
    pub fn plain(words: impl Into<String>) -> Run {
        Run {
            words: words.into(),
            ..Default::default()
        }
    }
}
struct LabelBody {
    field: Retained<Words>,
    runs: RefCell<Option<Vec<Run>>>,
    wrap: Cell<bool>,
    cut: Cell<bool>,
    lines: Cell<i32>,
    most: Cell<i32>,
    least: Cell<i32>,
    centered: Cell<bool>,
    at_right: Cell<bool>,
    /// Says the whole of it on hover when it is cut.
    says: Cell<bool>,
    tip: RefCell<Option<String>>,
}
impl LabelBody {
    fn size(&self, width: f64) -> (f64, f64) {
        let bounds = frame(area(0.0, 0.0, width, 1e5));
        let s = self
            .field
            .cell()
            .map_or(NSSize::ZERO, |c| c.cellSizeForBounds(bounds));
        (s.width.ceil(), s.height.ceil())
    }
    fn line(&self) -> f64 {
        self.field.font().map_or(16.0, |f| {
            (f.ascender() - f.descender() + f.leading()).ceil()
        })
    }
    fn chars(&self, n: i32) -> f64 {
        n as f64 * self.field.font().map_or(7.0, |f| f.pointSize() * 0.56)
    }
}
impl Layout for LabelBody {
    fn width(&self, _: &View) -> (f64, f64) {
        let mut nat = self.size(1e5).0 + 1.0;
        if self.most.get() > 0 {
            nat = nat.min(self.chars(self.most.get()));
        }
        let least = self.chars(self.least.get());
        nat = nat.max(least);
        let min = if self.wrap.get() || self.cut.get() {
            nat.min(28.0)
        } else {
            nat
        };
        (min.max(least), nat)
    }
    fn height(&self, _: &View, width: f64) -> f64 {
        let whole = self.size(if self.wrap.get() { width } else { 1e5 }).1;
        if self.lines.get() > 0 {
            whole.min(self.lines.get() as f64 * self.line() + 2.0)
        } else {
            whole
        }
    }
    fn place(&self, v: &View, at: Area) {
        if self.says.get() && self.tip.borrow().is_none() {
            let cut = self.size(1e5).0 > at.w + 1.0;
            let words = self.field.stringValue();
            v.ns().setToolTip(cut.then_some(&*words));
        }
        // A field writes from its top, so what has more room than its words needs them moved to the middle.
        let words = self.height(v, at.w).min(at.h);
        self.field.setFrame(frame(area(
            at.x,
            at.y + ((at.h - words) / 2.0).round(),
            at.w,
            words,
        )));
    }
}
impl Label {
    pub fn new(words: &str) -> Self {
        let this = Words::alloc(mtm()).set_ivars(RefCell::new(None));
        let field: Retained<Words> = unsafe { msg_send![super(this), init] };
        field.setBezeled(false);
        field.setDrawsBackground(false);
        field.setEditable(false);
        field.setSelectable(false);
        field.setStringValue(&ns(words));
        let body = LabelBody {
            field: field.clone(),
            runs: Default::default(),
            wrap: Cell::new(false),
            cut: Cell::new(false),
            lines: Cell::new(0),
            most: Cell::new(0),
            least: Cell::new(0),
            centered: Cell::new(false),
            at_right: Cell::new(false),
            says: Cell::new(false),
            tip: Default::default(),
        };
        let l = Label(View::new(Self::KIND, body));
        l.ns().addSubview(&field);
        *l.worn.borrow_mut() = Some(Rc::new(|v| Label::from_view(v.clone()).dress_words()));
        l.dress_words();
        l.breaks();
        l
    }
    fn body(&self) -> &LabelBody {
        self.how()
    }
    fn dress_words(&self) {
        let b = self.body();
        let (ink, size, weight, mono) = self.written();
        let font = style::font(size, weight, mono);
        b.field.setFont(Some(&font));
        b.field.setTextColor(Some(&ink.color()));
        if let Some(runs) = &*b.runs.borrow() {
            b.field.setAttributedStringValue(&rich(
                runs,
                &ink.color(),
                size,
                weight,
                mono,
                b.centered.get(),
            ));
        }
    }
    fn breaks(&self) {
        let b = self.body();
        let one = !b.wrap.get();
        b.field.setUsesSingleLineMode(one && b.cut.get());
        b.field.setMaximumNumberOfLines(if one && b.cut.get() {
            1
        } else {
            b.lines.get().max(0) as isize
        });
        b.field.setLineBreakMode(match (one, b.cut.get()) {
            (true, true) => NSLineBreakMode::ByTruncatingTail,
            (true, false) => NSLineBreakMode::ByClipping,
            _ => NSLineBreakMode::ByWordWrapping,
        });
        if let Some(c) = b.field.cell() {
            c.setWraps(!one);
            c.setTruncatesLastVisibleLine(b.cut.get());
        }
        b.field.setAlignment(if b.centered.get() {
            NSTextAlignment::Center
        } else if b.at_right.get() {
            NSTextAlignment::Right
        } else {
            NSTextAlignment::Natural
        });
        self.resize();
    }
    pub fn text(&self) -> String {
        self.body().field.stringValue().to_string()
    }
    pub fn set_text(&self, words: &str) {
        let b = self.body();
        if b.runs.borrow().is_none() && self.text() == words {
            return;
        }
        b.runs.borrow_mut().take();
        b.field.setStringValue(&ns(words));
        self.resize();
    }
    /// Words of more than one look. Links are followed by `on_link`.
    pub fn set_runs(&self, runs: Vec<Run>) {
        *self.body().runs.borrow_mut() = Some(runs);
        self.set_selectable(self.body().field.isSelectable());
        self.dress_words();
        self.resize();
    }
    pub fn set_wrap(&self, on: bool) {
        self.body().wrap.set(on);
        self.breaks();
    }
    /// Cut with an ellipsis when there is no room.
    pub fn set_cut(&self, on: bool) {
        self.body().cut.set(on);
        self.breaks();
    }
    /// One line that is cut at its start, for the end of a path.
    pub fn cut_start(&self) {
        self.set_cut(true);
        self.body()
            .field
            .setLineBreakMode(NSLineBreakMode::ByTruncatingHead);
    }
    pub fn say_when_cut(&self) {
        self.body().says.set(true);
    }
    pub fn set_lines(&self, n: i32) {
        self.body().lines.set(n);
        self.breaks();
    }
    pub fn set_max_width_chars(&self, n: i32) {
        self.body().most.set(n);
        self.resize();
    }
    pub fn set_centered(&self, on: bool) {
        self.body().centered.set(on);
        self.breaks();
        self.dress_words();
    }
    pub fn set_selectable(&self, on: bool) {
        self.body().field.setSelectable(on);
        self.body()
            .field
            .setAllowsEditingTextAttributes(on && self.body().runs.borrow().is_some());
    }
    /// Told where a link leads when it is clicked.
    pub fn on_link(&self, act: impl Fn(String) + 'static) {
        *self.body().field.ivars().borrow_mut() = Some(Rc::new(act));
    }
    /// For words that run from left to right, and still stand where the page's lines start.
    pub fn at_line_start(&self, on: bool) {
        self.body().at_right.set(on && right_to_left());
        self.dress_words();
    }
    /// Code is read from left to right in every language.
    pub fn left_to_right(&self) {
        self.body()
            .field
            .setBaseWritingDirection(NSWritingDirection::LeftToRight);
    }
}
pub fn rich(
    runs: &[Run],
    ink: &NSColor,
    size: f64,
    weight: i32,
    mono: bool,
    centered: bool,
) -> Retained<NSAttributedString> {
    let all = NSMutableAttributedString::new();
    let para = NSMutableParagraphStyle::new();
    para.setLineBreakMode(NSLineBreakMode::ByWordWrapping);
    if centered {
        para.setAlignment(NSTextAlignment::Center);
    }
    for r in runs {
        let part = NSMutableAttributedString::initWithString(
            NSMutableAttributedString::alloc(),
            &ns(&r.words),
        );
        let whole = NSRange::new(0, part.length());
        let mut font = style::font(size, if r.bold { 700 } else { weight }, mono || r.mono);
        if r.italic {
            font = NSFontManager::sharedFontManager(mtm())
                .convertFont_toHaveTrait(&font, NSFontTraitMask::ItalicFontMask);
        }
        let color = r.ink.map(|i| i.color());
        // SAFETY: each attribute gets the kind of value AppKit expects for it.
        unsafe {
            part.addAttribute_value_range(NSFontAttributeName, &font, whole);
            part.addAttribute_value_range(
                NSForegroundColorAttributeName,
                color.as_deref().unwrap_or(ink),
                whole,
            );
            part.addAttribute_value_range(NSParagraphStyleAttributeName, &para, whole);
            if let Some(b) = r.back {
                part.addAttribute_value_range(NSBackgroundColorAttributeName, &b.color(), whole);
            }
            if r.gone {
                part.addAttribute_value_range(
                    NSStrikethroughStyleAttributeName,
                    &NSNumber::new_isize(1),
                    whole,
                );
            }
            if let Some(url) = &r.link {
                part.addAttribute_value_range(NSToolTipAttributeName, &ns(url), whole);
                part.addAttribute_value_range(NSLinkAttributeName, &ns(url), whole);
                part.addAttribute_value_range(
                    NSUnderlineStyleAttributeName,
                    &NSNumber::new_isize(1),
                    whole,
                );
                part.addAttribute_value_range(
                    NSForegroundColorAttributeName,
                    &NSColor::linkColor(),
                    whole,
                );
            }
        }
        all.appendAttributedString(&part);
    }
    all.into_super()
}

// ---------------------------------------------------------------- pictures

struct ImageBody {
    view: Retained<NSImageView>,
    size: Cell<f64>,
    name: RefCell<String>,
}
impl Layout for ImageBody {
    fn width(&self, _: &View) -> (f64, f64) {
        let w = self.size.get() + 2.0;
        (w, w)
    }
    fn height(&self, _: &View, _: f64) -> f64 {
        self.size.get() + 2.0
    }
    fn place(&self, _: &View, at: Area) {
        self.view.setFrame(frame(at));
    }
}
/// One of the system's symbols.
pub fn symbol(name: &str, size: f64, weight: i32) -> Option<Retained<NSImage>> {
    let i = NSImage::imageWithSystemSymbolName_accessibilityDescription(&ns(name), None)?;
    let how =
        NSImageSymbolConfiguration::configurationWithPointSize_weight(size, style::weight(weight));
    i.imageWithSymbolConfiguration(&how).or(Some(i))
}
impl Image {
    pub fn new(name: &str) -> Self {
        let view = NSImageView::new(mtm());
        view.setImageScaling(NSImageScaling::ScaleProportionallyDown);
        let i = Image(View::new(
            Self::KIND,
            ImageBody {
                view: view.clone(),
                size: Cell::new(16.0),
                name: RefCell::new(name.into()),
            },
        ));
        i.ns().addSubview(&view);
        *i.worn.borrow_mut() = Some(Rc::new(|v| Image::from_view(v.clone()).dress_picture()));
        i.dress_picture();
        i
    }
    fn dress_picture(&self) {
        let b: &ImageBody = self.how();
        b.view
            .setImage(symbol(&b.name.borrow(), b.size.get() * 0.85, 400).as_deref());
        b.view.setContentTintColor(Some(&self.written().0.color()));
    }
    pub fn set_pixel_size(&self, size: i32) {
        self.how::<ImageBody>().size.set(size as f64);
        self.dress_picture();
        self.resize();
    }
    pub fn set_icon_name(&self, name: &str) {
        *self.how::<ImageBody>().name.borrow_mut() = name.into();
        self.dress_picture();
    }
}

// ---------------------------------------------------------------- buttons

/// A button is AppKit's own while it shows words and a picture, and drawn here when it holds something else.
struct ButtonBody {
    own: Retained<NSButton>,
    ears: Rc<Ears>,
    child: RefCell<Option<View>>,
    icon: RefCell<String>,
    words: RefCell<String>,
    on: Cell<bool>,
    toggles: Cell<bool>,
    group: RefCell<Vec<super::view::WeakView<View>>>,
    toggled: RefCell<Vec<Act>>,
    wheel: RefCell<Option<Retained<NSProgressIndicator>>>,
}
/// The room for the box to tick, in front of what a check button holds.
const TICK: f64 = 22.0;
fn tick_room(v: &View) -> f64 {
    if v.is::<CheckButton>() { TICK } else { 0.0 }
}
impl Layout for ButtonBody {
    fn width(&self, v: &View) -> (f64, f64) {
        if let Some(c) = &*self.child.borrow() {
            let (min, nat) = c.widths();
            return (min + tick_room(v), nat + tick_room(v));
        }
        let w = self.own.intrinsicContentSize().width.ceil();
        (
            if self.words.borrow().is_empty() {
                w
            } else {
                w.min(44.0)
            },
            w,
        )
    }
    fn height(&self, v: &View, width: f64) -> f64 {
        match &*self.child.borrow() {
            Some(c) => c
                .height_at(width - tick_room(v))
                .max(if tick_room(v) > 0.0 { 18.0 } else { 0.0 }),
            None => self.own.intrinsicContentSize().height.ceil().max(20.0),
        }
    }
    fn place(&self, v: &View, at: Area) {
        if let Some(c) = &*self.child.borrow() {
            let room = tick_room(v);
            if room == 0.0 {
                return c.allocate(at);
            }
            let (tick, rest) = if right_to_left() {
                (at.x + at.w - 16.0, at.x)
            } else {
                (at.x, at.x + room)
            };
            // Beside the first line of what is to be ticked.
            let high = at.h.min(18.0);
            self.own.setFrame(frame(area(tick, at.y, 16.0, high)));
            let tall = c.height_at(at.w - room);
            return c.allocate(area(
                rest,
                at.y + (high - tall).max(0.0) / 2.0,
                at.w - room,
                tall.max(at.h - high),
            ));
        }
        self.own.setFrame(self.own.frameForAlignmentRect(frame(at)));
        if let Some(w) = &*self.wheel.borrow() {
            w.setFrame(frame(area(
                at.x + 6.0,
                at.y + (at.h - 14.0) / 2.0,
                14.0,
                14.0,
            )));
        }
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Sort {
    Push,
    Check,
}
fn button(kind: &'static str, sort: Sort, toggles: bool) -> View {
    let own = NSButton::new(mtm());
    own.setTitle(&ns(""));
    if sort == Sort::Check {
        own.setButtonType(NSButtonType::Switch);
    } else {
        own.setBezelStyle(NSBezelStyle::Push);
    }
    if let Some(c) = own.cell() {
        c.setLineBreakMode(NSLineBreakMode::ByTruncatingTail);
    }
    let ears: Rc<Ears> = Default::default();
    let v = View::new(
        kind,
        ButtonBody {
            own: own.clone(),
            ears: ears.clone(),
            child: Default::default(),
            icon: Default::default(),
            words: Default::default(),
            on: Cell::new(false),
            toggles: Cell::new(toggles),
            group: Default::default(),
            toggled: Default::default(),
            wheel: Default::default(),
        },
    );
    v.ns().addSubview(&own);
    listen(&v, &own, &ears);
    let weak = v.downgrade();
    ears.pressed.borrow_mut().push(Rc::new(move || {
        if let Some(v) = weak.upgrade() {
            v.click();
        }
    }));
    let weak = v.downgrade();
    v.on_click(move |_, _| {
        let Some(v) = weak.upgrade() else { return };
        let b: &ButtonBody = v.how();
        if b.toggles.get() {
            // One of several stays on when it is pressed again.
            let on = !b.on.get() || !b.group.borrow().is_empty();
            // The control may already show it, and shows it again.
            b.on.set(b.on.get());
            turn(&v, on);
        }
        tell(&b.ears.changed);
    });
    *v.worn.borrow_mut() = Some(Rc::new(dress_button));
    dress_button(&v);
    v
}
fn dress_button(v: &View) {
    let b: &ButtonBody = v.how();
    let drawn = b.child.borrow().is_some();
    let check = v.is::<CheckButton>();
    b.own.setHidden(drawn && !check);
    v.set_focusable(drawn);
    if drawn {
        if check {
            // One thing to the keyboard and to VoiceOver: the box together with what stands beside it.
            b.own.setTitle(&ns(""));
            b.own.setImagePosition(NSCellImagePosition::ImageOnly);
            b.own.setRefusesFirstResponder(true);
            b.own.setAccessibilityElement(false);
            say_ticked(v, b.on.get());
        }
        return;
    }
    let (words, icon) = (b.words.borrow().clone(), b.icon.borrow().clone());
    b.own.setTitle(&ns(&words));
    if !check {
        let bare = v.has_class("flat") || v.has_class("pill-tag");
        b.own.setBezelStyle(if bare {
            NSBezelStyle::AccessoryBarAction
        } else {
            NSBezelStyle::Push
        });
        if v.has_class("pill-tag") {
            b.own.setBezelStyle(NSBezelStyle::AccessoryBar);
        }
        if b.toggles.get() {
            b.own.setButtonType(NSButtonType::PushOnPushOff);
        }
        b.own
            .setShowsBorderOnlyWhileMouseInside(v.has_class("flat"));
        b.own.setBezelColor(
            v.has_class("suggested-action")
                .then(NSColor::controlAccentColor)
                .as_deref(),
        );
        let ink = v.look().ink;
        b.own.setContentTintColor(ink.map(|i| i.color()).as_deref());
        b.own.setImage(
            if icon.is_empty() {
                None
            } else {
                symbol(&icon, 12.0, 500)
            }
            .as_deref(),
        );
        b.own
            .setImagePosition(match (icon.is_empty(), words.is_empty()) {
                (true, _) => NSCellImagePosition::NoImage,
                (_, true) => NSCellImagePosition::ImageOnly,
                _ => NSCellImagePosition::ImageLeading,
            });
        b.own.setImageHugsTitle(true);
    }
    b.own.setState(if b.on.get() {
        NSControlStateValueOn
    } else {
        NSControlStateValueOff
    });
}
fn say_ticked(v: &View, on: bool) {
    // SAFETY: a check box has a number as its value.
    unsafe {
        v.ns()
            .setAccessibilityValue(Some(&NSNumber::new_isize(on as isize)));
    }
}
fn turn(v: &View, on: bool) {
    let b: &ButtonBody = v.how();
    let was = b.on.replace(on);
    b.own.setState(if on {
        NSControlStateValueOn
    } else {
        NSControlStateValueOff
    });
    if was == on {
        return;
    }
    if on {
        let others: Vec<View> = b
            .group
            .borrow()
            .iter()
            .filter_map(|o| o.upgrade())
            .filter(|o| o != v)
            .collect();
        for o in others {
            turn(&o, false);
        }
    }
    if b.child.borrow().is_some() {
        if v.is::<CheckButton>() {
            say_ticked(v, on);
        } else {
            v.set_class("picked", on);
        }
    }
    tell(&b.toggled);
}
fn join(v: &View, to: &View) {
    let mut all: Vec<View> = to
        .how::<ButtonBody>()
        .group
        .borrow()
        .iter()
        .filter_map(|o| o.upgrade())
        .collect();
    if all.is_empty() {
        all.push(to.clone());
    }
    all.push(v.clone());
    for m in &all {
        *m.how::<ButtonBody>().group.borrow_mut() = all.iter().map(|o| o.downgrade()).collect();
    }
}
macro_rules! button_like {
    ($($name:ident)*) => {$(
        #[allow(dead_code)] // Not each kind needs each of these.
        impl $name {
            pub fn with_label(words: &str) -> Self {
                let b = Self::new();
                b.say("", words);
                b
            }
            pub fn say(&self, icon: &str, words: &str) {
                let b: &ButtonBody = self.how();
                *b.icon.borrow_mut() = icon.into();
                *b.words.borrow_mut() = words.into();
                if !words.is_empty() {
                    self.set_name(words);
                    b.own.setAccessibilityLabel(Some(&ns(words)));
                }
                dress_button(self);
                self.resize();
            }
            pub fn set_label(&self, words: &str) {
                let icon = self.how::<ButtonBody>().icon.borrow().clone();
                self.say(&icon, words);
            }
            pub fn label(&self) -> String {
                self.how::<ButtonBody>().words.borrow().clone()
            }
            pub fn child(&self) -> Option<View> {
                self.how::<ButtonBody>().child.borrow().clone()
            }
            pub fn set_child(&self, child: Option<&impl Part>) {
        let child = child.map(|k| k.view());
                let b: &ButtonBody = self.how();
                let old = b.child.replace(child.cloned());
                if let Some(old) = old {
                    old.unparent();
                }
                if let Some(c) = child {
                    self.add(c);
                    // SAFETY: names AppKit declares.
                    self.set_role(unsafe {
                        if self.is::<CheckButton>() { NSAccessibilityCheckBoxRole } else { NSAccessibilityButtonRole }
                    });
                }
                dress_button(self);
                self.resize();
            }
            pub fn connect_clicked(&self, act: impl Fn(&Self) + 'static) {
                let own = self.downgrade();
                self.how::<ButtonBody>().ears.changed.borrow_mut().push(Rc::new(move || {
                    if let Some(own) = own.upgrade() {
                        act(&own);
                    }
                }));
            }
            /// The name read out and said on hover, for a button that shows no words.
            pub fn call(&self, words: &str) {
                self.set_name(words);
                self.how::<ButtonBody>().own.setAccessibilityLabel(Some(&ns(words)));
                self.set_tooltip_text(Some(words));
            }
            /// What Return does in a dialog.
            pub fn be_default(&self) {
                self.how::<ButtonBody>().own.setKeyEquivalent(&ns("\r"));
            }
            pub fn control(&self) -> Retained<NSButton> {
                self.how::<ButtonBody>().own.clone()
            }
        }
    )*};
}
button_like! { Button ToggleButton CheckButton }
macro_rules! toggles {
    ($($name:ident)*) => {$(
        #[allow(dead_code)] // Not each kind needs each of these.
        impl $name {
            pub fn is_active(&self) -> bool {
                self.how::<ButtonBody>().on.get()
            }
            pub fn set_active(&self, on: bool) {
                turn(self, on);
            }
            pub fn connect_toggled(&self, act: impl Fn(&Self) + 'static) {
                let own = self.downgrade();
                self.how::<ButtonBody>().toggled.borrow_mut().push(Rc::new(move || {
                    if let Some(own) = own.upgrade() {
                        act(&own);
                    }
                }));
            }
        }
    )*};
}
toggles! { ToggleButton CheckButton }
impl Button {
    pub fn new() -> Self {
        Button(button(Self::KIND, Sort::Push, false))
    }
    pub fn from_icon_name(icon: &str) -> Self {
        let b = Self::new();
        b.say(icon, "");
        b
    }
    /// Turns a small wheel in place of the picture while something is being done.
    pub fn set_busy(&self, on: bool) {
        let b: &ButtonBody = self.how();
        if !on {
            if let Some(w) = b.wheel.borrow_mut().take() {
                w.removeFromSuperview();
            }
            dress_button(self);
        } else if b.wheel.borrow().is_none() {
            let w = wheel(14.0);
            self.ns().addSubview(&w);
            *b.wheel.borrow_mut() = Some(w);
            b.own.setImage(None);
        }
        self.resize();
    }
}
impl ToggleButton {
    pub fn new() -> Self {
        ToggleButton(button(Self::KIND, Sort::Push, true))
    }
    pub fn set_group(&self, to: Option<&ToggleButton>) {
        if let Some(to) = to {
            join(self, to);
        }
    }
}
impl CheckButton {
    pub fn new() -> Self {
        CheckButton(button(Self::KIND, Sort::Check, true))
    }
    /// One of several, as a round button.
    pub fn set_group(&self, to: Option<&CheckButton>) {
        if let Some(to) = to {
            join(self, to);
            for b in [self, to] {
                b.how::<ButtonBody>().own.setButtonType(NSButtonType::Radio);
                dress_button(b);
            }
        }
    }
}

// ---------------------------------------------------------------- rows, columns and other ways to put parts together

fn take(widths: &[(f64, f64)], room: f64) -> Vec<f64> {
    let (min, nat): (f64, f64) = widths
        .iter()
        .fold((0.0, 0.0), |a, w| (a.0 + w.0, a.1 + w.1));
    if nat <= room {
        return widths.iter().map(|w| w.1).collect();
    }
    // What there is beyond the least goes first to the parts that lack the smallest amounts.
    let mut out: Vec<f64> = widths.iter().map(|w| w.0).collect();
    let mut left = (room - min).max(0.0);
    let mut order: Vec<usize> = (0..widths.len()).collect();
    order.sort_by(|&a, &b| (widths[a].1 - widths[a].0).total_cmp(&(widths[b].1 - widths[b].0)));
    for (n, &i) in order.iter().enumerate() {
        let share = left / (order.len() - n) as f64;
        let more = (widths[i].1 - widths[i].0).min(share).floor();
        out[i] += more;
        left -= more;
    }
    out
}
struct Line {
    down: Cell<bool>,
    gap: Cell<f64>,
    even: Cell<bool>,
}
impl Line {
    fn across(&self, kids: &[View], room: f64) -> Vec<f64> {
        let gaps = self.gap.get() * kids.len().saturating_sub(1) as f64;
        let room = (room - gaps).max(0.0);
        if self.even.get() {
            return vec![(room / kids.len().max(1) as f64).floor(); kids.len()];
        }
        let widths: Vec<(f64, f64)> = kids.iter().map(|k| k.widths()).collect();
        let mut out = take(&widths, room);
        let extra = room - out.iter().sum::<f64>();
        let wide: Vec<usize> = (0..kids.len()).filter(|&i| kids[i].hexpand()).collect();
        if extra > 0.0 && !wide.is_empty() {
            for &i in &wide {
                out[i] += extra / wide.len() as f64;
            }
        }
        out
    }
}
impl Layout for Line {
    fn width(&self, v: &View) -> (f64, f64) {
        let kids = v.shown_kids();
        let gaps = self.gap.get() * kids.len().saturating_sub(1) as f64;
        let widths = kids.iter().map(|k| k.widths());
        if self.down.get() {
            return widths.fold((0.0, 0.0), |a, w| (a.0.max(w.0), a.1.max(w.1)));
        }
        let (min, nat) = if self.even.get() {
            let most = widths.fold((0.0f64, 0.0f64), |a, w| (a.0.max(w.0), a.1.max(w.1)));
            (most.0 * kids.len() as f64, most.1 * kids.len() as f64)
        } else {
            widths.fold((0.0, 0.0), |a, w| (a.0 + w.0, a.1 + w.1))
        };
        (min + gaps, nat + gaps)
    }
    fn height(&self, v: &View, width: f64) -> f64 {
        let kids = v.shown_kids();
        if self.down.get() {
            return kids.iter().map(|k| k.height_at(width)).sum::<f64>()
                + self.gap.get() * kids.len().saturating_sub(1) as f64;
        }
        let widths = self.across(&kids, width);
        kids.iter()
            .zip(widths)
            .map(|(k, w)| k.height_at(w))
            .fold(0.0, f64::max)
    }
    fn place(&self, v: &View, at: Area) {
        let kids = v.shown_kids();
        if self.down.get() {
            let heights: Vec<f64> = kids.iter().map(|k| k.height_at(at.w)).collect();
            let used =
                heights.iter().sum::<f64>() + self.gap.get() * kids.len().saturating_sub(1) as f64;
            let tall = kids.iter().filter(|k| k.vexpand()).count();
            // Something that scrolls gives way when there is not enough room.
            let extra = if tall > 0 {
                (at.h - used) / tall as f64
            } else {
                0.0
            };
            let mut y = at.y;
            for (k, h) in kids.iter().zip(heights) {
                let h = if k.vexpand() { (h + extra).max(0.0) } else { h };
                k.allocate(area(at.x, y, at.w, h));
                y += h + self.gap.get();
            }
            return;
        }
        let back = right_to_left();
        let mut x = 0.0;
        for (k, w) in kids.iter().zip(self.across(&kids, at.w)) {
            k.allocate(area(
                if back { at.x + at.w - x - w } else { at.x + x },
                at.y,
                w,
                at.h,
            ));
            x += w + self.gap.get();
        }
    }
}
thread_local!(static MIRRORED: Cell<bool> = const { Cell::new(false) });
/// The program starts in Arabic: the system lays its own parts of the window out from right to left as well. It reads this once,
/// so a change to or from Arabic turns the window round when Coevon is opened again.
pub fn mirror() {
    MIRRORED.with(|m| m.set(true));
    let yes = NSNumber::new_bool(true);
    let yes: &objc2::runtime::AnyObject = &yes;
    // Beside what the program was started with, which goes before anything the system or the person has set.
    let all = NSMutableDictionary::<NSString, objc2::runtime::AnyObject>::new();
    let own = NSUserDefaults::standardUserDefaults();
    // SAFETY: names of the system's own settings, each with the kind of value it has.
    unsafe {
        all.addEntriesFromDictionary(&own.volatileDomainForName(NSArgumentDomain));
        all.insert(&*ns("AppleTextDirection"), yes);
        all.insert(&*ns("NSForceRightToLeftWritingDirection"), yes);
        own.setVolatileDomain_forName(&all, NSArgumentDomain);
    }
}
pub fn right_to_left() -> bool {
    MIRRORED.with(Cell::get)
}
impl Stack {
    fn make(down: bool, gap: i32) -> Self {
        Stack(View::new(
            Self::KIND,
            Line {
                down: Cell::new(down),
                gap: Cell::new(gap as f64),
                even: Cell::new(false),
            },
        ))
    }
    pub fn down(gap: i32) -> Self {
        Self::make(true, gap)
    }
    pub fn across(gap: i32) -> Self {
        Self::make(false, gap)
    }
    pub fn set_homogeneous(&self, on: bool) {
        self.how::<Line>().even.set(on);
        self.resize();
    }
    pub fn set_spacing(&self, gap: i32) {
        self.how::<Line>().gap.set(gap as f64);
        self.resize();
    }
}
/// What holds other parts in a row of its own making.
pub trait Holds {
    fn append(&self, kid: &impl Part);
}
macro_rules! holds {
    ($($name:ident)*) => {$(
        #[allow(dead_code)] // Not each kind needs each of these.
        impl $name {
            pub fn append(&self, kid: &impl Part) {
                self.0.add(kid);
            }
            pub fn prepend(&self, kid: &impl Part) {
                self.0.insert(kid.view(), 0, self.0.ns());
            }
        }
        impl Holds for $name {
            fn append(&self, kid: &impl Part) {
                self.0.add(kid);
            }
        }
    )*};
}
holds! { Stack Flow Columns }
impl Stack {}

/// Beside one another, and onto the next line when there is no room.
struct Flowing(f64, f64);
impl Flowing {
    fn lines(&self, v: &View, width: f64) -> Vec<(f64, Vec<(View, f64)>)> {
        let mut lines: Vec<(f64, Vec<(View, f64)>)> = Vec::new();
        let mut x = 0.0;
        for k in v.shown_kids() {
            let (min, nat) = k.widths();
            let w = nat.min(width).max(min);
            if lines.is_empty() || x + w > width + 0.5 {
                lines.push((0.0, Vec::new()));
                x = 0.0;
            }
            let line = lines.last_mut().expect("just added");
            line.0 = line.0.max(k.height_at(w));
            line.1.push((k, w));
            x += w + self.0;
        }
        lines
    }
}
impl Layout for Flowing {
    fn width(&self, v: &View) -> (f64, f64) {
        let widths: Vec<(f64, f64)> = v.shown_kids().iter().map(|k| k.widths()).collect();
        let gaps = self.0 * widths.len().saturating_sub(1) as f64;
        (
            widths.iter().map(|w| w.0).fold(0.0, f64::max),
            widths.iter().map(|w| w.1).sum::<f64>() + gaps,
        )
    }
    fn height(&self, v: &View, width: f64) -> f64 {
        let lines = self.lines(v, width);
        lines.iter().map(|l| l.0).sum::<f64>() + self.1 * lines.len().saturating_sub(1) as f64
    }
    fn place(&self, v: &View, at: Area) {
        let back = right_to_left();
        let mut y = at.y;
        for (height, line) in self.lines(v, at.w) {
            let mut x = 0.0;
            for (k, w) in line {
                let own = k.height_at(w).min(height);
                k.allocate(area(
                    if back { at.x + at.w - x - w } else { at.x + x },
                    y + (height - own) / 2.0,
                    w,
                    own,
                ));
                x += w + self.0;
            }
            y += height + self.1;
        }
    }
}
impl Flow {
    pub fn new(across: i32, down: i32) -> Self {
        Flow(View::new(Self::KIND, Flowing(across as f64, down as f64)))
    }
}

/// As many columns as fit. With `even` every row is as tall as its tallest part; otherwise each part goes under the shortest.
struct Masonry {
    gap: f64,
    most: Cell<usize>,
    least: f64,
    even: bool,
}
impl Masonry {
    fn spots(&self, v: &View, width: f64) -> (Vec<(View, Area)>, f64) {
        let kids = v.shown_kids();
        let fit = ((width + self.gap) / (self.least + self.gap)) as usize;
        let n = fit.clamp(1, self.most.get().min(kids.len()).max(1));
        let each = ((width - self.gap * (n - 1) as f64) / n as f64)
            .floor()
            .max(1.0);
        let mut out = Vec::with_capacity(kids.len());
        if self.even && n > 1 {
            let mut y = 0.0;
            for row in kids.chunks(n) {
                let h = row.iter().map(|k| k.height_at(each)).fold(0.0, f64::max);
                out.extend(
                    row.iter()
                        .enumerate()
                        .map(|(i, k)| (k.clone(), area(i as f64 * (each + self.gap), y, each, h))),
                );
                y += h + self.gap;
            }
            return (out, (y - self.gap).max(0.0));
        }
        let mut heights = vec![0.0f64; n];
        for k in kids {
            let at = (0..n)
                .min_by(|&a, &b| heights[a].total_cmp(&heights[b]))
                .unwrap_or(0);
            let y = if heights[at] > 0.0 {
                heights[at] + self.gap
            } else {
                0.0
            };
            let h = k.height_at(each);
            heights[at] = y + h;
            out.push((k, area(at as f64 * (each + self.gap), y, each, h)));
        }
        (out, heights.into_iter().fold(0.0, f64::max))
    }
}
impl Layout for Masonry {
    fn width(&self, v: &View) -> (f64, f64) {
        let kids = v.shown_kids();
        let min = kids.iter().map(|k| k.widths().0).fold(0.0, f64::max);
        let n = self.most.get().min(kids.len()).max(1) as f64;
        (min, (self.least * n + self.gap * (n - 1.0)).max(min))
    }
    fn height(&self, v: &View, width: f64) -> f64 {
        self.spots(v, width).1
    }
    fn place(&self, v: &View, at: Area) {
        for (k, a) in self.spots(v, at.w).0 {
            let x = if right_to_left() {
                at.w - a.x - a.w
            } else {
                a.x
            };
            k.allocate(area(at.x + x, at.y + a.y, a.w, a.h));
        }
    }
}
impl Columns {
    pub fn new(gap: i32, most: i32, least: i32, even: bool) -> Self {
        Columns(View::new(
            Self::KIND,
            Masonry {
                gap: gap as f64,
                most: Cell::new(most.max(1) as usize),
                least: least as f64,
                even,
            },
        ))
    }
}

#[derive(Default)]
struct Cells {
    /// Column, row, and how many of each.
    at: RefCell<Vec<(View, [usize; 4])>>,
    gaps: Cell<(f64, f64)>,
    even: Cell<bool>,
}
impl Cells {
    fn shown(&self) -> Vec<(View, [usize; 4])> {
        self.at
            .borrow()
            .iter()
            .filter(|c| c.0.is_visible())
            .cloned()
            .collect()
    }
    fn wide(&self) -> Vec<(f64, f64)> {
        let all = self.shown();
        let n = all.iter().map(|(_, c)| c[0] + c[2]).max().unwrap_or(0);
        let mut out = vec![(0.0f64, 0.0f64); n];
        for (k, c) in all.iter().filter(|c| c.1[2] == 1) {
            let w = k.widths();
            out[c[0]] = (out[c[0]].0.max(w.0), out[c[0]].1.max(w.1));
        }
        for (k, c) in all.iter().filter(|c| c.1[2] > 1) {
            let (w, gaps, n) = (
                k.widths(),
                self.gaps.get().0 * (c[2] - 1) as f64,
                c[2] as f64,
            );
            let have = out[c[0]..c[0] + c[2]]
                .iter()
                .fold((0.0, 0.0), |a, w| (a.0 + w.0, a.1 + w.1));
            for o in &mut out[c[0]..c[0] + c[2]] {
                o.0 += ((w.0 - gaps - have.0) / n).max(0.0);
                o.1 += ((w.1 - gaps - have.1) / n).max(0.0);
            }
        }
        if self.even.get() {
            let most = out
                .iter()
                .fold((0.0f64, 0.0f64), |a, w| (a.0.max(w.0), a.1.max(w.1)));
            out.fill(most);
        }
        out
    }
    fn columns(&self, room: f64) -> Vec<f64> {
        let wide = self.wide();
        let room = room - self.gaps.get().0 * wide.len().saturating_sub(1) as f64;
        if self.even.get() {
            return vec![room / wide.len().max(1) as f64; wide.len()];
        }
        let mut out = take(&wide, room);
        let extra = room - out.iter().sum::<f64>();
        let mut grows: Vec<usize> = self
            .shown()
            .iter()
            .filter(|(k, c)| c[2] == 1 && k.hexpand())
            .map(|(_, c)| c[0])
            .collect();
        grows.sort_unstable();
        grows.dedup();
        for &i in &grows {
            out[i] += extra.max(0.0) / grows.len() as f64;
        }
        out
    }
    fn span(&self, sizes: &[f64], from: usize, n: usize, gap: f64) -> f64 {
        sizes[from..(from + n).min(sizes.len())].iter().sum::<f64>() + gap * (n - 1) as f64
    }
    fn rows(&self, columns: &[f64]) -> Vec<f64> {
        let all = self.shown();
        let n = all.iter().map(|(_, c)| c[1] + c[3]).max().unwrap_or(0);
        let mut out = vec![0.0f64; n];
        for (k, c) in all.iter().filter(|c| c.1[3] == 1) {
            out[c[1]] =
                out[c[1]].max(k.height_at(self.span(columns, c[0], c[2], self.gaps.get().0)));
        }
        out
    }
}
impl Layout for Cells {
    fn width(&self, _: &View) -> (f64, f64) {
        let wide = self.wide();
        let gaps = self.gaps.get().0 * wide.len().saturating_sub(1) as f64;
        wide.iter()
            .fold((gaps, gaps), |a, w| (a.0 + w.0, a.1 + w.1))
    }
    fn height(&self, _: &View, width: f64) -> f64 {
        let rows = self.rows(&self.columns(width));
        rows.iter().sum::<f64>() + self.gaps.get().1 * rows.len().saturating_sub(1) as f64
    }
    fn place(&self, _: &View, at: Area) {
        let columns = self.columns(at.w);
        let rows = self.rows(&columns);
        let (across, down) = self.gaps.get();
        for (k, c) in self.shown() {
            let x = columns[..c[0]].iter().sum::<f64>() + across * c[0] as f64;
            let y = rows[..c[1]].iter().sum::<f64>() + down * c[1] as f64;
            let w = self.span(&columns, c[0], c[2], across);
            let x = if right_to_left() { at.w - x - w } else { x };
            k.allocate(area(
                at.x + x,
                at.y + y,
                w,
                self.span(&rows, c[1], c[3], down),
            ));
        }
    }
}
impl Grid {
    pub fn new() -> Self {
        Grid(View::new(Self::KIND, Cells::default()))
    }
    pub fn attach(&self, kid: &impl Part, x: i32, y: i32, w: i32, h: i32) {
        self.how::<Cells>().at.borrow_mut().push((
            kid.view().clone(),
            [x as usize, y as usize, w as usize, h as usize],
        ));
        self.add(kid);
    }
    pub fn set_column_spacing(&self, by: i32) {
        let g = &self.how::<Cells>().gaps;
        g.set((by as f64, g.get().1));
    }
    pub fn set_row_spacing(&self, by: i32) {
        let g = &self.how::<Cells>().gaps;
        g.set((g.get().0, by as f64));
    }
    pub fn set_column_homogeneous(&self, on: bool) {
        self.how::<Cells>().even.set(on);
    }
}

/// One part that fills the place and says how large it is, with others lying on it.
struct Layers;
impl Layout for Layers {
    fn width(&self, v: &View) -> (f64, f64) {
        v.first_child().map_or((0.0, 0.0), |c| c.widths())
    }
    fn height(&self, v: &View, width: f64) -> f64 {
        v.first_child().map_or(0.0, |c| c.height_at(width))
    }
    fn place(&self, v: &View, at: Area) {
        for k in v.shown_kids() {
            k.allocate(at);
        }
    }
}
impl Overlay {
    pub fn new() -> Self {
        Overlay(View::new(Self::KIND, Layers))
    }
    pub fn set_child(&self, kid: &impl Part) {
        self.insert(kid.view(), 0, self.ns());
    }
    pub fn add_overlay(&self, kid: &impl Part) {
        self.add(kid);
    }
}
/// Holds one part, or none.
impl Bin {
    pub fn new() -> Self {
        Bin(View::new(Self::KIND, Layers))
    }
    pub fn set_child(&self, kid: Option<&impl Part>) {
        let kid = kid.map(|k| k.view());
        self.clear_kids();
        if let Some(k) = kid {
            self.add(k);
        }
    }
    pub fn child(&self) -> Option<View> {
        self.first_child()
    }
}

/// Parts at places of their own.
#[derive(Default)]
struct Spots {
    at: RefCell<Vec<(super::view::WeakView<View>, f64, f64)>>,
}
impl Layout for Spots {
    fn width(&self, _: &View) -> (f64, f64) {
        let w = self
            .at
            .borrow()
            .iter()
            .filter_map(|(k, x, _)| Some(x + k.upgrade()?.widths().1))
            .fold(0.0, f64::max);
        (w, w)
    }
    fn height(&self, _: &View, _: f64) -> f64 {
        self.at
            .borrow()
            .iter()
            .filter_map(|(k, _, y)| k.upgrade().map(|k| y + k.height_at(k.widths().1)))
            .fold(0.0, f64::max)
    }
    fn place(&self, _: &View, at: Area) {
        let all = self.at.borrow().clone();
        for (k, x, y) in all {
            if let Some(k) = k.upgrade().filter(|k| k.is_visible()) {
                let w = k.widths().1;
                k.allocate(area(at.x + x, at.y + y, w, k.height_at(w)));
            }
        }
    }
}
impl Fixed {
    pub fn new() -> Self {
        Fixed(View::new(Self::KIND, Spots::default()))
    }
    pub fn put(&self, kid: &impl Part, x: f64, y: f64) {
        self.how::<Spots>()
            .at
            .borrow_mut()
            .push((kid.view().downgrade(), x, y));
        self.add(kid);
    }
    pub fn move_(&self, kid: &impl Part, x: f64, y: f64) {
        for s in self.how::<Spots>().at.borrow_mut().iter_mut() {
            if s.0.upgrade().as_ref() == Some(kid.view()) {
                (s.1, s.2) = (x, y);
            }
        }
        self.resize();
    }
}

/// No wider than this, in the middle of its place.
struct Narrow(f64);
impl Layout for Narrow {
    fn width(&self, v: &View) -> (f64, f64) {
        let w = v.first_child().map_or((0.0, 0.0), |c| c.widths());
        (w.0.min(self.0), w.1.min(self.0))
    }
    fn height(&self, v: &View, width: f64) -> f64 {
        v.first_child()
            .map_or(0.0, |c| c.height_at(width.min(self.0).floor()))
    }
    fn place(&self, v: &View, at: Area) {
        let w = at.w.min(self.0).floor();
        if let Some(c) = v.first_child() {
            c.allocate(area(at.x + ((at.w - w) / 2.0).floor(), at.y, w, at.h));
        }
    }
}
impl Clamp {
    pub fn new(kid: &impl Part, most: i32) -> Self {
        let c = Clamp(View::new(Self::KIND, Narrow(most as f64)));
        c.add(kid);
        c.set_hexpand(true);
        c
    }
}

/// Several parts of which one is shown.
struct Leaves {
    names: RefCell<Vec<(String, View)>>,
    now: RefCell<String>,
}
impl Layout for Leaves {
    fn width(&self, v: &View) -> (f64, f64) {
        v.shown_kids().first().map_or((0.0, 0.0), |c| c.widths())
    }
    fn height(&self, v: &View, width: f64) -> f64 {
        v.shown_kids().first().map_or(0.0, |c| c.height_at(width))
    }
    fn place(&self, v: &View, at: Area) {
        if let Some(c) = v.shown_kids().first() {
            c.allocate(at);
        }
    }
}
impl Pages {
    pub fn new() -> Self {
        Pages(View::new(
            Self::KIND,
            Leaves {
                names: Default::default(),
                now: Default::default(),
            },
        ))
    }
    pub fn add_named(&self, kid: &impl Part, name: Option<&str>) {
        let b: &Leaves = self.how();
        let name = name.unwrap_or_default().to_owned();
        b.names
            .borrow_mut()
            .push((name.clone(), kid.view().clone()));
        let first = b.names.borrow().len() == 1;
        kid.view().set_visible(first);
        if first {
            *b.now.borrow_mut() = name;
        }
        self.add(kid);
    }
    pub fn child_by_name(&self, name: &str) -> Option<View> {
        self.how::<Leaves>()
            .names
            .borrow()
            .iter()
            .find(|n| n.0 == name)
            .map(|n| n.1.clone())
    }
    pub fn take(&self, kid: &View) {
        self.how::<Leaves>()
            .names
            .borrow_mut()
            .retain(|n| n.1 != *kid);
        self.remove(kid);
    }
    pub fn set_visible_child_name(&self, name: &str) {
        let b: &Leaves = self.how();
        if *b.now.borrow() == name {
            return;
        }
        *b.now.borrow_mut() = name.into();
        let all = b.names.borrow().clone();
        for (n, v) in all {
            v.set_visible(n == name);
        }
    }
    pub fn visible_child_name(&self) -> String {
        self.how::<Leaves>().now.borrow().clone()
    }
}

/// Two parts beside one another, or the second below the first when there is less room than `least`.
struct Two {
    side: f64,
    gap: f64,
    least: f64,
}
impl Layout for Two {
    fn width(&self, v: &View) -> (f64, f64) {
        let k = v.shown_kids();
        let w: Vec<(f64, f64)> = k.iter().map(|k| k.widths()).collect();
        (
            w.iter().map(|w| w.0).fold(0.0, f64::max),
            w.iter().map(|w| w.1).sum::<f64>() + self.gap,
        )
    }
    fn height(&self, v: &View, width: f64) -> f64 {
        let k = v.shown_kids();
        match k.as_slice() {
            [a, b] if width >= self.least => a
                .height_at(width - self.side - self.gap)
                .max(b.height_at(self.side)),
            _ => {
                k.iter().map(|k| k.height_at(width)).sum::<f64>()
                    + self.gap * k.len().saturating_sub(1) as f64
            }
        }
    }
    fn place(&self, v: &View, at: Area) {
        let k = v.shown_kids();
        if let ([a, b], true) = (k.as_slice(), at.w >= self.least) {
            let (main, back) = (at.w - self.side - self.gap, right_to_left());
            a.allocate(area(
                if back {
                    at.x + self.side + self.gap
                } else {
                    at.x
                },
                at.y,
                main,
                at.h,
            ));
            b.allocate(area(
                if back { at.x } else { at.x + main + self.gap },
                at.y,
                self.side,
                b.height_at(self.side),
            ));
            return;
        }
        let mut y = at.y;
        for k in k {
            let h = k.height_at(at.w);
            k.allocate(area(at.x, y, at.w, h));
            y += h + self.gap;
        }
    }
}
/// A list and what is picked from it: beside one another, or one at a time where there is little room.
struct Pair {
    width: f64,
    least: f64,
    narrow: Cell<bool>,
    /// The picked thing is what is shown while there is room for one.
    content: Cell<bool>,
    told: RefCell<Vec<Act>>,
}
impl Layout for Pair {
    fn width(&self, v: &View) -> (f64, f64) {
        let w = v.kids().iter().map(|k| k.widths().0).fold(0.0, f64::max);
        (w, w.max(self.least))
    }
    fn height(&self, v: &View, width: f64) -> f64 {
        v.kids()
            .iter()
            .map(|k| k.height_at(width.min(self.width)))
            .fold(0.0, f64::max)
    }
    fn place(&self, v: &View, at: Area) {
        let narrow = at.w < self.least;
        if self.narrow.replace(narrow) != narrow {
            let all = self.told.borrow().clone();
            super::run::later(move || all.iter().for_each(|act| act()));
        }
        let kids = v.kids();
        let [list, edge, body] = kids.as_slice() else {
            return;
        };
        let show = |k: &View, on: bool| k.ns().setHidden(!on);
        show(list, !narrow || !self.content.get());
        show(edge, !narrow);
        show(body, !narrow || self.content.get());
        if narrow {
            list.allocate(at);
            body.allocate(at);
            return;
        }
        let back = right_to_left();
        let x = |from: f64, w: f64| {
            if back {
                at.x + at.w - from - w
            } else {
                at.x + from
            }
        };
        list.allocate(area(x(0.0, self.width), at.y, self.width, at.h));
        edge.allocate(area(x(self.width, 1.0), at.y, 1.0, at.h));
        body.allocate(area(
            x(self.width + 1.0, at.w - self.width - 1.0),
            at.y,
            at.w - self.width - 1.0,
            at.h,
        ));
    }
}
impl Master {
    pub fn new(list: &impl Part, body: &impl Part, width: i32, least: i32) -> Self {
        let m = Master(View::new(
            Self::KIND,
            Pair {
                width: width as f64,
                least: least as f64,
                narrow: Cell::new(false),
                content: Cell::new(false),
                told: Default::default(),
            },
        ));
        m.add(list);
        m.add(&Separator::new(true));
        m.add(body);
        m
    }
    pub fn is_narrow(&self) -> bool {
        self.how::<Pair>().narrow.get()
    }
    pub fn show_content(&self, on: bool) {
        self.how::<Pair>().content.set(on);
        self.resize();
    }
    pub fn on_narrow(&self, act: impl Fn() + 'static) {
        self.how::<Pair>().told.borrow_mut().push(Rc::new(act));
    }
}
impl Beside {
    pub fn new(main: &impl Part, side: &impl Part, width: i32, gap: i32, least: f64) -> Self {
        let b = Beside(View::new(
            Self::KIND,
            Two {
                side: width as f64,
                gap: gap as f64,
                least,
            },
        ));
        b.add(main);
        b.add(side);
        b
    }
}

// ---------------------------------------------------------------- what scrolls and what opens

struct Scrolling {
    view: Retained<NSScrollView>,
    sheet: Retained<NSView>,
    across: Cell<bool>,
    down: Cell<bool>,
    /// As tall as its content, up to the most.
    natural: Cell<bool>,
    least: Cell<f64>,
    most: Cell<f64>,
    moved: Rc<Ears>,
}
impl Layout for Scrolling {
    fn width(&self, v: &View) -> (f64, f64) {
        let w = v.first_child().map_or((0.0, 0.0), |c| c.widths());
        if self.across.get() {
            (w.0.min(40.0), w.1)
        } else {
            w
        }
    }
    fn height(&self, v: &View, width: f64) -> f64 {
        if !self.natural.get() {
            return self.least.get();
        }
        let Some(c) = v.first_child() else {
            return self.least.get();
        };
        let (min, nat) = c.widths();
        let h = c.height_at(if self.across.get() {
            width.max(if min > width { min } else { nat })
        } else {
            width
        });
        let h = if self.most.get() > 0.0 {
            h.min(self.most.get())
        } else {
            h
        };
        h.max(self.least.get())
    }
    fn place(&self, v: &View, at: Area) {
        self.view.setFrame(frame(at));
        let Some(c) = v.first_child() else { return };
        let room = self.view.contentSize();
        let w = if self.across.get() {
            room.width.max(c.widths().1)
        } else {
            room.width
        };
        let h = c.height_at(w);
        let h = if self.down.get() {
            h.max(room.height)
        } else {
            room.height.max(h)
        };
        self.sheet.setFrameSize(NSSize::new(w, h));
        c.allocate(area(0.0, 0.0, w, h));
    }
}
define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "CoevonSheetView"]
    #[ivars = ()]
    struct Paper;

    impl Paper {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }
    }
);
define_class!(
    #[unsafe(super(NSScrollView))]
    #[thread_kind = MainThreadOnly]
    #[name = "CoevonScrollView"]
    #[ivars = Cell<bool>]
    struct Roll;

    impl Roll {
        /// One that only moves sideways leaves the rest of the wheel to the page it stands on.
        #[unsafe(method(scrollWheel:))]
        fn scroll_wheel(&self, e: &NSEvent) {
            if self.ivars().get() && e.scrollingDeltaY().abs() >= e.scrollingDeltaX().abs() {
                if let Some(next) = unsafe { self.nextResponder() } {
                    next.scrollWheel(e);
                }
                return;
            }
            let _: () = unsafe { msg_send![super(self), scrollWheel: e] };
        }
    }
);
impl Scroller {
    pub fn new(across: bool, down: bool) -> Self {
        let this = Roll::alloc(mtm()).set_ivars(Cell::new(!down));
        let view: Retained<Roll> = unsafe { msg_send![super(this), init] };
        let view: Retained<NSScrollView> = view.into_super();
        view.setDrawsBackground(false);
        view.setHasVerticalScroller(down);
        view.setHasHorizontalScroller(across);
        view.setAutohidesScrollers(true);
        view.setScrollerStyle(NSScrollerStyle::Overlay);
        let sheet: Retained<Paper> =
            unsafe { msg_send![super(Paper::alloc(mtm()).set_ivars(())), init] };
        let sheet: Retained<NSView> = sheet.into_super();
        view.setDocumentView(Some(&sheet));
        let s = Scroller(View::new(
            Self::KIND,
            Scrolling {
                view: view.clone(),
                sheet,
                across: Cell::new(across),
                down: Cell::new(down),
                natural: Default::default(),
                least: Default::default(),
                most: Default::default(),
                moved: Default::default(),
            },
        ));
        s.ns().addSubview(&view);
        s
    }
    pub fn set_child(&self, kid: &impl Part) {
        self.clear_kids();
        self.insert(kid.view(), 0, &self.how::<Scrolling>().sheet);
    }
    pub fn child(&self) -> Option<View> {
        self.first_child()
    }
    pub fn set_natural(&self, on: bool) {
        self.how::<Scrolling>().natural.set(on);
        self.resize();
    }
    pub fn set_max_content_height(&self, h: i32) {
        self.how::<Scrolling>().most.set(h as f64);
        self.resize();
    }
    /// How far down it is, how tall a view of it is, and how tall all of it is.
    pub fn at(&self) -> (f64, f64, f64) {
        let b: &Scrolling = self.how();
        let clip = b.view.contentView().bounds();
        (clip.origin.y, clip.size.height, b.sheet.frame().size.height)
    }
    pub fn at_x(&self) -> f64 {
        self.how::<Scrolling>().view.contentView().bounds().origin.x
    }
    pub fn go_to(&self, y: f64) {
        let b: &Scrolling = self.how();
        let (_, page, all) = self.at();
        let clip = b.view.contentView();
        clip.scrollToPoint(NSPoint::new(
            self.at_x(),
            y.clamp(0.0, (all - page).max(0.0)),
        ));
        b.view.reflectScrolledClipView(&clip);
    }
    pub fn go_to_end(&self) {
        self.go_to(f64::MAX);
    }
    /// Its content can be made larger and smaller, with two fingers as well.
    pub fn zooms(&self, least: f64, most: f64) {
        let v = &self.how::<Scrolling>().view;
        v.setAllowsMagnification(true);
        v.setMinMagnification(least);
        v.setMaxMagnification(most);
    }
    pub fn zoom(&self) -> f64 {
        self.how::<Scrolling>().view.magnification()
    }
    pub fn set_zoom(&self, k: f64) {
        self.how::<Scrolling>().view.setMagnification(k);
    }
    pub fn go_to_start(&self) {
        let v = &self.how::<Scrolling>().view;
        let clip = v.contentView();
        clip.scrollToPoint(NSPoint::ZERO);
        v.reflectScrolledClipView(&clip);
    }
    /// Told whenever it moves, by hand or not.
    pub fn on_scrolled(&self, act: impl Fn() + 'static) {
        let b: &Scrolling = self.how();
        let first = b.moved.pressed.borrow().is_empty();
        b.moved.pressed.borrow_mut().push(Rc::new(act));
        if first {
            let l = Listener::new(b.moved.clone());
            let clip = b.view.contentView();
            clip.setPostsBoundsChangedNotifications(true);
            let own: &AnyObject = &l;
            unsafe {
                NSNotificationCenter::defaultCenter().addObserver_selector_name_object(
                    own,
                    sel!(pressed:),
                    Some(NSViewBoundsDidChangeNotification),
                    Some(&clip),
                );
            }
            self.keep(l);
        }
    }
}

struct Folding {
    arrow: Retained<NSButton>,
    head: RefCell<Option<View>>,
    child: RefCell<Option<View>>,
    open: Cell<bool>,
    told: RefCell<Vec<Act>>,
}
const ARROW: f64 = 16.0;
impl Folding {
    fn inner(&self) -> Option<View> {
        self.child.borrow().clone().filter(|_| self.open.get())
    }
}
impl Layout for Folding {
    fn width(&self, _: &View) -> (f64, f64) {
        let h = self
            .head
            .borrow()
            .as_ref()
            .map_or((0.0, 0.0), |h| h.widths());
        let c = self.inner().map_or((0.0, 0.0), |c| c.widths());
        ((h.0 + ARROW).max(c.0), (h.1 + ARROW).max(c.1))
    }
    fn height(&self, _: &View, width: f64) -> f64 {
        let h = self
            .head
            .borrow()
            .as_ref()
            .map_or(0.0, |h| h.height_at(width - ARROW))
            .max(16.0);
        h + self.inner().map_or(0.0, |c| c.height_at(width))
    }
    fn place(&self, _: &View, at: Area) {
        let back = right_to_left();
        let head = self.head.borrow().clone();
        let h = head
            .as_ref()
            .map_or(0.0, |h| h.height_at(at.w - ARROW))
            .max(16.0);
        let first = h.min(18.0);
        self.arrow.setFrame(frame(area(
            if back {
                at.x + at.w - ARROW + 2.0
            } else {
                at.x - 2.0
            },
            at.y + (first - 14.0) / 2.0,
            14.0,
            14.0,
        )));
        if let Some(l) = head {
            l.allocate(area(
                if back { at.x } else { at.x + ARROW },
                at.y,
                at.w - ARROW,
                h,
            ));
        }
        if let Some(c) = self.inner() {
            c.allocate(area(at.x, at.y + h, at.w, at.h - h));
        }
    }
}
impl Expander {
    pub fn new(words: &str) -> Self {
        let arrow = NSButton::new(mtm());
        arrow.setBezelStyle(NSBezelStyle::Disclosure);
        arrow.setButtonType(NSButtonType::PushOnPushOff);
        arrow.setTitle(&ns(""));
        arrow.setAccessibilityLabel(Some(&ns(words)));
        let e = Expander(View::new(
            Self::KIND,
            Folding {
                arrow: arrow.clone(),
                head: Default::default(),
                child: Default::default(),
                open: Default::default(),
                told: Default::default(),
            },
        ));
        e.ns().addSubview(&arrow);
        let ears: Rc<Ears> = Default::default();
        listen(&e, &arrow, &ears);
        let own = e.downgrade();
        ears.pressed.borrow_mut().push(Rc::new(move || {
            if let Some(e) = own.upgrade() {
                e.set_expanded(!e.is_expanded());
            }
        }));
        let l = Label::new(words);
        l.set_wrap(true);
        e.set_label_widget(&l);
        e.set_name(words);
        e
    }
    pub fn set_label(&self, words: &str) {
        let head = self.how::<Folding>().head.borrow().clone();
        if let Some(l) = head
            .and_then(|h| h.first_child())
            .and_then(|h| h.downcast_ref::<Label>())
        {
            l.set_text(words);
        }
        self.set_name(words);
    }
    pub fn label(&self) -> String {
        self.said_name()
    }
    pub fn set_label_widget(&self, head: &impl Part) {
        // The whole line opens it, not only the arrow.
        let line = Bin::new();
        line.set_child(Some(head.view()));
        let own = self.downgrade();
        line.on_click(move |_, _| {
            if let Some(e) = own.upgrade() {
                e.set_expanded(!e.is_expanded());
            }
        });
        if let Some(old) = self
            .how::<Folding>()
            .head
            .replace(Some(line.view().clone()))
        {
            old.unparent();
        }
        self.add(&line);
    }
    pub fn child(&self) -> Option<View> {
        self.how::<Folding>().child.borrow().clone()
    }
    pub fn set_child(&self, kid: Option<&impl Part>) {
        let kid = kid.map(|k| k.view());
        let b: &Folding = self.how();
        if let Some(old) = b.child.replace(kid.cloned()) {
            old.unparent();
        }
        if let Some(k) = kid {
            k.set_visible(b.open.get());
            self.add(k);
        }
        self.resize();
    }
    pub fn is_expanded(&self) -> bool {
        self.how::<Folding>().open.get()
    }
    pub fn set_expanded(&self, on: bool) {
        let b: &Folding = self.how();
        b.arrow.setState(if on {
            NSControlStateValueOn
        } else {
            NSControlStateValueOff
        });
        if b.open.replace(on) == on {
            return;
        }
        tell(&b.told);
        let c = b.child.borrow().clone();
        if let Some(c) = c {
            c.set_visible(on);
        }
        self.resize();
    }
    pub fn connect_expanded_notify(&self, act: impl Fn(&Self) + 'static) {
        let own = self.downgrade();
        self.how::<Folding>()
            .told
            .borrow_mut()
            .push(Rc::new(move || {
                if let Some(own) = own.upgrade() {
                    act(&own);
                }
            }));
    }
}
/// Shows its part or takes no room at all.
impl Revealer {
    pub fn new() -> Self {
        let r = Revealer(View::new(Self::KIND, Layers));
        r.set_visible(false);
        r
    }
    pub fn set_child(&self, kid: Option<&impl Part>) {
        let kid = kid.map(|k| k.view());
        self.clear_kids();
        if let Some(k) = kid {
            self.add(k);
        }
    }
    pub fn child(&self) -> Option<View> {
        self.first_child()
    }
    pub fn set_reveal_child(&self, on: bool) {
        self.set_visible(on);
    }
}

// ---------------------------------------------------------------- what is typed

struct FieldBody {
    field: Retained<NSTextField>,
    ears: Rc<Ears>,
    chars: Cell<i32>,
    most: Cell<usize>,
    more: RefCell<Option<View>>,
}
impl Layout for FieldBody {
    fn width(&self, _: &View) -> (f64, f64) {
        let nat = if self.chars.get() > 0 {
            self.chars.get() as f64 * 8.0 + 12.0
        } else {
            160.0
        };
        (nat.min(90.0), nat)
    }
    fn height(&self, _: &View, _: f64) -> f64 {
        self.field.intrinsicContentSize().height.max(22.0)
    }
    fn place(&self, _: &View, at: Area) {
        let more = self.more.borrow().clone();
        let side = if more.is_some() { 24.0 } else { 0.0 };
        self.field
            .setFrame(frame(area(at.x, at.y, at.w - side, at.h)));
        if let Some(m) = more {
            m.allocate(area(at.x + at.w - 22.0, at.y, 22.0, at.h));
        }
    }
}
fn field(kind: &'static str, field: Retained<NSTextField>) -> View {
    field.setUsesSingleLineMode(true);
    if let Some(c) = field.cell() {
        c.setScrollable(true);
    }
    let ears: Rc<Ears> = Default::default();
    let v = View::new(
        kind,
        FieldBody {
            field: field.clone(),
            ears: ears.clone(),
            chars: Default::default(),
            most: Default::default(),
            more: Default::default(),
        },
    );
    v.ns().addSubview(&field);
    let l = Listener::new(ears.clone());
    // SAFETY: the view keeps the delegate for as long as it keeps the field.
    unsafe { field.setDelegate(Some(ProtocolObject::from_ref(&*l))) };
    v.keep(l);
    let weak = v.downgrade();
    ears.changed.borrow_mut().push(Rc::new(move || {
        let Some(v) = weak.upgrade() else { return };
        let b: &FieldBody = v.how();
        let words = b.field.stringValue().to_string();
        if b.most.get() > 0 && words.chars().count() > b.most.get() {
            b.field
                .setStringValue(&ns(&words.chars().take(b.most.get()).collect::<String>()));
        }
    }));
    v.set_hexpand(true);
    v
}
macro_rules! fields {
    ($($name:ident)*) => {$(
        #[allow(dead_code)] // Not each kind needs each of these.
        impl $name {
            fn body(&self) -> &FieldBody {
                self.how()
            }
            pub fn control(&self) -> Retained<NSTextField> {
                self.body().field.clone()
            }
            pub fn text(&self) -> String {
                self.body().field.stringValue().to_string()
            }
            pub fn set_text(&self, words: &str) {
                if self.text() != words {
                    self.body().field.setStringValue(&ns(words));
                    tell(&self.body().ears.changed);
                }
            }
            pub fn set_placeholder_text(&self, words: Option<&str>) {
                self.body().field.setPlaceholderString(words.map(ns).as_deref());
            }
            pub fn call(&self, words: &str) {
                self.set_name(words);
                self.body().field.setAccessibilityLabel(Some(&ns(words)));
            }
            pub fn set_width_chars(&self, n: i32) {
                self.body().chars.set(n);
                self.resize();
            }
            pub fn set_max_length(&self, n: i32) {
                self.body().most.set(n.max(0) as usize);
            }
            pub fn connect_changed(&self, act: impl Fn(&Self) + 'static) {
                let own = self.downgrade();
                self.body().ears.changed.borrow_mut().push(Rc::new(move || {
                    if let Some(own) = own.upgrade() {
                        act(&own);
                    }
                }));
            }
            /// Return was pressed.
            pub fn connect_activate(&self, act: impl Fn(&Self) + 'static) {
                let own = self.downgrade();
                self.on_order(move |what| {
                    let go = what == sel!(insertNewline:);
                    if let Some(own) = own.upgrade().filter(|_| go) {
                        act(&own);
                    }
                    go
                });
            }
            pub fn on_leave(&self, act: impl Fn() + 'static) {
                self.body().ears.left.borrow_mut().push(Rc::new(act));
            }
            /// What a key means while something is typed here. True keeps the field from doing it.
            pub fn on_order(&self, act: impl Fn(Sel) -> bool + 'static) {
                let before = self.body().ears.order.borrow().clone();
                *self.body().ears.order.borrow_mut() = Some(Rc::new(move |what| act(what) || before.as_ref().is_some_and(|b| b(what))));
            }
            pub fn focus(&self) {
                if let Some(w) = self.ns().window() {
                    w.makeFirstResponder(Some(&self.body().field));
                }
            }
            pub fn is_typing(&self) -> bool {
                self.body().field.currentEditor().is_some()
            }
            pub fn select_all(&self) {
                self.focus();
                unsafe { self.body().field.selectText(None) };
            }
        }
    )*};
}
fields! { Entry SearchEntry }
impl Entry {
    pub fn new() -> Self {
        Entry(field(Self::KIND, NSTextField::new(mtm())))
    }
    /// A small button at its end, for a list to pick from.
    pub fn set_more(&self, b: &Button) {
        *self.body().more.borrow_mut() = Some(b.view().clone());
        self.add(b);
    }
}
impl SearchEntry {
    pub fn new() -> Self {
        let f = NSSearchField::new(mtm());
        let s = SearchEntry(field(Self::KIND, f.into_super()));
        s
    }
    /// A moment after the last key, or at once when it is emptied.
    pub fn connect_search_changed(&self, act: impl Fn(&Self) + 'static) {
        let own = self.downgrade();
        let act = Rc::new(act);
        let late = {
            let (own, act) = (own.clone(), act.clone());
            super::run::Timer::new(150, move || {
                if let Some(own) = own.upgrade() {
                    act(&own);
                }
            })
        };
        self.connect_changed(move |s| {
            if s.text().is_empty() {
                late.stop();
                act(s);
            } else {
                late.restart();
            }
        });
    }
}

struct Writing {
    view: Retained<NSTextView>,
    scroll: Retained<NSScrollView>,
    ears: Rc<Ears>,
    least: Cell<f64>,
    most: Cell<f64>,
    ghost: Retained<NSTextField>,
}
impl Writing {
    fn tall(&self, width: f64) -> f64 {
        let side = self.view.textContainerInset();
        let words = self.view.string();
        // A last line that is empty has no words to measure.
        let words = if words.length() == 0 || words.hasSuffix(&ns("\n")) {
            ns(&format!("{words} "))
        } else {
            words.copy()
        };
        let font = self
            .view
            .font()
            .unwrap_or_else(|| style::font(13.0, 400, false));
        let s = NSAttributedString::from_nsstring(&words);
        let s = NSMutableAttributedString::initWithAttributedString(
            NSMutableAttributedString::alloc(),
            &s,
        );
        unsafe {
            s.addAttribute_value_range(NSFontAttributeName, &font, NSRange::new(0, s.length()))
        };
        let r = s.boundingRectWithSize_options_context(
            NSSize::new((width - side.width * 2.0 - 12.0).max(20.0), 1e6),
            NSStringDrawingOptions::UsesLineFragmentOrigin
                | NSStringDrawingOptions::UsesFontLeading,
            None,
        );
        r.size.height.ceil() + side.height * 2.0 + 2.0
    }
}
impl Layout for Writing {
    fn width(&self, _: &View) -> (f64, f64) {
        (80.0, 260.0)
    }
    fn height(&self, _: &View, width: f64) -> f64 {
        self.tall(width)
            .clamp(self.least.get(), self.most.get().max(self.least.get()))
    }
    fn place(&self, _: &View, at: Area) {
        self.scroll.setFrame(frame(at));
        let room = self.scroll.contentSize();
        self.view.setMinSize(room);
        self.view.setMaxSize(NSSize::new(1e7, 1e7));
        self.view.setFrameSize(NSSize::new(
            room.width,
            self.tall(room.width).max(room.height),
        ));
        self.ghost.setFrame(frame(area(
            at.x + 9.0,
            at.y + 7.0,
            at.w - 18.0,
            at.h - 10.0,
        )));
    }
}
impl TextView {
    pub fn new(least: i32, most: i32) -> Self {
        let view = NSTextView::new(mtm());
        view.setRichText(false);
        view.setAllowsUndo(true);
        view.setDrawsBackground(false);
        view.setFont(Some(&style::font(13.0, 400, false)));
        view.setTextColor(Some(&NSColor::labelColor()));
        view.setTextContainerInset(NSSize::new(4.0, 7.0));
        view.setVerticallyResizable(true);
        view.setHorizontallyResizable(false);
        view.setAutomaticQuoteSubstitutionEnabled(false);
        view.setAutomaticDashSubstitutionEnabled(false);
        if let Some(c) = unsafe { view.textContainer() } {
            c.setWidthTracksTextView(true);
        }
        let scroll = NSScrollView::new(mtm());
        scroll.setDrawsBackground(false);
        scroll.setHasVerticalScroller(true);
        scroll.setAutohidesScrollers(true);
        scroll.setDocumentView(Some(&view));
        let ghost: Retained<Words> = unsafe {
            msg_send![
                super(Words::alloc(mtm()).set_ivars(Default::default())),
                init
            ]
        };
        ghost.setBezeled(false);
        ghost.setDrawsBackground(false);
        ghost.setEditable(false);
        ghost.setSelectable(false);
        ghost.setTextColor(Some(&NSColor::placeholderTextColor()));
        ghost.setFont(Some(&style::font(13.0, 400, false)));
        let ghost: Retained<NSTextField> = ghost.into_super();
        let ears: Rc<Ears> = Default::default();
        let v = TextView(View::new(
            Self::KIND,
            Writing {
                view: view.clone(),
                scroll: scroll.clone(),
                ears: ears.clone(),
                least: Cell::new(least as f64),
                most: Cell::new(most as f64),
                ghost: ghost.clone(),
            },
        ));
        v.ns().addSubview(&scroll);
        v.ns().addSubview(&ghost);
        let l = Listener::new(ears.clone());
        view.setDelegate(Some(ProtocolObject::from_ref(&*l)));
        v.keep(l);
        let weak = v.downgrade();
        ears.changed.borrow_mut().push(Rc::new(move || {
            let Some(v) = weak.upgrade() else { return };
            let b: &Writing = v.how();
            b.ghost.setHidden(b.view.string().length() > 0);
            v.resize();
        }));
        v.set_hexpand(true);
        v
    }
    fn body(&self) -> &Writing {
        self.how()
    }
    pub fn control(&self) -> Retained<NSTextView> {
        self.body().view.clone()
    }
    pub fn text(&self) -> String {
        self.body().view.string().to_string()
    }
    pub fn set_text(&self, words: &str) {
        if self.text() != words {
            self.body().view.setString(&ns(words));
            tell(&self.body().ears.changed);
        }
    }
    pub fn set_placeholder(&self, words: &str) {
        self.body().ghost.setStringValue(&ns(words));
        self.body()
            .view
            .setAccessibilityPlaceholderValue(Some(&ns(words)));
    }
    pub fn call(&self, words: &str) {
        self.set_name(words);
        self.body().view.setAccessibilityLabel(Some(&ns(words)));
    }
    /// For code, which runs that way in every language.
    pub fn left_to_right(&self) {
        self.body()
            .view
            .setBaseWritingDirection(NSWritingDirection::LeftToRight);
    }
    pub fn set_editable(&self, on: bool) {
        self.body().view.setEditable(on);
    }
    pub fn set_monospace(&self) {
        self.body()
            .view
            .setFont(Some(&style::font(12.0, 400, true)));
    }
    pub fn on_change(&self, act: impl Fn(String) + 'static) {
        let own = self.downgrade();
        self.body().ears.changed.borrow_mut().push(Rc::new(move || {
            if let Some(own) = own.upgrade() {
                act(own.text());
            }
        }));
    }
    pub fn on_leave(&self, act: impl Fn() + 'static) {
        self.body().ears.left.borrow_mut().push(Rc::new(act));
    }
    pub fn on_order(&self, act: impl Fn(Sel) -> bool + 'static) {
        *self.body().ears.order.borrow_mut() = Some(Rc::new(act));
    }
    pub fn is_typing(&self) -> bool {
        let own = self.control();
        own.window()
            .and_then(|w| w.firstResponder())
            .is_some_and(|r| r.downcast_ref::<NSTextView>().is_some_and(|t| *t == *own))
    }
    pub fn focus(&self) {
        if let Some(w) = self.ns().window() {
            w.makeFirstResponder(Some(&self.body().view));
        }
    }
}

// ---------------------------------------------------------------- lists to pick from, and the rest

struct Picking {
    menu: Retained<NSPopUpButton>,
    ears: Rc<Ears>,
}
impl Layout for Picking {
    fn width(&self, _: &View) -> (f64, f64) {
        let w = self.menu.intrinsicContentSize().width.ceil();
        (w.min(70.0), w)
    }
    fn height(&self, _: &View, _: f64) -> f64 {
        self.menu.intrinsicContentSize().height.ceil().max(20.0)
    }
    fn place(&self, _: &View, at: Area) {
        self.menu
            .setFrame(self.menu.frameForAlignmentRect(frame(at)));
    }
}
impl DropDown {
    pub fn new(options: &[&str]) -> Self {
        let menu = NSPopUpButton::new(mtm());
        // Added to the menu itself, since the button drops one of two titles that are the same.
        if let Some(m) = menu.menu() {
            for o in options {
                let i = NSMenuItem::new(mtm());
                i.setTitle(&ns(o));
                m.addItem(&i);
            }
        }
        let ears: Rc<Ears> = Default::default();
        let d = DropDown(View::new(
            Self::KIND,
            Picking {
                menu: menu.clone(),
                ears: ears.clone(),
            },
        ));
        d.ns().addSubview(&menu);
        listen(&d, &menu, &ears);
        d
    }
    /// Its place in the list, or none.
    pub fn selected(&self) -> Option<usize> {
        usize::try_from(self.how::<Picking>().menu.indexOfSelectedItem()).ok()
    }
    pub fn set_selected(&self, at: Option<usize>) {
        self.how::<Picking>()
            .menu
            .selectItemAtIndex(at.map_or(-1, |i| i as isize));
        self.resize();
    }
    pub fn call(&self, words: &str) {
        self.set_name(words);
        self.how::<Picking>()
            .menu
            .setAccessibilityLabel(Some(&ns(words)));
    }
    pub fn connect_selected_notify(&self, act: impl Fn(&Self) + 'static) {
        let own = self.downgrade();
        self.how::<Picking>()
            .ears
            .pressed
            .borrow_mut()
            .push(Rc::new(move || {
                if let Some(own) = own.upgrade() {
                    act(&own);
                }
            }));
    }
}

/// A number with two small arrows beside it.
struct Counting {
    entry: Entry,
    step: Retained<NSStepper>,
}
impl Layout for Counting {
    fn width(&self, _: &View) -> (f64, f64) {
        let w = self.entry.widths();
        (w.0 + 20.0, w.1 + 20.0)
    }
    fn height(&self, _: &View, _: f64) -> f64 {
        26.0
    }
    fn place(&self, _: &View, at: Area) {
        self.entry
            .allocate(area(at.x, at.y + 2.0, at.w - 20.0, 22.0));
        self.step
            .setFrame(frame(area(at.x + at.w - 17.0, at.y - 1.0, 17.0, 28.0)));
    }
}
impl SpinButton {
    pub fn new(least: f64, most: f64, by: f64) -> Self {
        let step = NSStepper::new(mtm());
        step.setMinValue(least);
        step.setMaxValue(most);
        step.setIncrement(by);
        step.setValueWraps(false);
        let entry = Entry::new();
        entry.set_width_chars(5);
        let s = SpinButton(View::new(
            Self::KIND,
            Counting {
                entry: entry.clone(),
                step: step.clone(),
            },
        ));
        s.add(&entry);
        s.ns().addSubview(&step);
        let ears: Rc<Ears> = Default::default();
        listen(&s, &step, &ears);
        let own = s.downgrade();
        ears.pressed.borrow_mut().push(Rc::new(move || {
            if let Some(s) = own.upgrade() {
                let c: &Counting = s.how();
                c.entry.set_text(&(c.step.doubleValue() as i64).to_string());
            }
        }));
        let own = s.downgrade();
        entry.connect_changed(move |e| {
            if let (Some(s), Ok(n)) = (own.upgrade(), e.text().trim().parse::<f64>()) {
                s.how::<Counting>().step.setDoubleValue(n);
            }
        });
        s.set_value(least);
        s
    }
    pub fn value_as_int(&self) -> i32 {
        self.value().round() as i32
    }
    pub fn value(&self) -> f64 {
        self.how::<Counting>().step.doubleValue()
    }
    pub fn set_value(&self, n: f64) {
        self.how::<Counting>()
            .entry
            .set_text(&(n as i64).to_string());
    }
}

struct Turning(Retained<NSProgressIndicator>, Cell<f64>);
impl Layout for Turning {
    fn width(&self, _: &View) -> (f64, f64) {
        (self.1.get(), self.1.get())
    }
    fn height(&self, _: &View, _: f64) -> f64 {
        self.1.get()
    }
    fn place(&self, _: &View, at: Area) {
        self.0.setFrame(frame(at));
    }
}
fn wheel(size: f64) -> Retained<NSProgressIndicator> {
    let w = NSProgressIndicator::new(mtm());
    w.setStyle(NSProgressIndicatorStyle::Spinning);
    w.setControlSize(if size > 20.0 {
        NSControlSize::Regular
    } else {
        NSControlSize::Small
    });
    w.setIndeterminate(true);
    w.setFrame(frame(area(0.0, 0.0, size, size)));
    unsafe { w.startAnimation(None) };
    w
}
impl Spinner {
    pub fn new() -> Self {
        let w = wheel(16.0);
        let s = Spinner(View::new(Self::KIND, Turning(w.clone(), Cell::new(16.0))));
        s.ns().addSubview(&w);
        s.set_valign(Align::Center);
        s.set_halign(Align::Start);
        s
    }
    pub fn start(&self) {}
}

struct Thin(bool);
impl Layout for Thin {
    fn width(&self, _: &View) -> (f64, f64) {
        (1.0, 1.0)
    }
    fn height(&self, _: &View, _: f64) -> f64 {
        1.0
    }
    fn place(&self, _: &View, _: Area) {}
}
impl Separator {
    pub fn new(down: bool) -> Self {
        let s = Separator(View::new(Self::KIND, Thin(down)));
        s.set_draw(|v, w, h| {
            style::Ink(style::Hue::Edge, 1.0).color().setFill();
            let down = v.how::<Thin>().0;
            NSBezierPath::fillRect(frame(if down {
                area(0.0, 0.0, 1.0, h)
            } else {
                area(0.0, 0.0, w, 1.0)
            }));
        });
        s
    }
}
impl Canvas {
    pub fn new(draw: impl Fn(&View, f64, f64) + 'static) -> Self {
        let c = Canvas(View::new(Self::KIND, Leaf));
        c.set_draw(draw);
        c
    }
}

/// Lines of which one is picked, gone through with the arrow keys.
struct Listing {
    line: Line,
    now: RefCell<Option<View>>,
    opened: RefCell<Vec<Rc<dyn Fn(&View)>>>,
}
impl Layout for Listing {
    fn width(&self, v: &View) -> (f64, f64) {
        self.line.width(v)
    }
    fn height(&self, v: &View, width: f64) -> f64 {
        self.line.height(v, width)
    }
    fn place(&self, v: &View, at: Area) {
        self.line.place(v, at);
    }
}
impl Rows {
    pub fn new(gap: i32) -> Self {
        let line = Line {
            down: Cell::new(true),
            gap: Cell::new(gap as f64),
            even: Cell::new(false),
        };
        let r = Rows(View::new(
            Self::KIND,
            Listing {
                line,
                now: Default::default(),
                opened: Default::default(),
            },
        ));
        let own = r.downgrade();
        r.on_key(move |k, m: Mods| {
            let Some(r) = own.upgrade() else { return false };
            if m.command || m.option || m.control {
                return false;
            }
            let all: Vec<View> = r
                .shown_kids()
                .into_iter()
                .filter(|k| k.has_class("line"))
                .collect();
            let at = r
                .selected_row()
                .and_then(|n| all.iter().position(|k| *k == n));
            let to = match (k, at) {
                (Key::Down, None) | (Key::Home, _) => Some(0),
                (Key::Down, Some(i)) => Some(i + 1),
                (Key::Up, Some(i)) => i.checked_sub(1),
                (Key::End, _) => all.len().checked_sub(1),
                (Key::Return | Key::Space, Some(i)) => {
                    all[i].click();
                    return true;
                }
                _ => return false,
            };
            if let Some(row) = to.and_then(|i| all.get(i)) {
                r.open(row);
            }
            true
        });
        r.set_role(unsafe { NSAccessibilityListRole });
        // The line that is picked shows where the keyboard is, as in the system's own lists.
        r.ns().setFocusRingType(NSFocusRingType::None);
        r
    }
    /// A line that can be picked.
    pub fn line(&self, kid: &impl Part) -> View {
        let row = Bin::new();
        row.add_class("line");
        row.set_child(Some(kid.view()));
        let (own, me) = (self.downgrade(), row.view().downgrade());
        row.on_click(move |_, _| {
            if let (Some(r), Some(me)) = (own.upgrade(), me.upgrade()) {
                r.grab_focus();
                r.open(&me);
            }
        });
        self.add(&row);
        row.view().clone()
    }
    fn open(&self, row: &View) {
        self.select_row(Some(row));
        let all = self.how::<Listing>().opened.borrow().clone();
        for act in all {
            act(row);
        }
    }
    pub fn selected_row(&self) -> Option<View> {
        self.how::<Listing>()
            .now
            .borrow()
            .clone()
            .filter(|v| v.parent().is_some())
    }
    /// Shows it as picked without opening it.
    pub fn select_row(&self, row: Option<&View>) {
        let old = self.how::<Listing>().now.replace(row.cloned());
        if let Some(o) = old.filter(|o| Some(o) != row) {
            o.remove_class("now");
        }
        if let Some(r) = row {
            r.add_class("now");
        }
    }
    pub fn on_open(&self, act: impl Fn(&View) + 'static) {
        self.how::<Listing>().opened.borrow_mut().push(Rc::new(act));
    }
}

/// Turned on for a moment, so a change is seen.
pub fn light(v: &impl Part) {
    if !super::kit::motion() {
        return;
    }
    let v = v.view().clone();
    v.add_class("lit");
    after(600, move || v.remove_class("lit"));
}

// ---------------------------------------------------------------- one of a few

struct Parts {
    control: Retained<NSSegmentedControl>,
    ears: Rc<Ears>,
}
impl Layout for Parts {
    fn width(&self, _: &View) -> (f64, f64) {
        let w = self.control.intrinsicContentSize().width;
        (w.min(120.0), w)
    }
    fn height(&self, _: &View, _: f64) -> f64 {
        self.control.intrinsicContentSize().height
    }
    fn place(&self, _: &View, at: Area) {
        self.control.setFrame(frame(at));
    }
}
impl Segments {
    /// Words beside one another, one of them picked.
    pub fn new(words: &[&str]) -> Self {
        let control = NSSegmentedControl::new(mtm());
        control.setTrackingMode(NSSegmentSwitchTracking::SelectOne);
        control.setSegmentCount(words.len() as isize);
        for (i, w) in words.iter().enumerate() {
            control.setLabel_forSegment(&ns(w), i as isize);
        }
        let ears: Rc<Ears> = Default::default();
        let v = View::new(
            Self::KIND,
            Parts {
                control: control.clone(),
                ears: ears.clone(),
            },
        );
        v.ns().addSubview(&control);
        listen(&v, &control, &ears);
        Segments(v)
    }
    pub fn control(&self) -> Retained<NSSegmentedControl> {
        self.how::<Parts>().control.clone()
    }
    pub fn selected(&self) -> usize {
        self.control().selectedSegment().max(0) as usize
    }
    /// Shows it as picked without telling anyone.
    pub fn select(&self, at: usize) {
        self.control().setSelectedSegment(at as isize);
    }
    pub fn on_pick(&self, act: impl Fn(usize) + 'static) {
        let own = self.downgrade();
        self.how::<Parts>()
            .ears
            .pressed
            .borrow_mut()
            .push(Rc::new(move || {
                if let Some(s) = own.upgrade() {
                    act(s.selected());
                }
            }));
    }
}
