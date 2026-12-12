//! What a first map is made of: the contract between reading a repository (`facts`) and composing its map (`compose`).
//! Composing needs nothing else, so it can be tried on facts made by hand or saved from a real repository.
use crate::facts::Function;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashSet};

/// A place in the code: file and line.
pub type At = (String, u64);
/// An interface the scanner recognised: kind, name, and where it is used.
pub type Found = (String, String, Vec<At>);
/// A hand-off object (queue, topic, channel): name, and each use's verb, file and line.
pub type Handoff = (String, Vec<(String, String, u64)>);

/// A C callback's registration site. An initializer may have a type, object, or both.
#[derive(Debug, Serialize, Deserialize)]
pub enum RegistrationSite {
    Table {
        ty: Option<String>,
        object: Option<String>,
        owner: Option<String>,
    },
    Assignment {
        owner: String,
    },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Registration {
    pub file: String,
    pub line: u64,
    pub field: String,
    pub site: RegistrationSite,
}

/// What a first map is made of. Code paths are relative to the selected source folder, with forward slashes.
#[derive(Default, Serialize, Deserialize)]
pub struct Input {
    pub project: String,
    pub repo: String,
    /// A subsystem's known entry, by indexed definition key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preferred_start: Option<String>,
    /// Folders of other people's code the repository names, each ending in `/`: its git submodules' paths.
    #[serde(default)]
    pub others: Vec<String>,
    /// Source paths in the snapshot, including files with no indexed definitions.
    /// Older saved inputs only have the definitions as a lower bound.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub source_files: BTreeSet<String>,
    /// Every definition the index knows; only functions, methods and constructors outside tests become steps.
    pub definitions: Vec<Function>,
    /// Calls between definitions, by their keys.
    pub calls: Vec<(String, String)>,
    /// The subset of calls recovered inside C bodies. They enrich descriptions
    /// and drill results while the original calls continue to determine the map layout.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub adapter_calls: BTreeSet<(String, String)>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub exports: BTreeMap<String, String>,
    /// Transfers through function values, kept outside the graph used to choose steps.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hands_off: Vec<crate::facts::HandoffEdge>,
    /// The macro that invokes each startup function, keyed by definition.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub startup: BTreeMap<String, String>,
    /// Setup call title, file and line, keyed by the callback definition.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub armed: BTreeMap<String, (String, String, u64)>,
    /// External registration sites, keyed by the function they register.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub registrations: BTreeMap<String, Vec<Registration>>,
    /// Places the scanner recognised: what kind (入口, 启动, 中断, 任务/线程 …), file and line.
    pub contexts: Vec<(String, String, u64)>,
    /// Interfaces the scanner recognised: kind, name, and each use's file and line.
    pub interfaces: Vec<Found>,
    /// Hand-off objects (queues, topics, channels): name, and each use's verb, file and line.
    pub handoffs: Vec<Handoff>,
    /// Interface modules imported from the project's configuration, already in the map's form.
    pub imported: Vec<Value>,
    /// Definitions that are tests by how they are written (a test attribute, a Rust `#[cfg(test)]` module), by key.
    pub tests: HashSet<String>,
}
