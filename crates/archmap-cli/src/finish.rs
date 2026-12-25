//! The report an AI tool's work ends with (`coevon init --agents --report`). Claude Code and Codex run a `Stop` hook
//! when they have answered; it writes the change report and shows its summary to the person. It never blocks the tool,
//! and says nothing when nothing changed since the last time.
use super::{guard, quick::View};
use archmap_infra::{evidence, git, guide, i18n::say};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

/// How long the tool waits for the hook, in seconds; the report itself ends before, so that something is always said.
pub const WAIT: u64 = 120;
pub const WAIT_TESTED: u64 = 600;
const MARGIN: u64 = 20;
const SAID: usize = 5;

#[derive(clap::Args)]
pub struct Options {
    /// Local state directory pinned by the installation that created the hook.
    #[arg(long, hide = true)]
    pub activity_root: Option<PathBuf>,
}

/// What was set up. Kept outside the project, so nothing in it can name a command to run.
#[derive(Clone, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Watch {
    pub clients: Vec<crate::connect::Client>,
    pub command: String,
    /// The person's own test command.
    pub test: Option<String>,
    pub created: BTreeSet<crate::connect::Client>,
}

impl Watch {
    pub fn wait(&self) -> u64 {
        if self.test.is_some() {
            WAIT_TESTED
        } else {
            WAIT
        }
    }
}

pub fn location(view: &View) -> Result<PathBuf, String> {
    guide::index::local_file(view.ws, view.path, view.activity_root, "finish.json")
}

/// Every changed file, with a digest of what is in it: the same before and after it is committed.
type Files = BTreeMap<String, String>;

/// What had been reported when the tool last finished.
#[derive(Default, Deserialize, Serialize)]
struct Seen {
    base: String,
    files: Files,
    /// What was changed before the reports were turned on, such as the files that connecting Coevon wrote.
    before: Files,
}

impl Seen {
    fn location(view: &View) -> Result<PathBuf, String> {
        guide::index::local_file(view.ws, view.path, view.activity_root, "finish-state.json")
    }

    fn load(view: &View) -> Option<Self> {
        let text = crate::setup::read_managed(&Self::location(view).ok()?).ok()??;
        serde_json::from_str(&text).ok()
    }

    fn save(&self, view: &View) -> Result<(), String> {
        let text = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        crate::oneshot::write_atomically(&Self::location(view)?, &text)
    }
}

/// From here on: what is changed already is not the next task's work.
pub fn begin(view: &View) -> Result<(), String> {
    let base = head(&view.ws.repo)?;
    let files = changed(&view.ws.repo, &base)?;
    let before = files.clone();
    Seen {
        base,
        files,
        before,
    }
    .save(view)
}

pub fn forget(view: &View) {
    if let Ok(file) = Seen::location(view) {
        let _ = fs::remove_file(file);
    }
}

pub fn head(repo: &Path) -> Result<String, String> {
    git::text(repo, &["rev-parse", "--verify", "--quiet", "HEAD^{commit}"])
        .map_err(|_| say("report-no-first-commit", &[]))
}

fn names(listing: &[u8]) -> impl Iterator<Item = String> + '_ {
    listing
        .split(|b| *b == 0)
        .filter(|name| !name.is_empty())
        .map(|name| String::from_utf8_lossy(name).into_owned())
}

/// Every file that differs from a commit, new files too.
fn changed(repo: &Path, base: &str) -> Result<Files, String> {
    let tracked = git::run(
        repo,
        &[
            "--no-optional-locks",
            "diff",
            "--name-only",
            "--no-renames",
            "--no-ext-diff",
            "-z",
            base,
            "--",
        ],
    )?;
    let new = git::run(repo, &["ls-files", "--others", "--exclude-standard", "-z"])?;
    let content = |name: &str| {
        let path = repo.join(name);
        match fs::symlink_metadata(&path) {
            Ok(m) if m.is_file() => git::digest_file(&path).unwrap_or_default(),
            Ok(m) if m.is_symlink() => fs::read_link(&path)
                .map(|to| evidence::digest(to.to_string_lossy().as_bytes()))
                .unwrap_or_default(),
            Ok(_) => "folder".into(),
            Err(_) => "deleted".into(),
        }
    };
    Ok(names(&tracked)
        .chain(names(&new))
        .map(|name| {
            let content = content(&name);
            (name, content)
        })
        .collect())
}

/// The files of the commits made here since `base`, going by Git's own record of how HEAD moved. What a pull, a merge
/// or a switch of branches brought in is other people's work. `None`: the record does not go back that far.
fn committed_here(repo: &Path, base: &str) -> Option<BTreeSet<String>> {
    const MOST: usize = 200;
    let moves = git::text(repo, &["log", "-g", "--format=%H %gs", "HEAD", "--"]).ok()?;
    let mut files = BTreeSet::new();
    for (at, line) in moves.lines().enumerate() {
        let (commit, how) = line.split_once(' ')?;
        if commit == base {
            return Some(files);
        }
        if at == MOST {
            break;
        }
        let here = ["commit", "revert", "cherry-pick"]
            .iter()
            .any(|word| how.starts_with(word))
            || ["(pick)", "(continue)"]
                .iter()
                .any(|word| how.contains(word));
        if here {
            // For a merge: only what differs from every side of it.
            let made = [
                "diff-tree",
                "--root",
                "--no-commit-id",
                "--name-only",
                "--no-renames",
                "-r",
                "-c",
                "-z",
                commit,
            ];
            files.extend(names(&git::run(repo, &made).ok()?));
        }
    }
    None
}

/// Whether the event is one of this checkout's tools coming to an end.
fn stopped(input: impl Read, repo: &Path) -> bool {
    const MAX: u64 = 8 * 1024 * 1024;
    let mut bytes = vec![];
    if input.take(MAX).read_to_end(&mut bytes).is_err() {
        return false;
    }
    let Ok(event) = serde_json::from_slice::<Value>(&bytes) else {
        return false;
    };
    event["hook_event_name"] == "Stop"
        && event["cwd"]
            .as_str()
            .and_then(|cwd| dunce::canonicalize(cwd).ok())
            .is_some_and(|cwd| cwd.starts_with(repo))
}

/// What the person is shown, if anything.
pub fn run(view: &View) -> Result<Option<String>, String> {
    let repo = &view.ws.repo;
    // The desktop reports on its own tasks.
    if std::env::var_os("ARCHMAP_TASK_REPO").is_some() || !stopped(std::io::stdin().lock(), repo) {
        return Ok(None);
    }
    let Some(watch) = crate::setup::read_managed(&location(view)?)?
        .and_then(|text| serde_json::from_str::<Watch>(&text).ok())
    else {
        return Ok(None);
    };
    let head = head(repo)?;
    // A tool that commits its own work is reported on as well: against the commit it began from.
    let seen = Seen::load(view)
        .filter(|seen| {
            let ancestor = ["merge-base", "--is-ancestor", &seen.base, &head];
            !seen.base.is_empty() && git::run(repo, &ancestor).is_ok()
        })
        .unwrap_or_else(|| Seen {
            base: head.clone(),
            ..Seen::default()
        });
    let open = changed(repo, &head)?;
    let mut now = changed(repo, &seen.base)?;
    if seen.base != head {
        if let Some(here) = committed_here(repo, &seen.base) {
            now.retain(|file, _| open.contains_key(file) || here.contains(file));
        }
    }
    let same = now == seen.files;
    // Reported before and committed since, or there before all this: settled.
    now.retain(|file, content| {
        (open.contains_key(file) || seen.files.get(file) != Some(content))
            && seen.before.get(file) != Some(content)
    });
    let said = if same || now.is_empty() {
        None
    } else {
        match report(view, &watch, &seen.base, now.keys().collect()) {
            Ok(report) if report["report"].is_null() => None,
            Ok(report) => Some(told(&report)),
            Err(problem) => Some(say("finish-failed", &[("problem", &problem)])),
        }
    };
    // Read again: the test may have left files of its own, which are not the next task's work either.
    Seen {
        files: changed(repo, &head)?,
        base: head,
        before: seen.before,
    }
    .save(view)?;
    Ok(said)
}

/// The change report, made as `coevon report` makes it.
fn report(view: &View, watch: &Watch, base: &str, files: Vec<&String>) -> Result<Value, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut command = Command::new(exe);
    command
        .arg("--repo")
        .arg(&view.ws.source)
        .arg("--map")
        .arg(view.path)
        .args(["report", "--no-open", "--json", "--listed", "--since", base]);
    if let Some(test) = &watch.test {
        command.arg("--test").arg(test);
    }
    if let Some(root) = view.activity_root {
        command.env("ARCHMAP_ACTIVITY_ROOT", root);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let listed = serde_json::to_vec(&files).map_err(|e| e.to_string())?;
    if let Some(mut pipe) = child.stdin.take() {
        // Fails only when the report ended early, which its status tells.
        let _ = pipe.write_all(&listed);
    }
    let read = |pipe: Option<Box<dyn Read + Send>>| {
        std::thread::spawn(move || {
            let mut text = String::new();
            if let Some(mut pipe) = pipe {
                let _ = pipe.read_to_string(&mut text);
            }
            text
        })
    };
    let out = read(child.stdout.take().map(|p| Box::new(p) as _));
    let problems = read(child.stderr.take().map(|p| Box::new(p) as _));
    let until = Instant::now() + Duration::from_secs(watch.wait() - MARGIN);
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            break status;
        }
        if Instant::now() >= until {
            stop(&mut child);
            return Err(say("finish-too-long", &[]));
        }
        std::thread::sleep(Duration::from_millis(40));
    };
    if !status.success() {
        let problems = problems.join().unwrap_or_default();
        let last = problems.lines().rfind(|l| !l.trim().is_empty());
        return Err(last.unwrap_or_default().to_owned());
    }
    serde_json::from_str(&out.join().unwrap_or_default()).map_err(|e| e.to_string())
}

/// Lets the report stop its own reader first, where it can be asked to.
fn stop(child: &mut Child) {
    #[cfg(unix)]
    {
        use nix::{
            sys::signal::{kill, Signal},
            unistd::Pid,
        };
        let _ = kill(Pid::from_raw(child.id() as i32), Signal::SIGTERM);
        for _ in 0..60 {
            if matches!(child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// The report in a few lines: whether to accept it, what stands out, and where the rest is.
fn told(made: &Value) -> String {
    let report = &made["report"];
    if report.is_null() {
        return say(
            "finish-title",
            &[("verdict", &say("viewer-report-ok", &[]))],
        );
    }
    let verdict = report["verdict"].as_str().unwrap_or("look");
    let verdict = say(&format!("viewer-report-{verdict}"), &[]);
    let mut lines = vec![
        say("finish-title", &[("verdict", &verdict)]),
        say("finish-files", &[("count", &report["count"])]),
    ];
    let scope = &report["scope"];
    let out: Vec<&str> = scope["out"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    match scope["state"].as_str() {
        Some("out") => {
            lines.push(say("finish-out", &[("count", &out.len())]));
            lines.extend(out.iter().take(SAID).map(|f| format!("  {f}")));
            if out.len() > SAID {
                let more = say("oneshot-problems-more", &[("count", &(out.len() - SAID))]);
                lines.push(format!("  {more}"));
            }
        }
        Some("in") => lines.push(say("finish-in", &[])),
        Some("stale") => lines.push(say("viewer-report-scope-stale", &[])),
        _ => {}
    }
    if let Some(count) = report["blocked"]["count"].as_u64() {
        let joined = report["blocked"]["connected"]
            .as_array()
            .map_or(0, Vec::len);
        lines.push(say(
            "finish-blocked",
            &[("count", &count), ("connected", &joined)],
        ));
    }
    lines.push(if report["test"].is_null() {
        say("finish-no-test", &[])
    } else {
        say(
            "finish-test",
            &[("result", &crate::oneshot::report::tested(&report["test"]))],
        )
    });
    if let Some(page) = made["html"].as_str() {
        lines.push(say("finish-page", &[("path", &page)]));
    }
    lines.join("\n")
}

/// What the hook answers with, in the form both tools read.
pub fn answer(said: &str) -> Value {
    json!({ "systemMessage": said })
}

/// The files of the project setup writes or adds to, as they are once it is done.
pub fn setup_digests(
    repo: &Path,
    after: impl Fn(&Path) -> Option<String>,
) -> BTreeMap<String, String> {
    crate::setup::FILES
        .iter()
        .filter_map(|file| {
            let text = after(&repo.join(file))?;
            Some(((*file).to_owned(), guard::digest(text.as_bytes())))
        })
        .collect()
}
