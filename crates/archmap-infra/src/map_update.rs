//! A map update an agent hands in: a whole new version of the map, written next to the map instead of over it. It is
//! compared with the map and split into items a person can take or leave one by one: the arrangement (which stages there
//! are, which steps are in them and in what order, their code and the links between them) as one item, and the words
//! (names and descriptions) of the map, of each stage, of each step and of each interface as one item each.
//!
//! Only what is named here ever comes from the agent. Taking the arrangement starts from the map as it is and brings over
//! just the arrangement; everything else a place has (its acceptance criteria, tests, anchors, interface configuration,
//! and the person's own record: history, what was retired, the draft note, the division of work, the rules) stays as it
//! was. Steps are known by their first code location and stages by the steps they hold, so a step keeps its identity when
//! the agent renames, moves or renumbers it, and a stage keeps its own when the agent inserts another before it.
use crate::i18n::say;
use serde_json::{Map, Value};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    path::{Path, PathBuf},
};

/// The words of each kind of place.
const MAP_WORDS: [&str; 2] = ["project", "summary"];
const STAGE_WORDS: [&str; 7] = [
    "name",
    "where",
    "handoff",
    "handoff_note",
    "states",
    "tag",
    "exit",
];
const STEP_WORDS: [&str; 7] = [
    "title", "what", "state", "timing", "group", "records", "settings",
];
const MODULE_WORDS: [&str; 4] = ["name", "what", "kind", "group"];
/// The arrangement of each kind of place. Nothing else is taken from an update.
const MAP_ARRANGEMENT: [&str; 8] = [
    "stages", "modules", "lanes", "systems", "links", "loops", "exits", "start",
];
const STAGE_ARRANGEMENT: [&str; 6] = ["id", "lane", "main", "parallel", "system", "nodes"];
const STEP_ARRANGEMENT: [&str; 3] = ["id", "code", "modules"];
const MODULE_ARRANGEMENT: [&str; 4] = ["id", "via", "code", "match"];
/// Lines of detail an arrangement item shows at most.
const DETAIL: usize = 30;

/// Where an agent hands in an update for a map: beside it, named after it.
pub fn proposal_path(map: &Path) -> PathBuf {
    let stem = map
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("arch-map");
    map.with_file_name(format!("{stem}.update.json"))
}

/// One thing the person can take or leave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub key: String,
    /// arrangement, map, stage, step or module
    pub kind: &'static str,
    pub title: String,
    pub before: Vec<String>,
    pub after: Vec<String>,
}

fn identity(step: &Value) -> Option<String> {
    step["code"][0]
        .as_str()
        .map(|c| c.trim().to_owned())
        .filter(|c| !c.is_empty())
}

fn stages(map: &Value) -> &[Value] {
    map.get("stages")
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn nodes(stage: &Value) -> &[Value] {
    stage
        .get("nodes")
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn modules(map: &Value) -> &[Value] {
    map.get("modules")
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn text<'a>(place: &'a Value, key: &str) -> &'a str {
    place.get(key).and_then(Value::as_str).unwrap_or_default()
}

/// Steps by identity, with the id of the stage they are in.
fn steps(map: &Value) -> BTreeMap<String, (&Value, String)> {
    let mut out = BTreeMap::new();
    for stage in stages(map) {
        for node in nodes(stage) {
            if let Some(key) = identity(node) {
                out.entry(key)
                    .or_insert((node, text(stage, "id").to_owned()));
            }
        }
    }
    out
}

/// Which stage of the map each stage of the update is (by index into each), told by the steps they hold: an agent may give
/// stages new letters or put a new one first. A stage of the update that shares no step with any stage of the map is new;
/// two empty stages with the same id are the same stage.
fn stage_pairs(current: &Value, proposed: &Value) -> HashMap<usize, usize> {
    let held = |map: &Value| -> Vec<HashSet<String>> {
        stages(map)
            .iter()
            .map(|s| nodes(s).iter().filter_map(identity).collect())
            .collect()
    };
    let (now, next) = (held(current), held(proposed));
    let mut candidates: Vec<(usize, bool, usize, usize)> = Vec::new();
    for (p, steps) in next.iter().enumerate() {
        for (c, was) in now.iter().enumerate() {
            let shared = steps.intersection(was).count();
            let same_id = text(&stages(proposed)[p], "id") == text(&stages(current)[c], "id");
            if shared > 0 || (same_id && steps.is_empty() && was.is_empty()) {
                candidates.push((shared, same_id, p, c));
            }
        }
    }
    candidates.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then(b.1.cmp(&a.1))
            .then(a.2.cmp(&b.2))
            .then(a.3.cmp(&b.3))
    });
    let (mut pairs, mut used) = (HashMap::new(), HashSet::new());
    for (_, _, p, c) in candidates {
        if !pairs.contains_key(&p) && used.insert(c) {
            pairs.insert(p, c);
        }
    }
    pairs
}

fn pick(place: &Value, fields: &[&str]) -> Map<String, Value> {
    fields
        .iter()
        .filter_map(|k| place.get(*k).map(|v| ((*k).to_owned(), v.clone())))
        .collect()
}

/// Sets these fields of a place to what they are in another (taking away those the other does not have).
fn set_fields(place: &mut Value, from: &Value, fields: &[&str]) {
    let Some(map) = place.as_object_mut() else {
        return;
    };
    for k in fields {
        match from.get(*k) {
            Some(v) => {
                map.insert((*k).to_owned(), v.clone());
            }
            None => {
                map.remove(*k);
            }
        }
    }
}

/// The arrangement of a map, to compare: only the fields that are arrangement, with steps and interfaces in the same way.
fn arrangement(map: &Value) -> Value {
    let mut out = Value::Object(pick(map, &MAP_ARRANGEMENT));
    if let Some(list) = out.get_mut("stages").and_then(Value::as_array_mut) {
        for stage in list.iter_mut() {
            let mut kept = Value::Object(pick(stage, &STAGE_ARRANGEMENT));
            if let Some(steps) = kept.get_mut("nodes").and_then(Value::as_array_mut) {
                for node in steps.iter_mut() {
                    *node = Value::Object(pick(node, &STEP_ARRANGEMENT));
                }
            }
            *stage = kept;
        }
    }
    if let Some(list) = out.get_mut("modules").and_then(Value::as_array_mut) {
        for module in list.iter_mut() {
            *module = Value::Object(pick(module, &MODULE_ARRANGEMENT));
        }
    }
    out
}

/// An empty text or list is no different from none at all.
fn meaningful(v: Option<&Value>) -> Option<&Value> {
    v.filter(|v| match v {
        Value::Null => false,
        Value::String(s) => !s.trim().is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
        _ => true,
    })
}

fn shown(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .map(|x| x.as_str().map_or_else(|| x.to_string(), str::to_owned))
            .collect::<Vec<_>>()
            .join(&say("list-sep", &[])),
        other => other.to_string(),
    }
}

/// Only what changes, side by side; a field the update empties says so.
fn changed(was: &Value, will: &Value, labels: &[(&str, String)]) -> (Vec<String>, Vec<String>) {
    let (mut before, mut after) = (Vec::new(), Vec::new());
    for (k, label) in labels {
        let (a, b) = (meaningful(was.get(*k)), meaningful(will.get(*k)));
        if a == b {
            continue;
        }
        if let Some(a) = a {
            before.push(say(
                "update-text",
                &[("label", &label), ("shown", &shown(a))],
            ));
        }
        match b {
            Some(b) => after.push(say(
                "update-text",
                &[("label", &label), ("shown", &shown(b))],
            )),
            None => after.push(say("update-cleared", &[("label", &label)])),
        }
    }
    (before, after)
}

fn words_differ(was: &Value, will: &Value, fields: &[&str]) -> bool {
    fields
        .iter()
        .any(|k| meaningful(was.get(*k)) != meaningful(will.get(*k)))
}

fn stage_labels() -> [(&'static str, String); 7] {
    [
        ("name", say("update-name", &[]).to_string()),
        ("where", say("update-where", &[]).to_string()),
        ("handoff", say("update-handoff", &[]).to_string()),
        ("handoff_note", say("update-handoff-note", &[]).to_string()),
        ("states", say("details-state", &[]).to_string()),
        ("tag", say("update-tag", &[]).to_string()),
        ("exit", say("graph-exit", &[]).to_string()),
    ]
}
fn step_labels() -> [(&'static str, String); 7] {
    [
        ("title", say("update-name", &[]).to_string()),
        ("what", say("update-what-does-now", &[]).to_string()),
        ("state", say("details-state", &[]).to_string()),
        ("timing", say("details-timing", &[]).to_string()),
        ("group", say("update-subheading", &[]).to_string()),
        ("records", say("details-records", &[]).to_string()),
        ("settings", say("details-settings-2", &[]).to_string()),
    ]
}
fn module_labels() -> [(&'static str, String); 4] {
    [
        ("name", say("update-name", &[]).to_string()),
        ("what", say("update-what-does", &[]).to_string()),
        ("kind", say("panels-kind", &[]).to_string()),
        ("group", say("update-group", &[]).to_string()),
    ]
}
fn map_labels() -> [(&'static str, String); 2] {
    [
        ("project", say("update-project-name", &[]).to_string()),
        ("summary", say("update-one-line-summary", &[]).to_string()),
    ]
}

/// The stages in a few lines, with how many steps each has.
fn outline(map: &Value) -> Vec<String> {
    let mut lines: Vec<String> = stages(map)
        .iter()
        .map(|s| {
            say(
                "update-text-2",
                &[
                    ("text", &text(s, "id")),
                    ("text2", &text(s, "name")),
                    ("steps", &(nodes(s).len())),
                    (
                        "as_bool",
                        &(if s["main"].as_bool() == Some(true) {
                            say("update-main-path", &[])
                        } else {
                            "".to_string()
                        }),
                    ),
                ],
            )
        })
        .collect();
    let count = |k: &str| map.get(k).and_then(Value::as_array).map_or(0, Vec::len);
    lines.push(say(
        "update-text-3",
        &[
            ("count", &count("links")),
            ("count2", &count("loops")),
            ("count3", &count("exits")),
            ("modules", &(modules(map).len())),
        ],
    ));
    lines
}

/// Everything the arrangement changes, place by place, in words: stages that came, went or were renumbered, steps that
/// moved, came, went or got other code, interfaces that came or went, and the links.
fn details(current: &Value, next: &Value) -> Vec<String> {
    let mut out = Vec::new();
    let pairs = stage_pairs(current, next);
    let matched: HashSet<usize> = pairs.values().copied().collect();
    for (p, stage) in stages(next).iter().enumerate() {
        match pairs.get(&p) {
            None => out.push(say(
                "update-new-stage",
                &[
                    ("text", &text(stage, "id")),
                    ("text2", &text(stage, "name")),
                ],
            )),
            Some(&c) => {
                let old = &stages(current)[c];
                if text(old, "id") != text(stage, "id") {
                    out.push(say(
                        "update-stage-renumbered-as",
                        &[
                            ("text", &text(old, "id")),
                            ("text2", &text(old, "name")),
                            ("text3", &text(stage, "id")),
                        ],
                    ));
                }
                let order = |s: &Value| nodes(s).iter().filter_map(identity).collect::<Vec<_>>();
                let (was, now) = (order(old), order(stage));
                let kept: Vec<&String> = now.iter().filter(|k| was.contains(k)).collect();
                let before: Vec<&String> = was.iter().filter(|k| now.contains(k)).collect();
                if kept != before {
                    out.push(say(
                        "update-order-steps-in-stage",
                        &[("text", &text(stage, "id")), ("text2", &text(old, "name"))],
                    ));
                }
                for k in ["lane", "main", "parallel", "system"] {
                    if old.get(k) != stage.get(k) {
                        out.push(say(
                            "update-stage-changed",
                            &[
                                ("text", &text(stage, "id")),
                                ("text2", &text(old, "name")),
                                ("k", &k),
                            ],
                        ));
                    }
                }
            }
        }
    }
    for (c, old) in stages(current).iter().enumerate() {
        if !matched.contains(&c) {
            out.push(say(
                "update-stage-removed",
                &[("text", &text(old, "id")), ("text2", &text(old, "name"))],
            ));
        }
    }
    let (was, now) = (steps(current), steps(next));
    let stage_name = |map: &Value, id: &str| {
        stages(map)
            .iter()
            .find(|s| text(s, "id") == id)
            .map_or("", |s| text(s, "name"))
            .to_owned()
    };
    for (key, (node, sid)) in &now {
        match was.get(key) {
            None => out.push(say(
                "update-new-step-in-stage",
                &[("text", &text(node, "title")), ("sid", &sid), ("key", &key)],
            )),
            Some((old, was_sid)) => {
                let moved_stage = pairs
                    .iter()
                    .find(|(p, _)| text(&stages(next)[**p], "id") == sid)
                    .map(|(_, c)| text(&stages(current)[*c], "id"));
                if moved_stage != Some(was_sid.as_str()) {
                    out.push(say(
                        "update-step-moved-from-stage",
                        &[
                            ("text", &text(old, "title")),
                            ("was_sid", &was_sid),
                            ("stage_name", &stage_name(current, was_sid)),
                            ("sid", &sid),
                            ("stage_name2", &stage_name(next, sid)),
                        ],
                    ));
                }
                if old.get("code") != node.get("code") {
                    out.push(say(
                        "update-step-code-locations-changed",
                        &[("text", &text(old, "title"))],
                    ));
                }
                if meaningful(old.get("modules")) != meaningful(node.get("modules")) {
                    out.push(say(
                        "update-step-interfaces-used-changed",
                        &[("text", &text(old, "title"))],
                    ));
                }
            }
        }
    }
    for (key, (old, sid)) in &was {
        if !now.contains_key(key) {
            out.push(say(
                "update-step-removed-was-in",
                &[("text", &text(old, "title")), ("sid", &sid)],
            ));
        }
    }
    let ids = |map: &Value| -> BTreeMap<String, Value> {
        modules(map)
            .iter()
            .map(|m| (text(m, "id").to_owned(), m.clone()))
            .collect()
    };
    let (mods_was, mods_now) = (ids(current), ids(next));
    for (id, m) in &mods_now {
        match mods_was.get(id) {
            None => out.push(say("update-new-interface", &[("text", &text(m, "name"))])),
            Some(old) => {
                if pick(old, &MODULE_ARRANGEMENT) != pick(m, &MODULE_ARRANGEMENT) {
                    out.push(say(
                        "update-interface-how-s-recognized",
                        &[("text", &text(old, "name"))],
                    ));
                }
            }
        }
    }
    for (id, old) in &mods_was {
        if !mods_now.contains_key(id) {
            out.push(say(
                "update-interface-removed",
                &[("text", &text(old, "name"))],
            ));
        }
    }
    for (k, label) in [
        ("links", say("update-links", &[])),
        ("loops", say("update-loops", &[])),
        ("exits", say("update-exits", &[])),
        ("lanes", say("update-lanes", &[])),
        ("systems", say("update-systems", &[])),
        ("start", say("update-start", &[])),
    ] {
        if meaningful(current.get(k)) != meaningful(next.get(k)) {
            out.push(say("update-changed", &[("label", &label)]));
        }
    }
    if out.len() > DETAIL {
        let more = out.len() - DETAIL;
        out.truncate(DETAIL);
        out.push(say("update-text-4", &[("more", &more)]));
    }
    out
}

/// The items an update brings, against the map as it is now. Taking one changes the map, so the list is worked out again.
pub fn items(current: &Value, proposed: &Value) -> Vec<Item> {
    let mut out = Vec::new();
    if arrangement(current) != arrangement(proposed) {
        // What the map would be, so the stages read as they would after taking it (their names stay until their own item).
        let mut next = current.clone();
        take_arrangement(&mut next, proposed);
        let mut after = outline(&next);
        after.push(String::new());
        after.extend(details(current, &next));
        out.push(Item {
            key: "arrangement".into(),
            kind: "arrangement",
            title: say("update-how-stages-steps-are", &[]),
            before: outline(current),
            after,
        });
    }
    if words_differ(current, proposed, &MAP_WORDS) {
        let (before, after) = changed(current, proposed, &map_labels());
        out.push(Item {
            key: "map".into(),
            kind: "map",
            title: say("update-map-s-name-summary", &[]),
            before,
            after,
        });
    }
    let pairs = stage_pairs(current, proposed);
    for (p, stage) in stages(proposed).iter().enumerate() {
        let Some(&c) = pairs.get(&p) else { continue };
        let old = &stages(current)[c];
        if words_differ(old, stage, &STAGE_WORDS) {
            let (before, after) = changed(old, stage, &stage_labels());
            out.push(Item {
                key: format!("stage:{}", text(old, "id")),
                kind: "stage",
                title: say(
                    "update-stage-name-description",
                    &[("text", &text(old, "id")), ("text2", &text(old, "name"))],
                ),
                before,
                after,
            });
        }
    }
    let now_steps = steps(current);
    for stage in stages(proposed) {
        for node in nodes(stage) {
            let Some(key) = identity(node) else { continue };
            let Some((old, _)) = now_steps.get(&key) else {
                continue;
            };
            if words_differ(old, node, &STEP_WORDS) {
                let (before, after) = changed(old, node, &step_labels());
                out.push(Item {
                    key: format!("step:{key}"),
                    kind: "step",
                    title: say(
                        "update-step-name-description",
                        &[("text", &text(old, "id")), ("text2", &text(old, "title"))],
                    ),
                    before,
                    after,
                });
            }
        }
    }
    let now_modules: HashMap<&str, &Value> = modules(current)
        .iter()
        .map(|m| (text(m, "id"), m))
        .collect();
    for module in modules(proposed) {
        let Some(old) = now_modules.get(text(module, "id")) else {
            continue;
        };
        if words_differ(old, module, &MODULE_WORDS) {
            let (before, after) = changed(old, module, &module_labels());
            out.push(Item {
                key: format!("module:{}", text(old, "id")),
                kind: "module",
                title: say(
                    "update-interface-name-description",
                    &[("text", &text(old, "name"))],
                ),
                before,
                after,
            });
        }
    }
    out
}

/// The arrangement from the update, on the map as it is: everything else each place has stays as it was. A new place comes
/// whole; a step whose code changed loses anchors that no longer match it (it is then checked by name, as code written by
/// hand is).
fn take_arrangement(current: &mut Value, proposed: &Value) {
    let pairs = stage_pairs(current, proposed);
    let old_stages: Vec<Value> = stages(current).to_vec();
    let old_steps: HashMap<String, Value> = steps(current)
        .into_iter()
        .map(|(k, (n, _))| (k, n.clone()))
        .collect();
    let old_modules: HashMap<String, Value> = modules(current)
        .iter()
        .map(|m| (text(m, "id").to_owned(), m.clone()))
        .collect();
    let mut next_stages = Vec::new();
    for (p, stage) in stages(proposed).iter().enumerate() {
        let mut merged = match pairs.get(&p) {
            Some(&c) => {
                let mut kept = old_stages[c].clone();
                set_fields(&mut kept, stage, &STAGE_ARRANGEMENT);
                kept
            }
            None => stage.clone(),
        };
        let mut steps_out = Vec::new();
        for node in nodes(stage) {
            let step = match identity(node).and_then(|k| old_steps.get(&k)) {
                Some(old) => {
                    let mut kept = old.clone();
                    set_fields(&mut kept, node, &STEP_ARRANGEMENT);
                    if old.get("code") != node.get("code") {
                        if let Some(m) = kept.as_object_mut() {
                            m.remove("anchors");
                        }
                    }
                    kept
                }
                None => node.clone(),
            };
            steps_out.push(step);
        }
        if let Some(m) = merged.as_object_mut() {
            m.insert("nodes".into(), Value::Array(steps_out));
        }
        next_stages.push(merged);
    }
    let next_modules: Vec<Value> = modules(proposed)
        .iter()
        .map(|module| match old_modules.get(text(module, "id")) {
            Some(old) => {
                let mut kept = old.clone();
                set_fields(&mut kept, module, &MODULE_ARRANGEMENT);
                if old.get("code") != module.get("code") {
                    if let Some(m) = kept.as_object_mut() {
                        m.remove("anchors");
                    }
                }
                kept
            }
            None => module.clone(),
        })
        .collect();
    let ids: Vec<Value> = next_stages
        .iter()
        .map(|s| Value::String(text(s, "id").to_owned()))
        .collect();
    set_fields(current, proposed, &MAP_ARRANGEMENT);
    let Some(map) = current.as_object_mut() else {
        return;
    };
    map.insert("stages".into(), Value::Array(next_stages));
    if proposed.get("modules").is_some() || map.contains_key("modules") {
        map.insert("modules".into(), Value::Array(next_modules));
    }
    // An agent's arrangement is not a person's look: a first map stays unlooked at, stage by stage.
    if let Some(draft) = map.get_mut("draft").and_then(Value::as_object_mut) {
        draft.insert("unreviewed".into(), Value::Array(ids));
    }
}

/// Takes one item into the map: the arrangement, or the words of one place.
pub fn take(current: &mut Value, proposed: &Value, key: &str) -> Result<(), String> {
    match key {
        "arrangement" => {
            if !proposed.is_object() {
                return Err(say("update-map-update-isn-t", &[]));
            }
            take_arrangement(current, proposed);
            Ok(())
        }
        "map" => {
            set_fields(current, proposed, &MAP_WORDS);
            Ok(())
        }
        _ => {
            if let Some(id) = key.strip_prefix("stage:") {
                let c = stages(current)
                    .iter()
                    .position(|s| text(s, "id") == id)
                    .ok_or(say("update-stage-no-longer-on", &[]))?;
                let pairs = stage_pairs(current, proposed);
                let p = pairs
                    .iter()
                    .find(|(_, cc)| **cc == c)
                    .map(|(p, _)| *p)
                    .ok_or(say("update-stage-no-longer-in", &[]))?;
                let from = stages(proposed)[p].clone();
                let place = current
                    .get_mut("stages")
                    .and_then(Value::as_array_mut)
                    .and_then(|s| s.get_mut(c))
                    .ok_or(say("update-stage-no-longer-on", &[]))?;
                set_fields(place, &from, &STAGE_WORDS);
                Ok(())
            } else if let Some(code) = key.strip_prefix("step:") {
                let from = steps(proposed)
                    .get(code)
                    .map(|(n, _)| (*n).clone())
                    .ok_or(say("update-step-no-longer-in", &[]))?;
                let place = current
                    .get_mut("stages")
                    .and_then(Value::as_array_mut)
                    .into_iter()
                    .flatten()
                    .flat_map(|s| {
                        s.get_mut("nodes")
                            .and_then(Value::as_array_mut)
                            .into_iter()
                            .flatten()
                    })
                    .find(|n| identity(n).as_deref() == Some(code))
                    .ok_or(say("update-step-no-longer-on", &[]))?;
                set_fields(place, &from, &STEP_WORDS);
                Ok(())
            } else if let Some(id) = key.strip_prefix("module:") {
                let from = modules(proposed)
                    .iter()
                    .find(|m| text(m, "id") == id)
                    .cloned()
                    .ok_or(say("update-interface-no-longer-in", &[]))?;
                let place = current
                    .get_mut("modules")
                    .and_then(Value::as_array_mut)
                    .into_iter()
                    .flatten()
                    .find(|m| text(m, "id") == id)
                    .ok_or(say("update-interface-no-longer-on", &[]))?;
                set_fields(place, &from, &MODULE_WORDS);
                Ok(())
            } else {
                Err(say("update-map-update-entry-isn", &[]))
            }
        }
    }
}

/// Takes the items one after another, each only if the map still passes `check` with it; says which could not be taken
/// and why. With no keys named, takes all of them (the arrangement first, since the words follow it).
pub fn take_all(
    current: &mut Value,
    proposed: &Value,
    keys: &[String],
    check: &dyn Fn(&Value) -> Result<(), String>,
) -> Vec<(String, String)> {
    let mut wanted: Vec<String> = if keys.is_empty() {
        items(current, proposed)
            .into_iter()
            .map(|i| i.key)
            .collect()
    } else {
        keys.to_vec()
    };
    wanted.sort_by_key(|k| k != "arrangement");
    let mut refused = Vec::new();
    for key in wanted {
        let mut next = current.clone();
        match take(&mut next, proposed, &key).and_then(|()| check(&next)) {
            Ok(()) => *current = next,
            Err(why) => refused.push((key, why)),
        }
    }
    // After the arrangement, places that were new or renumbered can have words of their own to take; with all asked for,
    // those come too.
    if keys.is_empty() {
        let tried: BTreeSet<String> = refused.iter().map(|(k, _)| k.clone()).collect();
        for item in items(current, proposed) {
            if tried.contains(&item.key) {
                continue;
            }
            let mut next = current.clone();
            if take(&mut next, proposed, &item.key)
                .and_then(|()| check(&next))
                .is_ok()
            {
                *current = next;
            }
        }
    }
    refused
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn draft() -> Value {
        json!({
            "schema": 2, "project": "shop", "repo": "R", "root": ".", "version": "草图",
            "summary": "由代码推出的草图：2 段、3 步，还没有人审过。",
            "team": {"roles": [{"id": "design", "owns": ["web/**"]}]}, "rules": "动手前先读 AGENTS.md",
            "stages": [
                {"id": "A", "name": "api", "lane": "main", "main": true, "nodes": [
                    {"id": "A1", "title": "handle", "what": "在 routes.py 第 1 行。", "code": ["src/api/routes.py:handle"],
                     "criteria": {"io": "收到订单"}},
                    {"id": "A2", "title": "reply", "what": "在 views.py 第 1 行。", "code": ["src/api/views.py:reply"]},
                ]},
                {"id": "B", "name": "core", "lane": "main", "main": true, "nodes": [
                    {"id": "B1", "title": "process", "what": "在 orders.py 第 1 行。", "code": ["src/core/orders.py:process"]},
                ]},
            ],
            "modules": [{"id": "sqlite3", "name": "sqlite3", "kind": "数据库", "group": "数据库", "what": "扫描认出它",
                         "config": {"file": "shop.db"}}],
            "lanes": [{"id": "main", "label": "主程序"}],
            "history": [], "draft": {"by": "code", "unreviewed": ["A", "B"]},
        })
    }

    /// What an agent hands back: Chinese names, descriptions, "reply" moved into a new third stage. It also drops the
    /// acceptance criteria, the interface's configuration, the team and the rules, and writes its own history and note.
    fn improved() -> Value {
        json!({
            "schema": 2, "project": "小店", "repo": "R", "root": ".", "version": "草图",
            "summary": "从下单到出结果。",
            "stages": [
                {"id": "A", "name": "接收请求", "lane": "main", "main": true, "nodes": [
                    {"id": "A1", "title": "解析请求", "what": "校验参数后交给订单处理。", "code": ["src/api/routes.py:handle"]},
                ]},
                {"id": "B", "name": "处理订单", "lane": "main", "main": true, "nodes": [
                    {"id": "B1", "title": "处理订单", "what": "算金额并保存。", "code": ["src/core/orders.py:process"]},
                ]},
                {"id": "C", "name": "回复", "lane": "main", "main": true, "nodes": [
                    {"id": "C1", "title": "生成回复", "what": "把结果写成页面。", "code": ["src/api/views.py:reply"]},
                ]},
            ],
            "modules": [{"id": "sqlite3", "name": "订单数据库", "kind": "数据库", "group": "数据", "what": "保存订单。"}],
            "lanes": [{"id": "main", "label": "主程序"}],
            "links": [{"from": "A1", "to": "B1", "label": "订单"}],
            "history": [{"at": "x", "ids": ["A1"]}], "draft": {"by": "agent", "unreviewed": []},
        })
    }

    fn keys(items: &[Item]) -> Vec<&str> {
        items.iter().map(|i| i.key.as_str()).collect()
    }

    #[test]
    fn an_update_comes_apart_into_the_arrangement_and_the_words_of_each_place() {
        let items = items(&draft(), &improved());
        assert_eq!(
            keys(&items),
            [
                "arrangement",
                "map",
                "stage:A",
                "stage:B",
                "step:src/api/routes.py:handle",
                "step:src/core/orders.py:process",
                "step:src/api/views.py:reply",
                "module:sqlite3",
            ]
        );
        let arrangement = &items[0];
        // The stages read as they would be: names stay until their own item is taken; the new stage comes with its own.
        assert!(
            arrangement
                .after
                .contains(&"A api：1 步（主路）".to_owned()),
            "{arrangement:?}"
        );
        assert!(
            arrangement
                .after
                .contains(&"C 回复：1 步（主路）".to_owned()),
            "{arrangement:?}"
        );
        assert!(
            arrangement.after.contains(&"新加 C 段「回复」".to_owned()),
            "{arrangement:?}"
        );
        assert!(
            arrangement
                .after
                .contains(&"步骤「reply」从 A 段「api」移到 C 段「回复」".to_owned()),
            "{arrangement:?}"
        );
        assert!(
            arrangement.after.contains(&"连接改了".to_owned()),
            "{arrangement:?}"
        );
        let step = &items[4];
        assert_eq!(step.title, "步骤 A1「handle」：名字和说明");
        assert_eq!(
            step.before,
            ["名字：handle", "现在怎么做：在 routes.py 第 1 行。"]
        );
        assert_eq!(
            step.after,
            ["名字：解析请求", "现在怎么做：校验参数后交给订单处理。"]
        );
    }

    #[test]
    fn words_alone_leave_the_arrangement_and_the_record_as_they_are() {
        let mut map = draft();
        take(&mut map, &improved(), "step:src/api/routes.py:handle").unwrap();
        take(&mut map, &improved(), "stage:B").unwrap();
        assert_eq!(map["stages"][0]["nodes"][0]["title"], "解析请求");
        assert_eq!(map["stages"][1]["name"], "处理订单");
        assert_eq!(
            map["stages"][0]["nodes"].as_array().unwrap().len(),
            2,
            "reply did not move"
        );
        assert_eq!(map["draft"]["by"], "code");
        let left = items(&map, &improved());
        assert!(!keys(&left).contains(&"step:src/api/routes.py:handle"));
        assert!(!keys(&left).contains(&"stage:B"));
        assert!(keys(&left).contains(&"arrangement"));
    }

    #[test]
    fn the_arrangement_brings_only_the_arrangement_and_keeps_everything_else_each_place_had() {
        let mut map = draft();
        take(&mut map, &improved(), "arrangement").unwrap();
        let stages: Vec<&str> = map["stages"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["id"].as_str().unwrap())
            .collect();
        assert_eq!(stages, ["A", "B", "C"]);
        // The moved step keeps its words; the new stage, which had none, takes the agent's.
        assert_eq!(map["stages"][2]["nodes"][0]["title"], "reply");
        assert_eq!(map["stages"][2]["name"], "回复");
        assert_eq!(map["stages"][0]["name"], "api");
        assert_eq!(map["links"].as_array().unwrap().len(), 1);
        // What the agent left out or wrote for itself stays the person's.
        assert_eq!(
            map["stages"][0]["nodes"][0]["criteria"],
            json!({"io": "收到订单"})
        );
        assert_eq!(map["modules"][0]["config"], json!({"file": "shop.db"}));
        assert_eq!(map["team"], draft()["team"]);
        assert_eq!(map["rules"], "动手前先读 AGENTS.md");
        assert_eq!(map["history"], json!([]));
        assert_eq!(
            map["draft"],
            json!({"by": "code", "unreviewed": ["A", "B", "C"]})
        );
        assert_eq!(map["project"], "shop");
        let left = items(&map, &improved());
        assert!(!keys(&left).contains(&"arrangement"));
        assert!(keys(&left).contains(&"step:src/api/views.py:reply"));
    }

    #[test]
    fn a_stage_keeps_its_own_words_when_the_agent_puts_a_new_one_before_it() {
        let mut proposed = draft();
        // A new stage first, and the old A and B renumbered B and C, each renamed.
        let mut stages = proposed["stages"].as_array().unwrap().clone();
        stages[0]["id"] = json!("B");
        stages[0]["name"] = json!("接收请求");
        stages[1]["id"] = json!("C");
        stages[1]["name"] = json!("处理订单");
        stages.insert(
            0,
            json!({"id": "A", "name": "启动", "lane": "main", "main": true, "nodes": [
            {"id": "A1", "title": "main", "what": "入口。", "code": ["app.py:main"]}]}),
        );
        proposed["stages"] = json!(stages);
        let found = items(&draft(), &proposed);
        let titles: Vec<&str> = found.iter().map(|i| i.title.as_str()).collect();
        assert!(titles.contains(&"A 段「api」：名字和说明"), "{titles:?}");
        let api = found.iter().find(|i| i.key == "stage:A").unwrap();
        assert_eq!(
            api.after,
            ["名字：接收请求"],
            "the words for the old A are the renumbered B's"
        );
        let mut map = draft();
        take(&mut map, &proposed, "stage:A").unwrap();
        assert_eq!(map["stages"][0]["name"], "接收请求");
        // After the arrangement, the old A is B and still has its own name until its item is taken.
        let mut map = draft();
        take(&mut map, &proposed, "arrangement").unwrap();
        assert_eq!(map["stages"][1]["id"], "B");
        assert_eq!(map["stages"][1]["name"], "api");
        assert!(items(&map, &proposed)
            .iter()
            .any(|i| i.key == "stage:B" && i.after == ["名字：接收请求"]));
    }

    #[test]
    fn a_step_whose_code_changes_loses_anchors_that_no_longer_match() {
        let mut map = draft();
        map["stages"][1]["nodes"][0]["anchors"] = json!([{"id": "a1", "kind": "symbol", "file": "src/core/orders.py", "symbol": "process"}]);
        let mut proposed = map.clone();
        proposed["stages"][1]["nodes"][0]["code"] =
            json!(["src/core/orders.py:process", "src/core/orders.py:total"]);
        take(&mut map, &proposed, "arrangement").unwrap();
        assert!(map["stages"][1]["nodes"][0].get("anchors").is_none());
        assert_eq!(
            map["stages"][1]["nodes"][0]["code"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
    }

    #[test]
    fn taking_everything_gives_the_agents_map_with_the_persons_record() {
        let mut map = draft();
        let refused = take_all(&mut map, &improved(), &[], &|_| Ok(()));
        assert!(refused.is_empty());
        assert!(items(&map, &improved()).is_empty());
        assert_eq!(map["project"], "小店");
        assert_eq!(map["stages"][2]["nodes"][0]["title"], "生成回复");
        assert_eq!(map["modules"][0]["name"], "订单数据库");
        assert_eq!(map["team"], draft()["team"]);
        assert_eq!(map["history"], json!([]));
        assert_eq!(
            map["draft"],
            json!({"by": "code", "unreviewed": ["A", "B", "C"]})
        );
    }

    #[test]
    fn an_item_the_check_refuses_is_not_taken_and_says_why() {
        let mut map = draft();
        let check = |m: &Value| {
            if m["stages"].as_array().is_some_and(|s| s.len() > 2) {
                Err("段 C 的代码位置找不到".to_owned())
            } else {
                Ok(())
            }
        };
        let refused = take_all(
            &mut map,
            &improved(),
            &["arrangement".into(), "stage:A".into()],
            &check,
        );
        assert_eq!(
            refused,
            [("arrangement".to_owned(), "段 C 的代码位置找不到".to_owned())]
        );
        assert_eq!(map["stages"].as_array().unwrap().len(), 2);
        assert_eq!(map["stages"][0]["name"], "接收请求");
    }

    #[test]
    fn an_emptied_field_says_so_and_empty_is_the_same_as_none() {
        let mut proposed = draft();
        proposed["stages"][0]["nodes"][0]["what"] = json!("");
        proposed["stages"][0]["nodes"][1]["state"] = json!("");
        let items = items(&draft(), &proposed);
        assert_eq!(
            keys(&items),
            ["step:src/api/routes.py:handle"],
            "an empty state is no change"
        );
        assert_eq!(items[0].after, ["现在怎么做：（清空）"]);
    }

    #[test]
    fn a_map_without_interfaces_gets_no_empty_list_of_them() {
        let mut map = draft();
        let mut proposed = improved();
        for m in [&mut map, &mut proposed] {
            m.as_object_mut().unwrap().remove("modules");
        }
        take(&mut map, &proposed, "arrangement").unwrap();
        assert!(map.get("modules").is_none());
        assert!(!keys(&items(&map, &proposed)).contains(&"arrangement"));
    }

    #[test]
    fn the_update_sits_beside_the_map() {
        assert_eq!(
            proposal_path(Path::new("D:/data/maps/shop-1/arch-map.json")),
            Path::new("D:/data/maps/shop-1/arch-map.update.json")
        );
    }
}
