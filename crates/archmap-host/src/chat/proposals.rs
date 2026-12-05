//! Turning a reviewed proposal into dispatch entries, and comparing its versions.
use super::{Conversation, Exchange, Mode};
use crate::project::{BusinessItem, Todo};
use serde_json::{Value, json};

impl Conversation {
    /// A direct review covers this version only. The manual basket keeps its own selection.
    pub fn dispatch_entries(&self, index: usize, basket: &[Todo]) -> Result<Vec<Todo>, String> {
        let turn = self.turns.get(index).ok_or("方案版本不存在")?;
        if self.latest_plan(turn.session, turn.mode) != Some(index) {
            return Err("已有新版方案，请重新审阅。".into());
        }
        let mut entries = Vec::new();
        match turn.mode {
            Mode::Business => {
                let plan = turn.plan.as_ref().ok_or("缺少业务方案")?;
                for (work_index, work) in plan.work.iter().enumerate() {
                    let mut item = basket
                        .iter()
                        .find(|item| {
                            item.proposal == Some(index)
                                && item.work.as_ref().is_some_and(|w| w.index == work_index)
                        })
                        .cloned()
                        .unwrap_or_else(|| Todo {
                            step: work.title.clone(),
                            note: plan.work_note(&turn.user, work_index).unwrap_or_default(),
                            proposal: Some(index),
                            turn: Some(turn.id.clone()),
                            work: Some(BusinessItem {
                                index: work_index,
                                item: work.clone(),
                                allowed_files: String::new(),
                            }),
                            ..Todo::default()
                        });
                    item.checked = true;
                    entries.push(item);
                }
            }
            Mode::Plan => {
                if turn.steps.is_empty() {
                    return Err("请加入上下文步骤并生成新版技术计划，再审阅派工。".into());
                }
                for step in &turn.steps {
                    entries.push(Todo {
                        step: step.clone(),
                        note: turn.response.clone(),
                        checked: true,
                        proposal: Some(index),
                        turn: Some(turn.id.clone()),
                        ..Todo::default()
                    });
                }
            }
            Mode::Ask => return Err("问答不提供派工。".into()),
        }
        Ok(entries)
    }
}

/// Lines that changed since the previous version. Both versions stay readable in full.
pub(super) fn diff(previous: &Exchange, current: &Exchange) -> Vec<Value> {
    let source = |t: &Exchange| {
        t.plan
            .as_ref()
            .and_then(|plan| serde_json::to_string_pretty(plan).ok())
            .unwrap_or_else(|| t.response.clone())
    };
    let (old_text, new_text) = (source(previous), source(current));
    let old: Vec<_> = old_text.lines().collect();
    let new: Vec<_> = new_text.lines().collect();
    let prefix = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
    let tail = old[prefix..]
        .iter()
        .rev()
        .zip(new[prefix..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let line =
        |added: bool, text: &str| json!({"added": added, "text": crate::task_info::display(text)});
    let removed = old[prefix..old.len() - tail]
        .iter()
        .map(|text| line(false, text));
    let added = new[prefix..new.len() - tail]
        .iter()
        .map(|text| line(true, text));
    removed.chain(added).collect()
}
