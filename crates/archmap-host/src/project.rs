pub mod legacy;
pub mod maps;
pub mod recent;
use archmap_core::MapDocument;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub struct Project {
    pub requested_repo: Option<PathBuf>,
    pub revision: String,
    pub path: PathBuf,
    pub repo: PathBuf,
    pub source: PathBuf,
    pub key: PathBuf,
    pub doc: MapDocument,
    pub owners: Value,
    pub details: HashMap<String, Value>,
    pub map_file: String,
    pub map_owner: String,
    pub problems: Result<Vec<archmap_infra::check::Problem>, String>,
    roles: HashMap<String, String>,
}

impl Project {
    pub fn roles(&self) -> &HashMap<String, String> {
        &self.roles
    }
    /// The readable name of a role. Unknown roles keep their id.
    pub fn role_name<'a>(&'a self, id: &'a str) -> &'a str {
        self.roles.get(id).map_or(id, String::as_str)
    }
    pub fn refresh_role_names(&mut self) {
        self.roles = Self::display_roles(&self.doc);
    }

    fn display_roles(doc: &MapDocument) -> HashMap<String, String> {
        let team = archmap_core::team::profile(doc, None).unwrap_or_default();
        team["roles"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|role| {
                let mut role = role.clone();
                archmap_infra::i18n::role_shown(&mut role);
                Some((
                    role["id"].as_str()?.to_owned(),
                    role["label"].as_str()?.to_owned(),
                ))
            })
            .collect()
    }
    #[cfg(test)]
    pub fn open(path: &Path) -> Result<Self, String> {
        Self::open_bound(path, None)
    }
    pub fn is_overview(&self) -> bool {
        self.doc
            .extra
            .get("overview")
            .is_some_and(|overview| overview["kind"] == "source_tree")
    }

    pub fn overview_folder(&self, id: &str, folder: &str) -> Result<PathBuf, String> {
        let invalid = || archmap_infra::i18n::say("lib-workspace-mismatch-source-folder", &[]);
        let listed = self.doc.nodes().any(|node| {
            node.id == id
                && node
                    .extra
                    .get("folders")
                    .and_then(Value::as_array)
                    .is_some_and(|folders| folders.iter().any(|entry| entry == folder))
        });
        if !self.is_overview()
            || !listed
            || folder.contains(['\\', ':'])
            || folder
                .split('/')
                .any(|part| matches!(part, "" | "." | ".."))
        {
            return Err(invalid());
        }
        // Use the actual binding, never an absolute path supplied by the map. Reject
        // junctions or symlinks resolving outside this scope or back to its root.
        let parent = self.source.canonicalize().map_err(|_| invalid())?;
        let child = parent.join(folder).canonicalize().map_err(|_| invalid())?;
        if child == parent || !child.starts_with(&parent) || !child.is_dir() {
            return Err(invalid());
        }
        Ok(archmap_infra::Workspace::for_source(&child)?.source)
    }

    pub fn binding(&self) -> archmap_infra::Workspace {
        archmap_infra::Workspace {
            repo: self.repo.clone(),
            source: self.source.clone(),
        }
    }
    pub fn open_bound(path: &Path, repo_override: Option<&Path>) -> Result<Self, String> {
        let path = path.canonicalize().map_err(|e| e.to_string())?;
        let bytes = fs::read(&path).map_err(|e| e.to_string())?;
        let raw: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        let doc = MapDocument::deserialize(&raw).map_err(|e| e.to_string())?;
        let mut details = HashMap::new();
        for item in raw["stages"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|s| s["nodes"].as_array().into_iter().flatten())
            .chain(raw["modules"].as_array().into_iter().flatten())
        {
            if let Some(id) = item["id"].as_str() {
                details.insert(id.to_owned(), item.clone());
            }
        }
        let ws = archmap_infra::Workspace::bind(&path, &doc, repo_override)?;
        let key = if repo_override.is_some()
            && archmap_infra::Workspace::bind(&path, &doc, None)
                .ok()
                .is_none_or(|default| default.repo != ws.repo)
        {
            use sha2::{Digest, Sha256};
            path.join(format!(
                "workspace-{:x}",
                Sha256::digest(ws.repo.to_string_lossy().as_bytes())
            ))
        } else {
            path.clone()
        };
        let repo = ws.repo;
        let root = ws.source;
        let ids = details.keys().cloned().collect::<Vec<_>>();
        let ownership = archmap_core::team::Ownership::from_map(&doc)?;
        let owners = ownership.owners(&doc, &repo, &root, &ids);
        let real_repo = repo.canonicalize().map_err(|e| e.to_string())?;
        let local_map = path
            .strip_prefix(&real_repo)
            .ok()
            .map(|rel| rel.to_string_lossy().replace('\\', "/"));
        let map_owner = ownership
            .owner(local_map.as_deref().unwrap_or("docs/arch-map.json"))
            .to_owned();
        let map_file = local_map.unwrap_or_else(|| archmap_infra::worktree::EXTERNAL_MAP.into());
        let problems = archmap_infra::check::problems(&doc, &repo, &root);
        let revision = archmap_infra::map_edit::revision(&path, &bytes)?;
        if bytes != fs::read(&path).map_err(|e| e.to_string())? {
            return Err("读取期间地图已修改".into());
        }
        let roles = Self::display_roles(&doc);
        Ok(Self {
            map_file,
            map_owner,
            problems,
            roles,
            requested_repo: repo_override.map(|_| repo.clone()),
            revision,
            repo,
            source: root,
            key,
            owners,
            path,
            doc,
            details,
        })
    }
}

/// Where the settings are (one rule, shared with the command line and its MCP tools).
pub fn settings_path() -> PathBuf {
    archmap_infra::repo_group::file::settings_path()
}

#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Todo {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map: Option<archmap_runtime::run_host::MapWork>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub legacy_item: Option<legacy::Basket>,
    pub step: String,
    pub note: String,
    pub checked: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proposal: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub work: Option<BusinessItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BusinessItem {
    pub index: usize,
    pub item: archmap_core::business::BusinessWork,
    #[serde(default)]
    pub allowed_files: String,
}
impl Todo {
    pub fn includes(&self, id: &str) -> bool {
        if let Some(map) = &self.map {
            return map.steps.iter().any(|step| step == id);
        }
        if let Some(w) = &self.work {
            return w.item.targets.iter().any(|s| s == id);
        }
        self.legacy_item
            .as_ref()
            .map_or_else(|| self.step == id, |b| b.ids.iter().any(|s| s == id))
    }
    /// A change note is kept in two places. Both go to the agent, so both must change.
    pub fn rewrite(&mut self, note: String) -> Result<(), String> {
        if let Some(item) = &mut self.legacy_item {
            if item.difference.is_some() {
                return Err("这是已批准的地图变更，不能改写。请重新提交提案。".into());
            }
            item.note.clone_from(&note);
        }
        self.note = note;
        Ok(())
    }
    pub fn targets(&self) -> Vec<String> {
        if let Some(map) = &self.map {
            return map.steps.clone();
        }
        if let Some(b) = &self.legacy_item {
            return b.ids.clone();
        }
        self.work
            .as_ref()
            .map_or_else(|| vec![self.step.clone()], |w| w.item.targets.clone())
    }
}
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Density {
    Tags,
    #[default]
    Standard,
    All,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub view: Option<String>,
    pub selection: Vec<String>,
    pub details_open: Option<bool>,
    pub drawer_width: f32,
    pub density: Density,
    pub todos: Vec<Todo>,
    pub collapsed: BTreeSet<String>,
    pub dark: bool,
    pub reduce_motion: bool,
    pub chat: crate::chat::Conversation,
    pub role_colors: bool,
    pub roles: std::collections::BTreeMap<String, crate::dispatch::RoleSetting>,
    /// What the last order copied for an agent covers, so changes can be told in or out of it.
    pub order_scope: Option<OrderScope>,
}

/// The files an order covers, what it was called, and when it was copied (seconds since 1970).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct OrderScope {
    pub files: Vec<String>,
    pub label: String,
    pub at: u64,
}
impl Default for Prefs {
    fn default() -> Self {
        Self {
            view: None,
            selection: vec![],
            details_open: None,
            drawer_width: 380.,
            density: Default::default(),
            todos: Vec::new(),
            collapsed: BTreeSet::new(),
            dark: false,
            reduce_motion: false,
            chat: Default::default(),
            role_colors: false,
            roles: Default::default(),
            order_scope: None,
        }
    }
}

pub fn load_settings(path: &Path) -> io::Result<HashMap<PathBuf, Prefs>> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(io::Error::other),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(HashMap::new()),
        Err(e) => Err(e),
    }
}

pub fn save_settings(path: &Path, project: &Path, prefs: &Prefs) -> io::Result<()> {
    update_settings(path, |all| {
        all.insert(project.to_owned(), prefs.clone());
        Ok(())
    })
}

pub fn update_settings(
    path: &Path,
    edit: impl FnOnce(&mut HashMap<PathBuf, Prefs>) -> io::Result<()>,
) -> io::Result<()> {
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(dir)?;
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path.with_extension("lock"))?;
    lock.lock()?;
    let mut all = load_settings(path)?;
    edit(&mut all)?;
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    serde_json::to_writer_pretty(&mut file, &all)?;
    file.flush()?;
    file.as_file().sync_all()?;
    file.persist(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_rewritten_note_never_leaves_its_old_text_behind() {
        let mut todo = Todo {
            note: "old".into(),
            legacy_item: Some(legacy::Basket {
                ids: vec!["A1".into()],
                note: "old".into(),
                ..Default::default()
            }),
            ..Todo::default()
        };
        todo.rewrite("new".into()).unwrap();
        assert!(!serde_json::to_string(&todo).unwrap().contains("old"));
        todo.legacy_item.as_mut().unwrap().difference = Some(serde_json::json!({"key": "d1"}));
        assert!(todo.rewrite("changed".into()).is_err());
        assert_eq!(todo.note, "new");
    }
    #[test]
    fn project_settings_roundtrip_keeps_other_project() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("state");
        let a = Path::new("a/map.json");
        let b = Path::new("b/map.json");
        let p = Prefs {
            dark: true,
            ..Prefs::default()
        };
        save_settings(&file, a, &p).unwrap();
        save_settings(&file, b, &Prefs::default()).unwrap();
        let stored = load_settings(&file).unwrap();
        assert!(stored[a].dark && !stored[b].dark);
        fs::write(&file, "invalid").unwrap();
        assert!(save_settings(&file, a, &p).is_err());
        assert_eq!(fs::read(&file).unwrap(), b"invalid");
    }
}
