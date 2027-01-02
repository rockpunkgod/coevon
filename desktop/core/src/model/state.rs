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
    set("XDG_STATE_HOME")
        .unwrap_or_else(|| home.join(".local/state"))
        .join("coevon/window")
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
/// A unique sibling keeps concurrent window saves from sharing a staging file.
fn write(file: &std::path::Path, value: &Value) -> std::io::Result<()> {
    use std::io::Write;
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let beside = file.with_extension(format!(
        "{}.{}.new",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let mut output = std::fs::File::create_new(&beside)?;
    let result = (|| {
        output.write_all(value.to_string().as_bytes())?;
        output.sync_all()?;
        drop(output);
        std::fs::rename(&beside, file)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(beside);
    }
    result
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StateError {
    Conflict,
    Unavailable,
}

impl From<std::io::Error> for StateError {
    fn from(_: std::io::Error) -> Self {
        Self::Unavailable
    }
}

fn file_for(map: &str) -> PathBuf {
    let digest = Sha1::digest(super::full(map).to_string_lossy().as_bytes());
    let name: String = digest.iter().take(8).map(|b| format!("{b:02x}")).collect();
    base().join("maps").join(name + ".json")
}

impl MapState {
    pub fn load(map: &str) -> Self {
        read(&file_for(map)).map(Self::parse).unwrap_or_default()
    }

    fn parse(mut f: serde_json::Map<String, Value>) -> Self {
        let mut s = MapState::default();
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
    fn snapshot(&self) -> Value {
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
        json!({
            "sel": self.sel, "view": self.view, "action": self.action, "goals": self.goals, "note": self.note, "details": self.details,
            "pane_width": self.pane_width, "all_edges": self.all_edges, "overview": self.overview, "tests": tests,
        })
    }

    /// A note, goals, action and selection make up one order. Navigation
    /// alone must never give another window's note a new target.
    fn merge(&self, saved: &Self, raw: Value) -> Result<Value, StateError> {
        let Value::Object(fields) = &raw else {
            return Err(StateError::Unavailable);
        };
        let mut disk = Self::parse(fields.clone());
        let draft =
            |a: &Self, b: &Self| a.note != b.note || a.action != b.action || a.goals != b.goals;
        let theirs = draft(&disk, saved);
        if draft(self, saved) {
            if theirs && (draft(self, &disk) || self.sel != disk.sel) {
                return Err(StateError::Conflict);
            }
            disk.sel.clone_from(&self.sel);
            disk.goals.clone_from(&self.goals);
            disk.note.clone_from(&self.note);
            disk.action.clone_from(&self.action);
        } else if !theirs && self.sel != saved.sel {
            disk.sel.clone_from(&self.sel);
        }
        if self.view != saved.view {
            disk.view.clone_from(&self.view);
        }
        if self.details != saved.details {
            disk.details = self.details;
        }
        if self.all_edges != saved.all_edges {
            disk.all_edges = self.all_edges;
        }
        if self.pane_width != saved.pane_width {
            disk.pane_width = self.pane_width;
        }
        if self.overview != saved.overview {
            disk.overview = self.overview;
        }
        for key in saved.tests.keys().chain(self.tests.keys()) {
            let old = saved.tests.get(key);
            let local = self.tests.get(key);
            let current = disk.tests.get(key);
            if local == old || local == current {
                continue;
            }
            if current != old {
                return Err(StateError::Conflict);
            }
            match local {
                Some(test) => {
                    disk.tests.insert(key.clone(), test.clone());
                }
                None => {
                    disk.tests.shift_remove(key);
                }
            }
        }
        let Value::Object(mut all) = raw else {
            unreachable!()
        };
        if let Value::Object(known) = disk.snapshot() {
            all.extend(known);
        }
        Ok(Value::Object(all))
    }

    pub fn save(&self, map: &str, saved: &mut Self) -> Result<(), StateError> {
        let file = file_for(map);
        if saved == self && file.is_file() {
            return Ok(());
        }
        if let Some(folder) = file.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let lock = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(file.with_extension("lock"))?;
        lock.try_lock().map_err(|_| StateError::Unavailable)?;
        let value = match std::fs::read(&file) {
            Ok(raw) => self.merge(
                saved,
                serde_json::from_slice(&raw).map_err(|_| StateError::Unavailable)?,
            )?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => self.snapshot(),
            Err(e) => return Err(e.into()),
        };
        write(&file, &value)?;
        saved.clone_from(self);
        Ok(())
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
    pub map_language: String,
    /// Tips already seen.
    pub tips: Vec<String>,
}

fn window_file() -> PathBuf {
    base().join("window.json")
}

impl WindowState {
    pub fn load() -> Self {
        Self::from_settings(read(&window_file()).unwrap_or_default())
    }

    fn from_settings(mut f: serde_json::Map<String, Value>) -> Self {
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
            map_language: get("mapLanguage")
                .as_str()
                .and_then(|saved| crate::tr::LANGUAGES.iter().find(|(code, _)| *code == saved))
                .map_or("auto", |(code, _)| *code)
                .to_owned(),
            tips: Vec::take(get("tips")),
        }
    }
    pub fn save(&self) {
        let _ = write(
            &window_file(),
            &json!({
                "w": self.width, "h": self.height, "max": self.maximized, "theme": self.theme, "motion": self.motion,
                "requirements": self.requirements, "assembly": self.assembly, "language": self.language,
                "mapLanguage": self.map_language, "tips": self.tips,
            }),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_language_follows_the_interface_unless_explicitly_saved() {
        let saved = |value: Value| {
            WindowState::from_settings(value.as_object().unwrap().clone()).map_language
        };
        assert_eq!(saved(json!({})), "auto");
        assert_eq!(saved(json!({"mapLanguage": "unknown"})), "auto");
        for code in ["auto", "en", "zh-CN", "es", "ru", "fr", "ar"] {
            assert_eq!(saved(json!({"mapLanguage": code})), code);
        }
    }

    #[test]
    fn navigation_preserves_the_other_windows_selection_and_draft() {
        let base = MapState::default();
        let written = MapState {
            note: "for A2".into(),
            sel: vec!["A2".into()],
            ..base.clone()
        };
        let local = MapState {
            view: "flow".into(),
            sel: vec!["A3".into()],
            ..base.clone()
        };
        let mut saved = written.snapshot();
        saved["future"] = json!("keep");
        let merged = local.merge(&base, saved).unwrap();
        assert_eq!(merged["note"], "for A2");
        assert_eq!(merged["sel"], json!(["A2"]));
        assert_eq!(merged["view"], "flow");
        assert_eq!(merged["future"], "keep");
        let edited = MapState {
            note: "for A3".into(),
            ..local.clone()
        };
        assert_eq!(edited.merge(&local, merged), Err(StateError::Conflict));
        assert_eq!(
            edited.merge(&local, Value::Null),
            Err(StateError::Unavailable)
        );
    }

    #[test]
    fn commands_merge_by_test_name_and_preserve_removals() {
        let mut base = MapState::default();
        let command = |name: &str| SavedTest {
            program: name.into(),
            args: vec!["a b".into()],
            timeout: 8,
        };
        base.tests.insert("old".into(), command("old"));
        let mut disk = base.clone();
        disk.tests.shift_remove("old");
        disk.tests.insert("lint".into(), command("lint"));
        let mut local = base.clone();
        local.tests.insert("build".into(), command("build"));
        let result = local.merge(&base, disk.snapshot()).unwrap();
        assert!(result["tests"].get("old").is_none());
        assert_eq!(result["tests"]["lint"]["program"], "lint");
        assert_eq!(result["tests"]["build"]["args"], json!(["a b"]));
        local.tests.insert("lint".into(), command("new"));
        assert_eq!(
            local.merge(&base, disk.snapshot()),
            Err(StateError::Conflict)
        );
    }
}
