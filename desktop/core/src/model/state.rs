//! What this window remembers: its own size and choices, and for each map the selection, page, panes and the note being
//! written. The to-do list, dispatch choices, conversations and recent projects belong to the background service.

use crate::json::{Map, Take};
use crate::records;
use serde_json::{Value, json};
use sha1::{Digest, Sha1};
use std::path::PathBuf;

/// Beside the background service's own state, so both move together.
pub fn base() -> PathBuf {
    if let Some(file) = std::env::var_os("ARCHMAP_DESKTOP_STATE")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
    {
        return file.parent().unwrap_or(&file).join("window");
    }
    let set = |k: &str| {
        std::env::var_os(k)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    let home = set("HOME").unwrap_or_else(std::env::temp_dir);
    if cfg!(target_os = "macos") {
        home.join("Library/Application Support/Coevon/window")
    } else {
        set("XDG_STATE_HOME")
            .unwrap_or_else(|| home.join(".local/state"))
            .join("coevon/window")
    }
}

records! {
    /// A required test's command as the person last saved it.
    SavedTest { program: String, args: Vec<String>, timeout: i64 }
}

#[derive(Clone, PartialEq, Debug)]
pub struct MapState {
    pub sel: Vec<String>,
    pub view: String,
    pub action: String,
    pub goals: Vec<String>,
    pub note: String,
    pub details: bool,
    pub pane_width: f64,
    pub all_edges: bool,
    pub overview: bool,
    pub tests: Map<SavedTest>,
}
impl Default for MapState {
    fn default() -> Self {
        MapState {
            sel: vec![],
            view: "guide".into(),
            action: "optimize".into(),
            goals: vec![],
            note: String::new(),
            details: true,
            pane_width: 400.0,
            all_edges: false,
            overview: false,
            tests: Map::new(),
        }
    }
}

fn read(file: &PathBuf) -> Option<serde_json::Map<String, Value>> {
    match serde_json::from_slice(&std::fs::read(file).ok()?).ok()? {
        Value::Object(o) => Some(o),
        _ => None,
    }
}
/// Written beside and moved into place, so a full disk never leaves half a file.
fn write(file: &PathBuf, value: &Value) {
    let beside = file.with_extension("new");
    let done = file
        .parent()
        .map(std::fs::create_dir_all)
        .is_some_and(|r| r.is_ok())
        && std::fs::write(&beside, value.to_string()).is_ok()
        && std::fs::rename(&beside, file).is_ok();
    if !done {
        let _ = std::fs::remove_file(&beside);
    }
}

fn file_for(map: &str) -> PathBuf {
    let digest = Sha1::digest(super::full(map).to_string_lossy().as_bytes());
    let name: String = digest.iter().take(8).map(|b| format!("{b:02x}")).collect();
    base().join("maps").join(name + ".json")
}

impl MapState {
    pub fn load(map: &str) -> Self {
        let mut s = MapState::default();
        let Some(mut f) = read(&file_for(map)) else {
            return s;
        };
        let mut get = |k: &str| f.get_mut(k).map(Value::take).unwrap_or_default();
        s.sel = Vec::take(get("sel"));
        let view = String::take(get("view"));
        s.view = match view.as_str() {
            "" => s.view,
            "guide" | "flow" | "graph" | "modules" | "todo" | "tasks" | "changes" | "team" => view,
            _ => "graph".into(),
        };
        let action = String::take(get("action"));
        if !action.is_empty() {
            s.action = action;
        }
        s.goals = Vec::take(get("goals"));
        s.note = String::take(get("note"));
        s.details = get("details").as_bool().unwrap_or(true);
        s.pane_width = get("pane_width")
            .as_f64()
            .filter(|w| (340.0..=640.0).contains(w))
            .unwrap_or(400.0);
        s.all_edges = bool::take(get("all_edges"));
        s.overview = bool::take(get("overview"));
        s.tests = Map::take(get("tests"));
        s
    }
    pub fn save(&self, map: &str) {
        let tests: serde_json::Map<String, Value> = self
            .tests
            .iter()
            .map(|(k, t)| {
                (
                    k.clone(),
                    json!({ "program": t.program, "args": t.args, "timeout": t.timeout }),
                )
            })
            .collect();
        write(
            &file_for(map),
            &json!({
                "sel": self.sel, "view": self.view, "action": self.action, "goals": self.goals, "note": self.note, "details": self.details,
                "pane_width": self.pane_width, "all_edges": self.all_edges, "overview": self.overview, "tests": tests,
            }),
        );
    }
}

#[derive(Clone, Debug)]
pub struct WindowState {
    pub width: i32,
    pub height: i32,
    pub maximized: bool,
    pub theme: String,
    /// "on" or "reduced" is the person's choice for this program; anything else follows the system.
    pub motion: String,
    pub requirements: bool,
    pub assembly: Option<String>,
    pub language: String,
    /// Tips already seen.
    pub tips: Vec<String>,
}

fn window_file() -> PathBuf {
    base().join("window.json")
}

impl WindowState {
    pub fn load() -> Self {
        let mut f = read(&window_file()).unwrap_or_default();
        let mut get = |k: &str| f.get_mut(k).map(Value::take).unwrap_or_default();
        WindowState {
            width: get("w").as_i64().unwrap_or(1360).clamp(400, 8000) as i32,
            height: get("h").as_i64().unwrap_or(860).clamp(320, 6000) as i32,
            maximized: bool::take(get("max")),
            theme: String::take(get("theme")),
            motion: String::take(get("motion")),
            requirements: get("requirements").as_bool().unwrap_or(true),
            assembly: Take::take(get("assembly")),
            language: String::take(get("language")),
            tips: Vec::take(get("tips")),
        }
    }
    pub fn save(&self) {
        write(
            &window_file(),
            &json!({
                "w": self.width, "h": self.height, "max": self.maximized, "theme": self.theme, "motion": self.motion,
                "requirements": self.requirements, "assembly": self.assembly, "language": self.language, "tips": self.tips,
            }),
        );
    }
}
