//! The few pieces every page is made of, so spacing, tone and behaviour stay the same everywhere.

use crate::tr;
use adw::prelude::*;
use gtk::{Align, Orientation, glib, pango};
use std::cell::{Cell, RefCell};
use std::future::Future;
use std::rc::Rc;
use std::time::Duration;

/// Anything that can stand in a row or a column. None and an empty list add nothing.
pub trait Kid {
    fn put(self, to: &gtk::Box);
}
macro_rules! kids {
    ($($t:ty),* $(,)?) => {$(
        impl Kid for $t {
            fn put(self, to: &gtk::Box) {
                to.append(&self);
            }
        }
        impl Kid for &$t {
            fn put(self, to: &gtk::Box) {
                to.append(self);
            }
        }
    )*};
}
kids!(
    gtk::Widget,
    gtk::Box,
    gtk::Label,
    gtk::Button,
    gtk::Image,
    gtk::Expander,
    gtk::Entry,
    gtk::DropDown,
    gtk::Overlay,
    gtk::ScrolledWindow,
    gtk::CheckButton,
    gtk::ToggleButton,
    gtk::MenuButton,
    gtk::Separator,
    gtk::Grid,
    gtk::TextView,
    gtk::Spinner,
    gtk::Revealer,
    gtk::Switch,
    gtk::SearchEntry,
    gtk::DrawingArea,
    gtk::ListBox,
    gtk::SpinButton,
    gtk::Paned,
    gtk::Stack,
    gtk::Frame,
    gtk::PasswordEntry,
    gtk::ProgressBar,
    adw::Bin,
    adw::ComboRow,
    adw::PreferencesGroup,
    adw::Clamp,
    adw::ToolbarView
);
impl<T: Kid> Kid for Option<T> {
    fn put(self, to: &gtk::Box) {
        if let Some(kid) = self {
            kid.put(to);
        }
    }
}
impl<T: Kid> Kid for Vec<T> {
    fn put(self, to: &gtk::Box) {
        for kid in self {
            kid.put(to);
        }
    }
}

/// `col![8; a, b]`: children under one another.
#[macro_export]
macro_rules! col {
    ($gap:expr $(; $($k:expr),* $(,)?)?) => {{
        let b = gtk::Box::new(gtk::Orientation::Vertical, $gap);
        $($($crate::ui::kit::Kid::put($k, &b);)*)?
        b
    }};
}
/// `row![8; a, b]`: children beside one another.
#[macro_export]
macro_rules! row {
    ($gap:expr $(; $($k:expr),* $(,)?)?) => {{
        let b = gtk::Box::new(gtk::Orientation::Horizontal, $gap);
        $($($crate::ui::kit::Kid::put($k, &b);)*)?
        b
    }};
}
/// `wrap![a, b]`: beside one another, onto the next line when there is no room.
#[macro_export]
macro_rules! wrap {
    ($($k:expr),* $(,)?) => {{
        let b = $crate::ui::layout::flow(8, 8);
        $($crate::ui::kit::Kid::put($k, &b);)*
        b
    }};
}

pub fn go(work: impl Future<Output = ()> + 'static) {
    glib::spawn_future_local(work);
}
/// After GTK has laid out what just changed.
pub fn later(act: impl FnOnce() + 'static) {
    glib::idle_add_local_once(act);
}

/// Runs once, a while after the last time it was asked to.
pub struct Timer {
    wait: Cell<Duration>,
    act: Rc<dyn Fn()>,
    due: Rc<RefCell<Option<glib::SourceId>>>,
}
impl Timer {
    pub fn new(ms: u64, act: impl Fn() + 'static) -> Self {
        Timer {
            wait: Cell::new(Duration::from_millis(ms)),
            act: Rc::new(act),
            due: Default::default(),
        }
    }
    pub fn restart(&self) {
        self.stop();
        let (act, due) = (self.act.clone(), self.due.clone());
        *self.due.borrow_mut() = Some(glib::timeout_add_local_once(self.wait.get(), move || {
            due.borrow_mut().take();
            act();
        }));
    }
    pub fn stop(&self) {
        if let Some(id) = self.due.borrow_mut().take() {
            id.remove();
        }
    }
}
impl Drop for Timer {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Calls `act` every second for as long as the widget exists.
pub fn every_second(widget: &impl IsA<gtk::Widget>, act: impl Fn() + 'static) {
    let widget = widget.upcast_ref::<gtk::Widget>().downgrade();
    glib::timeout_add_seconds_local(1, move || match widget.upgrade() {
        // A row taken out of the window has no root; one not shown yet gets a moment to be placed.
        Some(w) if w.root().is_some() => {
            act();
            glib::ControlFlow::Continue
        }
        _ => glib::ControlFlow::Break,
    });
}

pub fn motion() -> bool {
    match crate::app::motion_choice().as_str() {
        "on" => true,
        "reduced" => false,
        _ => gtk::Settings::default().is_none_or(|s| s.is_gtk_enable_animations()),
    }
}

// ---------------------------------------------------------------- text

pub fn text(words: &str) -> gtk::Label {
    let l = gtk::Label::new(Some(words));
    l.set_wrap(true);
    l.set_wrap_mode(pango::WrapMode::WordChar);
    l.set_natural_wrap_mode(gtk::NaturalWrapMode::None);
    l.set_xalign(0.0);
    l
}
fn classed(words: &str, class: &str) -> gtk::Label {
    let l = text(words);
    for c in class.split(' ').filter(|c| !c.is_empty()) {
        l.add_css_class(c);
    }
    l
}
pub fn hint(words: &str) -> gtk::Label {
    classed(words, "dim-label small")
}
pub fn strong(words: &str) -> gtk::Label {
    classed(words, "heading")
}
pub fn title(words: &str) -> gtk::Label {
    classed(words, "title-4")
}
pub fn tone_class(tone: &str) -> &'static str {
    match tone {
        "accent" => "accent",
        "success" => "success",
        "warn" => "warning",
        "danger" => "error",
        _ => "dim-label",
    }
}
pub fn tone(tone: &str, words: &str) -> gtk::Label {
    classed(words, &format!("{} small", tone_class(tone)))
}
pub fn mono(words: &str) -> gtk::Label {
    let l = classed(words, "monospace small");
    l.set_direction(gtk::TextDirection::Ltr);
    // It runs from left to right, and still stands where the page's lines start.
    if gtk::Widget::default_direction() == gtk::TextDirection::Rtl {
        l.set_xalign(1.0);
    }
    l.set_selectable(true);
    l
}
/// Code as it is written: no wrapping unless asked, always left to right, and it can be copied.
pub fn code(words: &str, wraps: bool) -> gtk::Label {
    let l = mono(words);
    l.set_xalign(0.0);
    l.set_wrap(wraps);
    l
}

pub trait LabelExt {
    fn one_line(self) -> Self;
    fn selectable(self) -> Self;
    fn centered(self) -> Self;
    fn grow(self) -> Self;
}
impl LabelExt for gtk::Label {
    /// On one line, cut with an ellipsis and then said in full on hover.
    fn one_line(self) -> Self {
        self.set_wrap(false);
        self.set_ellipsize(pango::EllipsizeMode::End);
        self.set_has_tooltip(true);
        self.connect_query_tooltip(|l, _, _, _, tip| {
            tip.set_text(Some(&l.text()));
            l.layout().is_ellipsized()
        });
        self
    }
    fn selectable(self) -> Self {
        self.set_selectable(true);
        self
    }
    fn centered(self) -> Self {
        self.set_xalign(0.5);
        self.set_justify(gtk::Justification::Center);
        self
    }
    fn grow(self) -> Self {
        self.set_hexpand(true);
        self
    }
}

pub fn icon(name: &str) -> gtk::Image {
    gtk::Image::from_icon_name(name)
}
pub fn quiet_icon(name: &str, size: i32) -> gtk::Image {
    let i = icon(name);
    i.set_pixel_size(size);
    i.add_css_class("dim-label");
    i
}

pub fn pill(tone: &str, words: &str) -> gtk::Label {
    let l = gtk::Label::new(Some(words));
    l.add_css_class("tag");
    l.add_css_class(match tone {
        "accent" => "tag-accent",
        "success" => "tag-success",
        "warn" => "tag-warn",
        "danger" => "tag-danger",
        _ => "tag-neutral",
    });
    l.set_halign(Align::Start);
    l.set_valign(Align::Center);
    l.set_ellipsize(pango::EllipsizeMode::End);
    l
}
pub fn pill_tip(tone: &str, words: &str, tip: &str) -> gtk::Label {
    let l = pill(tone, words);
    self::tip(&l, tip);
    l
}
/// A state that may be a sentence: two lines at most, the rest on hover.
pub fn status_pill(tone: &str, words: &str) -> gtk::Label {
    let l = pill(tone, words);
    l.set_wrap(true);
    l.set_wrap_mode(pango::WrapMode::WordChar);
    l.set_natural_wrap_mode(gtk::NaturalWrapMode::None);
    l.set_lines(2);
    l.set_xalign(0.0);
    l
}
/// A role, with the picture that stands for its kind of work.
pub fn role(label: &str, tip: &str) -> gtk::Box {
    let b = row![4; quiet_icon(role_icon(label), 12), gtk::Label::new(Some(label))];
    b.add_css_class("tag");
    b.add_css_class("tag-neutral");
    b.set_halign(Align::Start);
    b.set_valign(Align::Center);
    self::tip(&b, tip);
    b
}
pub fn role_icon(label: &str) -> &'static str {
    let low = label.to_lowercase();
    let has = |id: &str| low.contains(&tr!(id).to_lowercase());
    if label.contains("后端") || has("role-word-backend") {
        "network-server-symbolic"
    } else if label.contains("前端")
        || label.contains("设计")
        || low == tr!("role-name-frontend").to_lowercase()
        || low == tr!("role-name-design").to_lowercase()
        || has("role-word-design")
    {
        "applications-graphics-symbolic"
    } else if label.contains("用户") || label == tr!("tasks-you") || has("role-word-user") {
        "avatar-default-symbolic"
    } else {
        "system-users-symbolic"
    }
}

pub fn tip(widget: &impl IsA<gtk::Widget>, words: &str) {
    widget.set_tooltip_text(if words.is_empty() { None } else { Some(words) });
}
/// The name read out for something that shows no words, also said on hover.
pub fn name(widget: &(impl IsA<gtk::Widget> + IsA<gtk::Accessible>), words: &str) {
    widget.update_property(&[gtk::accessible::Property::Label(words)]);
    tip(widget, words);
}

// ---------------------------------------------------------------- buttons

/// What a button shows: an icon, words, or both. An empty icon name shows words alone.
pub fn say(b: &gtk::Button, icon_name: &str, words: &str) {
    if icon_name.is_empty() {
        b.set_label(words);
        return;
    }
    let content = adw::ButtonContent::new();
    content.set_icon_name(icon_name);
    content.set_label(words);
    content.set_can_shrink(true);
    b.set_child(Some(&content));
    b.update_property(&[gtk::accessible::Property::Label(words)]);
}
fn made(style: &str, icon_name: &str, words: &str) -> gtk::Button {
    let b = gtk::Button::new();
    say(&b, icon_name, words);
    if !style.is_empty() {
        b.add_css_class(style);
    }
    b.set_valign(Align::Center);
    b.set_halign(Align::Start);
    b
}
macro_rules! buttons {
    ($($plain:ident $slow:ident $style:expr;)*) => {$(
        pub fn $plain(icon: &str, words: &str, act: impl Fn() + 'static) -> gtk::Button {
            let b = made($style, icon, words);
            b.connect_clicked(move |_| act());
            b
        }
        /// Shows that it is working until the work is done; the work says whether it went well.
        pub fn $slow<F: Future<Output = bool> + 'static>(icon: &str, words: &str, act: impl Fn() -> F + 'static) -> gtk::Button {
            let b = made($style, icon, words);
            b.connect_clicked(move |b| go(working(b.clone(), act())));
            b
        }
    )*};
}
buttons! {
    primary primary_slow "suggested-action";
    secondary secondary_slow "";
    ghost ghost_slow "flat";
}
pub fn icon_button(icon_name: &str, words: &str, act: impl Fn() + 'static) -> gtk::Button {
    let b = gtk::Button::from_icon_name(icon_name);
    b.add_css_class("flat");
    b.set_valign(Align::Center);
    name(&b, words);
    b.connect_clicked(move |_| act());
    b
}
pub fn link(words: &str, act: impl Fn() + 'static) -> gtk::Button {
    let l = text(words);
    let b = gtk::Button::new();
    b.set_child(Some(&l));
    b.add_css_class("flat");
    b.add_css_class("quiet-link");
    b.set_halign(Align::Start);
    b.set_valign(Align::Center);
    b.connect_clicked(move |_| act());
    b
}

pub async fn working(b: gtk::Button, work: impl Future<Output = bool>) {
    if b.has_css_class("working") {
        return;
    }
    b.add_css_class("working");
    let shown = b.child();
    let spinner = Rc::new(Cell::new(false));
    let timer = {
        let (b, spinner) = (b.downgrade(), spinner.clone());
        // Quick work never flickers.
        Timer::new(150, move || {
            let Some(b) = b.upgrade() else { return };
            let words = b.child().map(|c| words_of(&c)).unwrap_or_default();
            let s = gtk::Spinner::new();
            s.start();
            let l = gtk::Label::new(Some(&words));
            l.set_visible(!words.is_empty());
            b.set_child(Some(&row![8; s, l]));
            b.update_state(&[gtk::accessible::State::Busy(true)]);
            spinner.set(true);
        })
    };
    timer.restart();
    let ok = work.await;
    timer.stop();
    b.remove_css_class("working");
    if spinner.get() {
        b.set_child(shown.as_ref());
        b.update_state(&[gtk::accessible::State::Busy(false)]);
    }
    if !ok && motion() {
        b.add_css_class("shake");
        glib::timeout_add_local_once(Duration::from_millis(320), move || {
            b.remove_css_class("shake")
        });
    }
}
fn words_of(w: &gtk::Widget) -> String {
    if let Some(l) = w.downcast_ref::<gtk::Label>() {
        return l.text().into();
    }
    w.downcast_ref::<adw::ButtonContent>()
        .map(|c| c.label().into())
        .unwrap_or_default()
}

/// A button that cannot be used yet, and why, said beside it rather than only on hover.
pub fn blocked(b: gtk::Button, reason: Option<&str>) -> gtk::Widget {
    b.set_sensitive(reason.is_none());
    match reason {
        None => b.upcast(),
        Some(why) => {
            b.update_property(&[gtk::accessible::Property::Description(why)]);
            let why = hint(why);
            why.set_valign(Align::Center);
            why.set_max_width_chars(50);
            row![8; b, why].upcast()
        }
    }
}
/// A question whose answer opens beside it.
pub fn explain(question: &str, answer: &str) -> gtk::Button {
    let answer = answer.to_owned();
    let holder: Rc<RefCell<Option<gtk::Button>>> = Default::default();
    let own = holder.clone();
    let b = link(question, move || {
        let Some(b) = own.borrow().clone() else {
            return;
        };
        popover(&b, &{
            let t = text(&answer).selectable();
            t.set_max_width_chars(44);
            t
        });
    });
    b.connect_destroy({
        let holder = holder.clone();
        move |_| {
            holder.borrow_mut().take();
        }
    });
    *holder.borrow_mut() = Some(b.clone());
    b
}
/// Something shown beside a widget until the person looks elsewhere.
pub fn popover(beside: &impl IsA<gtk::Widget>, content: &impl IsA<gtk::Widget>) -> gtk::Popover {
    let p = gtk::Popover::new();
    p.set_child(Some(content));
    p.set_parent(beside);
    p.connect_closed(|p| {
        let p = p.clone();
        later(move || p.unparent());
    });
    p.popup();
    p
}

// ---------------------------------------------------------------- containers

pub fn card(child: &impl IsA<gtk::Widget>) -> gtk::Box {
    let b = gtk::Box::new(Orientation::Vertical, 0);
    b.add_css_class("card");
    b.add_css_class("padded");
    b.append(child);
    b
}
pub fn inset(child: &impl IsA<gtk::Widget>) -> gtk::Box {
    let b = gtk::Box::new(Orientation::Vertical, 0);
    b.add_css_class("inset");
    b.append(child);
    b
}
/// One thing that fills the row, and one at its end.
pub fn split(main: &impl IsA<gtk::Widget>, side: &impl IsA<gtk::Widget>) -> gtk::Box {
    main.set_hexpand(true);
    side.set_hexpand(false);
    side.set_halign(Align::End);
    let b = gtk::Box::new(Orientation::Horizontal, 12);
    b.append(main);
    b.append(side);
    b
}
pub fn margins(w: &impl IsA<gtk::Widget>, top: i32, side: i32, bottom: i32) {
    w.set_margin_top(top);
    w.set_margin_bottom(bottom);
    w.set_margin_start(side);
    w.set_margin_end(side);
}
pub fn scroll(content: &impl IsA<gtk::Widget>) -> gtk::ScrolledWindow {
    let s = gtk::ScrolledWindow::new();
    s.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    s.set_vexpand(true);
    s.set_child(Some(content));
    // A list or a diff inside gets the height it would like, not the least it can do with.
    if let Some(v) = s.child().and_downcast::<gtk::Viewport>() {
        v.set_vscroll_policy(gtk::ScrollablePolicy::Natural);
    }
    s
}
/// Scrolls sideways for long lines and stays as tall as its content, up to `most`.
pub fn scroll_code(content: &impl IsA<gtk::Widget>, most: i32) -> gtk::ScrolledWindow {
    let s = gtk::ScrolledWindow::new();
    s.set_policy(
        gtk::PolicyType::Automatic,
        if most > 0 {
            gtk::PolicyType::Automatic
        } else {
            gtk::PolicyType::Never
        },
    );
    s.set_propagate_natural_height(true);
    if most > 0 {
        s.set_max_content_height(most);
    }
    s.set_child(Some(content));
    s
}
/// Scrolls so that the widget is in view, once it has its place.
pub fn into_view(widget: &impl IsA<gtk::Widget>) {
    let widget = widget.clone().upcast::<gtk::Widget>();
    glib::timeout_add_local_once(Duration::from_millis(60), move || {
        let Some(s) = widget
            .ancestor(gtk::ScrolledWindow::static_type())
            .and_downcast::<gtk::ScrolledWindow>()
        else {
            return;
        };
        let Some(content) = s.child().and_then(|v| v.first_child()) else {
            return;
        };
        let Some(at) = widget.compute_bounds(&content) else {
            return;
        };
        let a = s.vadjustment();
        let (top, bottom) = (at.y() as f64, (at.y() + at.height()) as f64);
        if top < a.value() || bottom > a.value() + a.page_size() {
            a.set_value((top - 24.0).clamp(0.0, (a.upper() - a.page_size()).max(0.0)));
        }
    });
}
/// Its content is made when it is first opened.
pub fn disclosure(words: &str, content: impl Fn() -> gtk::Widget + 'static) -> gtk::Expander {
    let e = gtk::Expander::new(Some(words));
    e.connect_expanded_notify(move |e| {
        if e.is_expanded() && e.child().is_none() {
            let c = content();
            c.set_margin_top(8);
            e.set_child(Some(&c));
        }
    });
    e
}
/// One empty state everywhere: the page's icon, a title, a sentence, and at most one thing to do.
pub fn empty(
    icon_name: &str,
    words: &str,
    more: &str,
    action: Option<gtk::Widget>,
    compact: bool,
) -> gtk::Box {
    let heading = if compact {
        strong(words)
    } else {
        classed(words, "title-3")
    }
    .centered();
    let body = if compact {
        hint(more)
    } else {
        classed(more, "dim-label")
    }
    .centered();
    if let Some(a) = &action {
        a.set_halign(Align::Center);
        a.set_margin_top(12);
    }
    let b = col![if compact { 4 } else { 12 }; quiet_icon(icon_name, if compact { 24 } else { 64 }), heading, body, action];
    b.set_halign(Align::Center);
    b.set_valign(Align::Center);
    b.set_vexpand(!compact);
    for l in [
        b.first_child().and_then(|c| c.next_sibling()),
        b.first_child()
            .and_then(|c| c.next_sibling()?.next_sibling()),
    ]
    .into_iter()
    .flatten()
    {
        l.downcast_ref::<gtk::Label>()
            .expect("a label")
            .set_max_width_chars(46);
    }
    let m = if compact { 12 } else { 24 };
    margins(&b, m, m, m);
    b
}
pub fn clear(b: &gtk::Box) {
    while let Some(c) = b.first_child() {
        b.remove(&c);
    }
}
pub fn clear_fixed(f: &gtk::Fixed) {
    while let Some(w) = f.first_child() {
        f.remove(&w);
    }
}
pub fn separator() -> gtk::Separator {
    gtk::Separator::new(Orientation::Horizontal)
}
pub fn space() -> gtk::Box {
    let b = gtk::Box::new(Orientation::Horizontal, 0);
    b.set_hexpand(true);
    b
}
/// Something done by clicking a whole row or card.
pub fn on_click(w: &impl IsA<gtk::Widget>, act: impl Fn(gtk::gdk::ModifierType, i32) + 'static) {
    let g = gtk::GestureClick::new();
    g.connect_released(move |g, n, _, _| {
        g.set_state(gtk::EventSequenceState::Claimed);
        act(g.current_event_state(), n);
    });
    w.add_controller(g);
}

/// A panel over the window: a title, content that scrolls, and buttons below it when there are any.
#[derive(Clone)]
pub struct Panel {
    pub dialog: adw::Dialog,
    pub body: gtk::Box,
    pub buttons: gtk::Box,
}
impl Panel {
    pub fn new(title: &str, width: i32) -> Self {
        let body = gtk::Box::new(Orientation::Vertical, 12);
        margins(&body, 4, 18, 18);
        let buttons = super::layout::flow(8, 8);
        margins(&buttons, 8, 12, 8);
        buttons.set_halign(Align::End);
        buttons.set_visible(false);
        let s = scroll(&body);
        s.set_propagate_natural_height(true);
        let view = adw::ToolbarView::new();
        view.add_top_bar(&adw::HeaderBar::new());
        view.set_content(Some(&s));
        view.add_bottom_bar(&buttons);
        let dialog = adw::Dialog::new();
        dialog.set_title(title);
        dialog.set_content_width(width);
        dialog.set_child(Some(&view));
        Panel {
            dialog,
            body,
            buttons,
        }
    }
    pub fn button(&self, b: &impl IsA<gtk::Widget>) {
        self.buttons.append(b);
        self.buttons.set_visible(true);
    }
    pub fn close(&self) {
        self.dialog.force_close();
    }
}

// ---------------------------------------------------------------- input

/// A choice from a short list; `act` is told the value picked.
pub fn choice(
    options: &[(String, String)],
    current: &str,
    act: impl Fn(String) + 'static,
) -> gtk::DropDown {
    let words: Vec<&str> = options.iter().map(|o| o.1.as_str()).collect();
    let d = gtk::DropDown::from_strings(&words);
    d.set_selected(
        options
            .iter()
            .position(|o| o.0 == current)
            .map_or(gtk::INVALID_LIST_POSITION, |i| i as u32),
    );
    d.set_valign(Align::Center);
    let values: Vec<String> = options.iter().map(|o| o.0.clone()).collect();
    d.connect_selected_notify(move |d| {
        if let Some(v) = values.get(d.selected() as usize) {
            act(v.clone());
        }
    });
    d
}
pub fn entry(value: &str, placeholder: &str) -> gtk::Entry {
    let e = gtk::Entry::new();
    e.set_text(value);
    e.set_placeholder_text(Some(placeholder));
    e.set_hexpand(true);
    e
}
/// A labelled field.
pub fn field(label: &str, input: &(impl IsA<gtk::Widget> + IsA<gtk::Accessible>)) -> gtk::Box {
    let l = hint(label);
    l.set_mnemonic_widget(Some(input));
    input.update_property(&[gtk::accessible::Property::Label(label)]);
    let b = col![4; l];
    b.append(input);
    b
}

/// Several lines of the person's own words.
#[derive(Clone)]
pub struct Area {
    pub root: gtk::Overlay,
    pub view: gtk::TextView,
    ghost: gtk::Label,
}
impl Area {
    pub fn new(value: &str, placeholder: &str, least: i32, most: i32) -> Self {
        let view = gtk::TextView::new();
        view.set_wrap_mode(gtk::WrapMode::WordChar);
        view.set_accepts_tab(false);
        for set in [
            gtk::TextView::set_top_margin,
            gtk::TextView::set_bottom_margin,
            gtk::TextView::set_left_margin,
            gtk::TextView::set_right_margin,
        ] {
            set(&view, 8);
        }
        view.buffer().set_text(value);
        view.buffer().set_enable_undo(true);
        let s = gtk::ScrolledWindow::new();
        s.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
        s.set_min_content_height(least);
        s.set_max_content_height(most.max(least));
        s.set_propagate_natural_height(true);
        s.set_child(Some(&view));
        s.add_css_class("area");
        let ghost = hint(placeholder);
        ghost.remove_css_class("small");
        ghost.set_can_target(false);
        ghost.set_valign(Align::Start);
        margins(&ghost, 8, 9, 8);
        ghost.set_visible(value.is_empty());
        let shown = ghost.downgrade();
        view.buffer().connect_changed(move |b| {
            if let Some(g) = shown.upgrade() {
                g.set_visible(b.char_count() == 0);
            }
        });
        let root = gtk::Overlay::new();
        root.set_child(Some(&s));
        root.add_overlay(&ghost);
        root.set_measure_overlay(&ghost, false);
        view.update_property(&[gtk::accessible::Property::Placeholder(placeholder)]);
        Area { root, view, ghost }
    }
    pub fn set_placeholder(&self, words: &str) {
        if self.ghost.text() != words {
            self.ghost.set_text(words);
            self.view
                .update_property(&[gtk::accessible::Property::Placeholder(words)]);
        }
    }
    pub fn text(&self) -> String {
        let b = self.view.buffer();
        b.text(&b.start_iter(), &b.end_iter(), false).into()
    }
    pub fn set_text(&self, words: &str) {
        if self.text() != words {
            self.view.buffer().set_text(words);
        }
    }
    pub fn on_change(&self, act: impl Fn(String) + 'static) {
        self.view
            .buffer()
            .connect_changed(move |b| act(b.text(&b.start_iter(), &b.end_iter(), false).into()));
    }
}
/// A labelled field of several lines.
pub fn area_field(label: &str, input: &Area) -> gtk::Box {
    let l = hint(label);
    l.set_mnemonic_widget(Some(&input.view));
    input
        .view
        .update_property(&[gtk::accessible::Property::Label(label)]);
    col![4; l, input]
}
impl Kid for &Area {
    fn put(self, to: &gtk::Box) {
        to.append(&self.root);
    }
}

// ---------------------------------------------------------------- questions

/// A question with fields of its own whose answers can be used only when the fields allow it.
#[derive(Clone)]
pub struct Question(pub adw::AlertDialog);
impl Question {
    pub fn new(title: &str, text: &str, fields: &impl IsA<gtk::Widget>) -> Self {
        let d = adw::AlertDialog::new(Some(title), Some(text));
        d.set_extra_child(Some(fields));
        d.add_response("no", &tr!("group-cancel"));
        d.set_close_response("no");
        d.set_default_response(Some("no"));
        Question(d)
    }
    pub fn answer(self, id: &str, words: &str, main: bool) -> Self {
        self.0.add_response(id, words);
        if main {
            self.0
                .set_response_appearance(id, adw::ResponseAppearance::Suggested);
        }
        self
    }
    pub fn enable(&self, id: &str, on: bool) {
        self.0.set_response_enabled(id, on);
    }
    /// The answer picked, or "no".
    pub async fn ask(&self) -> gtk::glib::GString {
        // What has to be written is where the keyboard goes, not a button.
        if let Some(field) = self.0.extra_child().and_then(|c| first_field(&c)) {
            self.0.set_focus(Some(&field));
        }
        self.0
            .clone()
            .choose_future(Some(&crate::app::app().window))
            .await
    }
}

fn first_field(w: &gtk::Widget) -> Option<gtk::Widget> {
    if w.is::<gtk::Text>() || w.is::<gtk::TextView>() {
        return Some(w.clone());
    }
    let mut kid = w.first_child();
    while let Some(k) = kid {
        if let Some(f) = first_field(&k) {
            return Some(f);
        }
        kid = k.next_sibling();
    }
    None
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
/// A menu at a place in a widget. GTK's own menus draw no icons and no hints, so this one is a list of flat buttons.
pub fn menu(
    on: &impl IsA<gtk::Widget>,
    at: Option<(f64, f64)>,
    entries: Vec<Entry>,
) -> gtk::Popover {
    let p = gtk::Popover::new();
    p.add_css_class("menu");
    p.set_has_arrow(false);
    p.set_child(Some(&{
        let list = menu_list(entries, &p);
        let s = scroll(&list);
        s.set_propagate_natural_height(true);
        s.set_propagate_natural_width(true);
        s.set_max_content_height(560);
        s
    }));
    p.set_parent(on);
    if let Some((x, y)) = at {
        p.set_pointing_to(Some(&gtk::gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
        p.set_halign(Align::Start);
    }
    p.connect_closed(|p| {
        let p = p.clone();
        later(move || p.unparent());
    });
    p.popup();
    p
}
pub fn menu_list(entries: Vec<Entry>, close: &gtk::Popover) -> gtk::Box {
    let b = gtk::Box::new(Orientation::Vertical, 0);
    let mut last: Option<gtk::Box> = None;
    for e in entries {
        match e {
            Entry::Item {
                icon: i,
                text: words,
                tip: more,
                on,
                act,
            } => {
                let l = gtk::Label::new(Some(&words));
                l.set_xalign(0.0);
                l.set_hexpand(true);
                l.set_ellipsize(pango::EllipsizeMode::End);
                l.set_max_width_chars(48);
                let pic = icon(if i.is_empty() {
                    "object-select-symbolic"
                } else {
                    i
                });
                pic.set_opacity(if i.is_empty() { 0.0 } else { 1.0 });
                let line = row![8; pic, l];
                let button = gtk::Button::new();
                button.set_child(Some(&line));
                button.add_css_class("flat");
                button.add_css_class("menu-item");
                button.set_accessible_role(gtk::AccessibleRole::MenuItem);
                tip(&button, &more);
                button.set_sensitive(on);
                let close = close.downgrade();
                button.connect_clicked(move |_| {
                    if let Some(p) = close.upgrade() {
                        p.popdown();
                    }
                    let act = act.clone();
                    later(move || act());
                });
                b.append(&button);
                last = Some(line);
            }
            Entry::Keys(keys) => {
                if let Some(line) = &last {
                    line.append(&hint(keys));
                }
            }
            Entry::Line => b.append(&separator()),
            Entry::More { text: words, items } => {
                let e = gtk::Expander::new(Some(&words));
                e.add_css_class("menu-more");
                e.set_child(Some(&menu_list(items, close)));
                b.append(&e);
            }
        }
    }
    b
}
// ---------------------------------------------------------------- names

pub fn since(started: i64) -> String {
    crate::tr::span((crate::tr::now_ms() - started) / 1000)
}
pub fn provider(id: &str) -> String {
    match id {
        "codex" => "Codex".into(),
        "claude" => "Claude".into(),
        "gemini" => "Gemini".into(),
        "manual" => tr!("kit-by-hand"),
        other => other.into(),
    }
}
pub fn effort_name(effort: &str) -> String {
    match effort {
        "" => tr!("tasks-default-effort"),
        "minimal" | "low" | "medium" | "high" | "xhigh" | "max" => tr!(format!("effort-{effort}")),
        other => other.into(),
    }
}
pub fn agent_model(id: &str, model: &str) -> String {
    match id {
        "" => String::new(),
        "manual" | "human" | "user" => tr!("tasks-you"),
        _ if model.trim().is_empty() => provider(id),
        _ => format!("{} {}", provider(id), model.trim()),
    }
}
/// Who does a stage and who checks it, in one line.
pub fn duty(doer: &str, reviewer_job: &str, checker: &str) -> String {
    let data = crate::tr::data;
    let you = tr!("tasks-you");
    let mut parts = Vec::new();
    if !doer.is_empty() {
        parts.push(if doer == you {
            tr!("kit-you-implement")
        } else {
            tr!("kit-implements", who = data(doer))
        });
    }
    if !checker.is_empty() {
        parts.push(if checker == you {
            tr!("kit-you-review")
        } else if !reviewer_job.is_empty() && reviewer_job != you {
            tr!(
                "kit-job-reviews",
                job = data(reviewer_job),
                checker = data(checker)
            )
        } else {
            tr!("kit-reviews", who = data(checker))
        });
    }
    parts.join(&tr!("kit-duty-sep"))
}
/// The icons the background service names in a task's log.
pub fn glyph(name: &str) -> &'static str {
    match name {
        "command" => "utilities-terminal-symbolic",
        "edit" => "document-edit-symbolic",
        "gear" => "emblem-system-symbolic",
        "search" => "system-search-symbolic",
        "pulse" => "power-profile-performance-symbolic",
        "blocked" => "action-unavailable-symbolic",
        "shield" => "security-high-symbolic",
        "test" => "checkbox-checked-symbolic",
        "play" => "media-playback-start-symbolic",
        "diff" => "text-x-generic-symbolic",
        "delivery" => "package-x-generic-symbolic",
        "check" => "object-select-symbolic",
        "return" => "edit-undo-symbolic",
        "alert" => "dialog-warning-symbolic",
        "stop" => "media-playback-stop-symbolic",
        "handoff" => "mail-forward-symbolic",
        "link" => "insert-link-symbolic",
        "info" => "dialog-information-symbolic",
        "chat" => "chat-message-new-symbolic",
        "history" => "document-open-recent-symbolic",
        "user" => "avatar-default-symbolic",
        _ => "media-record-symbolic",
    }
}

/// The top of a page, in line with its cards: how much there is and what can be done with all of it. The window's own title
/// already says which page it is.
pub fn page_head(
    width: i32,
    left: &impl IsA<gtk::Widget>,
    side: Option<gtk::Widget>,
) -> gtk::Widget {
    left.set_hexpand(true);
    left.set_valign(Align::Center);
    let head = row![12; left.upcast_ref::<gtk::Widget>(), side];
    margins(&head, 12, 24, 4);
    clamped(&head, width).upcast()
}
fn clamped(content: &impl IsA<gtk::Widget>, width: i32) -> adw::Clamp {
    let clamp = adw::Clamp::new();
    clamp.set_maximum_size(width + 48);
    clamp.set_tightening_threshold(width);
    clamp.set_child(Some(content));
    clamp
}
/// Cards in one column of a readable width, in the middle of the page.
pub fn page_body(content: &impl IsA<gtk::Widget>, width: i32) -> gtk::ScrolledWindow {
    margins(content, 8, 24, 24);
    let s = scroll(&clamped(content, width));
    s.set_vexpand(true);
    s
}
/// A page whose side panel stands beside the rest, or below it when the page is narrower than `least`.
pub fn beside(
    all: &impl IsA<gtk::Widget>,
    both: &gtk::Box,
    side: &impl IsA<gtk::Widget>,
    panel: i32,
    width: i32,
    least: f64,
) -> adw::BreakpointBin {
    let held = adw::Clamp::new();
    held.set_maximum_size(panel);
    held.set_tightening_threshold(panel);
    held.set_child(Some(side));
    held.set_valign(Align::Start);
    held.set_hexpand(false);
    side.set_size_request(panel, -1);
    both.append(&held);
    let bin = adw::BreakpointBin::new();
    bin.set_size_request(320, 200);
    bin.set_child(Some(&page_body(all, width)));
    let narrow = adw::Breakpoint::new(adw::BreakpointCondition::new_length(
        adw::BreakpointConditionLengthType::MaxWidth,
        least,
        adw::LengthUnit::Px,
    ));
    narrow.add_setter(both, "orientation", Some(&Orientation::Vertical.to_value()));
    narrow.add_setter(&held, "maximum-size", Some(&4000i32.to_value()));
    bin.add_breakpoint(narrow);
    bin
}
