//! Who does what: each role's agent, model, effort and reviewer, from the person's choices or else from the map's team,
//! and the team itself as the map describes it.
use crate::project::Prefs;
use archmap_infra::i18n::say;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RoleSetting {
    #[serde(default = "manual")]
    pub review_agent: String,
    #[serde(default)]
    pub review_model: String,
    #[serde(default)]
    pub review_effort: String,
    pub provider: String,
    pub model: String,
    pub effort: String,
    pub reviewer: String,
}
pub(super) fn manual() -> String {
    "manual".to_owned()
}
#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Field {
    Provider,
    Model,
    Effort,
    Reviewer,
    ReviewAgent,
    ReviewModel,
    ReviewEffort,
}
pub(crate) fn default_model(provider: &str) -> &'static str {
    archmap_core::team::default_model(provider)
}
impl RoleSetting {
    pub fn set(&mut self, field: Field, value: String) {
        match field {
            Field::Provider => {
                if self.provider != value {
                    self.model = default_model(&value).into();
                    self.effort = "xhigh".into();
                    self.provider = value;
                }
            }
            Field::Model => self.model = value,
            Field::Effort => self.effort = value,
            Field::Reviewer => self.reviewer = value,
            Field::ReviewAgent => {
                if self.review_agent != value {
                    self.review_model = default_model(&value).into();
                    self.review_effort = if value == "manual" {
                        String::new()
                    } else {
                        "xhigh".into()
                    };
                    self.review_agent = value;
                }
            }
            Field::ReviewModel => self.review_model = value,
            Field::ReviewEffort => self.review_effort = value,
        }
    }
}

pub(crate) fn team(doc: &archmap_core::MapDocument) -> Result<BTreeMap<String, Value>, String> {
    let team = archmap_core::team::profile(doc, None)?;
    let mut roles = BTreeMap::new();
    for role in team["roles"]
        .as_array()
        .ok_or(say("dispatch-roles-no-team-roles", &[]))?
    {
        roles.insert(
            role["id"]
                .as_str()
                .ok_or(say("dispatch-roles-role-has-no-id", &[]))?
                .to_owned(),
            role.clone(),
        );
    }
    Ok(roles)
}

pub(crate) fn setting(prefs: &Prefs, team: &BTreeMap<String, Value>, role: &str) -> RoleSetting {
    prefs.roles.get(role).cloned().unwrap_or_else(|| {
        let default = team.get(role);
        let provider = default.and_then(|d| d["agent"].as_str()).unwrap_or("");
        let model = default
            .and_then(|d| d["model"].as_str())
            .unwrap_or_else(|| default_model(provider));
        let reviewer = team
            .iter()
            .find(|(id, d)| id.as_str() != role && d["accepts"].as_str() == Some(role))
            .map(|(id, _)| id.as_str())
            .unwrap_or("human");
        let selected = team.get(reviewer).filter(|r| {
            r["agent"]
                .as_str()
                .is_some_and(|s| !default_model(s).is_empty())
        });
        RoleSetting {
            provider: provider.to_owned(),
            model: model.to_owned(),
            effort: default
                .and_then(|d| d["effort"].as_str())
                .unwrap_or("xhigh")
                .to_owned(),
            reviewer: reviewer.to_owned(),
            review_agent: selected
                .and_then(|r| r["agent"].as_str())
                .unwrap_or("manual")
                .into(),
            review_model: selected
                .and_then(|r| {
                    r["model"]
                        .as_str()
                        .or_else(|| r["agent"].as_str().map(default_model))
                })
                .unwrap_or("")
                .into(),
            review_effort: selected
                .and_then(|r| r["effort"].as_str())
                .unwrap_or(if selected.is_some() { "xhigh" } else { "" })
                .into(),
        }
    })
}
