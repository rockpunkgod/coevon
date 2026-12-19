//! Optional parts of Coevon on top of its core. The core is always there: the map, going below it, the first map, map
//! updates, the to-do list copied to any agent, what is being changed, and the MCP tools. An extension adds a workflow of
//! its own and stays out of sight until the person turns it on, for the whole program (it decides what the window has, so
//! it is not a per-project choice).
//!
//! The first extension is "strict", the strict workflow (business requirements and plans, review and dispatch, frozen
//! parameters, task worktrees, checks, item-by-item acceptance, merge and revert, usage limits, roles and models).
//!
//! The team extension lets a person configure an agent team, its handoffs and guardrails. It is off by default and has
//! its own switch so a person can use it independently of strict. Until T3 adds the window control, enable it in
//! extensions.json or use ARCHMAP_EXTENSIONS=team as the default when there is no settings file.
use archmap_infra::i18n::say;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{fs, path::PathBuf};

/// The extensions there are: name, and what the window calls it.
pub const ALL: [(&str, &str); 1] = [("strict", "严格流程")];

#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Extensions {
    pub strict: bool,
    pub team: bool,
    /// When the file was last read or written here, so a choice made in another window is seen.
    #[serde(skip)]
    seen: Option<std::time::SystemTime>,
}

impl Extensions {
    /// Kept beside the project settings, so a test's own settings folder has its own.
    fn path() -> PathBuf {
        crate::project::settings_path().with_file_name("extensions.json")
    }

    /// What the person chose; before they chose anything, `ARCHMAP_EXTENSIONS` (a comma-separated list, for tests and
    /// managed installs), else none.
    pub fn load() -> Self {
        let mut out: Self = match fs::read(Self::path()) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_default(),
            Err(_) => {
                let named = std::env::var("ARCHMAP_EXTENSIONS").unwrap_or_default();
                Self {
                    strict: named.split(',').any(|n| n.trim() == "strict"),
                    team: named.split(',').any(|n| n.trim() == "team"),
                    seen: None,
                }
            }
        };
        out.seen = Self::stamp();
        out
    }

    fn stamp() -> Option<std::time::SystemTime> {
        fs::metadata(Self::path()).and_then(|m| m.modified()).ok()
    }

    /// Reads the choice again when another window changed it.
    pub fn refresh(&mut self) {
        let now = Self::stamp();
        if now != self.seen {
            *self = Self::load();
        }
    }

    pub fn set(&mut self, name: &str, on: bool) -> Result<(), String> {
        // Publish the new permissions only after the atomic settings replacement succeeds.
        let mut staged = self.clone();
        match name {
            "strict" => staged.strict = on,
            "team" => staged.team = on,
            _ => return Err(say("extensions-no-such-extension", &[])),
        }
        staged
            .save()
            .map_err(|e| say("extensions-extension-settings-couldn-t", &[("e", &e)]))?;
        *self = staged;
        Ok(())
    }

    fn save(&mut self) -> Result<(), String> {
        let path = Self::path();
        let dir = path.parent().filter(|d| !d.as_os_str().is_empty());
        if let Some(dir) = dir {
            fs::create_dir_all(dir)
                .map_err(|e| format!("create extension settings directory: {e}"))?;
        }
        let mut file = tempfile::NamedTempFile::new_in(dir.unwrap_or(std::path::Path::new(".")))
            .map_err(|e| format!("create temporary extension settings: {e}"))?;
        serde_json::to_writer_pretty(&mut file, self)
            .map_err(|e| format!("write temporary extension settings: {e}"))?;
        file.persist(path)
            .map_err(|e| format!("replace extension settings: {}", e.error))?;
        self.seen = Self::stamp();
        Ok(())
    }

    /// For the window: each extension, what it is called, and whether it is on.
    pub fn view(&self) -> Value {
        json!({
            "strict": self.strict,
            "team": self.team,
            "all": ALL.iter().map(|(name, title)| json!({"name": name, "title": title})).collect::<Vec<_>>(),
        })
    }
}
