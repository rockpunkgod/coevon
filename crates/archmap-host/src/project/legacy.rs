//! Lift per-project settings into the Rust workspace on first open. Legacy files remain read-only.
use super::{Prefs, Project, Todo};
use crate::dispatch::default_model;
use archmap_infra::i18n::say;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{io, path::Path};

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct Basket {
    pub ids: Vec<String>,
    pub action: String,
    pub goals: Vec<String>,
    pub note: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub difference: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approval: Option<String>,
}
fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}
fn provider(name: &str) -> Option<&'static str> {
    match name.trim().to_lowercase().as_str() {
        "claude" | "claude-code" | "claude code" => Some("claude"),
        "gemini" | "agy" | "antigravity" => Some("gemini"),
        "codex" => Some("codex"),
        _ => None,
    }
}
pub fn load(p: &Project, seed: &Path) -> io::Result<Prefs> {
    let mut prefs = Prefs::default();
    // An external map explicitly rebound to a different checkout has a different settings identity.
    if p.key != p.path {
        return Ok(prefs);
    }
    let base = match archmap_infra::app_state::data_dir() {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(prefs),
        base => base?,
    };
    let Some(v) = archmap_infra::app_state::read(seed, &base)? else {
        return Ok(prefs);
    };
    apply(&mut prefs, p, &v)?;
    Ok(prefs)
}
fn apply(prefs: &mut Prefs, p: &Project, v: &Value) -> io::Result<()> {
    prefs.view = v["view"].as_str().map(str::to_owned);
    prefs.selection = strings(&v["sel"])
        .into_iter()
        .filter(|i| p.details.contains_key(i))
        .collect();
    prefs.details_open = v["details"].as_bool();
    let mut draft = strings(&v["goals"]);
    if let Some(note) = v["note"].as_str().filter(|s| !s.is_empty()) {
        draft.push(note.into())
    }
    if !draft.is_empty() {
        if let Some(action) = v["action"].as_str().filter(|s| !s.is_empty()) {
            draft.insert(0, action.into());
        }
        prefs.chat.draft = draft.join("\n");
    }
    for data in v["basket"].as_array().into_iter().flatten() {
        let b: Basket = serde_json::from_value(data.clone()).map_err(io::Error::other)?;
        let mut detail = b.goals.clone();
        if !b.action.is_empty() {
            detail.insert(0, b.action.clone());
        }
        if !b.note.is_empty() {
            detail.push(b.note.clone());
        }
        if let Some(d) = &b.difference {
            detail.push(say("project-legacy-older-map-difference", &[("d", &d)]));
        }
        let title = if b.ids.is_empty() {
            say("project-legacy-older-do-item", &[]).to_owned()
        } else {
            b.ids.join(&say("list-sep", &[]))
        };
        prefs.todos.push(Todo {
            step: title,
            note: detail.join("\n"),
            checked: false,
            legacy_item: Some(b),
            ..Default::default()
        });
    }
    for agent in ["codex", "gemini", "claude"] {
        let dispatch = &v[format!("{agent}_dispatch")];
        let model = v[format!("{agent}_model")]
            .as_str()
            .filter(|s| !s.is_empty())
            .or_else(|| dispatch["model"].as_str().filter(|s| !s.is_empty()));
        if let Some(model) = model {
            let effort = v[format!("{agent}_efforts")][model]
                .as_str()
                .or_else(|| {
                    (dispatch["model"] == model)
                        .then(|| dispatch["effort"].as_str())
                        .flatten()
                })
                .unwrap_or("");
            prefs
                .chat
                .saved_models
                .insert(agent.into(), (model.into(), effort.into()));
        }
    }
    let chat = provider(v["chat_agent"].as_str().unwrap_or("")).unwrap_or("claude");
    prefs.chat.select_provider(chat);
    let roles = crate::dispatch::team(&p.doc).map_err(io::Error::other)?;
    let mut effective = roles.clone();
    for (id, r) in &mut effective {
        let requested = v["role_agents"]
            .as_object()
            .and_then(|items| items.iter().find(|(key, _)| key.eq_ignore_ascii_case(id)))
            .and_then(|(_, value)| value.as_str())
            .and_then(provider);
        let Some(agent) = requested.or_else(|| r["agent"].as_str().and_then(provider)) else {
            continue;
        };
        let changed = r["agent"] != agent;
        r["agent"] = agent.into();
        let d = &v[format!("{agent}_dispatch")];
        if let Some(model) = d["model"].as_str().filter(|s| !s.trim().is_empty()) {
            r["model"] = model.into();
            r["effort"] = d["effort"].as_str().unwrap_or("").into();
        } else if changed || r["model"].as_str().is_none_or(str::is_empty) {
            r["model"] = default_model(agent).into();
            r["effort"] = "xhigh".into();
        }
    }
    for id in effective.keys() {
        let setting = crate::dispatch::setting(prefs, &effective, id);
        prefs.roles.insert(id.clone(), setting);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "run with migration/oracle/app_state.py to read a real old-format AppState fixture"]
    fn reads_the_original_programs_saved_project() {
        let map = std::path::PathBuf::from(
            std::env::var_os("ARCHMAP_ORACLE_STATE_MAP").expect("oracle fixture"),
        );
        let p = Project::open(&map).unwrap();
        let imported = load(&p, &map).unwrap();
        assert_eq!(imported.view.as_deref(), Some("changes"));
        assert_eq!(imported.selection, ["A2", "A1"]);
        assert_eq!(imported.todos.len(), 2);
        let first = &imported.todos[0];
        assert_eq!(first.targets(), ["A1", "A2"]);
        assert!(first.includes("A2") && !first.checked);
        assert!(first.note.contains("更稳") && first.note.contains("核实交接"));
        let second = imported.todos[1].legacy_item.as_ref().unwrap();
        assert_eq!(second.approval.as_deref(), Some("historical-id"));
        assert!(second.difference.is_some());
        assert_eq!(imported.chat.provider, "gemini");
        assert_eq!(imported.chat.model, "chosen-model");
        assert_eq!(imported.chat.effort, "high");
        assert_eq!(
            imported.chat.saved_models["codex"],
            ("user-codex".into(), "medium".into())
        );
        assert_eq!(
            imported.chat.saved_models["claude"],
            ("user-claude".into(), "xhigh".into())
        );
        assert!(imported.chat.draft.contains("旧草稿"));
        assert_eq!(imported.roles["backend"].provider, "gemini");
        assert_eq!(imported.roles["backend"].model, "frozen-preference");
        let target = super::super::settings_path();
        super::super::save_settings(&target, &p.key, &imported).unwrap();
        let saved = super::super::load_settings(&target).unwrap();
        assert_eq!(saved[&p.key].todos, imported.todos);
        let recent =
            archmap_infra::app_state::recent(&archmap_infra::app_state::data_dir().unwrap())
                .unwrap();
        assert_eq!(recent.len(), 1);
        assert_eq!(std::fs::canonicalize(&recent[0]).unwrap(), p.path);
    }
}
