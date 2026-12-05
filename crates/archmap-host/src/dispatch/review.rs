//! The review the person sees before anything is handed out: per role, its files, tests, agent and reviewer. It can be
//! edited (a file on or off, a test added), says when it is ready, and gives each role's stage its input.
use super::RoleSetting;
use crate::project::Todo;
use archmap_infra::proposal::approval::Change;
use archmap_runtime::{
    Assignment, Plan,
    acceptance::AcceptanceItem,
    run_host::{MAP_CHECK, RequirementOrigin, Reviewer, StageInput},
};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
};

#[derive(Clone, PartialEq)]
pub struct Review {
    pub limits: archmap_runtime::limits::RunLimits,
    pub repo: PathBuf,
    pub map: PathBuf,
    pub branch: String,
    pub base: String,
    pub revision: String,
    pub entries: Vec<Todo>,
    pub(super) proposal: Option<usize>,
    pub(super) origins: BTreeMap<usize, Value>,
    pub(super) requirements: BTreeMap<usize, RequirementOrigin>,
    pub(super) acceptance: Vec<(Option<usize>, Vec<AcceptanceItem>)>,
    pub(super) map_material: Option<String>,
    pub(super) map_file: String,
    /// Stages that require this name independently of the map file being selected.
    pub(super) explicit_map_tests: BTreeSet<String>,
    pub(super) approved: Vec<Change>,
    pub(super) entry_roles: Vec<BTreeSet<String>>,
    pub assignments: BTreeMap<String, Assignment>,
    pub choices: BTreeMap<String, RoleSetting>,
    pub dirty: bool,
    pub blockers: Vec<String>,
    pub candidate_files: BTreeMap<String, BTreeSet<String>>,
    /// What each role is called, for the messages about it.
    pub(super) names: BTreeMap<String, String>,
}

impl Review {
    pub fn require_test(&mut self, role: &str, name: &str) -> Result<(), String> {
        let a = self.assignments.get_mut(role).ok_or("找不到这个角色。")?;
        if name == MAP_CHECK {
            self.explicit_map_tests.insert(role.into());
        }
        a.required_tests.insert(name.into());
        Ok(())
    }

    pub fn set_scope(&mut self, role: &str, file: String, on: bool) -> Result<(), String> {
        if !self
            .candidate_files
            .get(role)
            .is_some_and(|files| files.contains(&file))
        {
            return Err("这个文件不在可选范围内。".into());
        }
        let a = self.assignments.get_mut(role).ok_or("找不到这个角色。")?;
        if file == self.map_file {
            if on {
                a.required_tests.insert(MAP_CHECK.into());
            } else if !self.explicit_map_tests.contains(role) {
                a.required_tests.remove(MAP_CHECK);
            }
        }
        if on {
            a.files.insert(file);
        } else {
            a.files.remove(&file);
        }
        Ok(())
    }
    pub(super) fn plan(&self, id: &str) -> Plan {
        Plan {
            task: id.into(),
            base: self.base.clone(),
            map_revision: self.revision.clone(),
            branch: self.branch.clone(),
            assignments: self.assignments.clone(),
        }
    }
    pub fn readiness(&self) -> Result<(), String> {
        self.limits.validate()?;
        if self.map_material.is_some()
            && self
                .assignments
                .values()
                .filter(|a| a.files.contains(&self.map_file))
                .count()
                > 1
        {
            return Err("多个阶段都选中了这张地图，请从其他阶段移除地图或分别派工".into());
        }
        if self.dirty {
            return Err("项目里有未提交的改动。请先提交或撤销，再派工。".into());
        }
        if !self.blockers.is_empty() {
            return Err(self.blockers.join("\n"));
        }
        let known = |agent: &str| matches!(agent, "codex" | "claude" | "gemini");
        let name = |role: &str| self.names.get(role).map_or(role, String::as_str).to_owned();
        for (role, c) in &self.choices {
            let role = name(role);
            if !known(&c.provider) {
                return Err(format!("{role}：请选择实施用的 Agent。"));
            }
            if c.review_agent == "manual" {
                continue;
            }
            if !known(&c.review_agent) {
                return Err(format!("{role}：请选择验收方式。"));
            }
            if c.review_model.trim().is_empty() {
                return Err(format!("{role}：请填写验收模型，或改成人工验收。"));
            }
            if c.review_agent.trim() == c.provider.trim()
                && c.review_model.trim().eq_ignore_ascii_case(c.model.trim())
            {
                return Err(format!(
                    "{role}：验收和实施用了同一个模型，不算独立验收。请换一个验收模型，或改成人工验收。"
                ));
            }
        }
        if let Some((role, _)) = self.assignments.iter().find(|(_, a)| a.files.is_empty()) {
            return Err(format!("{}：请至少勾选一个允许修改的文件。", name(role)));
        }
        self.plan("review").validate()
    }
    pub fn stage_input(&self, stage: &str, role: &Assignment) -> StageInput {
        let choice = &self.choices[stage];
        let entries = self
            .entries
            .iter()
            .zip(&self.entry_roles)
            .filter_map(|(item, roles)| roles.contains(stage).then_some(item))
            .collect::<Vec<_>>();
        let mut material = json!({"entries":entries,"scope":role.files});
        let applicable: BTreeSet<_> = entries.iter().filter_map(|e| e.proposal).collect();
        if !applicable.is_empty() {
            material["proposal_versions"] = json!(
                applicable
                    .iter()
                    .filter_map(|id| self.origins.get(id))
                    .collect::<Vec<_>>()
            );
        }
        let mut prompt = format!(
            "已确认的范围与业务待办\n{}\n只在当前任务工作树实施，交付时列出改动和验证依据。",
            material
        );
        let map_work = entries.iter().find_map(|e| e.map.as_ref());
        if let Some(sections) = self.map_material.as_ref().filter(|_| map_work.is_some()) {
            prompt.push_str("\n本次只允许更新这张地图。");
            prompt.push_str(sections);
        }
        StageInput {
            map_check: role.files.contains(&self.map_file),
            map_work: map_work.cloned(),
            limits: self.limits,
            prompt,
            acceptance: self
                .acceptance
                .iter()
                .filter(|(id, _)| id.map_or(map_work.is_some(), |i| applicable.contains(&i)))
                .flat_map(|(_, items)| items.iter().cloned())
                .collect(),
            reviewer: Reviewer {
                provider: choice.review_agent.clone(),
                model: choice.review_model.clone(),
                effort: choice.review_effort.clone(),
            },
        }
    }
}
