//! Draws on a GTK widget what the shared code asks for.

use crate::paint::{Color, Font, Icon, Painter, Pt, Rect};
use gtk::prelude::*;
use gtk::{gdk, graphene, gsk, pango};
use std::cell::RefCell;
use std::collections::HashMap;

/// Laid-out words, kept between pictures: a map repeats the same few hundred.
#[derive(Default)]
pub struct Words {
    kept: RefCell<HashMap<(String, i32, i32), pango::Layout>>,
}
impl Words {
    pub fn clear(&self) {
        self.kept.borrow_mut().clear();
    }
    fn get(&self, widget: &gtk::Widget, words: &str, font: Font) -> pango::Layout {
        let mut kept = self.kept.borrow_mut();
        if kept.len() > 6000 {
            kept.clear();
        }
        kept.entry((words.into(), (font.size * 2.0) as i32, font.weight)).or_insert_with(|| {
            let layout = widget.create_pango_layout(Some(words));
            let mut face = widget.pango_context().font_description().unwrap_or_default();
            face.set_absolute_size(font.size * pango::SCALE as f64);
            face.set_weight(match font.weight {
                700.. => pango::Weight::Bold,
                600.. => pango::Weight::Semibold,
                _ => pango::Weight::Normal,
            });
            layout.set_font_description(Some(&face));
            layout
        }).clone()
    }
}

pub struct Brush<'a> {
    pub snapshot: &'a gtk::Snapshot,
    pub widget: &'a gtk::Widget,
    pub words: &'a Words,
}

fn rgba(c: Color) -> gdk::RGBA {
    gdk::RGBA::new(c.r as f32 / 255.0, c.g as f32 / 255.0, c.b as f32 / 255.0, c.a as f32 / 255.0)
}
fn area(r: Rect) -> graphene::Rect {
    graphene::Rect::new(r.x as f32, r.y as f32, r.w.max(0.0) as f32, r.h.max(0.0) as f32)
}
fn at(x: f64, y: f64) -> graphene::Point {
    graphene::Point::new(x as f32, y as f32)
}
fn round(r: Rect, radius: f64) -> gsk::Path {
    let b = gsk::PathBuilder::new();
    b.add_rounded_rect(&gsk::RoundedRect::from_rect(area(r), radius.min(r.w / 2.0).min(r.h / 2.0).max(0.0) as f32));
    b.to_path()
}
fn circle(c: Pt, radius: f64) -> gsk::Path {
    let b = gsk::PathBuilder::new();
    b.add_circle(&at(c.x, c.y), radius as f32);
    b.to_path()
}
pub fn icon_name(icon: Icon) -> &'static str {
    match icon {
        Icon::Reading => "view-reveal-symbolic",
        Icon::Modified => "document-edit-symbolic",
        Icon::Pending => "content-loading-symbolic",
        Icon::Returned => "edit-undo-symbolic",
        Icon::Failed => "window-close-symbolic",
        Icon::Undetermined => "dialog-warning-symbolic",
        Icon::Question | Icon::Unknown => "dialog-question-symbolic",
        Icon::Passed => "object-select-symbolic",
        Icon::Expired => "document-open-recent-symbolic",
        Icon::Person => "avatar-default-symbolic",
        Icon::Speech => "chat-message-new-symbolic",
        Icon::Evidence => "mail-attachment-symbolic",
        Icon::Play => "media-playback-start-symbolic",
        Icon::Document => "text-x-generic-symbolic",
        Icon::Stop => "media-playback-stop-symbolic",
        Icon::Mail => "mail-unread-symbolic",
        Icon::Data => "drive-harddisk-symbolic",
        Icon::Window => "video-display-symbolic",
        Icon::Web => "web-browser-symbolic",
        Icon::Service => "network-server-symbolic",
        Icon::Motor => "power-profile-performance-symbolic",
        Icon::Remote => "input-gaming-symbolic",
        Icon::Rotate => "object-rotate-right-symbolic",
        Icon::Camera => "camera-photo-symbolic",
        Icon::Clock => "preferences-system-time-symbolic",
        Icon::Gear => "emblem-system-symbolic",
        Icon::Link => "insert-link-symbolic",
    }
}

impl Brush<'_> {
    fn line(&self, path: &gsk::Path, c: Color, width: f64, dash: bool) {
        let stroke = gsk::Stroke::new(width as f32);
        stroke.set_line_join(gsk::LineJoin::Round);
        if dash {
            stroke.set_dash(&[4.0, 3.0]);
        }
        self.snapshot.append_stroke(path, &stroke, &rgba(c));
    }
    fn fill(&self, path: &gsk::Path, c: Color) {
        self.snapshot.append_fill(path, gsk::FillRule::Winding, &rgba(c));
    }
}

impl Painter for Brush<'_> {
    fn fill_round(&mut self, r: Rect, radius: f64, c: Color) {
        if radius <= 0.0 {
            self.snapshot.append_color(&rgba(c), &area(r));
            return;
        }
        let shape = gsk::RoundedRect::from_rect(area(r), radius.min(r.w / 2.0).min(r.h / 2.0).max(0.0) as f32);
        self.snapshot.push_rounded_clip(&shape);
        self.snapshot.append_color(&rgba(c), &area(r));
        self.snapshot.pop();
    }
    fn stroke_round(&mut self, r: Rect, radius: f64, c: Color, width: f64, dash: bool) {
        if dash {
            self.line(&round(r, radius), c, width, true);
            return;
        }
        // A border lies inside its box; the line asked for runs along the box's edge.
        let outer = r.grow(width / 2.0);
        let shape = gsk::RoundedRect::from_rect(area(outer), (radius + width / 2.0).min(outer.w / 2.0).min(outer.h / 2.0).max(0.0) as f32);
        self.snapshot.append_border(&shape, &[width as f32; 4], &[rgba(c); 4]);
    }
    fn fill_circle(&mut self, c: Pt, radius: f64, color: Color) {
        self.fill_round(Rect { x: c.x - radius, y: c.y - radius, w: 2.0 * radius, h: 2.0 * radius }, radius, color);
    }
    fn stroke_circle(&mut self, c: Pt, radius: f64, color: Color, width: f64) {
        self.line(&circle(c, radius), color, width, false);
    }
    fn path(&mut self, points: &[Pt], radius: f64, c: Color, width: f64, dash: bool) {
        let [first, .., last] = points else { return };
        let b = gsk::PathBuilder::new();
        b.move_to(first.x as f32, first.y as f32);
        for p in points.windows(3) {
            let (before, corner, after) = (p[0], p[1], p[2]);
            let toward = |to: Pt| {
                let len = (to.x - corner.x).hypot(to.y - corner.y);
                let k = if len > 0.0 { radius.min(len / 2.0) / len } else { 0.0 };
                (corner.x + (to.x - corner.x) * k, corner.y + (to.y - corner.y) * k)
            };
            let (a, z) = (toward(before), toward(after));
            b.line_to(a.0 as f32, a.1 as f32);
            b.quad_to(corner.x as f32, corner.y as f32, z.0 as f32, z.1 as f32);
        }
        b.line_to(last.x as f32, last.y as f32);
        self.line(&b.to_path(), c, width, dash);
    }
    fn polygon(&mut self, points: &[Pt], c: Color) {
        let Some((first, rest)) = points.split_first() else { return };
        let b = gsk::PathBuilder::new();
        b.move_to(first.x as f32, first.y as f32);
        rest.iter().for_each(|p| b.line_to(p.x as f32, p.y as f32));
        b.close();
        self.fill(&b.to_path(), c);
    }
    fn text(&mut self, words: &str, r: Rect, c: Color, font: Font) {
        if words.is_empty() || r.w < 1.0 || r.h < 1.0 {
            return;
        }
        let layout = self.words.get(self.widget, words, font);
        layout.set_wrap(pango::WrapMode::WordChar);
        layout.set_ellipsize(pango::EllipsizeMode::End);
        // A height below zero counts lines.
        layout.set_height(if font.wrap { (r.h * pango::SCALE as f64) as i32 } else { -1 });
        layout.set_alignment(if font.center { pango::Alignment::Center } else { pango::Alignment::Left });
        layout.set_width((r.w.ceil() * pango::SCALE as f64) as i32);
        let height = layout.pixel_size().1 as f64;
        self.snapshot.save();
        self.snapshot.translate(&at(r.x, r.y + (r.h - height) / 2.0));
        self.snapshot.append_layout(&layout, &rgba(c));
        self.snapshot.restore();
    }
    fn icon(&mut self, icon: Icon, r: Rect, size: f64, c: Color) {
        let theme = gtk::IconTheme::for_display(&self.widget.display());
        let found = theme.lookup_icon(icon_name(icon), &[], 16, self.widget.scale_factor(), gtk::TextDirection::Ltr, gtk::IconLookupFlags::empty());
        self.snapshot.save();
        self.snapshot.translate(&at(r.x + (r.w - size) / 2.0, r.y + (r.h - size) / 2.0));
        found.snapshot_symbolic(self.snapshot, size, size, &[rgba(c); 4]);
        self.snapshot.restore();
    }
    fn width(&mut self, words: &str, font: Font) -> f64 {
        let layout = self.words.get(self.widget, words, font);
        layout.set_width(-1);
        layout.size().0 as f64 / pango::SCALE as f64
    }
    fn wrapped(&mut self, words: &str, font: Font, width: f64) -> (f64, f64) {
        let layout = self.words.get(self.widget, words, font);
        layout.set_wrap(pango::WrapMode::WordChar);
        layout.set_ellipsize(pango::EllipsizeMode::None);
        layout.set_height(-1);
        layout.set_width((width.ceil() * pango::SCALE as f64) as i32);
        let (w, h) = layout.size();
        (w as f64 / pango::SCALE as f64, h as f64 / pango::SCALE as f64)
    }
    fn dots(&mut self, r: Rect, from: Pt, step: f64, radius: f64, c: Color) {
        let one = graphene::Rect::new((from.x + r.x) as f32, (from.y + r.y) as f32, step as f32, step as f32);
        self.snapshot.push_repeat(&area(r), Some(&one));
        self.fill_circle(Pt { x: from.x + r.x + radius, y: from.y + r.y + radius }, radius, c);
        self.snapshot.pop();
    }
}
