//! How much of the code a first map reaches: the files with a step's code location, and the files reached from the
//! steps' functions by following calls (as far as going down from the map can go); which folders were left out, most
//! files first; and what was set aside on purpose, by why.
use super::{aside, code::Code, input::Input};
use serde_json::{json, Value};
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet, HashSet, VecDeque},
};

/// The map's coverage note. `assigned` is the step each function went to.
pub(super) fn of(
    input: &Input,
    code: &Code,
    stages: &[Value],
    assigned: &[Option<String>],
) -> Value {
    let files: BTreeSet<&str> = code.defs.iter().map(|f| f.file.as_str()).collect();
    let anchored: BTreeSet<&str> = stages
        .iter()
        .flat_map(|s| s["nodes"].as_array().cloned().unwrap_or_default())
        .flat_map(|n| n["code"].as_array().cloned().unwrap_or_default())
        .filter_map(|c| {
            c.as_str()
                .and_then(|c| c.split_once(':').map(|(f, _)| f.to_owned()))
        })
        .filter_map(|f| files.get(f.as_str()).copied())
        .collect();
    // From the steps' functions, following calls, as far as going down from the map can go.
    let mut reached: HashSet<usize> = (0..code.len()).filter(|&i| assigned[i].is_some()).collect();
    let mut queue: VecDeque<usize> = reached.iter().copied().collect();
    while let Some(i) = queue.pop_front() {
        for &c in &code.callees[i] {
            if reached.insert(c) {
                queue.push_back(c);
            }
        }
    }
    let covered: BTreeSet<&str> = anchored
        .iter()
        .copied()
        .chain(reached.iter().map(|&i| code.defs[i].file.as_str()))
        .collect();
    let mut left: BTreeMap<String, usize> = BTreeMap::new();
    for f in files.iter().filter(|f| !covered.contains(*f)) {
        let dir = f.rsplit_once('/').map_or("（仓库根目录）", |(d, _)| d);
        *left.entry(dir.to_owned()).or_default() += 1;
    }
    let mut left: Vec<(String, usize)> = left.into_iter().collect();
    left.sort_by_key(|(d, k)| (Reverse(*k), d.clone()));
    let aside = aside::tally(&input.definitions, &input.others);
    json!({
        "files": files.len(), "covered": covered.len(), "anchored": anchored.len(),
        "left": left.iter().take(8).map(|(d, k)| json!({"dir": d, "files": k})).collect::<Vec<_>>(),
        "left_dirs": left.len(),
        "aside": aside.iter().map(|(why, f)| json!({"why": why, "files": f.len()})).collect::<Vec<_>>(),
    })
}
