//! How things look, by name. Colours come from the system, so they follow light, dark, the person's accent and more contrast.

use crate::paint::{self, Color};
use objc2::rc::Retained;
use objc2_app_kit::{NSApplication, NSColor, NSFont, NSFontWeight};
use objc2_foundation::{MainThreadMarker, NSArray, NSString};

pub fn mtm() -> MainThreadMarker {
    MainThreadMarker::new().expect("windows live on the main thread")
}

/// A colour by what it means.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hue {
    Text,
    Quiet,
    Accent,
    OnAccent,
    Success,
    Warn,
    Danger,
    Card,
    Window,
    Edge,
    /// The map's own colours for a state, and for a lane.
    Tone(&'static str),
    Lane(usize),
    Rgb(u32),
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ink(pub Hue, pub f64);

pub fn dark() -> bool {
    let app = NSApplication::sharedApplication(mtm());
    app.effectiveAppearance()
        .name()
        .to_string()
        .contains("Dark")
}
pub fn palette() -> paint::Palette {
    let accent = shade(Hue::Accent);
    let mut words = accent;
    if dark() {
        // The system's blue is as dark as the cards; words in it are lightened to be read.
        let lighter = |c: u8| c + ((255 - c) as f64 * 0.45) as u8;
        (words.r, words.g, words.b) = (lighter(words.r), lighter(words.g), lighter(words.b));
    }
    paint::Palette::new(dark(), accent, words)
}
/// A colour as the map draws it.
pub fn shade(h: Hue) -> Color {
    let c = Ink(h, 1.0).color();
    let Some(c) = c.colorUsingColorSpace(&objc2_app_kit::NSColorSpace::sRGBColorSpace()) else {
        return paint::rgb(0);
    };
    let part = |v: f64| (v * 255.0).round() as u8;
    Color {
        r: part(c.redComponent()),
        g: part(c.greenComponent()),
        b: part(c.blueComponent()),
        a: part(c.alphaComponent()),
    }
}
pub fn solid(c: Color) -> Retained<NSColor> {
    let part = |v: u8| v as f64 / 255.0;
    NSColor::colorWithSRGBRed_green_blue_alpha(part(c.r), part(c.g), part(c.b), part(c.a))
}
impl Ink {
    pub fn color(self) -> Retained<NSColor> {
        let c = match self.0 {
            Hue::Text => NSColor::labelColor(),
            Hue::Quiet => NSColor::secondaryLabelColor(),
            Hue::Accent => NSColor::controlAccentColor(),
            Hue::OnAccent => NSColor::alternateSelectedControlTextColor(),
            Hue::Success => NSColor::systemGreenColor(),
            Hue::Warn => NSColor::systemOrangeColor(),
            Hue::Danger => NSColor::systemRedColor(),
            Hue::Card => NSColor::controlBackgroundColor(),
            Hue::Window => NSColor::windowBackgroundColor(),
            Hue::Edge => NSColor::separatorColor(),
            Hue::Tone(t) => solid(palette().tone(t)),
            Hue::Lane(n) => solid(palette().lane(n)),
            Hue::Rgb(v) => solid(paint::rgb(v)),
        };
        if self.1 < 1.0 {
            c.colorWithAlphaComponent(self.1)
        } else {
            c
        }
    }
}
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Look {
    pub pad: [f64; 4],
    pub radius: f64,
    pub fill: Option<Ink>,
    pub hover: Option<Ink>,
    /// A line just inside the edge: its colour and how thick it is.
    pub line: Option<(Ink, f64)>,
    pub least: (f64, f64),
    pub ink: Option<Ink>,
    pub size: Option<f64>,
    pub weight: Option<i32>,
    pub mono: bool,
    /// Thrown on what is behind it.
    pub shadow: bool,
}
const fn all(p: f64) -> [f64; 4] {
    [p; 4]
}
/// Top, right, bottom, left, as in CSS.
const fn pad(y: f64, x: f64) -> [f64; 4] {
    [y, x, y, x]
}

/// Adds what a name stands for to a look.
pub fn wear(l: &mut Look, class: &str) {
    use Hue::*;
    let tone = |t: &str| -> Hue {
        match t {
            "reading" => Tone("reading"),
            "modified" => Tone("modified"),
            "pending" => Tone("pending"),
            "returned" | "failed" | "undetermined" | "red" => Tone("failed"),
            "question" | "stale" => Tone("question"),
            "green" => Tone("green"),
            "accent" => Accent,
            "success" => Success,
            "warn" => Warn,
            "danger" => Danger,
            _ => Quiet,
        }
    };
    match class {
        "small" => l.size = Some(11.0),
        "dim-label" => l.ink = Some(Ink(Quiet, 1.0)),
        "accent" => l.ink = Some(Ink(Accent, 1.0)),
        "success" => l.ink = Some(Ink(Success, 1.0)),
        "warning" => l.ink = Some(Ink(Warn, 1.0)),
        "error" => l.ink = Some(Ink(Danger, 1.0)),
        "heading" => l.weight = Some(600),
        "title-4" => (l.size, l.weight) = (Some(15.0), Some(600)),
        "title-3" => (l.size, l.weight) = (Some(17.0), Some(600)),
        "title-2" => (l.size, l.weight) = (Some(20.0), Some(700)),
        "monospace" => l.mono = true,
        "tag" => (l.pad, l.radius, l.size, l.weight) = (pad(2.0, 8.0), 99.0, Some(10.5), Some(600)),
        "count" => {
            (l.pad, l.radius, l.size, l.weight) = (pad(1.0, 7.0), 99.0, Some(10.5), Some(600));
            (l.fill, l.ink) = (Some(Ink(Accent, 1.0)), Some(Ink(OnAccent, 1.0)));
        }
        "badge" => {
            (l.pad, l.radius, l.size, l.weight, l.ink) = (
                pad(1.0, 8.0),
                99.0,
                Some(10.5),
                Some(600),
                Some(Ink(Window, 1.0)),
            )
        }
        "ringed" => {
            let c = l.fill.map_or(Ink(Quiet, 1.0), |f| Ink(f.0, 1.0));
            (l.fill, l.ink, l.line) = (None, Some(c), Some((c, 1.0)));
        }
        "id-chip" => (l.pad, l.radius, l.fill) = (pad(4.0, 9.0), 6.0, Some(Ink(Text, 0.08))),
        "card" => {
            (l.radius, l.fill, l.line) = (10.0, Some(Ink(Card, 1.0)), Some((Ink(Edge, 1.0), 1.0)))
        }
        "padded" => l.pad = all(14.0),
        "inset" => (l.pad, l.radius, l.fill) = (all(12.0), 8.0, Some(Ink(Text, 0.045))),
        "area" => {
            (l.radius, l.fill, l.line) = (6.0, Some(Ink(Text, 0.04)), Some((Ink(Edge, 1.0), 1.0)))
        }
        "quiet-link" => (l.pad, l.ink) = (pad(2.0, 4.0), Some(Ink(Accent, 1.0))),
        "bare" => l.pad = all(0.0),
        "flat" => (l.radius, l.hover) = (6.0, Some(Ink(Text, 0.07))),
        "row-body" => (l.pad, l.radius) = (pad(8.0, 12.0), 8.0),
        "row-button" => (l.pad, l.radius, l.hover) = (pad(8.0, 12.0), 8.0, Some(Ink(Text, 0.06))),
        "picked" => l.fill = Some(Ink(Accent, 0.2)),
        "strip" => l.pad = pad(4.0, 12.0),
        "status" => l.pad = pad(2.0, 10.0),
        "floating" => {
            (l.pad, l.radius, l.fill, l.line, l.shadow) = (
                pad(6.0, 10.0),
                12.0,
                Some(Ink(Window, 1.0)),
                Some((Ink(Edge, 1.0), 1.0)),
                true,
            )
        }
        "function" => l.pad = pad(10.0, 12.0),
        "center" => l.line = Some((Ink(Accent, 1.0), 2.0)),
        "changed" => l.line = Some((Ink(Tone("modified"), 1.0), 2.0)),
        "banner" => (l.pad, l.radius, l.fill) = (pad(12.0, 14.0), 10.0, Some(Ink(Text, 0.05))),
        "section-head" => {
            (l.pad, l.radius, l.hover) = (pad(10.0, 14.0), 10.0, Some(Ink(Text, 0.05)))
        }
        "section-body" => l.pad = [12.0, 14.0, 14.0, 14.0],
        "member" => {
            (l.pad, l.radius, l.fill, l.line, l.hover) = (
                all(12.0),
                9.0,
                Some(Ink(Card, 1.0)),
                Some((Ink(Edge, 1.0), 1.0)),
                Some(Ink(Text, 0.05)),
            )
        }
        "route" => {
            (l.pad, l.radius, l.fill, l.line, l.hover) = (
                pad(3.0, 10.0),
                99.0,
                Some(Ink(Window, 1.0)),
                Some((Ink(Edge, 1.0), 1.0)),
                Some(Ink(Text, 0.05)),
            )
        }
        "chosen" => l.line = Some((Ink(Accent, 1.0), 2.0)),
        "item-chip" => {
            (l.pad, l.radius, l.fill, l.least, l.hover) = (
                pad(0.0, 8.0),
                8.0,
                Some(Ink(Text, 0.13)),
                (28.0, 40.0),
                Some(Ink(Text, 0.06)),
            )
        }
        "interface" => (l.fill, l.ink) = (Some(Ink(Accent, 0.16)), Some(Ink(Accent, 1.0))),
        "plain" => (l.fill, l.ink) = (Some(Ink(Text, 0.08)), Some(Ink(Quiet, 1.0))),
        "composer" => {
            (l.pad, l.radius, l.fill, l.line) = (
                all(8.0),
                10.0,
                Some(Ink(Card, 1.0)),
                Some((Ink(Edge, 1.0), 1.0)),
            )
        }
        "said" => (l.pad, l.radius, l.fill) = (pad(8.0, 12.0), 12.0, Some(Ink(Accent, 0.16))),
        "part-free" => l.line = Some((Ink(Success, 1.0), 2.0)),
        "part-held" => l.line = Some((Ink(Warn, 1.0), 2.0)),
        "line" => (l.radius, l.hover) = (8.0, Some(Ink(Text, 0.045))),
        "now" => l.fill = Some(Ink(Accent, 0.2)),
        "lit" => l.fill = Some(Ink(Accent, 0.24)),
        "repo-blue" => l.ink = Some(Ink(Lane(0), 1.0)),
        "repo-purple" => l.ink = Some(Ink(Lane(1), 1.0)),
        "repo-teal" => l.ink = Some(Ink(Lane(2), 1.0)),
        "repo-orange" => l.ink = Some(Ink(Lane(3), 1.0)),
        "repo-pink" => l.ink = Some(Ink(Lane(4), 1.0)),
        "repo-green" => l.ink = Some(Ink(Lane(5), 1.0)),
        "repo-brown" => l.ink = Some(Ink(Rgb(0x986a44), 1.0)),
        "repo-gray" => l.ink = Some(Ink(Quiet, 1.0)),
        _ => {
            if let Some(t) = class.strip_prefix("tag-") {
                match t {
                    "neutral" => l.fill = Some(Ink(Text, 0.09)),
                    _ => (l.fill, l.ink) = (Some(Ink(tone(t), 0.17)), Some(Ink(tone(t), 1.0))),
                }
            } else if let Some(t) = class.strip_prefix("tone-") {
                match t {
                    "none" => (l.fill, l.ink) = (None, Some(Ink(Quiet, 1.0))),
                    "green" => {
                        (l.fill, l.ink) = (
                            Some(Ink(Tone("green"), 0.16)),
                            Some(Ink(Tone("green"), 1.0)),
                        )
                    }
                    "accent" => {
                        (l.fill, l.ink) = (Some(Ink(Accent, 1.0)), Some(Ink(OnAccent, 1.0)))
                    }
                    _ => l.fill = Some(Ink(tone(t), 1.0)),
                }
            } else if let Some(t) = class.strip_prefix("run-") {
                (l.fill, l.line) = (
                    Some(Ink(tone(t), 0.11)),
                    Some((
                        Ink(tone(t), 1.0),
                        if tone(t) == Tone("failed") { 2.0 } else { 1.0 },
                    )),
                );
            } else if let Some(t) = class.strip_prefix("banner-") {
                if t != "neutral" {
                    l.fill = Some(Ink(tone(t), 0.13));
                }
            } else if let Some(n) = class.strip_prefix("lane-").and_then(|n| n.parse().ok()) {
                l.ink = Some(Ink(Lane(n), 1.0));
            }
        }
    }
}

pub fn weight(w: i32) -> NSFontWeight {
    // The system's own steps from ultralight to black.
    match w {
        700.. => 0.4,
        600.. => 0.3,
        500.. => 0.23,
        _ => 0.0,
    }
}
pub fn font(size: f64, w: i32, mono: bool) -> Retained<NSFont> {
    if mono {
        NSFont::monospacedSystemFontOfSize_weight(size, weight(w))
    } else {
        NSFont::systemFontOfSize_weight(size, weight(w))
    }
}
/// What the system says in the person's own languages, best first.
pub fn languages() -> Vec<String> {
    let all: Retained<NSArray<NSString>> = objc2_foundation::NSLocale::preferredLanguages();
    all.iter().map(|l| l.to_string()).collect()
}
