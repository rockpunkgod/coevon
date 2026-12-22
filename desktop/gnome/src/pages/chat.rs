use adw::prelude::*;
pub struct Chat {
    pub root: gtk::Widget,
}
impl Chat {
    pub fn new() -> Self {
        Chat { root: gtk::Box::new(gtk::Orientation::Vertical, 0).upcast() }
    }
    pub fn refresh(&self) {}
    pub fn changed(&self) {}
    pub fn save_draft(&self) {}
    pub fn selection_changed(&self) {}
    pub fn focus_input(&self) {}
}
