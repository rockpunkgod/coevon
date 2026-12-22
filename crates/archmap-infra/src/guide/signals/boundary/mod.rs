//! Generate tests for the selected AST definitions only. Expected outcomes
//! come from independent evidence. Current outputs never become their own oracle.
mod agent;
mod assertions;
mod native;
mod plan;
mod runner;

use super::{
    isolated::{self, Target},
    programs::Tool,
    scan, Workspace,
};
use crate::{git, worktree};
use plan::{Case, Expectation, Signature};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    collections::BTreeSet,
    fs,
    io::Read,
    path::{Path, PathBuf},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    head: String,
    targets: Vec<Target>,
    #[serde(default)]
    compare: bool,
    agent: Option<agent::Config>,
    python: Option<PathBuf>,
    node: Option<PathBuf>,
    clang: Option<PathBuf>,
    rustc: Option<PathBuf>,
}

pub(super) fn native_source(file: &str) -> bool {
    native::Language::of(file).is_some()
}

fn source(root: &Path, file: &str) -> Option<String> {
    let path = root.join(file);
    if dunce::canonicalize(&path).ok()? != path || !path.is_file() {
        return None;
    }
    let f = fs::File::open(&path).ok()?;
    let mut text = String::new();
    f.take(1024 * 1024 + 1).read_to_string(&mut text).ok()?;
    (text.len() <= 1024 * 1024).then_some(text)
}

fn equivalent(expected: &Value, actual: &Value) -> bool {
    if let Some(k) = expected["kind"].as_str() {
        return match k {
            "integer" => actual["value"].is_i64() || actual["value"].is_u64(),
            "number" => actual["value"].is_number(),
            "boolean" => actual["value"].is_boolean(),
            "string" => actual["value"].is_string() || actual["kind"] == "string",
            _ => actual["kind"] == k,
        };
    }
    if let (Some(a), Some(b)) = (expected.get("value"), actual.get("value")) {
        if a == b {
            return true;
        }
        if a.is_number() && b.is_number() && (a.is_f64() || b.is_f64()) {
            return a.as_f64() == b.as_f64()
                && a.as_f64()
                    .is_some_and(|n| n.abs() <= 9_007_199_254_740_991.0);
        }
        return false;
    }
    expected == actual
}

fn comparable(outcome: &Value) -> bool {
    outcome.get("value").is_some()
        || outcome.get("exception").is_some()
        || matches!(outcome["kind"].as_str(), Some("undefined" | "Err"))
}

fn problem(outcome: &Value) -> Option<&'static str> {
    match outcome["exception"].as_str()? {
        "DivisionByZero" => Some("divzero"),
        "IntegerOverflow" => Some("overflow"),
        "InvalidShift" => Some("shift"),
        "NullDereference" => Some("nullaccess"),
        "Panic" | "Throw" => Some("panic"),
        _ => None,
    }
}

fn opposite_sign(expected: &Value, actual: &Value) -> bool {
    fn negative(outcome: &Value) -> Option<bool> {
        let value = &outcome["value"];
        if let Some(n) = value.as_f64() {
            return (n != 0.0).then_some(n < 0.0);
        }
        let a = value["val"].as_i64()?;
        let b = value["val2"].as_i64()?;
        match value["format"].as_str()? {
            "MICRO" | "NANO" if a != 0 || b != 0 => Some(a < 0 || b < 0),
            "FRACTIONAL" if a != 0 && b != 0 => Some((a < 0) ^ (b < 0)),
            "LOG2" if a != 0 => Some(a < 0),
            _ => None,
        }
    }
    negative(expected)
        .zip(negative(actual))
        .is_some_and(|(a, b)| a != b)
}

fn judge(
    case: &Case,
    sig: &Signature,
    actual: &Value,
    before: &Value,
    prior: Option<&str>,
) -> Value {
    let typed = sig.returns.map(|kind| Expectation {
        basis: "type",
        expected: json!({"kind":kind}),
        evidence: None,
    });
    let native = sig.native.is_some();
    let fault = native.then(|| problem(actual)).flatten();
    let prior_result = prior
        .filter(|_| comparable(before) && (!native || problem(before).is_none()))
        .map(|id| Expectation {
            basis: "previous",
            expected: before.clone(),
            evidence: Some(id.chars().take(10).collect()),
        });
    let explicit = case.expected.as_ref().filter(|v| {
        v.basis != "agent" || (v.evidence.is_some() && !(native && problem(&v.expected).is_some()))
    });
    let guard = fault.map(|_| Expectation {
        basis: "checked",
        expected: json!({"kind":"guarded"}),
        evidence: None,
    });
    let rule = explicit
        .or(prior_result.as_ref())
        .or(guard.as_ref())
        .or(typed.as_ref())
        .or(case.expected.as_ref());
    let warning = native && actual.get("warning").is_some();
    let status = if actual.is_null() || actual.get("error").is_some() {
        "blocked"
    } else if fault.is_some() {
        "failed"
    } else if let Some(rule) = rule {
        let matches = equivalent(&rule.expected, actual);
        if (rule.basis == "type"
            && (actual.get("exception").is_some() || case.args.iter().any(Value::is_null)))
            || (rule.basis == "agent" && rule.evidence.is_none())
            || (rule.expected["value"].is_string() && actual["kind"] == "string")
            || (rule.expected["value"].is_number() && actual["kind"] == "largeInteger")
            || (warning && matches && rule.basis == "previous")
        {
            "review"
        } else if matches {
            "passed"
        } else {
            "failed"
        }
    } else {
        "review"
    };
    let input: serde_json::Map<_, _> = sig
        .names
        .iter()
        .cloned()
        .zip(case.args.iter().cloned())
        .collect();
    let issue = fault.or_else(|| {
        if status == "failed" && rule.is_some_and(|r| opposite_sign(&r.expected, actual)) {
            Some("sign")
        } else if warning {
            Some("conversion")
        } else {
            None
        }
    });
    json!({"target":case.target,"category":case.category,"input":input,"issue":issue,
        "expected":rule.map(|e|&e.expected),"basis":rule.map(|e|e.basis).unwrap_or("unknown"),
        "evidence":rule.and_then(|e|e.evidence.as_ref()),"actual":actual,"status":status})
}

pub fn run(ws: &Workspace, input: &str) -> Result<Value, String> {
    let request: Request = serde_json::from_str(input).map_err(|e| e.to_string())?;
    let targets = &request.targets;
    if !(1..=16).contains(&targets.len())
        || targets.iter().collect::<BTreeSet<_>>().len() != targets.len()
    {
        return Err("Select 1..16 distinct functions".into());
    }
    worktree::clean(&ws.repo)?;
    let head = isolated::head(ws)?;
    if request.head != head {
        return Err("The selected commit changed. Analyze the chain again.".into());
    }
    let scope = ws
        .source
        .strip_prefix(&ws.repo)
        .map_err(|_| "WORKSPACE_MISMATCH")?;
    let prior = if request.compare {
        git::text(&ws.repo, &["rev-parse", "--verify", &format!("{head}^1")]).ok()
    } else {
        None
    };
    let compilers =
        native::Compilers::new(&ws.repo, request.clang.as_deref(), request.rustc.as_deref());
    let programs = [
        Tool::Python.find(&ws.repo, request.python.as_deref()),
        Tool::Node.find(&ws.repo, request.node.as_deref()),
    ];
    let report = isolated::checkout(ws, &head, |root| {
        isolated::validate_files(ws, root, targets.iter().map(|t| t.file.as_str()), None)?;
        let mut sigs = Vec::new();
        let mut cases = Vec::new();
        let mut skipped = vec![];
        for (index, t) in targets.iter().enumerate() {
            let text = source(root, &t.file).ok_or("Cannot read target from HEAD")?;
            let sig = plan::signature(t, &text, false)?;
            if let Some(sig) = &sig {
                cases.extend(plan::generate(index, sig));
            } else {
                skipped.push(index);
            }
            sigs.push(sig);
        }
        let mut proposals = 0;
        let mode = if let Some(config) = request.agent.as_ref().filter(|_| !cases.is_empty()) {
            match agent::generate(root, config, targets, &sigs, &mut cases) {
                Ok(n) if n > 0 => {
                    proposals = n;
                    "agent"
                }
                Ok(_) => "empty",
                Err(_) => "fallback",
            }
        } else {
            "local"
        };
        native::apply_iio_contract(root, scope, targets, &sigs, &mut cases);
        // Existing assertions win even for extra, project-specific agent cases.
        assertions::infer(root, scope, targets, &mut cases);
        let before = if let Some(id) = prior.as_deref().filter(|_| !cases.is_empty()) {
            isolated::checkout(ws, id, |base| {
                let old = targets
                    .iter()
                    .zip(&sigs)
                    .map(|(t, now)| {
                        let now = now.as_ref()?;
                        isolated::validate_files(ws, base, std::iter::once(t.file.as_str()), None)
                            .ok()?;
                        let sig = plan::signature(t, &source(base, &t.file)?, true).ok()??;
                        (sig.names == now.names && sig.native == now.native).then_some(sig)
                    })
                    .collect::<Vec<_>>();
                runner::execute(base, targets, &old, &cases, &programs, &compilers)
            })?
        } else {
            vec![Value::Null; cases.len()]
        };
        let results = runner::execute(root, targets, &sigs, &cases, &programs, &compilers)?;
        let rows = cases
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let sig = sigs[c.target]
                    .as_ref()
                    .expect("only callable targets have cases");
                judge(c, sig, &results[i], &before[i], prior.as_deref())
            })
            .collect::<Vec<_>>();
        let count = |s: &str| rows.iter().filter(|r| r["status"] == s).count();
        let failed = count("failed");
        let guard_failed = rows
            .iter()
            .filter(|r| r["status"] == "failed" && r["basis"] == "checked")
            .count();
        let blocked = count("blocked");
        let review = count("review");
        Ok(
            json!({"head":head,"previous":prior,"generator":mode,"proposals":proposals,
            "passed":count("passed"),"failed":failed,"guardFailed":guard_failed,"review":review,"blocked":blocked,
            "skipped":skipped,"cases":rows,"cleaned":true,
            "success":failed==0 && blocked==0 && review==0 && skipped.is_empty() && !rows.is_empty()}),
        )
    })?;
    if isolated::head(ws)? != head {
        return Err("The selected commit changed during the run.".into());
    }
    Ok(report)
}

#[cfg(test)]
mod tests;
