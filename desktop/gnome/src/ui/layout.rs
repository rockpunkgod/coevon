//! Two ways to place children that GTK 4.14 and libadwaita 1.5 lack: flowing onto the next line, and even columns.

use adw::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{Orientation, SizeRequestMode, glib};
use std::cell::Cell;

fn children(widget: &gtk::Widget) -> impl Iterator<Item = gtk::Widget> + use<> {
    let mut next = widget.first_child();
    std::iter::from_fn(move || {
        let now = next.take()?;
        next = now.next_sibling();
        Some(now)
    })
    .filter(|c| c.should_layout())
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Flow {
        pub across: Cell<i32>,
        pub down: Cell<i32>,
    }
    #[glib::object_subclass]
    impl ObjectSubclass for Flow {
        const NAME: &'static str = "CoevonFlow";
        type Type = super::Flow;
        type ParentType = gtk::LayoutManager;
    }
    impl ObjectImpl for Flow {}
    impl Flow {
        /// Lines of children with their natural sizes, for a width.
        fn lines(&self, widget: &gtk::Widget, width: i32) -> Vec<(i32, Vec<(gtk::Widget, i32)>)> {
            let mut lines: Vec<(i32, Vec<(gtk::Widget, i32)>)> = Vec::new();
            let mut x = 0;
            for c in children(widget) {
                let (min, nat, ..) = c.measure(Orientation::Horizontal, -1);
                let w = nat.min(width).max(min);
                if lines.is_empty() || x + w > width {
                    lines.push((0, Vec::new()));
                    x = 0;
                }
                let line = lines.last_mut().expect("just added");
                line.0 = line.0.max(c.measure(Orientation::Vertical, w).1);
                line.1.push((c, w));
                x += w + self.across.get();
            }
            lines
        }
    }
    impl LayoutManagerImpl for Flow {
        fn request_mode(&self, _: &gtk::Widget) -> SizeRequestMode {
            SizeRequestMode::HeightForWidth
        }
        fn measure(
            &self,
            widget: &gtk::Widget,
            orientation: Orientation,
            for_size: i32,
        ) -> (i32, i32, i32, i32) {
            if orientation == Orientation::Horizontal {
                let (mut min, mut nat, mut n) = (0, 0, 0);
                for c in children(widget) {
                    let m = c.measure(Orientation::Horizontal, -1);
                    min = min.max(m.0);
                    nat += m.1;
                    n += 1;
                }
                return (
                    min,
                    (nat + self.across.get() * (n - 1).max(0)).max(min),
                    -1,
                    -1,
                );
            }
            let width = if for_size < 0 { i32::MAX / 4 } else { for_size };
            let lines = self.lines(widget, width);
            let height = lines.iter().map(|l| l.0).sum::<i32>()
                + self.down.get() * (lines.len() as i32 - 1).max(0);
            (height, height, -1, -1)
        }
        fn allocate(&self, widget: &gtk::Widget, width: i32, _: i32, _: i32) {
            let rtl = widget.direction() == gtk::TextDirection::Rtl;
            let mut y = 0;
            for (height, line) in self.lines(widget, width) {
                let mut x = 0;
                for (c, w) in line {
                    let own = c.measure(Orientation::Vertical, w).1.min(height);
                    let at = gtk::Allocation::new(
                        if rtl { width - x - w } else { x },
                        y + (height - own) / 2,
                        w,
                        own,
                    );
                    c.size_allocate(&at, -1);
                    x += w + self.across.get();
                }
                y += height + self.down.get();
            }
        }
    }

    pub struct Columns {
        pub spacing: Cell<i32>,
        pub most: Cell<i32>,
        pub width: Cell<i32>,
        /// Every row as tall as its tallest child; otherwise each child goes under the shortest column.
        pub even: Cell<bool>,
    }
    impl Default for Columns {
        fn default() -> Self {
            Columns {
                spacing: Cell::new(8),
                most: Cell::new(1),
                width: Cell::new(480),
                even: Cell::new(false),
            }
        }
    }
    #[glib::object_subclass]
    impl ObjectSubclass for Columns {
        const NAME: &'static str = "CoevonColumns";
        type Type = super::Columns;
        type ParentType = gtk::LayoutManager;
    }
    impl ObjectImpl for Columns {}
    impl Columns {
        fn place(
            &self,
            widget: &gtk::Widget,
            width: i32,
        ) -> (Vec<(gtk::Widget, gtk::Allocation)>, i32) {
            let kids: Vec<gtk::Widget> = children(widget).collect();
            let gap = self.spacing.get();
            let fit = (width + gap) / (self.width.get() + gap);
            let n = fit.clamp(1, self.most.get().min(kids.len() as i32).max(1));
            let each = ((width - gap * (n - 1)) / n).max(1);
            let mut heights = vec![0; n as usize];
            let mut out = Vec::with_capacity(kids.len());
            let height_of = |c: &gtk::Widget| {
                let least = c.measure(Orientation::Horizontal, -1).0;
                c.measure(Orientation::Vertical, each.max(least)).1
            };
            if self.even.get() && n > 1 {
                let mut y = 0;
                for row in kids.chunks(n as usize) {
                    let height = row.iter().map(height_of).max().unwrap_or(0);
                    for (k, c) in row.iter().enumerate() {
                        out.push((
                            c.clone(),
                            gtk::Allocation::new(k as i32 * (each + gap), y, each, height),
                        ));
                    }
                    y += height + gap;
                }
                return (out, (y - gap).max(0));
            }
            for c in kids {
                let at = (0..heights.len()).min_by_key(|&i| heights[i]).unwrap_or(0);
                let y = if heights[at] > 0 {
                    heights[at] + gap
                } else {
                    0
                };
                let height = height_of(&c);
                out.push((
                    c,
                    gtk::Allocation::new(at as i32 * (each + gap), y, each, height),
                ));
                heights[at] = y + height;
            }
            (out, heights.into_iter().max().unwrap_or(0))
        }
    }
    impl LayoutManagerImpl for Columns {
        fn request_mode(&self, _: &gtk::Widget) -> SizeRequestMode {
            SizeRequestMode::HeightForWidth
        }
        fn measure(
            &self,
            widget: &gtk::Widget,
            orientation: Orientation,
            for_size: i32,
        ) -> (i32, i32, i32, i32) {
            if orientation == Orientation::Horizontal {
                let (min, nat) = children(widget)
                    .map(|c| c.measure(Orientation::Horizontal, -1))
                    .fold((0, 0), |a, m| (a.0.max(m.0), a.1.max(m.1)));
                return (min, nat, -1, -1);
            }
            let width = if for_size < 0 {
                widget.measure(Orientation::Horizontal, -1).1
            } else {
                for_size
            };
            let height = self.place(widget, width).1;
            (height, height, -1, -1)
        }
        fn allocate(&self, widget: &gtk::Widget, width: i32, _: i32, _: i32) {
            let rtl = widget.direction() == gtk::TextDirection::Rtl;
            for (c, mut at) in self.place(widget, width).0 {
                if rtl {
                    at.set_x(width - at.x() - at.width());
                }
                c.size_allocate(&at, -1);
            }
        }
    }
}

glib::wrapper! {
    pub struct Flow(ObjectSubclass<imp::Flow>) @extends gtk::LayoutManager;
}
glib::wrapper! {
    pub struct Columns(ObjectSubclass<imp::Columns>) @extends gtk::LayoutManager;
}

/// A box whose children go onto the next line when the current one is full.
pub fn flow(across: i32, down: i32) -> gtk::Box {
    let layout: Flow = glib::Object::new();
    layout.imp().across.set(across);
    layout.imp().down.set(down);
    let b = gtk::Box::new(Orientation::Horizontal, 0);
    b.set_layout_manager(Some(layout));
    b
}

/// A box with as many columns of `width` as fit, up to `most`.
pub fn columns(spacing: i32, most: i32, width: i32, even: bool) -> gtk::Box {
    let layout: Columns = glib::Object::new();
    layout.imp().spacing.set(spacing);
    layout.imp().most.set(most);
    layout.imp().width.set(width);
    layout.imp().even.set(even);
    let b = gtk::Box::new(Orientation::Vertical, 0);
    b.set_layout_manager(Some(layout));
    b
}
