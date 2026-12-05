//! Frozen business criteria and their conclusions across the stages that own them.
use crate::{run_host::StageInput, StageReview};
use archmap_infra::i18n::say;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcceptanceItem {
    pub key: String,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Passed,
    Failed,
    NotApplicable,
    Unverifiable,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ItemVerdict {
    pub key: String,
    pub verdict: Verdict,
    pub reason: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Waiver {
    pub key: String,
    pub reason: String,
}

pub(crate) fn check_items(frozen: &[AcceptanceItem], items: &[ItemVerdict]) -> Result<(), String> {
    let expected: BTreeSet<_> = frozen.iter().map(|item| item.key.as_str()).collect();
    let mut seen = BTreeSet::new();
    for item in items {
        if !expected.contains(item.key.as_str()) {
            return Err(say("acceptance-review-verdict-includes-items", &[]));
        }
        if !seen.insert(item.key.as_str()) {
            return Err(say(
                "acceptance-item-verdict-given-twice",
                &[("key", &item.key)],
            ));
        }
        if item.reason.trim().is_empty() {
            return Err(say(
                "acceptance-item-enter-review-reason",
                &[("key", &item.key)],
            ));
        }
    }
    if let Some(key) = expected.difference(&seen).next() {
        return Err(say(
            "acceptance-item-review-verdict-missing",
            &[("key", &key)],
        ));
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemStatus {
    Passed,
    Failed,
    Open,
    NeedsReason,
    Waived,
}

pub struct Row<'a> {
    pub item: &'a AcceptanceItem,
    pub stages: Vec<(&'a str, Option<&'a ItemVerdict>)>,
}

impl Row<'_> {
    pub fn status(&self, signed: bool) -> ItemStatus {
        self.status_for(signed, |_| true)
    }

    pub fn status_for(&self, signed: bool, current: impl Fn(&str) -> bool) -> ItemStatus {
        let mut missing = false;
        let mut passed = false;
        for (stage, item) in &self.stages {
            match item.filter(|_| current(stage)).map(|v| v.verdict) {
                Some(Verdict::Failed) => return ItemStatus::Failed,
                None => missing = true,
                Some(Verdict::Passed) => passed = true,
                _ => {}
            }
        }
        if missing {
            ItemStatus::Open
        } else if passed {
            ItemStatus::Passed
        } else if signed {
            // The waiver and receipt are committed together. A new review clears the receipt.
            ItemStatus::Waived
        } else {
            ItemStatus::NeedsReason
        }
    }
}

pub fn rows<'a>(
    inputs: &'a BTreeMap<String, StageInput>,
    reviews: &'a BTreeMap<String, StageReview>,
) -> Vec<Row<'a>> {
    let mut rows = BTreeMap::new();
    for (stage, input) in inputs {
        let review = reviews.get(stage);
        for item in &input.acceptance {
            // Canonical positive decimal keys sort numerically by length then digits.
            let row = rows
                .entry((item.key.len(), &item.key))
                .or_insert_with(|| Row {
                    item,
                    stages: Vec::new(),
                });
            let verdict = review.and_then(|r| r.items.iter().find(|v| v.key == item.key));
            row.stages.push((stage.as_str(), verdict));
        }
    }
    rows.into_values().collect()
}

pub(crate) fn check_waivers(
    rows: &[Row<'_>],
    waivers: &[Waiver],
    signed: bool,
) -> Result<(), String> {
    let mut reasons = BTreeMap::new();
    for waiver in waivers {
        if reasons.insert(&waiver.key, waiver.reason.trim()).is_some() {
            return Err(say("acceptance-each-acceptance-condition-can", &[]));
        }
    }
    let mut problems = Vec::new();
    for row in rows {
        let key = &row.item.key;
        let reason = reasons.remove(key);
        let problem = match row.status(signed) {
            ItemStatus::Failed => say("acceptance-phase-judged-not-passed", &[]),
            ItemStatus::Open => say("acceptance-phase-still-has-no", &[]),
            ItemStatus::NeedsReason if reason.is_none_or(str::is_empty) => {
                say("acceptance-every-phase-judged-not", &[])
            }
            ItemStatus::Passed if reason.is_some() => say("acceptance-passed-no-sign-off", &[]),
            ItemStatus::Waived if reason.is_some() => {
                say("acceptance-signed-off-reason-recorded", &[])
            }
            _ => continue,
        };
        problems.push(say(
            "acceptance-item",
            &[("key", &key), ("problem", &problem)],
        ));
    }
    if !reasons.is_empty() {
        problems.push(say("acceptance-sign-off-reasons-include", &[]));
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
}
