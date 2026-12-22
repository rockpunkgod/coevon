use adw::prelude::*;
pub struct Details {
    pub root: gtk::Widget,
}
impl Details {
    pub fn new() -> Self {
        Details { root: gtk::Box::new(gtk::Orientation::Vertical, 0).upcast() }
    }
    pub fn refresh(&self) {}
    pub fn sync_composer(&self) {}
    pub fn open_tag(&self, _: &str) {}
    pub fn toggle(&self, _: usize) -> bool { false }
    pub fn focus_first(&self) {}
}
