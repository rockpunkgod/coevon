//! Side by side: a few similar steps from the group's repositories (found in the module library), to help pick which
//! one to use. For each: how big it is (files, functions, lines), the interfaces it uses, the steps of its own map it
//! takes from, whether tests name its functions, how many places call them, and when its code last changed. Read from
//! the map and the person's own Git (`git grep`, `git log`): no code index and no model, so it is quick across
//! repositories. Counts by name are approximate and said so.
use crate::i18n::say;
use archmap_core::{anchor_text::split_anchor, MapDocument};
use serde_json::{json, Value};
use std::{collections::BTreeSet, path::Path};

/// The facts of one step of a repository's map, for the comparison.
pub fn step_facts(repo: &Path, map: &Value, step: &str) -> Result<Value, String> {
    let node = map["stages"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|s| s["nodes"].as_array().into_iter().flatten())
        .find(|n| n["id"] == step)
        .ok_or(say("repo-group-compare-step-no-longer-on", &[]))?;
    let root = map["root"]
        .as_str()
        .unwrap_or(".")
        .trim_matches(['/', '\\']);
    let under_root = |file: &str| {
        if root.is_empty() || root == "." {
            file.to_owned()
        } else {
            format!("{root}/{file}")
        }
    };
    let mut files = BTreeSet::new();
    let mut functions = BTreeSet::new();
    for anchor in node["code"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        let (file, name) = split_anchor(anchor);
        if !file.is_empty() {
            files.insert(under_root(file).replace('\\', "/"));
        }
        // A method is found by its own name.
        if let Some(last) = name.rsplit(['.', ':']).next().filter(|n| !n.is_empty()) {
            functions.insert(last.to_owned());
        }
    }
    let lines: usize = files
        .iter()
        .filter_map(|f| std::fs::read_to_string(repo.join(f)).ok())
        .map(|t| t.lines().count())
        .sum();
    let interfaces: Vec<String> = node["modules"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(|m| m.split(':').next().unwrap_or(m).to_owned())
        .collect();
    let depends = takes_from(map, step);
    let (tests, callers) = named_elsewhere(repo, &files, &functions);
    let file_args: Vec<&str> = files.iter().map(String::as_str).collect();
    let mut log = vec!["log", "-1", "--format=%cs", "--"];
    log.extend(&file_args);
    let changed = (!files.is_empty())
        .then(|| crate::git::text(repo, &log).ok())
        .flatten()
        .filter(|d| !d.is_empty());
    Ok(json!({
        "files": files.len(), "functions": functions.len(), "lines": lines,
        "interfaces": interfaces, "dependsOn": depends,
        "tests": tests, "callers": callers, "changed": changed,
    }))
}

/// The steps of the same map a step takes from (its upstream on the map's own lines and links).
fn takes_from(map: &Value, step: &str) -> Vec<String> {
    let Ok(doc) = serde_json::from_value::<MapDocument>(map.clone()) else {
        return Vec::new();
    };
    let titles: std::collections::HashMap<&str, &str> = doc
        .stages
        .iter()
        .flat_map(|s| &s.nodes)
        .map(|n| (n.id.as_str(), n.title.as_str()))
        .collect();
    let mut out = Vec::new();
    for edge in doc.edges() {
        if edge.target == step && edge.source != step {
            if let Some(title) = titles.get(edge.source.as_str()) {
                let said = format!("{} {}", edge.source, title);
                if !out.contains(&said) {
                    out.push(said);
                }
            }
        }
    }
    out
}

/// Test files that name the step's functions, and how many lines elsewhere (not its own files, not tests) name them:
/// a rough count of the places that call it.
fn named_elsewhere(
    repo: &Path,
    own: &BTreeSet<String>,
    functions: &BTreeSet<String>,
) -> (Vec<String>, usize) {
    if functions.is_empty() {
        return (Vec::new(), 0);
    }
    let mut args = vec!["-c", "core.quotePath=false", "grep", "-n", "-w", "-F", "-I"];
    for f in functions {
        args.extend(["-e", f.as_str()]);
    }
    // No match is not a failure: it means nothing names them.
    let found = crate::git::text(repo, &args).unwrap_or_default();
    let mut tests = BTreeSet::new();
    let mut callers = 0;
    for line in found.lines() {
        let Some((file, _)) = line.split_once(':') else {
            continue;
        };
        let lower = file.to_lowercase();
        if lower.contains("test") || lower.contains("spec") {
            tests.insert(file.to_owned());
        } else if !own.contains(file) {
            callers += 1;
        }
    }
    (tests.into_iter().collect(), callers)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    fn git(dir: &Path, args: &[&str]) {
        let ok = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args(args)
            .status()
            .unwrap()
            .success();
        assert!(ok);
    }

    #[test]
    fn a_step_is_measured_from_its_map_and_its_repositorys_git() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        std::fs::create_dir_all(repo.join("src")).unwrap();
        std::fs::create_dir_all(repo.join("tests")).unwrap();
        std::fs::write(
            repo.join("src/pid.py"),
            "def pid_update(x):\n    return clamp(x)\n\n\ndef clamp(x):\n    return max(0, x)\n",
        )
        .unwrap();
        std::fs::write(
            repo.join("src/loop.py"),
            "from pid import pid_update\n\n\ndef tick():\n    return pid_update(1)\n",
        )
        .unwrap();
        std::fs::write(
            repo.join("tests/test_pid.py"),
            "from pid import pid_update\n\n\ndef test_it():\n    assert pid_update(1) == 1\n",
        )
        .unwrap();
        git(repo, &["init", "-q"]);
        git(repo, &["add", "-A"]);
        git(repo, &["commit", "-qm", "base"]);
        let map = json!({"root": ".", "stages": [{"id": "A", "name": "控制", "main": true, "nodes": [
            {"id": "A1", "title": "读传感器", "code": ["src/loop.py:tick"]},
            {"id": "A2", "title": "PID", "code": ["src/pid.py:pid_update", "src/pid.py:clamp"], "modules": ["pwm1:写"]},
        ]}]});
        let facts = step_facts(repo, &map, "A2").unwrap();
        assert_eq!(facts["files"], 1);
        assert_eq!(facts["functions"], 2);
        assert_eq!(facts["lines"], 6);
        assert_eq!(facts["interfaces"], json!(["pwm1"]));
        assert_eq!(facts["dependsOn"], json!(["A1 读传感器"]));
        assert_eq!(facts["tests"], json!(["tests/test_pid.py"]));
        // loop.py names it twice (the import and the call); its own file does not count.
        assert_eq!(facts["callers"], 2);
        assert!(facts["changed"].as_str().is_some_and(|d| d.len() == 10));
        assert!(step_facts(repo, &map, "Z9").is_err());
    }
}
