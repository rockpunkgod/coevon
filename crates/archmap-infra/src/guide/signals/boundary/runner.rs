//! Generate a bounded test file and data in a private worktree. Interpret only
//! numbered case outcomes, never process logs or precomputed agent results.
use super::{isolated, native, plan, Case, Signature, Target};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    env, fs,
    io::Write,
    path::{Path, PathBuf},
};

pub(super) fn program(repo: &Path, js: bool, supplied: Option<&Path>) -> Option<PathBuf> {
    let name = if js { "node.exe" } else { "python.exe" };
    let check = |path: &Path| {
        if !path.is_absolute() || !path.is_file() {
            return None;
        }
        let file = dunce::canonicalize(path).ok()?;
        if file.starts_with(repo) || !file.file_name()?.to_str()?.eq_ignore_ascii_case(name) {
            return None;
        }
        Some(file)
    };
    if let Some(path) = supplied {
        return check(path);
    }
    env::split_paths(&env::var_os("PATH")?)
        .filter(|p| p.is_absolute())
        .find_map(|dir| check(&dir.join(name)))
}

fn temporary(root: &Path, suffix: &str, data: &[u8]) -> Result<tempfile::NamedTempFile, String> {
    let mut file = tempfile::Builder::new()
        .prefix(".coevon-boundary-")
        .suffix(suffix)
        .tempfile_in(root)
        .map_err(|e| e.to_string())?;
    file.write_all(data)
        .and_then(|()| file.flush())
        .map_err(|e| e.to_string())?;
    Ok(file)
}

fn bind_js(
    root: &Path,
    slot: &str,
    bindings: BTreeMap<&str, Vec<(usize, &str)>>,
) -> Result<(), String> {
    for (file, names) in bindings {
        // The identifiers are simple, validated, top-level AST definitions.
        let path = root.join(file);
        let mut src = fs::read_to_string(&path).map_err(|e| e.to_string())?;
        for (index, name) in names {
            src.push_str(&format!(
                "\n;(globalThis[\"{slot}\"] ??= Object.create(null))[{index}] = {name};\n"
            ));
        }
        // Replace only the disposable copy, even if the file is a hard link.
        let tmp = temporary(root, ".tmp", src.as_bytes())?;
        tmp.persist(path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn valid(v: &Value) -> bool {
    v.as_object().is_some_and(|o| o.len() == 1)
        && (v.get("value").is_some_and(plan::scalar)
            || v["exception"].as_str().is_some_and(|s| {
                !s.is_empty() && s.len() <= 64 && s.chars().all(|c| c.is_alphanumeric() || c == '_')
            })
            || matches!(
                v["kind"].as_str(),
                Some("object" | "array" | "nonfinite" | "undefined" | "string" | "largeInteger")
            )
            || matches!(v["error"].as_str(), Some("load" | "timeout")))
}

fn collect(log: &str, marker: &str, ids: &[usize], success: bool, results: &mut [Value]) {
    let mut seen = std::collections::BTreeSet::new();
    for line in log
        .lines()
        .filter_map(|s| s.strip_prefix(marker))
        .filter(|s| s.len() < 2048)
    {
        if let Ok((i, v)) = serde_json::from_str::<(usize, Value)>(line) {
            if ids.binary_search(&i).is_err() {
                continue;
            }
            results[i] = if seen.insert(i) && valid(&v) {
                v
            } else {
                json!({"error":"output"})
            };
        }
    }
    for &i in ids {
        if !success || !seen.contains(&i) {
            results[i] = json!({"error":"output"});
        }
    }
}

pub(super) fn execute(
    root: &Path,
    targets: &[Target],
    signatures: &[Option<Signature>],
    cases: &[Case],
    programs: &[Option<PathBuf>; 2],
    compilers: &native::Compilers,
) -> Result<Vec<Value>, String> {
    let mut results = vec![Value::Null; cases.len()];
    native::execute(root, targets, signatures, cases, compilers, &mut results)?;
    for (runtime, program) in programs.iter().enumerate() {
        let js = runtime == 1;
        let mut bindings = BTreeMap::<_, Vec<_>>::new();
        let mut functions = Vec::new();
        let mut ids = vec![];
        for (index, t) in targets.iter().enumerate() {
            let Some(sig) = &signatures[index] else {
                continue;
            };
            if sig.native.is_some() || js != isolated::javascript(Path::new(&t.file)) {
                continue;
            }
            let mut tests = vec![];
            for (id, case) in cases.iter().enumerate().filter(|(_, c)| c.target == index) {
                if program.is_none() {
                    results[id] = json!({"error":"runtime"});
                    continue;
                }
                ids.push(id);
                tests.push(json!({"id":id, "args":case.args}));
            }
            if tests.is_empty() {
                continue;
            }
            if js {
                bindings
                    .entry(t.file.as_str())
                    .or_default()
                    .push((index, t.symbol.as_str()));
            }
            functions.push(json!({"index":index,"file":t.file,"symbol":t.symbol,"line":sig.line,"cases":tests}));
        }
        if functions.is_empty() {
            continue;
        }
        ids.sort_unstable();
        let (suffix, body) = if js {
            (".cjs", include_str!("run.cjs"))
        } else {
            (".py", include_str!("run.py"))
        };
        let suite = temporary(root, suffix, body.as_bytes())?;
        let filename = suite
            .path()
            .file_name()
            .unwrap()
            .to_str()
            .ok_or("Test path")?;
        let marker = format!("COEVON_{filename} ");
        let slot = format!("__coevon_{filename}");
        if js {
            bind_js(root, &slot, bindings)?;
        }
        let data = json!({"marker":marker,"slot":slot,"functions":functions});
        let manifest = temporary(
            root,
            ".json",
            &serde_json::to_vec(&data).map_err(|e| e.to_string())?,
        )?;
        let mut args = if js {
            vec![]
        } else {
            vec!["-I".to_string(), "-B".to_string()]
        };
        args.push(filename.to_owned());
        args.push(
            manifest
                .path()
                .file_name()
                .unwrap()
                .to_str()
                .ok_or("Case path")?
                .to_owned(),
        );
        let (success, log) =
            isolated::execute(root, program.as_ref().ok_or("Runtime unavailable")?, &args)?;
        collect(&log, &marker, &ids, success, &mut results);
    }
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn broken_missing_duplicate_or_wrong_group_is_not_success() {
        let mut rows = vec![Value::Null; 5];
        collect("secret\nR [0,{\"value\":1}]\nR [0,{\"value\":2}]\nR [1,{\"value\":null}]\nR [2,{\"value\":\"hi\",\"extra\":1}]\nR [4,{\"value\":5}]\n", "R ", &[0,1,2,3], true, &mut rows);
        for i in [0, 2, 3] {
            assert_eq!(rows[i]["error"], "output");
        }
        assert_eq!(rows[1], json!({"value":null}));
        assert!(rows[4].is_null());
        collect("R [4,{\"value\":5}]\n", "R ", &[4], false, &mut rows);
        assert_eq!(rows[4]["error"], "output");
    }
}
