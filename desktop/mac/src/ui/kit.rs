//! The few pieces every page is made of, so spacing, tone and behaviour stay the same everywhere.

use super::run::every;
pub use super::run::{Timer, after, go, later};
pub use super::sheet::{
    CHECK, Entry, Panel, Popover, Question, dialog_open, focus_first, item, menu,
};
use super::view::{Align, Mods, Part, View};
use super::widgets::*;
use crate::tr;
use objc2_app_kit::NSWorkspace;
use std::any::Any;
use std::cell::RefCell;
use std::future::Future;
use std::rc::Rc;

/// Anything that can stand in a row or a column. None and an empty list add nothing.
pub trait Kid {
    fn put(self, to: &impl Holds);
}
impl Kid for View {
    fn put(self, to: &impl Holds) {
        to.append(&self);
    }
}
impl<T: Part> Kid for &T {
    fn put(self, to: &impl Holds) {
        to.append(self);
    }
}
impl Kid for &Area {
    fn put(self, to: &impl Holds) {
        to.append(&self.root);
    }
}
impl<T: Kid> Kid for Option<T> {
    fn put(self, to: &impl Holds) {
        if let Some(kid) = self {
            kid.put(to);
        }
    }
}
impl<T: Kid> Kid for Vec<T> {
    fn put(self, to: &impl Holds) {
        for kid in self {
            kid.put(to);
        }
    }
}

/// `col![8; a, b]`: children under one another.
#[macro_export]
macro_rules! col {
    ($gap:expr $(; $($k:expr),* $(,)?)?) => {{
        let b = $crate::ui::widgets::Stack::down($gap);
        $($($crate::ui::kit::Kid::put($k, &b);)*)?
        b
    }};
}
/// `row![8; a, b]`: children beside one another.
#[macro_export]
macro_rules! row {
    ($gap:expr $(; $($k:expr),* $(,)?)?) => {{
        let b = $crate::ui::widgets::Stack::across($gap);
        $($($crate::ui::kit::Kid::put($k, &b);)*)?
        b
    }};
}
/// `wrap![a, b]`: beside one another, onto the next line when there is no room.
#[macro_export]
macro_rules! wrap {
    ($($k:expr),* $(,)?) => {{
        let b = $crate::ui::widgets::Flow::new(8, 8);
        $($crate::ui::kit::Kid::put($k, &b);)*
        b
    }};
}

/// Keeps what a part is filled by for as long as the part is on show. Being moved within the window is not being gone.
pub fn hold(part: &impl Part, what: impl Any) {
    let kept: Rc<RefCell<Option<Box<dyn Any>>>> = Rc::new(RefCell::new(Some(Box::new(what))));
    let own = part.view().downgrade();
    part.view().on_gone(move || {
        let (own, kept) = (own.clone(), kept.clone());
        later(move || {
            if own.upgrade().is_none_or(|v| !v.in_window()) {
                kept.borrow_mut().take();
            }
        });
    });
}

/// Calls `act` every second for as long as the part is in a window.
pub fn every_second(part: &impl Part, act: impl Fn() + 'static) {
    let own = part.view().downgrade();
    every(1000, move || match own.upgrade() {
        Some(v) if v.in_window() => {
            act();
            true
        }
        _ => false,
    });
}

pub fn motion() -> bool {
    match crate::app::motion_choice().as_str() {
        "on" => true,
        "reduced" => false,
        _ => !NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion(),
    }
}

// ---------------------------------------------------------------- text

pub fn text(words: &str) -> Label {
    let l = Label::new(words);
    l.set_wrap(true);
    l
}
fn classed(words: &str, class: &str) -> Label {
    let l = text(words);
    for c in class.split(' ').filter(|c| !c.is_empty()) {
        l.add_class(c);
    }
    l
}
pub fn hint(words: &str) -> Label {
    classed(words, "dim-label small")
}
pub fn strong(words: &str) -> Label {
    classed(words, "heading")
}
pub fn title(words: &str) -> Label {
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
pub fn tone(tone: &str, words: &str) -> Label {
    classed(words, &format!("{} small", tone_class(tone)))
}
pub fn mono(words: &str) -> Label {
    let l = classed(words, "monospace small");
    l.left_to_right();
    l.at_line_start(true);
    l.set_selectable(true);
    l
}
/// Code as it is written: no wrapping unless asked, always left to right, and it can be copied.
pub fn code(words: &str, wraps: bool) -> Label {
    let l = mono(words);
    l.at_line_start(false);
    l.set_wrap(wraps);
    l
}

pub trait LabelExt {
    fn one_line(self) -> Self;
    fn selectable(self) -> Self;
    fn centered(self) -> Self;
    fn grow(self) -> Self;
}
impl LabelExt for Label {
    /// On one line, cut with an ellipsis and then said in full on hover.
    fn one_line(self) -> Self {
        self.set_wrap(false);
        self.set_cut(true);
        self.say_when_cut();
        self
    }
    fn selectable(self) -> Self {
        self.set_selectable(true);
        self
    }
    fn centered(self) -> Self {
        self.set_centered(true);
        self
    }
    fn grow(self) -> Self {
        self.set_hexpand(true);
        self
    }
}

pub fn icon(name: &str) -> Image {
    Image::new(name)
}
pub fn quiet_icon(name: &str, size: i32) -> Image {
    let i = icon(name);
    i.set_pixel_size(size);
    i.add_class("dim-label");
    i
}

pub fn pill(tone: &str, words: &str) -> Label {
    let l = Label::new(words);
    l.add_class("tag");
    l.add_class(match tone {
        "accent" => "tag-accent",
        "success" => "tag-success",
        "warn" => "tag-warn",
        "danger" => "tag-danger",
        _ => "tag-neutral",
    });
    l.set_halign(Align::Start);
    l.set_valign(Align::Center);
    l.set_cut(true);
    l
}
pub fn pill_tip(tone: &str, words: &str, tip: &str) -> Label {
    let l = pill(tone, words);
    self::tip(&l, tip);
    l
}
/// A state that may be a sentence: two lines at most, the rest on hover.
pub fn status_pill(tone: &str, words: &str) -> Label {
    let l = pill(tone, words);
    l.set_wrap(true);
    l.set_lines(2);
    l
}
/// A role, with the picture that stands for its kind of work.
pub fn role(label: &str, tip: &str) -> Stack {
    let b = row![4; quiet_icon(role_icon(label), 12), Label::new(label)];
    b.add_class("tag");
    b.add_class("tag-neutral");
    b.set_halign(Align::Start);
    b.set_valign(Align::Center);
    self::tip(&b, tip);
    b
}
pub fn role_icon(label: &str) -> &'static str {
    let low = label.to_lowercase();
    let has = |id: &str| low.contains(&tr!(id).to_lowercase());
    if label.contains("后端") || has("role-word-backend") {
        "server.rack"
    } else if label.contains("前端")
        || label.contains("设计")
        || low == tr!("role-name-frontend").to_lowercase()
        || low == tr!("role-name-design").to_lowercase()
        || has("role-word-design")
    {
        "paintbrush"
    } else if label.contains("用户") || label == tr!("tasks-you") || has("role-word-user") {
        "person.crop.circle"
    } else {
        "person.2"
    }
}

pub fn tip(part: &impl Part, words: &str) {
    part.view()
        .set_tooltip_text(if words.is_empty() { None } else { Some(words) });
}

/// The name read out for something that shows no words, also said on hover.
pub fn name(part: &impl Part, words: &str) {
    called(part.view(), words);
    tip(part, words);
}
/// Scrolls up and down when its content is taller than `most`.
pub fn scroll_down(content: &impl Part, most: i32) -> Scroller {
    let s = Scroller::new(false, true);
    s.set_natural(true);
    s.set_max_content_height(most);
    s.set_child(content);
    s
}

// ---------------------------------------------------------------- buttons

/// What a button shows: a picture, words, or both.
pub fn say(b: &Button, icon: &str, words: &str) {
    b.say(icon, words);
}
fn made(style: &str, icon: &str, words: &str) -> Button {
    let b = Button::new();
    if !style.is_empty() {
        b.add_class(style);
    }
    b.say(icon, words);
    b.set_valign(Align::Center);
    b.set_halign(Align::Start);
    b
}
macro_rules! buttons {
    ($($plain:ident $slow:ident $style:expr;)*) => {$(
        pub fn $plain(icon: &str, words: &str, act: impl Fn() + 'static) -> Button {
            let b = made($style, icon, words);
            b.connect_clicked(move |_| act());
            b
        }
        /// Shows that it is working until the work is done; the work says whether it went well.
        pub fn $slow<F: Future<Output = bool> + 'static>(icon: &str, words: &str, act: impl Fn() -> F + 'static) -> Button {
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
pub fn icon_button(icon: &str, words: &str, act: impl Fn() + 'static) -> Button {
    let b = made("flat", icon, "");
    b.call(words);
    b.connect_clicked(move |_| act());
    b
}
/// Words that lead somewhere.
pub fn link(words: &str, act: impl Fn() + 'static) -> Button {
    let b = Button::new();
    b.add_class("flat");
    b.add_class("quiet-link");
    b.set_child(Some(&text(words)));
    b.set_name(words);
    b.set_halign(Align::Start);
    b.set_valign(Align::Center);
    b.connect_clicked(move |_| act());
    b
}

/// Turns the button's wheel until the work is done, and shakes it when the work went wrong.
pub async fn working(b: Button, work: impl Future<Output = bool>) {
    if b.has_class("working") {
        return;
    }
    b.add_class("working");
    let own = b.downgrade();
    // Quick work never flickers.
    let timer = Timer::new(150, move || {
        if let Some(b) = own.upgrade() {
            b.set_busy(true);
        }
    });
    timer.restart();
    let ok = work.await;
    timer.stop();
    b.remove_class("working");
    b.set_busy(false);
    if !ok && motion() {
        shake(b.view(), 0);
    }
}
fn shake(v: &View, n: usize) {
    const BY: [f64; 5] = [-4.0, 8.0, -8.0, 8.0, -4.0];
    let Some(by) = BY.get(n) else { return };
    let mut at = v.ns().frame();
    at.origin.x += by;
    v.ns().setFrame(at);
    let own = v.downgrade();
    after(50, move || {
        if let Some(v) = own.upgrade() {
            shake(&v, n + 1);
        }
    });
}

/// A button that cannot be used yet, and why, said beside it rather than only on hover.
pub fn blocked(b: Button, reason: Option<&str>) -> View {
    b.set_sensitive(reason.is_none());
    match reason {
        None => b.upcast(),
        Some(why) => {
            b.set_help(why);
            let why = hint(why);
            why.set_valign(Align::Center);
            why.set_max_width_chars(50);
            row![8; b, why].upcast()
        }
    }
}
/// A question whose answer opens beside it.
pub fn explain(question: &str, answer: &str) -> Button {
    let answer = answer.to_owned();
    let own: Rc<RefCell<super::view::WeakView<Button>>> = Default::default();
    let me = own.clone();
    let b = link(question, move || {
        if let Some(b) = me.borrow().upgrade() {
            let t = text(&answer).selectable();
            t.set_max_width_chars(44);
            popover(&b, &t);
        }
    });
    *own.borrow_mut() = b.downgrade();
    b
}
/// Something shown beside a part until the person looks elsewhere.
pub fn popover(beside: &impl Part, content: &impl Part) -> Popover {
    let p = Popover::new();
    p.set_child(content);
    p.popup(beside);
    p
}

// ---------------------------------------------------------------- containers

pub fn card(child: &impl Part) -> Stack {
    let b = col![0; child];
    b.add_class("card");
    b.add_class("padded");
    b
}
pub fn inset(child: &impl Part) -> Stack {
    let b = col![0; child];
    b.add_class("inset");
    b
}
/// One thing that fills the row, and one at its end.
pub fn split(main: &impl Part, side: &impl Part) -> Stack {
    main.view().set_hexpand(true);
    side.view().set_hexpand(false);
    side.view().set_halign(Align::End);
    row![12; main, side]
}
pub fn margins(w: &impl Part, top: i32, side: i32, bottom: i32) {
    let w = w.view();
    w.set_margin_top(top);
    w.set_margin_bottom(bottom);
    w.set_margin_start(side);
    w.set_margin_end(side);
}
pub fn scroll(content: &impl Part) -> Scroller {
    let s = Scroller::new(false, true);
    s.set_vexpand(true);
    s.set_child(content);
    s
}
/// Scrolls sideways for long lines and stays as tall as its content, up to `most`.
pub fn scroll_code(content: &impl Part, most: i32) -> Scroller {
    let s = Scroller::new(true, most > 0);
    s.set_natural(true);
    s.set_max_content_height(most);
    s.set_child(content);
    s
}
/// Scrolls so that the part is in view, once it has its place.
pub fn into_view(part: &impl Part) {
    let v = part.view().clone();
    after(60, move || {
        let (Some(s), true) = (v.around_me::<Scroller>(), v.in_window()) else {
            return;
        };
        let Some(content) = s.child() else { return };
        let (at, (top, page, _)) = (v.place_in(&content), s.at());
        if at.y < top || at.y + at.h > top + page {
            s.go_to(at.y - 24.0);
        }
    });
}
/// Its content is made when it is first opened.
pub fn disclosure(words: &str, content: impl Fn() -> View + 'static) -> Expander {
    let e = Expander::new(words);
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
pub fn empty(icon: &str, words: &str, more: &str, action: Option<View>, compact: bool) -> Stack {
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
    for l in [&heading, &body] {
        l.set_max_width_chars(46);
        l.set_halign(Align::Center);
    }
    body.set_visible(!more.is_empty());
    let picture = quiet_icon(icon, if compact { 24 } else { 52 });
    picture.set_halign(Align::Center);
    let b = col![if compact { 4 } else { 10 }; picture, heading, body, action];
    b.set_halign(Align::Center);
    b.set_valign(Align::Center);
    b.set_vexpand(!compact);
    let m = if compact { 12 } else { 24 };
    margins(&b, m, m, m);
    b
}
pub fn clear(b: &impl Part) {
    b.view().clear_kids();
}
pub fn separator() -> Separator {
    Separator::new(false)
}
pub fn space() -> Stack {
    let b = Stack::across(0);
    b.set_hexpand(true);
    b
}
/// Something done by clicking a whole row or card.
pub fn on_click(w: &impl Part, act: impl Fn(Mods, i32) + 'static) {
    w.view().on_click(act);
}

// ---------------------------------------------------------------- input

/// A choice from a short list; `act` is told the value picked.
pub fn choice(
    options: &[(String, String)],
    current: &str,
    act: impl Fn(String) + 'static,
) -> DropDown {
    let words: Vec<&str> = options.iter().map(|o| o.1.as_str()).collect();
    let d = DropDown::new(&words);
    d.set_selected(options.iter().position(|o| o.0 == current));
    d.set_valign(Align::Center);
    d.set_halign(Align::Start);
    let values: Vec<String> = options.iter().map(|o| o.0.clone()).collect();
    d.connect_selected_notify(move |d| {
        if let Some(v) = d.selected().and_then(|i| values.get(i)) {
            act(v.clone());
        }
    });
    d
}
pub fn entry(value: &str, placeholder: &str) -> super::widgets::Entry {
    let e = super::widgets::Entry::new();
    e.set_text(value);
    e.set_placeholder_text(Some(placeholder));
    e
}
/// A labelled field.
pub fn field(label: &str, input: &impl Part) -> Stack {
    called(input.view(), label);
    col![4; hint(label), input]
}
/// The name read out for a control, said to the control itself.
pub fn called(v: &View, words: &str) {
    if let Some(e) = v.downcast_ref::<super::widgets::Entry>() {
        e.call(words);
    } else if let Some(d) = v.downcast_ref::<DropDown>() {
        d.call(words);
    } else if let Some(t) = v.downcast_ref::<TextView>() {
        t.call(words);
    } else if let Some(b) = v.downcast_ref::<Button>() {
        b.call(words);
    } else {
        v.set_name(words);
    }
}

/// Several lines of the person's own words.
#[derive(Clone)]
pub struct Area {
    pub root: Stack,
    pub view: TextView,
}
impl Area {
    pub fn new(value: &str, placeholder: &str, least: i32, most: i32) -> Self {
        let view = TextView::new(least, most);
        view.set_text(value);
        view.set_placeholder(placeholder);
        let root = col![0; &view];
        root.add_class("area");
        Area { root, view }
    }
    pub fn set_placeholder(&self, words: &str) {
        self.view.set_placeholder(words);
    }
    pub fn text(&self) -> String {
        self.view.text()
    }
    pub fn set_text(&self, words: &str) {
        self.view.set_text(words);
    }
    pub fn on_change(&self, act: impl Fn(String) + 'static) {
        self.view.on_change(act);
    }
}
/// A labelled field of several lines.
pub fn area_field(label: &str, input: &Area) -> Stack {
    input.view.call(label);
    col![4; hint(label), &input.root]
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
        "command" => "terminal",
        "edit" => "pencil",
        "gear" => "gearshape",
        "search" => "magnifyingglass",
        "pulse" => "bolt",
        "blocked" => "nosign",
        "shield" => "checkmark.shield",
        "test" => "checklist",
        "play" => "play.fill",
        "diff" => "doc.text",
        "delivery" => "shippingbox",
        "check" => "checkmark",
        "return" => "arrow.uturn.backward",
        "alert" => "exclamationmark.triangle",
        "stop" => "stop.fill",
        "handoff" => "arrowshape.turn.up.right",
        "link" => "link",
        "info" => "info.circle",
        "chat" => "bubble.left",
        "history" => "clock.arrow.circlepath",
        "user" => "person.crop.circle",
        _ => "circle.fill",
    }
}

/// The top of a page, in line with its cards: how much there is and what can be done with all of it. The window's own title
/// already says which page it is.
pub fn page_head(width: i32, left: &impl Part, side: Option<View>) -> View {
    left.view().set_hexpand(true);
    left.view().set_valign(Align::Center);
    let head = row![12; left, side];
    margins(&head, 12, 20, 4);
    Clamp::new(&head, width + 40).upcast()
}
/// Cards in one column of a readable width, in the middle of the page.
pub fn page_body(content: &impl Part, width: i32) -> Scroller {
    margins(content, 8, 20, 20);
    scroll(&Clamp::new(content, width + 40))
}
/// A page whose side panel stands beside the rest, or below it when the page is narrower than `least`.
pub fn beside(
    main: &impl Part,
    side: &impl Part,
    panel: i32,
    width: i32,
    gap: i32,
    least: f64,
) -> Scroller {
    page_body(&Beside::new(main, side, panel, gap, least), width)
}
