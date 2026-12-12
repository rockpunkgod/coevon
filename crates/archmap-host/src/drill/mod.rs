//! Going down from the map: inside a step, a stage, a file or an interface, and from any function to what calls it and
//! what it calls. The window keeps the path the person took and asks for the last layer of it; the host works out what
//! that layer shows, folded and capped, and says where each thing came from. Nothing here is written to the map.
//!
//! How it is put together: `layers` works out what a layer shows (the algorithms), `watch` looks at what is being changed
//! in the background (a small state machine around Git), `marks` marks the changed functions on a layer, and this module
//! puts them together as the view the window gets, keeping the last layer while nothing it depends on changed.
mod layers;
mod marks;
mod watch;

pub use watch::{Watch, places};

use crate::Session;
use layers::{Ctx, MapPart, label, layer, owners};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

/// The last layer computed, kept while neither the index, the map nor the path changed: the view is rebuilt on every
/// turn of the loop, and a layer reads the whole map's code locations.
#[derive(Default)]
pub struct Cache(Mutex<Option<(String, Value)>>);

pub fn view(s: &Session) -> Value {
    let (Some(target), Some(p)) = (s.drill.last(), &s.project) else {
        return Value::Null;
    };
    let map = MapPart {
        doc: &p.doc,
        root: archmap_infra::map_code::root_of(&p.binding()),
    };
    let (state, problem) = s.facts.status();
    let path: Vec<_> = s
        .drill
        .iter()
        .map(|t| json!({"kind": t["kind"], "label": label(&map, t)}))
        .collect();
    if s.repos.map_only(&p.repo) {
        return json!({"path": path, "state": "failed", "problem": crate::repo_group::map_only()});
    }
    if p.is_overview() {
        return json!({"path": path, "state": "unavailable", "problem": archmap_infra::i18n::say("overview-no-index", &[])});
    }
    let mut out = json!({"path": path, "state": state});
    if let Some(problem) = problem {
        out["problem"] = problem.into();
    }
    let Some(index) = &s.facts.index else {
        return out;
    };
    let key = format!(
        "{:p}|{}|{}",
        Arc::as_ptr(index),
        p.revision,
        Value::Array(s.drill.clone())
    );
    let cached = s.drill_cache.0.lock().ok().and_then(|c| {
        c.as_ref()
            .filter(|(k, _)| *k == key)
            .map(|(_, v)| v.clone())
    });
    let layer = cached.unwrap_or_else(|| {
        let computed = owners(&map, index.as_ref())
            .and_then(|owners| {
                layer(
                    &map,
                    index.as_ref(),
                    &Ctx::new(&p.doc, &owners, &p.repo),
                    target,
                )
            })
            .unwrap_or_else(|e| json!({"problem": e}));
        if let Ok(mut c) = s.drill_cache.0.lock() {
            *c = Some((key, computed.clone()));
        }
        computed
    });
    match layer.get("problem").and_then(Value::as_str) {
        Some(problem) => out["problem"] = problem.into(),
        None => {
            let mut layer = layer;
            marks::mark(&mut layer, &s.drill_changes.latest());
            out["layer"] = layer;
        }
    }
    out
}

#[cfg(test)]
mod tests;
