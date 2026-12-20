//! The denominator comes from the source snapshot, independently of whether
//! the index found functions. Count only real locations and direct calls.
use super::{aside, code::Code};
use serde_json::{json, Value};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet, VecDeque},
};

/// The same direct edges as function drill-down, including repaired C and Rust calls.
/// Conditional transfers are separate suggestions and do not imply reachability.
pub(super) fn reached<'a>(code: &Code<'a>, assigned: &[Option<String>]) -> BTreeSet<&'a str> {
    let mut seen = vec![false; code.len()];
    let mut queue = VecDeque::new();
    for (i, step) in assigned.iter().enumerate() {
        if step.is_some() {
            seen[i] = true;
            queue.push_back(i);
        }
    }
    let mut files = BTreeSet::new();
    while let Some(i) = queue.pop_front() {
        files.insert(code.defs[i].file.as_str());
        for &c in code.callees[i]
            .iter()
            .chain(code.extra_callees.get(&i).into_iter().flatten())
        {
            if !seen[c] {
                seen[c] = true;
                queue.push_back(c);
            }
        }
    }
    files
}

/// Only count the steps that survived the final map check. A source file can
/// be present without a callable, e.g. a header of declarations.
pub(super) fn attach(map: &mut Value, code: &Code, mut assigned: Vec<Option<String>>) {
    let retained: BTreeSet<_> = map["stages"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|s| s["nodes"].as_array().into_iter().flatten())
        .filter_map(|n| n["id"].as_str())
        .collect();
    for step in &mut assigned {
        if step.as_deref().is_some_and(|id| !retained.contains(id)) {
            *step = None;
        }
    }
    let input = code.input;
    let indexed: BTreeSet<_> = code.weights.keys().map(String::as_str).collect();
    let files: BTreeSet<_> = input
        .source_files
        .iter()
        .map(String::as_str)
        .chain(indexed.iter().copied())
        .collect();
    let anchored: BTreeSet<_> = assigned
        .iter()
        .zip(&code.defs)
        .filter(|(step, _)| step.is_some())
        .map(|(_, f)| f.file.as_str())
        .collect();
    let covered = reached(code, &assigned);
    let mut left: BTreeMap<&str, usize> = BTreeMap::new();
    for f in files.difference(&covered) {
        let dir = f.rsplit_once('/').map_or("（仓库根目录）", |(d, _)| d);
        *left.entry(dir).or_default() += 1;
    }
    let mut left: Vec<_> = left.into_iter().collect();
    left.sort_by_key(|&(d, k)| (Reverse(k), d));
    let aside = aside::tally(&input.definitions, &input.others);
    let mut result = json!({
        "files": files.len(), "covered": covered.len(), "anchored": anchored.len(),
        "left": left.iter().take(8).map(|(d, k)| json!({"dir": d, "files": k})).collect::<Vec<_>>(),
        "left_dirs": left.len(),
        "aside": aside.iter().map(|(why, f)| json!({"why": why, "files": f.len()})).collect::<Vec<_>>(),
    });
    if !input.source_files.is_empty() {
        result["indexed"] = indexed.len().into();
        result["via_calls"] = (covered.len() - anchored.len()).into();
        result["without_functions"] = files.difference(&indexed).copied().collect();
        result["unreached"] = indexed.difference(&covered).copied().collect();
    }
    map["draft"]["coverage"] = result;
}
