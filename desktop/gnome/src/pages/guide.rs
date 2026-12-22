use adw::prelude::*;
pub struct GuidePage {
    pub root: gtk::Widget,
}
impl GuidePage {
    pub fn new() -> Self {
        GuidePage { root: gtk::Box::new(gtk::Orientation::Vertical, 0).upcast() }
    }
    pub fn refresh(&self) {}
    pub fn clear(&self) {}
    pub fn opened(&self) {}
    pub fn finish_trial(&self) {}
    pub fn diagnose_when_ready(&self) {}
}
