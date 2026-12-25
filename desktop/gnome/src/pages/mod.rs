//! The pages, made once and kept. Each reads what it shows from the app when it is told to look again.

pub mod activity;
pub mod agents;
mod blocked;
pub mod changes;
pub mod chat;
pub mod details;
pub mod drill;
pub mod flow;
pub mod graph;
pub mod guide;
pub mod list;
pub mod modules;
pub mod review;
pub mod roles;
pub mod signals;
pub mod tasks;
pub mod team;
pub mod todo;

use crate::model::map::MapData;
use adw::prelude::*;
use std::rc::Rc;

pub struct Pages {
    pub guide: guide::GuidePage,
    pub graph: graph::GraphPage,
    pub flow: flow::Flow,
    pub modules: modules::Modules,
    pub todo: todo::Todo,
    pub changes: changes::Changes,
    pub tasks: tasks::Tasks,
    pub team: team::Team,
    pub details: details::Details,
    pub chat: chat::Chat,
}

impl Pages {
    pub fn new() -> Self {
        Pages {
            guide: guide::GuidePage::new(),
            graph: graph::GraphPage::new(),
            flow: flow::Flow::new(),
            modules: modules::Modules::new(),
            todo: todo::Todo::new(),
            changes: changes::Changes::new(),
            tasks: tasks::Tasks::new(),
            team: team::Team::new(),
            details: details::Details::new(),
            chat: chat::Chat::new(),
        }
    }
    pub fn root(&self, view: &str) -> gtk::Widget {
        match view {
            "guide" => self.guide.root.clone(),
            "graph" => self.graph.root.clone().upcast(),
            "flow" => self.flow.root.clone(),
            "modules" => self.modules.root.clone(),
            "todo" => self.todo.root.clone(),
            "changes" => self.changes.root.clone(),
            "tasks" => self.tasks.root.clone(),
            _ => self.team.root.clone(),
        }
    }
    pub fn set_data(&self, d: &Rc<MapData>, keep: bool) {
        self.graph.set_data(d, keep);
    }
    pub fn refresh(&self, view: &str) {
        match view {
            "guide" => self.guide.refresh(),
            "graph" => self.graph.refresh(),
            "flow" => self.flow.refresh(),
            "modules" => self.modules.refresh(),
            "todo" => self.todo.refresh(),
            "changes" => self.changes.refresh(),
            "tasks" => self.tasks.refresh(),
            _ => self.team.refresh(),
        }
    }
    pub fn focus(&self, view: &str) {
        match view {
            "graph" => self.graph.focus(),
            "flow" => self.flow.focus(),
            "modules" => self.modules.focus(),
            other => {
                self.root(other).child_focus(gtk::DirectionType::TabForward);
            }
        }
    }
}
