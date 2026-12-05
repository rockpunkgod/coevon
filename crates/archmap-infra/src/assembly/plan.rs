//! The new project's map as an assembly plan, in fields older versions keep and ignore: on the map, `sources` (the
//! repositories modules come from); on a step, `from` (which repository, which step there, at which commit) and `plan`
//! (used as it is, reworked, or only as a reference; what to add and what to take out). A step taken from a source keeps
//! its code locations: once the agent has put that code in the new project, the map check finds them and the step has
//! landed.
use crate::i18n::say;
use serde_json::{json, Value};

/// How a module is used in the new project: the code, and its words' id.
pub const HOWS: [(&str, &str); 3] = [
    ("as_is", "how-as-is"),
    ("rework", "how-rework"),
    ("reference", "how-reference"),
];

/// A repository a module comes from, as the new project's map records it (no paths of this computer).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub name: String,
    pub url: Option<String>,
}

/// Puts a step of a source repository into the new project's map, under stage `stage` (made when it is not there yet),
/// as used as it is. Returns the new step's id.
pub fn add_step(
    map: &mut Value,
    source: &Source,
    commit: &str,
    node: &Value,
    stage: &str,
) -> Result<String, String> {
    let sources = map
        .as_object_mut()
        .ok_or(say("assembly-plan-new-project-s-map", &[]))?
        .entry("sources")
        .or_insert_with(|| json!([]));
    let list = sources
        .as_array_mut()
        .ok_or(say("assembly-plan-new-project-s-map", &[]))?;
    if !list.iter().any(|s| s["name"] == source.name.as_str()) {
        list.push(json!({"name": source.name, "url": source.url}));
    }
    let stages = map
        .as_object_mut()
        .ok_or(say("assembly-plan-new-project-s-map", &[]))?
        .entry("stages")
        .or_insert_with(|| json!([]))
        .as_array_mut()
        .ok_or(say("assembly-plan-new-project-s-map", &[]))?;
    if !stages.iter().any(|s| s["id"] == stage) {
        stages.push(
            json!({"id": stage, "name": say("asm-new-project", &[]), "main": true, "nodes": []}),
        );
    }
    let target = stages
        .iter_mut()
        .find(|s| s["id"] == stage)
        .ok_or(say("assembly-plan-there-s-no-such", &[]))?;
    let nodes = target["nodes"]
        .as_array_mut()
        .ok_or(say("assembly-plan-new-project-s-map", &[]))?;
    let mut n = 1;
    while nodes
        .iter()
        .any(|x| x["id"] == format!("{stage}{n}").as_str())
    {
        n += 1;
    }
    let id = format!("{stage}{n}");
    let mut step = json!({
        "id": id, "title": node["title"], "what": node["what"],
        "code": node["code"].clone(),
        "from": {"source": source.name, "step": node["id"], "commit": commit},
        "plan": {"how": "as_is", "add": "", "remove": ""},
    });
    if step["code"].is_null() {
        step["code"] = json!([]);
    }
    nodes.push(step);
    Ok(id)
}

/// Sets how a planned step is used, what to add and take out, and which of the functions it would take along are left
/// out (`file:name`).
pub fn set_plan(
    map: &mut Value,
    step: &str,
    how: &str,
    add: &str,
    remove: &str,
    drop: &[String],
) -> Result<(), String> {
    if !HOWS.iter().any(|(h, _)| *h == how) {
        return Err(say("assembly-plan-only-ways-use-are", &[]));
    }
    let node = map["stages"]
        .as_array_mut()
        .into_iter()
        .flatten()
        .flat_map(|s| s["nodes"].as_array_mut().into_iter().flatten())
        .find(|n| n["id"] == step)
        .ok_or_else(|| say("assembly-plan-new-project-s-map-2", &[("step", &step)]))?;
    if node.get("from").is_none() {
        return Err(say("assembly-plan-wasn-t-added-from", &[("step", &step)]));
    }
    node["plan"] = json!({"how": how, "add": add.trim(), "remove": remove.trim()});
    if !drop.is_empty() {
        node["plan"]["drop"] = json!(drop);
    }
    Ok(())
}

/// What the map says a planned step is.
pub fn how_said(how: &str) -> String {
    let id = HOWS
        .iter()
        .find(|(h, _)| *h == how)
        .map_or("how-as-is", |(_, id)| id);
    say(id, &[])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_from_a_source_carries_where_it_came_from_and_how_it_is_used() {
        let mut map = json!({"schema": 2, "project": "新板子", "stages": []});
        let source = Source {
            name: "motor-fw".into(),
            url: Some("https://example.invalid/fw.git".into()),
        };
        let node = json!({"id": "B3", "title": "PID 控制", "what": "按目标速度算占空比", "code": ["Core/Src/motor.c:pid_update"]});
        let id = add_step(&mut map, &source, "abc123", &node, "A").unwrap();
        assert_eq!(id, "A1");
        let again = add_step(&mut map, &source, "abc123", &node, "A").unwrap();
        assert_eq!(again, "A2");
        assert_eq!(map["sources"].as_array().unwrap().len(), 1);
        let step = &map["stages"][0]["nodes"][0];
        assert_eq!(
            step["from"],
            json!({"source": "motor-fw", "step": "B3", "commit": "abc123"})
        );
        assert_eq!(step["code"], json!(["Core/Src/motor.c:pid_update"]));
        set_plan(
            &mut map,
            "A1",
            "rework",
            "加一个积分限幅 ",
            "去掉串口打印",
            &["src/pid.py:clamp".into()],
        )
        .unwrap();
        assert_eq!(
            map["stages"][0]["nodes"][0]["plan"]["add"],
            "加一个积分限幅"
        );
        assert_eq!(
            map["stages"][0]["nodes"][0]["plan"]["drop"],
            json!(["src/pid.py:clamp"])
        );
        assert!(set_plan(&mut map, "A1", "rewrite", "", "", &[]).is_err());
        assert!(set_plan(&mut map, "A9", "as_is", "", "", &[]).is_err());
        // Older versions read it as an ordinary map.
        let doc: archmap_core::MapDocument = serde_json::from_value(map).unwrap();
        assert_eq!(doc.nodes().count(), 2);
    }
}
