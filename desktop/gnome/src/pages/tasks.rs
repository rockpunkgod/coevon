use adw::prelude::*;
pub struct Tasks {
    pub root: gtk::Widget,
}
impl Tasks {
    pub fn new() -> Self {
        Tasks { root: gtk::Box::new(gtk::Orientation::Vertical, 0).upcast() }
    }
    pub fn refresh(&self) {}
    pub fn opened(&self) {}
    pub fn pick_stage(&self, _: &str, _: &str) {}
}
