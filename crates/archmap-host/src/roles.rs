//! Project role defaults. A save only succeeds against the choices the user was shown.
use crate::{
    dispatch::{self, RoleSetting},
    project::{self, Prefs, Project},
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, io, path::Path};

type Choices = BTreeMap<String, RoleSetting>;

fn defaults(team: &BTreeMap<String, Value>) -> Choices {
    let base = Prefs::default();
    team.keys()
        .map(|id| (id.clone(), dispatch::setting(&base, team, id)))
        .collect()
}

pub fn view(p: &Project, prefs: &Prefs) -> Result<Value, String> {
    let team = dispatch::team(&p.doc)?;
    let defaults = defaults(&team);
    let roles: Vec<_> = team
        .iter()
        .map(|(id, role)| {
            json!({
                "id": id,
                "name": role["label"].as_str().unwrap_or(id),
                "duty": role["duty"],
                "value": dispatch::setting(prefs, &team, id),
                "default": defaults[id],
            })
        })
        .collect();
    Ok(json!({"roles": roles, "saved": prefs.roles}))
}

pub fn save(
    p: &Project,
    prefs: &Prefs,
    values: Choices,
    saved: Choices,
) -> Result<Choices, String> {
    commit(p, prefs, values, saved, &project::settings_path())
}

fn commit(
    p: &Project,
    current: &Prefs,
    values: Choices,
    saved: Choices,
    file: &Path,
) -> Result<Choices, String> {
    let defaults = defaults(&dispatch::team(&p.doc)?);
    let mut next = saved.clone();
    for (id, value) in values {
        match defaults.get(&id) {
            None => return Err(format!("项目里没有角色 {id}。")),
            // Defaults are not stored, so later changes to the map still reach this role.
            Some(default) if *default == value => {
                next.remove(&id);
            }
            Some(_) => {
                next.insert(id, value);
            }
        }
    }
    project::update_settings(file, |all| {
        let prefs = all.entry(p.key.clone()).or_insert_with(|| current.clone());
        if prefs.roles != saved {
            return Err(io::Error::other("分工已由其他窗口更新，请取消并重新打开。"));
        }
        prefs.roles = next.clone();
        Ok(())
    })
    .map_err(|e| e.to_string())?;
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dispatch::Field;

    #[test]
    fn saving_needs_current_choices_and_defaults_stay_unsaved() {
        let temp = tempfile::tempdir().unwrap();
        let map = temp.path().join("map.json");
        std::fs::write(&map,r#"{"project":"Empty","stages":[],"team":{"roles":[{"id":"text","agent":"gemini","label":"文案"}]}}"#).unwrap();
        let p = Project::open(&map).unwrap();
        let state = temp.path().join("state.json");
        let prefs = Prefs::default();
        let defaults = defaults(&dispatch::team(&p.doc).unwrap());
        assert!(defaults.contains_key("text"));
        let mut values = defaults.clone();
        values
            .get_mut("design")
            .unwrap()
            .set(Field::Provider, "gemini".into());

        let saved = commit(&p, &prefs, values.clone(), Choices::new(), &state).unwrap();
        assert_eq!(saved.keys().collect::<Vec<_>>(), ["design"]);
        assert_eq!(saved["design"].model, "gemini-4-neon");
        // A second window still holding the old choices must not overwrite them.
        assert!(commit(&p, &prefs, values, Choices::new(), &state).is_err());
        let stored = project::load_settings(&state).unwrap()[&p.key].clone();
        assert_eq!(stored.roles, saved);

        let reset = commit(&p, &stored, defaults.clone(), saved, &state).unwrap();
        assert!(reset.is_empty());
        let unknown = Choices::from([("missing".to_owned(), defaults["design"].clone())]);
        assert!(commit(&p, &stored, unknown, reset, &state).is_err());
    }
}
