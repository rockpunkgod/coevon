//! Checking a first map the way the map check does: each code location before it goes on the map, and the whole map
//! after it is composed, taking out every step the check still refuses and everything that pointed at it.
use super::Words;
use crate::check;
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

/// Takes out of a composed map every step the map check still finds a problem with, so the first map passes the check.
pub(super) fn settle(
    mut map: Value,
    repo: &Path,
    source: &Path,
    words: &Words,
) -> Result<Value, String> {
    for _ in 0..3 {
        let doc = serde_json::from_value(map.clone())
            .map_err(|e| words.say("first-map-malformed", &[("problem", e.to_string().into())]))?;
        let problems = check::problems(&doc, repo, source)?;
        if problems.is_empty() {
            return Ok(map);
        }
        let bad: HashSet<String> = problems.iter().filter_map(|p| p.step.clone()).collect();
        if bad.is_empty() {
            let problems = problems
                .iter()
                .map(|p| p.text.as_str())
                .collect::<Vec<_>>()
                .join(&words.say("first-map-problems-sep", &[]));
            return Err(words.say("first-map-unchecked", &[("problems", problems.into())]));
        }
        drop_steps(&mut map, &bad, words);
        if map["stages"].as_array().is_none_or(Vec::is_empty) {
            return Err(words.say("first-map-none-passed", &[]));
        }
    }
    Err(words.say("first-map-still-problems", &[]))
}

/// Takes steps off a first map and everything that pointed at them: links, the start, stages left empty and the note of
/// which stages nobody has looked at; the summary counts again.
fn drop_steps(map: &mut Value, bad: &HashSet<String>, words: &Words) {
    let mut gone: HashSet<String> = bad.clone();
    for stage in map
        .get_mut("stages")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
    {
        if let Some(nodes) = stage.get_mut("nodes").and_then(Value::as_array_mut) {
            nodes.retain(|n| !n["id"].as_str().is_some_and(|id| bad.contains(id)));
            if nodes.is_empty() {
                gone.insert(stage["id"].as_str().unwrap_or_default().to_owned());
            }
        }
    }
    if let Some(stages) = map.get_mut("stages").and_then(Value::as_array_mut) {
        stages.retain(|s| s["nodes"].as_array().is_some_and(|n| !n.is_empty()));
    }
    let points_away = |v: &Value| v.as_str().is_some_and(|id| gone.contains(id));
    if let Some(links) = map.get_mut("links").and_then(Value::as_array_mut) {
        links.retain(|l| !points_away(&l["from"]) && !points_away(&l["to"]));
    }
    if map.get("start").is_some_and(points_away) {
        let first = map["stages"][0]["nodes"][0]["id"].clone();
        if let Some(m) = map.as_object_mut() {
            if first.is_string() {
                m.insert("start".into(), first);
            } else {
                m.remove("start");
            }
        }
    }
    if let Some(list) = map
        .get_mut("draft")
        .and_then(|d| d.get_mut("unreviewed"))
        .and_then(Value::as_array_mut)
    {
        list.retain(|v| !points_away(v));
    }
    let stages = map["stages"].as_array().map_or(0, Vec::len);
    let steps: usize = map["stages"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|s| s["nodes"].as_array().map_or(0, Vec::len))
        .sum();
    if let Some(m) = map.as_object_mut() {
        m.insert("summary".into(), words.summary(stages, steps).into());
    }
}

/// Whether a code location passes the map check, asked the way the check asks it. The check compares paths in the form
/// the standard library gives them (on Windows the long `\\?\` form), so the root is given in that form too.
pub(super) fn validator(repo: &Path) -> Result<impl FnMut(&str) -> bool, String> {
    let root = repo.canonicalize().map_err(|e| e.to_string())?;
    let mut read = HashMap::new();
    Ok(move |anchor: &str| {
        let mut missing = Vec::new();
        check::legacy_refs("草图", &[anchor.to_owned()], &root, &mut read, &mut missing).is_ok()
            && missing.is_empty()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn steps_the_check_refuses_take_their_links_start_and_note_with_them() {
        let mut map = json!({
            "summary": "由代码推出的草图：2 段、3 步，还没有人审过。", "start": "A1",
            "stages": [
                {"id": "A", "nodes": [{"id": "A1"}]},
                {"id": "B", "nodes": [{"id": "B1"}, {"id": "B2"}]},
            ],
            "links": [{"from": "A1", "to": "B1"}, {"from": "B1", "to": "B2"}],
            "draft": {"unreviewed": ["A", "B"]},
        });
        let mut english = map.clone();
        drop_steps(
            &mut english,
            &HashSet::from(["A1".to_owned(), "B2".to_owned()]),
            &Words::new("en"),
        );
        assert_eq!(
            english["summary"],
            "Draft worked out from the code: 1 stage, 1 step; nobody has reviewed it yet."
        );
        drop_steps(
            &mut map,
            &HashSet::from(["A1".to_owned(), "B2".to_owned()]),
            &Words::new("zh-CN"),
        );
        assert_eq!(
            serde_json::to_string(&map).unwrap(),
            r#"{"summary":"由代码推出的草图：1 段、1 步，还没有人审过。","start":"B1","stages":[{"id":"B","nodes":[{"id":"B1"}]}],"links":[],"draft":{"unreviewed":["B"]}}"#
        );
        assert_eq!(map["stages"].as_array().unwrap().len(), 1);
        assert_eq!(map["links"], json!([]));
        assert_eq!(map["start"], "B1");
        assert_eq!(map["draft"]["unreviewed"], json!(["B"]));
        assert_eq!(
            map["summary"],
            "由代码推出的草图：1 段、1 步，还没有人审过。"
        );
    }
}
