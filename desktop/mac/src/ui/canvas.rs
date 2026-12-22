//! Draws with AppKit what the shared code asks for.

use super::run::every;
use super::style::{self, solid};
use super::view::{area, frame, rounded};
use super::widgets::{Canvas, ns, symbol};
use crate::paint::{Color, Font, Icon, Painter, Pt, Rect};
use objc2::rc::Retained;
use objc2_app_kit::*;
use objc2_foundation::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Instant;

/// How words come out at a size, kept between pictures: a map repeats the same few hundred.
#[derive(Default)]
pub struct Words {
    widths: RefCell<HashMap<(String, i32, i32), f64>>,
    pictures: RefCell<HashMap<(&'static str, i32, u32), Retained<NSImage>>>,
}
impl Words {
    pub fn clear(&self) {
        self.widths.borrow_mut().clear();
        self.pictures.borrow_mut().clear();
    }
}
pub struct Brush<'a> {
    pub words: &'a Words,
}

fn at(r: Rect) -> NSRect {
    frame(area(r.x, r.y, r.w, r.h))
}
fn point(p: Pt) -> NSPoint {
    NSPoint::new(p.x, p.y)
}
pub fn icon_name(icon: Icon) -> &'static str {
    match icon {
        Icon::Reading => "eye",
        Icon::Modified => "pencil",
        Icon::Pending => "ellipsis",
        Icon::Returned => "arrow.uturn.backward",
        Icon::Failed => "xmark",
        Icon::Undetermined => "exclamationmark.triangle",
        Icon::Question | Icon::Unknown => "questionmark",
        Icon::Passed => "checkmark",
        Icon::Expired => "clock.arrow.circlepath",
        Icon::Person => "person.fill",
        Icon::Speech => "bubble.left",
        Icon::Evidence => "paperclip",
        Icon::Play => "play.fill",
        Icon::Document => "doc.text",
        Icon::Stop => "stop.fill",
        Icon::Mail => "envelope",
        Icon::Data => "cylinder.split.1x2",
        Icon::Window => "macwindow",
        Icon::Web => "globe",
        Icon::Service => "server.rack",
        Icon::Motor => "bolt",
        Icon::Remote => "gamecontroller",
        Icon::Rotate => "rotate.right",
        Icon::Camera => "camera",
        Icon::Clock => "clock",
        Icon::Gear => "gearshape",
        Icon::Link => "link",
    }
}
fn set(words: &str, font: Font, c: Color) -> Retained<NSAttributedString> {
    let s = NSMutableAttributedString::from_nsstring(&ns(words));
    let whole = NSRange::new(0, s.length());
    let para = NSMutableParagraphStyle::new();
    para.setLineBreakMode(NSLineBreakMode::ByWordWrapping);
    para.setAlignment(if font.center {
        NSTextAlignment::Center
    } else {
        // The map keeps its places in every language, so words start at the left of theirs.
        NSTextAlignment::Left
    });
    // SAFETY: each attribute gets the kind of value AppKit expects for it.
    unsafe {
        s.addAttribute_value_range(
            NSFontAttributeName,
            &style::font(font.size, font.weight, false),
            whole,
        );
        s.addAttribute_value_range(NSForegroundColorAttributeName, &solid(c), whole);
        s.addAttribute_value_range(NSParagraphStyleAttributeName, &para, whole);
    }
    s.into_super()
}
fn draw(path: &NSBezierPath, c: Color, width: f64, dash: bool) {
    solid(c).setStroke();
    path.setLineWidth(width);
    path.setLineJoinStyle(NSLineJoinStyle::Round);
    if dash {
        let pattern = [4.0, 3.0];
        // SAFETY: the pattern has the two lengths it is said to have, and is copied.
        unsafe { path.setLineDash_count_phase(pattern.as_ptr(), 2, 0.0) };
    }
    path.stroke();
}

impl Painter for Brush<'_> {
    fn fill_round(&mut self, r: Rect, radius: f64, c: Color) {
        solid(c).setFill();
        rounded(at(r), radius).fill();
    }
    fn stroke_round(&mut self, r: Rect, radius: f64, c: Color, width: f64, dash: bool) {
        draw(&rounded(at(r), radius), c, width, dash);
    }
    fn fill_circle(&mut self, c: Pt, radius: f64, color: Color) {
        solid(color).setFill();
        NSBezierPath::bezierPathWithOvalInRect(frame(area(
            c.x - radius,
            c.y - radius,
            radius * 2.0,
            radius * 2.0,
        )))
        .fill();
    }
    fn stroke_circle(&mut self, c: Pt, radius: f64, color: Color, width: f64) {
        draw(
            &NSBezierPath::bezierPathWithOvalInRect(frame(area(
                c.x - radius,
                c.y - radius,
                radius * 2.0,
                radius * 2.0,
            ))),
            color,
            width,
            false,
        );
    }
    fn path(&mut self, points: &[Pt], radius: f64, c: Color, width: f64, dash: bool) {
        let [first, .., last] = points else { return };
        let b = NSBezierPath::bezierPath();
        b.moveToPoint(point(*first));
        for p in points.windows(3) {
            let (before, corner, after) = (p[0], p[1], p[2]);
            let toward = |to: Pt| {
                let len = (to.x - corner.x).hypot(to.y - corner.y);
                let k = if len > 0.0 {
                    radius.min(len / 2.0) / len
                } else {
                    0.0
                };
                Pt {
                    x: corner.x + (to.x - corner.x) * k,
                    y: corner.y + (to.y - corner.y) * k,
                }
            };
            let (a, z) = (toward(before), toward(after));
            // The same curve as one with a single control point in the corner.
            let near = |e: Pt| {
                NSPoint::new(
                    e.x + (corner.x - e.x) * 2.0 / 3.0,
                    e.y + (corner.y - e.y) * 2.0 / 3.0,
                )
            };
            b.lineToPoint(point(a));
            b.curveToPoint_controlPoint1_controlPoint2(point(z), near(a), near(z));
        }
        b.lineToPoint(point(*last));
        draw(&b, c, width, dash);
    }
    fn polygon(&mut self, points: &[Pt], c: Color) {
        let Some((first, rest)) = points.split_first() else {
            return;
        };
        let b = NSBezierPath::bezierPath();
        b.moveToPoint(point(*first));
        rest.iter().for_each(|p| b.lineToPoint(point(*p)));
        b.closePath();
        solid(c).setFill();
        b.fill();
    }
    fn text(&mut self, words: &str, r: Rect, c: Color, font: Font) {
        if words.is_empty() || r.w < 1.0 || r.h < 1.0 {
            return;
        }
        let s = set(words, font, c);
        let how = NSStringDrawingOptions::UsesLineFragmentOrigin
            | NSStringDrawingOptions::TruncatesLastVisibleLine;
        let line = font.size * 1.3;
        let room = NSSize::new(r.w.ceil(), if font.wrap { r.h.max(line) } else { line });
        let h = s
            .boundingRectWithSize_options_context(room, how, None)
            .size
            .height
            .ceil()
            .min(room.height.max(line));
        s.drawWithRect_options_context(
            frame(area(r.x, r.y + (r.h - h) / 2.0, room.width, h)),
            how,
            None,
        );
    }
    fn icon(&mut self, icon: Icon, r: Rect, size: f64, c: Color) {
        let key = (
            icon_name(icon),
            (size * 2.0) as i32,
            u32::from_be_bytes([c.r, c.g, c.b, c.a]),
        );
        let mut kept = self.words.pictures.borrow_mut();
        if kept.len() > 600 {
            kept.clear();
        }
        if !kept.contains_key(&key) {
            let Some(i) = symbol(key.0, size * 0.86, 500) else {
                return;
            };
            let tint = NSImageSymbolConfiguration::configurationWithPaletteColors(
                &NSArray::from_retained_slice(&[solid(c)]),
            );
            kept.insert(key, i.imageWithSymbolConfiguration(&tint).unwrap_or(i));
        }
        let i = &kept[&key];
        let own = i.size();
        let k = (size / own.width.max(own.height).max(1.0)).min(1.2);
        let (w, h) = (own.width * k, own.height * k);
        let to = frame(area(r.x + (r.w - w) / 2.0, r.y + (r.h - h) / 2.0, w, h));
        // SAFETY: there are no hints.
        unsafe {
            i.drawInRect_fromRect_operation_fraction_respectFlipped_hints(
                to,
                NSRect::ZERO,
                NSCompositingOperation::SourceOver,
                1.0,
                true,
                None,
            )
        };
    }
    fn width(&mut self, words: &str, font: Font) -> f64 {
        let mut kept = self.words.widths.borrow_mut();
        if kept.len() > 6000 {
            kept.clear();
        }
        *kept
            .entry((words.into(), (font.size * 2.0) as i32, font.weight))
            .or_insert_with(|| {
                set(
                    words,
                    Font {
                        center: false,
                        ..font
                    },
                    Color {
                        r: 0,
                        g: 0,
                        b: 0,
                        a: 255,
                    },
                )
                .size()
                .width
            })
    }
    fn wrapped(&mut self, words: &str, font: Font, width: f64) -> (f64, f64) {
        let s = set(
            words,
            Font {
                center: false,
                ..font
            },
            Color {
                r: 0,
                g: 0,
                b: 0,
                a: 255,
            },
        );
        let r = s.boundingRectWithSize_options_context(
            NSSize::new(width.ceil(), 1e6),
            NSStringDrawingOptions::UsesLineFragmentOrigin,
            None,
        );
        (r.size.width, r.size.height)
    }
    fn dots(&mut self, r: Rect, from: Pt, step: f64, radius: f64, c: Color) {
        solid(c).setFill();
        let all = NSBezierPath::bezierPath();
        let start = |edge: f64, first: f64| {
            edge + first.rem_euclid(step)
                - if first.rem_euclid(step) > 0.0 {
                    step
                } else {
                    0.0
                }
        };
        let mut y = start(r.y, from.y);
        while y < r.bottom() {
            let mut x = start(r.x, from.x);
            while x < r.right() {
                all.appendBezierPathWithRect(frame(area(x, y, radius * 2.0, radius * 2.0)));
                x += step;
            }
            y += step;
        }
        all.fill();
    }
}

/// Rings that breathe around what an agent works on now.
pub struct Halo {
    pub root: Canvas,
    rings: Rc<RefCell<Vec<Rect>>>,
    ticking: Cell<bool>,
}
impl Halo {
    pub fn new() -> Rc<Self> {
        let rings: Rc<RefCell<Vec<Rect>>> = Default::default();
        let own = rings.clone();
        let began = Instant::now();
        let root = Canvas::new(move |_, _, _| {
            let k = if super::kit::motion() {
                0.6 - 0.35 * (began.elapsed().as_secs_f64() / 2.6 * std::f64::consts::TAU).cos()
            } else {
                0.9
            };
            let c = style::shade(style::Hue::Accent).fade(k);
            for r in own.borrow().iter() {
                draw(&rounded(at(r.grow(5.0)), 9.0), c, 2.5, false);
            }
        });
        root.set_can_target(false);
        let halo = Rc::new(Halo {
            root,
            rings,
            ticking: Cell::new(false),
        });
        let own = Rc::downgrade(&halo);
        halo.root.on_shown(move || {
            if let Some(own) = own.upgrade() {
                own.breathe();
            }
        });
        halo
    }
    pub fn show(self: &Rc<Self>, rings: Vec<Rect>) {
        if *self.rings.borrow() != rings {
            *self.rings.borrow_mut() = rings;
            self.root.queue_draw();
        }
        self.breathe();
    }
    fn breathes(&self) -> bool {
        self.root.is_mapped() && !self.rings.borrow().is_empty() && super::kit::motion()
    }
    fn breathe(self: &Rc<Self>) {
        if !self.breathes() || self.ticking.replace(true) {
            return;
        }
        let own = Rc::downgrade(self);
        // Thirty steps a second look smooth over a breath this slow.
        every(33, move || {
            let Some(own) = own.upgrade() else {
                return false;
            };
            own.root.queue_draw();
            let on = own.breathes();
            own.ticking.set(on);
            on
        });
    }
}
