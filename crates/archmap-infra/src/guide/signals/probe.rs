//! A deliberate, local test run. Static signal queries never enter this path.
use super::*;
use crate::{agents, git, worktree};
use serde::Deserialize;
use std::{
    io::{Read, Seek},
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
    time::Duration,
};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Target {
    file: String,
    symbol: String,
    line: usize,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    program: PathBuf,
    entry: String,
    targets: Vec<Target>,
}

fn validate(ws: &Workspace, r: &Request, checkout: &Path, js: bool) -> Result<(), String> {
    if !(1..=16).contains(&r.targets.len()) {
        return Err("Select 1..16 functions".into());
    }
    let root = ws
        .source
        .strip_prefix(&ws.repo)
        .map_err(|_| "WORKSPACE_MISMATCH")?;
    let listing = git::run(checkout, &["ls-files", "--cached", "-z"])?;
    let tracked: BTreeSet<_> = listing.split(|&b| b == 0).collect();
    for file in std::iter::once(&r.entry).chain(r.targets.iter().map(|t| &t.file)) {
        let path = Path::new(file);
        let valid = if js {
            matches!(
                path.extension().and_then(|v| v.to_str()),
                Some("js" | "cjs" | "mjs" | "ts" | "cts" | "mts")
            )
        } else {
            file.ends_with(".py")
        };
        if file.len() > 512
            || !valid
            || !tracked.contains(file.as_bytes())
            || !path.starts_with(root)
            || local_name(file).as_ref() != Some(file)
            || trace::dependency(file)
            || dunce::canonicalize(checkout.join(path)).ok().as_ref() != Some(&checkout.join(path))
            || !checkout.join(path).is_file()
        {
            return Err(
                "Expected tracked project files for the same runtime, relative to the repository"
                    .into(),
            );
        }
    }
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    let mut seen = BTreeSet::new();
    for (i, t) in r.targets.iter().enumerate() {
        if !seen.insert((&t.file, &t.symbol, t.line)) {
            return Err("Duplicate probe target".into());
        }
        let files = web::parse_files(
            checkout,
            &[(&t.file, t.file.rsplit('.').next().unwrap_or_default())],
            1024 * 1024,
            |f, s, e| scan::parse(f, s, e, ""),
        );
        if t.symbol.is_empty()
            || !files.get(&t.file).is_some_and(|f| {
                !f.incomplete
                    && f.blocks
                        .iter()
                        .filter(|b| b.name == t.symbol && b.start == t.line)
                        .count()
                        == 1
            })
        {
            return Err("Function not found at the selected position in HEAD".into());
        }
        groups
            .entry(&t.file)
            .or_default()
            .push((i, t.symbol.as_str(), t.line));
    }
    if js {
        use std::io::Write;
        for (file, targets) in groups {
            let path = checkout.join(file);
            let src = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
            let code = super::javascript::instrument(
                &src,
                file.rsplit('.').next().unwrap_or_default(),
                &targets,
            )?;
            let mut tmp = tempfile::NamedTempFile::new_in(checkout).map_err(|e| e.to_string())?;
            tmp.write_all(code.as_bytes()).map_err(|e| e.to_string())?;
            tmp.persist(path).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn collect(log: &str, count: usize, success: bool) -> Value {
    let mut samples = Vec::new();
    let mut remaining = None;
    let mut seen = BTreeSet::new();
    for line in log.lines() {
        if let Some(end) = line.strip_prefix("COEVON_END ") {
            remaining = end.parse::<usize>().ok();
        }
        if samples.len() >= 128 || line.len() > 32768 {
            continue;
        }
        if let Some(mut v) = line
            .strip_prefix("COEVON_SAMPLE ")
            .and_then(|s| serde_json::from_str::<Value>(s).ok())
        {
            if v["target"].as_u64().is_some_and(|i| i < count as u64)
                && v["input"].is_object()
                && v["order"].as_u64().is_some_and(|n| (1..=128).contains(&n))
                && (v["exception"].is_string() || v.get("output").is_some())
                && seen.insert(v["order"].as_u64().unwrap())
            {
                v.as_object_mut().unwrap().retain(|k, _| {
                    matches!(
                        k.as_str(),
                        "target" | "order" | "input" | "output" | "exception"
                    )
                });
                samples.push(v);
            }
        }
    }
    samples.sort_by_key(|s| s["order"].as_u64());
    let limited = remaining.is_none_or(|n| n == 0 || n != 128 - samples.len());
    let missing = (0..count)
        .filter(|&idx| !samples.iter().any(|v| v["target"] == idx))
        .collect::<Vec<_>>();
    json!({"success":success,"samples":samples,"limited":limited,"missing":missing,"cleaned":true})
}

pub fn run(ws: &Workspace, input: &str) -> Result<Value, String> {
    let r: Request = serde_json::from_str(input).map_err(|e| e.to_string())?;
    let program = r
        .program
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    let js = program.eq_ignore_ascii_case("node.exe");
    if !r.program.is_absolute()
        || !r.program.is_file()
        || !(js || program.eq_ignore_ascii_case("python.exe"))
    {
        return Err("Select the absolute path to python.exe or node.exe".into());
    }
    worktree::clean(&ws.repo)?;
    let head = git::text(&ws.repo, &["rev-parse", "--verify", "HEAD"])?;
    let scratch = tempfile::Builder::new()
        .prefix("coevon-probe-")
        .tempdir()
        .map_err(|e| e.to_string())?;
    let parent = dunce::canonicalize(scratch.path()).map_err(|e| e.to_string())?;
    if parent.starts_with(&ws.repo) {
        return Err("Temporary folder must be outside the checkout".into());
    }
    let checkout = parent.join("project");
    worktree::detached(&ws.repo, &checkout, &head)?;
    let result = (|| {
        validate(ws, &r, &checkout, js)?;
        let args = if js {
            vec![
                "-e".into(),
                include_str!("probe.js").into(),
                "--".into(),
                r.entry.clone(),
            ]
        } else {
            vec![
                "-I".into(),
                "-B".into(),
                "-c".into(),
                include_str!("probe.py").into(),
                json!([r.entry, r.targets]).to_string(),
            ]
        };
        let mut log = tempfile::tempfile().map_err(|e| e.to_string())?;
        let status = agents::run_isolated_test(
            &checkout,
            &r.program,
            &args,
            Duration::from_secs(30),
            &AtomicBool::new(false),
            log.try_clone().map_err(|e| e.to_string())?,
        )?;
        log.rewind().map_err(|e| e.to_string())?;
        let mut bytes = Vec::new();
        log.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        Ok(collect(
            &String::from_utf8_lossy(&bytes),
            r.targets.len(),
            status.success(),
        ))
    })();
    if let Err(e) = worktree::release_detached(&ws.repo, &checkout) {
        let path = scratch.keep();
        return Err(format!("Probe cleanup failed at {}: {e}", path.display()));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_are_ordered_limited_and_distinguish_a_null_return_from_missing() {
        let out=collect(concat!(
            "private project log\n",
            "COEVON_SAMPLE {\"order\":2,\"target\":1,\"input\":{},\"output\":null,\"extra\":\"private\"}\n",
            "COEVON_SAMPLE {\"order\":1,\"target\":0,\"input\":{},\"exception\":\"TypeError\"}\n",
            "COEVON_SAMPLE {\"order\":3,\"target\":20,\"input\":{},\"output\":\"private\"}\n",
            "COEVON_END 126\n"
        ),3,false);
        assert_eq!(out["samples"][0]["exception"], "TypeError");
        assert!(out["samples"][1].get("output").unwrap().is_null());
        assert_eq!(out["limited"], false);
        assert_eq!(out["missing"], json!([2]));
        assert!(!out.to_string().contains("private"));
        assert_eq!(collect("COEVON_END 0", 1, true)["limited"], true);
        assert_eq!(collect("", 1, false)["limited"], true);
    }
    #[test]
    fn stale_target_outside_scope_and_untracked_scripts_are_rejected() {
        let d = tempfile::tempdir().unwrap();
        let repo = dunce::canonicalize(d.path()).unwrap();
        let ws = Workspace {
            repo: repo.clone(),
            source: repo.join("src"),
        };
        std::fs::create_dir(&ws.source).unwrap();
        git::run(&repo, &["init", "-q"]).unwrap();
        for file in ["src/main.py", "src/other.py", "outside.py"] {
            std::fs::write(repo.join(file), "def show(): pass\n").unwrap();
        }
        git::run(&repo, &["add", "src/main.py", "outside.py"]).unwrap();
        let mut r = Request {
            program: PathBuf::new(),
            entry: "src/main.py".into(),
            targets: vec![Target {
                file: "src/main.py".into(),
                symbol: "show".into(),
                line: 1,
            }],
        };
        validate(&ws, &r, &repo, false).unwrap();
        for entry in ["src/other.py", "outside.py", "src/../outside.py"] {
            r.entry = entry.into();
            assert!(validate(&ws, &r, &repo, false).is_err());
        }
        r.entry = "src/main.py".into();
        r.targets[0].line = 2;
        assert!(validate(&ws, &r, &repo, false).is_err());
    }
}
