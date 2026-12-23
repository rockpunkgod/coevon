//! What a drawing is made of. Each system's window draws these with its own graphics and its own fonts.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pt {
    pub x: f64,
    pub y: f64,
}
pub fn pt(x: f64, y: f64) -> Pt {
    Pt { x, y }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}
pub fn rect(x: f64, y: f64, w: f64, h: f64) -> Rect {
    Rect {
        x,
        y,
        w: w.max(0.0),
        h: h.max(0.0),
    }
}
impl Rect {
    pub fn right(&self) -> f64 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f64 {
        self.y + self.h
    }
    pub fn mid(&self) -> Pt {
        pt(self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
    pub fn has(&self, p: Pt) -> bool {
        p.x >= self.x && p.x <= self.right() && p.y >= self.y && p.y <= self.bottom()
    }
    pub fn grow(&self, by: f64) -> Rect {
        rect(
            self.x - by,
            self.y - by,
            self.w + by * 2.0,
            self.h + by * 2.0,
        )
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}
pub const fn rgb(hex: u32) -> Color {
    Color {
        r: (hex >> 16) as u8,
        g: (hex >> 8) as u8,
        b: hex as u8,
        a: 255,
    }
}
impl Color {
    pub const fn alpha(self, a: u8) -> Color {
        Color { a, ..self }
    }
    pub fn fade(self, k: f64) -> Color {
        Color {
            a: (self.a as f64 * k).clamp(0.0, 255.0) as u8,
            ..self
        }
    }
    pub fn mix(self, to: Color, t: f64) -> Color {
        let t = t.clamp(0.0, 1.0);
        let m = |a: u8, b: u8| (a as f64 + (b as f64 - a as f64) * t) as u8;
        Color {
            r: m(self.r, to.r),
            g: m(self.g, to.g),
            b: m(self.b, to.b),
            a: m(self.a, to.a),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Font {
    pub size: f64,
    pub weight: i32,
    pub center: bool,
    pub wrap: bool,
}
pub fn font(size: f64) -> Font {
    Font {
        size: (size * 2.0).round() / 2.0,
        weight: 400,
        center: false,
        wrap: false,
    }
}
impl Font {
    pub fn weight(self, weight: i32) -> Font {
        Font { weight, ..self }
    }
    pub fn center(self) -> Font {
        Font {
            center: true,
            ..self
        }
    }
    pub fn wrap(self, wrap: bool) -> Font {
        Font { wrap, ..self }
    }
}

/// The small pictures a drawing uses, by what they mean.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    Reading,
    Modified,
    Pending,
    Returned,
    Failed,
    Undetermined,
    Question,
    Passed,
    Expired,
    Person,
    Speech,
    Evidence,
    Play,
    Document,
    Stop,
    Unknown,
    Mail,
    Data,
    Window,
    Web,
    Service,
    Motor,
    Remote,
    Rotate,
    Camera,
    Clock,
    Gear,
    Link,
}

pub trait Painter {
    fn fill_round(&mut self, r: Rect, radius: f64, c: Color);
    fn stroke_round(&mut self, r: Rect, radius: f64, c: Color, width: f64, dash: bool);
    fn fill_circle(&mut self, at: Pt, radius: f64, c: Color);
    fn stroke_circle(&mut self, at: Pt, radius: f64, c: Color, width: f64);
    /// A line through the points, its corners rounded.
    fn path(&mut self, points: &[Pt], radius: f64, c: Color, width: f64, dash: bool);
    fn polygon(&mut self, points: &[Pt], c: Color);
    /// Text centred up and down in the box, cut with an ellipsis where it does not fit.
    fn text(&mut self, words: &str, r: Rect, c: Color, font: Font);
    fn icon(&mut self, icon: Icon, r: Rect, size: f64, c: Color);
    fn width(&mut self, words: &str, font: Font) -> f64;
    /// How wide and how tall the text gets when it wraps at a width.
    fn wrapped(&mut self, words: &str, font: Font, width: f64) -> (f64, f64);
    /// The dotted paper under the map.
    fn dots(&mut self, r: Rect, from: Pt, step: f64, radius: f64, c: Color);
}

pub struct Palette {
    pub dark: bool,
    pub text1: Color,
    pub text2: Color,
    pub text3: Color,
    pub on_accent: Color,
    pub card: Color,
    pub card_raised: Color,
    pub card_stroke: Color,
    pub divider: Color,
    pub subtle: Color,
    pub subtle_hover: Color,
    pub accent: Color,
    pub accent_text: Color,
    pub accent_soft: Color,
    pub accent_faint: Color,
    pub line: Color,
    pub line_strong: Color,
    pub loop_: Color,
    pub link: Color,
    pub exit: Color,
    pub ok: Color,
    pub focus: Color,
    lanes: [Color; 6],
}

impl Palette {
    /// `accent` and `accent_text` are the system's own; everything else keeps the meaning it has in every window.
    pub fn new(dark: bool, accent: Color, accent_text: Color) -> Self {
        let ink = rgb(if dark { 0xFFFFFF } else { 0 });
        if dark {
            Palette {
                dark,
                text1: ink,
                text2: ink.alpha(0xC5),
                text3: ink.alpha(0x87),
                on_accent: rgb(0),
                card: rgb(0x36363A),
                card_raised: rgb(0x3C3C41).alpha(0xF5),
                card_stroke: ink.alpha(0x14),
                divider: ink.alpha(0x15),
                subtle: ink.alpha(6),
                subtle_hover: ink.alpha(0x0F),
                accent,
                accent_text,
                accent_soft: accent.alpha(0x40),
                accent_faint: accent.alpha(0x1C),
                line: ink.alpha(0x4A),
                line_strong: ink.alpha(0x9A),
                loop_: rgb(0xF7A85C),
                link: rgb(0xB99CF8),
                exit: rgb(0xFF99A4),
                ok: rgb(0x6CCB5F),
                focus: ink,
                lanes: [0x60CDFF, 0xB99CF8, 0x5ED6B4, 0xF7A85C, 0xF28CB5, 0xA9D96C].map(rgb),
            }
        } else {
            Palette {
                dark,
                text1: ink.alpha(0xE4),
                text2: ink.alpha(0x9E),
                text3: ink.alpha(0x72),
                on_accent: rgb(0xFFFFFF),
                card: rgb(0xFFFFFF),
                card_raised: rgb(0xFFFFFF),
                card_stroke: ink.alpha(0x14),
                divider: ink.alpha(0x0F),
                subtle: ink.alpha(4),
                subtle_hover: ink.alpha(9),
                accent,
                accent_text,
                accent_soft: accent.alpha(0x30),
                accent_faint: accent.alpha(0x14),
                line: ink.alpha(0x40),
                line_strong: ink.alpha(0x90),
                loop_: rgb(0xC25E00),
                link: rgb(0x6B45C9),
                exit: rgb(0xC42B1C),
                ok: rgb(0x0F7B0F),
                focus: ink,
                lanes: [0x0067C0, 0x7A4FD1, 0x0B7A63, 0xBC5A00, 0xB4236A, 0x4A7C1C].map(rgb),
            }
        }
    }
    pub fn lane(&self, slot: usize) -> Color {
        self.lanes[slot % self.lanes.len()]
    }
    pub fn lane_soft(&self, slot: usize) -> Color {
        self.lane(slot).alpha(if self.dark { 0x30 } else { 0x1E })
    }
    pub fn how(&self, how: &str) -> Color {
        let pick = |dark, light| rgb(if self.dark { dark } else { light });
        match how {
            "收" | "读" | "中断" => pick(0x5ED6B4, 0x0B7A63),
            "写" => pick(0xF7A85C, 0xBC5A00),
            "配置" => self.text3,
            _ => pick(0x9AC8FF, 0x2B5CA8),
        }
    }
    /// The colour of a state in an agent's work.
    pub fn tone(&self, kind: &str) -> Color {
        let pick = |dark, light| rgb(if self.dark { dark } else { light });
        match kind {
            "reading" => pick(0x60CDFF, 0x005FB8),
            "modified" => pick(0xF7A85C, 0xBC5A00),
            "pending" => pick(0xB99CF8, 0x6B45C9),
            "returned" | "failed" | "undetermined" | "red" => pick(0xFF99A4, 0xC42B1C),
            "green" => pick(0x6CCB5F, 0x0F7B0F),
            "stale" | "question" => pick(0xFCE100, 0x9D5D00),
            "proposal" => pick(0x5ED6B4, 0x0B7A63),
            _ => rgb(if self.dark { 0xFFFFFF } else { 0 }),
        }
    }
}

/// Fast at first, then settling: 0 to 1.
pub fn decelerate(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    // The curve through (0,0), (0,0), (0,1), (1,1): x is u³, y is 3(1-u)u² + u³.
    let u = t.cbrt();
    3.0 * (1.0 - u) * u * u + u * u * u
}
