//! What a first map is made of: the contract between reading a repository (`facts`) and composing its map (`compose`).
//! Composing needs nothing else, so it can be tried on facts made by hand or saved from a real repository.
use crate::facts::Function;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashSet;

/// A place in the code: file and line.
pub type At = (String, u64);
/// An interface the scanner recognised: kind, name, and where it is used.
pub type Found = (String, String, Vec<At>);
/// A hand-off object (queue, topic, channel): name, and each use's verb, file and line.
pub type Handoff = (String, Vec<(String, String, u64)>);

/// What a first map is made of. Paths are relative to the repository, with forward slashes.
#[derive(Default, Serialize, Deserialize)]
pub struct Input {
    pub project: String,
    pub repo: String,
    /// Folders of other people's code the repository names, each ending in `/`: its git submodules' paths.
    #[serde(default)]
    pub others: Vec<String>,
    /// Every definition the index knows; only functions, methods and constructors outside tests become steps.
    pub definitions: Vec<Function>,
    /// Calls between definitions, by their keys.
    pub calls: Vec<(String, String)>,
    /// Places the scanner recognised: what kind (入口, 中断, 任务/线程 …), file and line.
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
