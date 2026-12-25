//! `coevon report [PATH]`: what was changed in a project, said for the person who has to accept it, whoever or whatever
//! made the change. Git says which lines, the code index which functions, the map which steps; the calls into them say
//! what else may behave differently. It says whether the change stayed inside the files that were allowed, and whether
//! the person's own test passed, and leaves the verdict on whether the change is right to them. No model is used.
use super::Below;
use archmap_core::MapDocument;
use archmap_infra::{
    changes::{self, Ranges},
    facts::{Function, Index},
    git, guide,
    i18n::say,
    map_code::{in_map, in_repo, root_of},
    Workspace,
};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    path::{Component, Path, PathBuf},
    process::{Command, Stdio},
    time::Instant,
};

const FILES: usize = 200;
const AFFECTED: usize = 40;
/// How far calls are followed back from what changed.
const FAR: usize = 2;
const SAID: usize = 8;

/// Reports what was changed in a project in plain words: which steps, what may be affected, whether it stayed inside the
/// allowed files, whether your test passed. For changes made by any AI tool, or by hand.
#[derive(clap::Args, Clone, Debug, Default, PartialEq, Eq)]
pub struct Request {
    /// The folder of the project (default: --repo, or the current folder)
    #[arg(value_name = "PATH")]
    pub path: Option<PathBuf>,
    /// Compare with this commit or branch instead of the last commit
    #[arg(long, value_name = "COMMIT")]
    pub since: Option<String>,
    /// A file or folder that was allowed to change, from the project's folder. Can be given more than once. Default:
    /// the features allowed with `coevon init --agents --allow`, if any
    #[arg(long, value_name = "FILE")]
    pub allow: Vec<PathBuf>,
    /// Your own test command, run in the project's folder, such as --test "npm test"
    #[arg(long, value_name = "COMMAND")]
    pub test: Option<String>,
    /// End with an error when a file outside the allowed ones was changed or the test failed
    #[arg(long)]
    pub strict: bool,
    /// Report on just the changed files listed on standard input, as JSON: what one tool did.
    #[arg(long, hide = true)]
    pub listed: bool,
    #[command(flatten)]
    pub flags: super::Flags,
}

/// The change, as it was before the test was run.
pub struct Change {
    base: String,
    /// When that commit was made, in seconds since 1970: edits refused before it are settled.
    since: i64,
    lines: Ranges,
    /// Every changed file, relative to the repository: `new`, `deleted` or `changed`.
    files: BTreeMap<String, &'static str>,
    allowed: Vec<String>,
    test: Option<Value>,
}

impl Change {
    /// Reads the change, then runs the test, whose own files are not part of it.
    pub fn read(request: &Request, ws: &Workspace) -> Result<Self, String> {
        if !ws.repo.join(".git").exists() {
            return Err(say("report-no-git", &[]));
        }
        let asked = request.since.as_deref().unwrap_or("HEAD");
        let commit = |name: &str| {
            let name = format!("{name}^{{commit}}");
            git::run(
                &ws.repo,
                &[
                    "rev-parse",
                    "--verify",
                    "--quiet",
                    "--end-of-options",
                    &name,
                ],
            )
        };
        let base = commit(asked).map_err(|_| match &request.since {
            Some(_) => say("report-no-commit", &[("commit", &asked)]),
            None => say("report-no-first-commit", &[]),
        })?;
        let base = String::from_utf8_lossy(&base).trim().to_owned();
        let root = root_of(ws);
        let inside = |file: &str| root.is_empty() || in_map(&root, file) != file;
        let mut files = BTreeMap::new();
        let names = git::run(
            &ws.repo,
            &[
                "--no-optional-locks",
                "diff",
                "--name-status",
                "--no-renames",
                "--no-ext-diff",
                "-z",
                &base,
                "--",
            ],
        )?;
        let mut names = names
            .split(|&b| b == 0)
            .filter_map(|p| std::str::from_utf8(p).ok());
        while let (Some(state), Some(file)) = (names.next(), names.next()) {
            let state = match state {
                "A" => "new",
                "D" => "deleted",
                _ => "changed",
            };
            files.insert(file.to_owned(), state);
        }
        // Lines not committed yet and new files in full, on top of what was committed since.
        let mut lines = changes::uncommitted(&ws.repo);
        for file in lines.keys() {
            files.entry(file.clone()).or_insert("new");
        }
        if request.since.is_some() {
            lines.extend(changes::diff(&ws.repo, &base));
        }
        files.retain(|file, _| inside(file));
        if request.listed {
            let listed: BTreeSet<String> =
                serde_json::from_reader(std::io::stdin().lock()).map_err(|e| e.to_string())?;
            files.retain(|file, _| listed.contains(file));
        }
        lines.retain(|file, _| files.contains_key(file));
        let allowed = request
            .allow
            .iter()
            .map(|path| allowed(path, &root))
            .collect::<Result<_, _>>()?;
        Ok(Self {
            base: match &request.since {
                // A name as the person knows it; a full commit id is as long as a line.
                Some(name) if !base.starts_with(name.as_str()) => name.clone(),
                _ => base.chars().take(9).collect(),
            },
            since: git::text(&ws.repo, &["show", "-s", "--format=%ct", &base])
                .ok()
                .and_then(|t| t.trim().parse().ok())
                .unwrap_or_default(),
            lines,
            files,
            allowed,
            test: request
                .test
                .as_deref()
                .map(|test| run(test, ws))
                .transpose()?,
        })
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    /// The edits the guard refused since the commit compared with, with the files as the map names them.
    pub fn blocked(&self, view: &crate::quick::View) -> Option<Value> {
        let mut blocked = crate::blocked::found(view, self.since).ok()??;
        let root = root_of(view.ws);
        for key in ["connected", "other"] {
            for row in blocked[key].as_array_mut().into_iter().flatten() {
                row["file"] = in_map(&root, row["file"].as_str().unwrap_or_default()).into();
            }
        }
        Some(blocked)
    }

    pub fn nothing(&self) -> String {
        say("report-nothing", &[("base", &self.base)])
    }
}

/// An allowed path as Git writes it: inside the project, no `..`.
fn allowed(path: &Path, root: &str) -> Result<String, String> {
    let parts = path
        .components()
        .filter(|c| *c != Component::CurDir)
        .map(|c| match c {
            Component::Normal(name) => name.to_str(),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| say("report-allow-outside", &[("path", &path.display())]))?;
    Ok(in_repo(root, &parts.join("/"))
        .trim_end_matches('/')
        .to_owned())
}

/// Runs the person's own test command as their terminal would. What it prints goes to standard error.
fn run(test: &str, ws: &Workspace) -> Result<Value, String> {
    eprintln!("{}", say("report-testing", &[("command", &test)]));
    let started = Instant::now();
    #[cfg(windows)]
    let mut command = {
        use std::os::windows::process::CommandExt;
        let mut command = Command::new("cmd");
        command
            .args(["/D", "/S", "/C"])
            .raw_arg(format!("\"{test}\""));
        command
    };
    #[cfg(not(windows))]
    let mut command = {
        let mut command = Command::new("sh");
        command.args(["-c", test]);
        command
    };
    let status = command
        .current_dir(&ws.source)
        .stdin(Stdio::null())
        .stdout(Stdio::from(std::io::stderr()))
        .status()
        .map_err(|e| say("report-test-not-started", &[("problem", &e)]))?;
    Ok(json!({
        "command": test, "passed": status.success(), "code": status.code(),
        "seconds": (started.elapsed().as_secs_f64() * 10.0).round() / 10.0,
    }))
}

/// Whether the change stayed inside what was allowed.
fn scope(change: &Change, view: &crate::quick::View) -> Value {
    let judge = |inside: &dyn Fn(&str) -> bool| {
        let out: Vec<_> = change
            .files
            .keys()
            .filter(|f| !inside(f))
            .cloned()
            .collect();
        let setup = out
            .iter()
            .any(|f| crate::setup::FILES.contains(&f.as_str()) && change.files[f] == "new");
        json!({"state": if out.is_empty() { "in" } else { "out" }, "out": out, "setup": setup})
    };
    if !change.allowed.is_empty() {
        return judge(&|file| {
            change.allowed.iter().any(|a| {
                a.is_empty()
                    || file == a
                    || file
                        .strip_prefix(a.as_str())
                        .is_some_and(|rest| rest.starts_with('/'))
            })
        });
    }
    match crate::guard::Selection::load(view) {
        Ok(Some(selection)) => judge(&|file| {
            // An agent that rewrites its own rules is worth knowing about, so only what setup left is taken as known.
            selection.covers(file, || std::fs::read(view.ws.repo.join(file)).ok())
        }),
        Ok(None) => json!({"state": "none"}),
        Err(_) => json!({"state": "stale"}),
    }
}

/// The report, for the page (`report`).
pub fn write(
    change: &Change,
    view: &crate::quick::View,
    project: &str,
    index: Option<&Index>,
    below: &Below,
) -> Result<Value, String> {
    let (doc, code) = (view.doc, view.ws);
    let root = root_of(code);
    let mut touched: Vec<Function> = Vec::new();
    let mut files = Vec::new();
    let mut steps = BTreeSet::new();
    for (file, state) in &change.files {
        let mut functions: Vec<Function> = Vec::new();
        for &(from, to) in change.lines.get(file).into_iter().flatten() {
            for f in below.functions(file, from, to) {
                if !functions.iter().any(|g| g.key == f.key && g.line == f.line) {
                    functions.push(f);
                }
            }
        }
        let mut on: Vec<String> = Vec::new();
        for step in functions
            .iter()
            .flat_map(|f| below.steps(f))
            .chain(below.whole(file))
        {
            if !on.contains(&step) {
                on.push(step);
            }
        }
        let near = if on.is_empty() {
            below.near(file)
        } else {
            Vec::new()
        };
        steps.extend(on.iter().cloned());
        files.push(json!({
            "file": in_map(&root, file), "state": state, "steps": on, "near": near,
            "functions": functions.iter().take(20).map(|f| json!({"name": f.name, "line": f.line})).collect::<Vec<_>>(),
        }));
        touched.extend(functions);
    }
    // Changed code before settings and documents, which the map says less about.
    files.sort_by_key(|f| f["functions"].as_array().is_none_or(Vec::is_empty));
    let affected = match index {
        Some(index) => affected(&touched, index, below, &root)?,
        None => Vec::new(),
    };
    let scope = scope(change, view);
    let mut scope = scope;
    if let Some(out) = scope["out"].as_array_mut() {
        for file in out {
            *file = in_map(&root, file.as_str().unwrap_or_default()).into();
        }
    }
    // Shortest first: a page by its address is easier to try than a call deep in an API.
    let mut routes = routes(change, &touched, view)?;
    routes.sort_by_key(|r| (r.len(), r.clone()));
    routes.dedup();
    let failed = change.test.as_ref().is_some_and(|t| t["passed"] != true);
    let verdict = if failed || scope["state"] == "out" {
        "stop"
    } else if scope["state"] == "in" && change.test.is_some() {
        "ok"
    } else {
        "look"
    };
    let mut report = json!({
        "verdict": verdict, "base": change.base, "count": change.files.len(), "steps": steps,
        "files": files.into_iter().take(FILES).collect::<Vec<_>>(),
        "affected": affected, "read": index.is_some(), "scope": scope, "test": change.test,
        "routes": routes.into_iter().take(12).collect::<Vec<_>>(),
        "blocked": change.blocked(view),
    });
    report["brief"] = told(&report, project, doc).into();
    Ok(report)
}

/// The functions that call what changed, directly or one call further back, and were not changed themselves.
fn affected(
    touched: &[Function],
    index: &Index,
    below: &Below,
    root: &str,
) -> Result<Vec<Value>, String> {
    let defs = index.definitions()?;
    let by_key: HashMap<&str, &Function> = defs.iter().map(|f| (f.key.as_str(), f)).collect();
    let mut callers: HashMap<String, Vec<String>> = HashMap::new();
    for (from, to) in index.call_pairs()? {
        callers.entry(to).or_default().push(from);
    }
    let mut seen: BTreeSet<String> = touched.iter().map(|f| f.key.clone()).collect();
    let mut edge: Vec<(String, String)> = touched
        .iter()
        .map(|f| (f.key.clone(), f.name.clone()))
        .collect();
    let mut out = Vec::new();
    for far in 1..=FAR {
        let mut next = Vec::new();
        for (key, via) in edge {
            for caller in callers.get(&key).into_iter().flatten() {
                let Some(f) = by_key.get(caller.as_str()) else {
                    continue;
                };
                if !seen.insert(caller.clone()) {
                    continue;
                }
                next.push((caller.clone(), f.name.clone()));
                out.push(json!({
                    "name": f.name, "file": in_map(root, &f.file), "line": f.line, "uses": via,
                    "steps": below.steps(f), "far": far,
                }));
            }
        }
        edge = next;
    }
    // What is on the map first, the direct callers before the ones behind them.
    out.sort_by_key(|f| {
        (
            f["far"].as_u64(),
            f["steps"].as_array().is_none_or(Vec::is_empty),
        )
    });
    out.truncate(AFFECTED);
    Ok(out)
}

/// The addresses whose code was changed.
fn routes(
    change: &Change,
    touched: &[Function],
    view: &crate::quick::View,
) -> Result<Vec<String>, String> {
    let guide = guide::for_map(view.doc, view.ws, view.path, view.bytes)?;
    let mut out = Vec::new();
    for r in guide["groups"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|g| g["routes"].as_array().into_iter().flatten())
    {
        let (Some(file), Some(line), Some(path)) =
            (r["file"].as_str(), r["line"].as_u64(), r["path"].as_str())
        else {
            continue;
        };
        // A route is declared at its handler, or in the lines (decorators) just above it.
        let handler = touched
            .iter()
            .filter(|f| f.file == file)
            .any(|f| (f.line.saturating_sub(4)..=f.end_line.max(f.line)).contains(&line));
        let changed = change
            .lines
            .get(file)
            .is_some_and(|l| l.iter().any(|&(a, b)| a <= line && line <= b));
        if handler || changed {
            let method = r["method"].as_str().unwrap_or_default();
            out.push(format!("{method} {path}").trim().to_owned());
        }
    }
    Ok(out)
}

/// The report in plain words: what the command line says and the page's button copies.
pub fn told(report: &Value, project: &str, doc: &MapDocument) -> String {
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    let names = |v: &Value| {
        list(v)
            .iter()
            .filter_map(Value::as_str)
            .map(|id| super::step_name(doc, id))
            .collect::<Vec<_>>()
            .join(&say("list-sep", &[]))
    };
    let mut lines = vec![say(
        "report-title",
        &[
            ("project", &project),
            ("base", &report["base"].as_str().unwrap_or_default()),
        ],
    )];
    lines.push(say(
        &format!(
            "viewer-report-{}",
            report["verdict"].as_str().unwrap_or("look")
        ),
        &[],
    ));
    let mut section = |id: &str, rows: Vec<String>| {
        lines.push(format!("\n{}", say(id, &[])));
        let more = rows.len().saturating_sub(SAID);
        lines.extend(rows.into_iter().take(SAID).map(|r| format!("  {r}")));
        if more > 0 {
            lines.push(format!(
                "  {}",
                say("oneshot-problems-more", &[("count", &more)])
            ));
        }
    };
    let mut rows: Vec<String> = list(&report["files"])
        .iter()
        .map(|f| {
            let state = say(&format!("viewer-report-file-{}", text(&f["state"])), &[]);
            let functions: Vec<_> = list(&f["functions"])
                .iter()
                .take(4)
                .map(|g| text(&g["name"]))
                .collect();
            [
                format!("{state}  {}", text(&f["file"])),
                functions.join(", "),
                names(&f["steps"]),
            ]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("  · ")
        })
        .collect();
    if rows.is_empty() {
        rows.push(say("viewer-report-no-change", &[]));
    }
    section("viewer-report-what", rows);
    let out = list(&report["scope"]["out"]);
    let state = text(&report["scope"]["state"]);
    let count: &dyn std::fmt::Display = if state == "out" {
        &out.len()
    } else {
        &report["count"]
    };
    let mut scope = vec![say(
        &format!("viewer-report-scope-{state}"),
        &[("count", count)],
    )];
    scope.extend(out.iter().map(text));
    if report["scope"]["setup"] == true {
        scope.insert(1, say("viewer-report-scope-setup", &[]));
    }
    section("viewer-report-scope", scope);
    for (title, rows) in crate::blocked::told(&report["blocked"]) {
        section(title, rows);
    }
    section("viewer-report-test", vec![tested(&report["test"])]);
    let affected: Vec<_> = list(&report["affected"])
        .iter()
        .map(|f| {
            let step = names(&f["steps"]);
            let uses = say("viewer-report-uses", &[("name", &text(&f["uses"]))]);
            let place = format!(
                "{}  {}:{}  · {uses}",
                text(&f["name"]),
                text(&f["file"]),
                f["line"]
            );
            if step.is_empty() {
                place
            } else {
                format!("{place}  · {step}")
            }
        })
        .collect();
    section(
        "viewer-report-affects",
        match (report["read"] == true, affected.is_empty()) {
            (false, _) => vec![say("viewer-report-unread", &[])],
            (true, true) => vec![say("viewer-report-affects-none", &[])],
            _ => affected,
        },
    );
    let mut tries: Vec<String> = list(&report["routes"]).iter().map(text).collect();
    if tries.is_empty() {
        tries.push(say("viewer-report-try-none", &[]));
    } else {
        tries.insert(0, say("viewer-report-try-routes", &[]));
    }
    section("viewer-report-try", tries);
    lines.push(format!("\n{}", say("viewer-report-static", &[])));
    lines.join("\n")
}

pub fn tested(test: &Value) -> String {
    if test.is_null() {
        return say("viewer-report-test-none", &[]);
    }
    let command = test["command"].as_str().unwrap_or_default();
    if test["passed"] == true {
        say(
            "viewer-report-test-ok",
            &[
                ("command", &command),
                ("seconds", &test["seconds"].to_string()),
            ],
        )
    } else {
        let code = test["code"]
            .as_i64()
            .map_or("?".to_owned(), |c| c.to_string());
        say(
            "viewer-report-test-bad",
            &[("command", &command), ("code", &code)],
        )
    }
}

/// Whether `--strict` ends with an error.
pub fn refused(report: &Value) -> bool {
    report["verdict"] == "stop"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_allowed_path_is_inside_the_project() {
        assert_eq!(allowed(Path::new("./src/pay/"), "").unwrap(), "src/pay");
        assert_eq!(
            allowed(Path::new("src/pay.py"), "shop").unwrap(),
            "shop/src/pay.py"
        );
        assert!(allowed(Path::new("../other"), "").is_err());
        assert!(allowed(Path::new("/etc"), "").is_err());
    }
}
