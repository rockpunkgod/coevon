//! What goes between steps: interfaces (from the project's configuration, then those the scanner found, most used first)
//! on the steps whose code uses them, and hand-offs (queues, topics, channels) written in one stage and read in another,
//! drawn as links and named on the stage that writes them.
use super::{
    code::Code,
    input::{Found, Input},
    names::{identifier_like, module_id},
};
use serde_json::{json, Value};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
};

/// Interfaces found by scanning, at most; the most used come first.
const MAX_FOUND_MODULES: usize = 24;
/// Links drawn for hand-offs between stages, at most.
const MAX_LINKS: usize = 20;

pub(super) struct Between {
    pub modules: Vec<Value>,
    pub links: Vec<Value>,
    /// The interfaces each step uses, as the step writes them ("sqlite3:用").
    step_modules: HashMap<String, BTreeSet<String>>,
    /// The hand-offs each stage writes for another, by stage id.
    handoff: BTreeMap<String, BTreeSet<String>>,
}

impl Between {
    /// `assigned` is the step each function went to.
    pub fn new(
        input: &Input,
        code: &Code,
        assigned: &[Option<String>],
        words: &super::Words,
    ) -> Self {
        let step_of =
            |file: &str, line: u64| code.around(file, line).and_then(|i| assigned[i].clone());

        let mut modules: Vec<Value> = input.imported.clone();
        let mut taken: HashSet<String> = modules
            .iter()
            .filter_map(|m| m["id"].as_str().map(str::to_owned))
            .collect();
        let known_names: HashSet<String> = modules
            .iter()
            .flat_map(|m| {
                let mut names = vec![m["name"].as_str().unwrap_or_default().to_lowercase()];
                names.extend(
                    m["match"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .map(str::to_lowercase),
                );
                names
            })
            .collect();
        let mut found: Vec<&Found> = input
            .interfaces
            .iter()
            .filter(|(_, name, uses)| {
                !uses.is_empty() && !known_names.contains(&name.to_lowercase())
            })
            .collect();
        found.sort_by_key(|t| (Reverse(t.2.len()), t.0.clone(), t.1.clone()));
        let mut step_modules: HashMap<String, BTreeSet<String>> = HashMap::new();
        for (kind, name, uses) in found.into_iter().take(MAX_FOUND_MODULES) {
            let id = module_id(name, &taken);
            taken.insert(id.clone());
            let shown: String = name.chars().take(60).collect();
            let mut module = json!({
                "id": id, "name": shown, "kind": kind, "group": kind,
                "what": words.say("first-map-module-found", &[("count", (uses.len() as i64).into())]),
            });
            if identifier_like(name) {
                module["match"] = json!([name]);
            }
            for (file, line) in uses {
                if let Some(step) = step_of(file, *line) {
                    step_modules
                        .entry(step)
                        .or_default()
                        .insert(format!("{id}:用"));
                }
            }
            modules.push(module);
        }

        // Hand-offs between stages: written in one, read in another.
        let stage_of_step = |step: &str| {
            step.trim_end_matches(|c: char| c.is_ascii_digit())
                .to_owned()
        };
        let mut links: Vec<Value> = Vec::new();
        let mut handoff: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (name, uses) in &input.handoffs {
            let side = |verbs: &[&str]| -> BTreeSet<String> {
                uses.iter()
                    .filter(|(verb, _, _)| verbs.contains(&verb.as_str()))
                    .filter_map(|(_, file, line)| step_of(file, *line))
                    .collect()
            };
            let (writers, readers) = (side(&["写", "建"]), side(&["读"]));
            for w in &writers {
                for r in &readers {
                    if stage_of_step(w) != stage_of_step(r) {
                        handoff
                            .entry(stage_of_step(w))
                            .or_default()
                            .insert(name.clone());
                        let link = json!({"from": w, "to": r, "label": name});
                        if links.len() < MAX_LINKS && !links.contains(&link) {
                            links.push(link);
                        }
                    }
                }
            }
        }
        Self {
            modules,
            links,
            step_modules,
            handoff,
        }
    }

    /// Writes onto the stages what they hand off, and onto the steps the interfaces they use.
    pub fn attach(&self, stages: &mut [Value], words: &super::Words) {
        for stage in stages.iter_mut() {
            let sid = stage["id"].as_str().unwrap_or_default().to_owned();
            if let Some(names) = self.handoff.get(&sid) {
                stage["handoff"] = words
                    .list(&names.iter().take(3).map(String::as_str).collect::<Vec<_>>())
                    .into();
            }
            for node in stage["nodes"].as_array_mut().into_iter().flatten() {
                let id = node["id"].as_str().unwrap_or_default().to_owned();
                if let Some(refs) = self.step_modules.get(&id) {
                    node["modules"] = json!(refs);
                }
            }
        }
    }
}
