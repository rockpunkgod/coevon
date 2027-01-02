//! `coevon mcp` without `--map`: the server an agent starts in any project, as `coevon mcp-config` sets it up. It binds
//! to the project the agent is in and answers `initialize` and `tools/list` at once (Codex gives a server ten seconds to
//! start); the map is looked for when a tool first needs it: the project's own `docs/arch-map.json`, then the map Coevon
//! keeps for it (where `coevon map` saves). A project with neither gets a map drawn from its code on that first call,
//! kept outside the project for this session only, with the reading tools alone: nothing is recorded against a map
//! nobody has looked at.
use super::{available, invoke, MapDocument, McpAccess};
use archmap_infra::{
    activity::{Journal, WRITABLE},
    facts::Index,
    i18n::say,
    Workspace,
};
use serde_json::Value;
use std::{
    ffi::{OsStr, OsString},
    fs,
    path::{Path, PathBuf},
};

/// The project a session is about, as the agent started the server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Bound {
    /// Where the agent is: the first folder named, or the current one.
    pub start: PathBuf,
    /// What is drawn and what kept maps are filed under: the Git work tree around `start`, or `start` itself.
    pub folder: PathBuf,
}

/// What the binding is read from; `var` reads the environment, so tests can give their own.
pub(crate) struct Place<'a> {
    /// `--repo`.
    pub repo: Option<&'a OsStr>,
    pub var: &'a dyn Fn(&str) -> Option<OsString>,
    pub cwd: &'a Path,
    pub home: Option<&'a Path>,
}

/// A value an agent passed on without filling it in, such as Cursor's `${workspaceFolder}` with no folder open.
fn unexpanded(value: &OsStr) -> bool {
    value.to_string_lossy().contains("${")
}

/// The folder the agent works in: `--repo`, then `ARCHMAP_TASK_REPO`, then `CLAUDE_PROJECT_DIR`, then Cursor's
/// `WORKSPACE_FOLDER_PATHS` when it names exactly one folder, then the current folder (where Claude Code and Codex start
/// a server). Empty and unexpanded values are passed over; a named folder that is not there is an error, not a reason to
/// fall back to another project.
pub(crate) fn start_folder(place: &Place) -> Result<PathBuf, String> {
    let named = [
        place.repo.map(OsStr::to_owned),
        (place.var)("ARCHMAP_TASK_REPO"),
        (place.var)("CLAUDE_PROJECT_DIR"),
    ];
    for value in named.into_iter().flatten() {
        if value.is_empty() || unexpanded(&value) {
            continue;
        }
        let folder = place.cwd.join(&value);
        return if folder.is_dir() {
            Ok(folder)
        } else {
            Err(say("mcp-folder-missing", &[("folder", &folder.display())]))
        };
    }
    if let Some(folder) = (place.var)("WORKSPACE_FOLDER_PATHS").and_then(|v| only_folder(&v)) {
        return Ok(folder);
    }
    Ok(place.cwd.to_owned())
}

/// Cursor's open folders, when they are clearly one existing folder: the whole value, or a JSON list of one. Several
/// folders, or anything else, name none.
fn only_folder(value: &OsStr) -> Option<PathBuf> {
    let text = value.to_str()?.trim();
    if text.is_empty() || text.contains("${") {
        return None;
    }
    let path = match serde_json::from_str::<Vec<String>>(text) {
        Ok(list) if list.len() == 1 => PathBuf::from(list[0].trim()),
        Ok(_) => return None,
        Err(_) => PathBuf::from(text),
    };
    (path.is_absolute() && path.is_dir()).then_some(path)
}

/// The project for a place. A home folder, a folder above it or a drive's root is no project: drawing it would read
/// everything the person has, so the session refuses to (the error says what to do).
pub(crate) fn bind(place: &Place) -> Result<Bound, String> {
    // A task path sets a hard scope. Do not expand it to an enclosing Git checkout.
    let usable = |value: &OsStr| !value.is_empty() && !unexpanded(value);
    let task = (place.var)("ARCHMAP_TASK_REPO")
        .filter(|v| usable(v))
        .map(|v| place.cwd.join(v))
        .map(|path| {
            dunce::canonicalize(&path)
                .ok()
                .filter(|dir| dir.is_dir())
                .ok_or_else(|| say("mcp-folder-missing", &[("folder", &path.display())]))
        })
        .transpose()?;
    if let (Some(repo), Some(task)) = (
        place
            .repo
            .filter(|v| usable(v))
            .and_then(|v| dunce::canonicalize(place.cwd.join(v)).ok()),
        &task,
    ) {
        if &repo != task {
            return Err(say("mcp-task-elsewhere", &[("folder", &repo.display())]));
        }
    }
    let named = start_folder(place)?;
    let start = dunce::canonicalize(&named)
        .map_err(|_| say("mcp-folder-missing", &[("folder", &named.display())]))?;
    let home = place.home.and_then(|h| dunce::canonicalize(h).ok());
    let wide = |dir: &Path| {
        dir.parent().is_none() || home.as_deref().is_some_and(|home| home.starts_with(dir))
    };
    if let Some(task) = task {
        if wide(&task) {
            return Err(say("mcp-open-a-project", &[("folder", &task.display())]));
        }
        return Ok(Bound {
            start,
            folder: task,
        });
    }
    let top = archmap_infra::git::checkout_root(&start).unwrap_or_else(|_| {
        // Git is missing or cannot read the checkout: the nearest folder with a `.git` is its top.
        start
            .ancestors()
            .find(|dir| dir.join(".git").exists())
            .unwrap_or(&start)
            .to_owned()
    });
    // A home folder kept in Git (dotfiles) would otherwise turn away every project under it without a Git of its own.
    let folder = if !wide(&top) {
        top
    } else if !wide(&start) {
        start.clone()
    } else {
        return Err(say("mcp-open-a-project", &[("folder", &start.display())]));
    };
    Ok(Bound { start, folder })
}

/// The person's home folder, as the platform names it.
fn home_folder() -> Option<PathBuf> {
    let name = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    std::env::var_os(name)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(std::env::home_dir)
}

/// The map a session answers from.
struct Serving {
    map: PathBuf,
    repo: PathBuf,
    /// Whether the writing tools (records, questions, proposals) work here, and if not, why.
    writes: Result<(), String>,
    /// The private folder of a map drawn in this session, held so it goes when the session ends.
    _draft: Option<tempfile::TempDir>,
}

pub(super) struct Anywhere {
    /// `--repo`.
    repo: Option<PathBuf>,
    bound: Option<Result<Bound, String>>,
    serving: Option<Serving>,
    /// A map was drawn in this session and the agent has not been told yet.
    untold: bool,
}

impl Anywhere {
    pub(super) fn new(repo: Option<&Path>) -> Self {
        Self {
            repo: repo.map(Path::to_owned),
            bound: None,
            serving: None,
            untold: false,
        }
    }

    /// The project, found once: one `git` call, on the first request that needs it, not at startup.
    fn bound(&mut self) -> Result<Bound, String> {
        let repo = self.repo.as_deref();
        self.bound
            .get_or_insert_with(|| {
                let cwd = std::env::current_dir().map_err(|e| plain_io(&e))?;
                let home = home_folder();
                bind(&Place {
                    repo: repo.map(Path::as_os_str),
                    var: &|name| std::env::var_os(name),
                    cwd: &cwd,
                    home: home.as_deref(),
                })
            })
            .clone()
    }

    /// The map this session has, or the one the project has now. A drawn map that is gone (cleared away after a day,
    /// see `sweep`) counts as none, so it is drawn again when needed.
    fn existing(&mut self) -> Result<Option<&Serving>, String> {
        if !self.serving.as_ref().is_some_and(|s| s.map.is_file()) {
            self.serving = None;
            let bound = self.bound()?;
            self.serving = found(&bound)?;
        }
        Ok(self.serving.as_ref())
    }

    /// Draws the project's map from its code and keeps it for this session.
    fn draw(&mut self, code: &mut Option<Index>, lang: &str) -> Result<Value, String> {
        let bound = self.bound()?;
        let ws = Workspace::for_source(&bound.folder).map_err(|e| plain(&e))?;
        let project = bound
            .folder
            .file_name()
            .and_then(OsStr::to_str)
            .map(str::to_owned)
            .unwrap_or_else(|| say("repo-group-file-repository", &[]));
        let (map, index) = archmap_infra::first_map::build_in(
            &ws,
            &project,
            lang,
            archmap_infra::cancel::flag(),
            &|_| (),
        )
        .map_err(|e| plain(&e))?;
        let folder = draft_folder(&bound.folder)?;
        let path = folder.path().join("arch-map.json");
        let text = serde_json::to_vec(&map).map_err(|e| e.to_string())?;
        fs::write(&path, text)
            .map_err(|e| say("mcp-draft-no-place", &[("problem", &plain_io(&e))]))?;
        if index.is_some() {
            *code = index;
        }
        self.serving = Some(Serving {
            map: path,
            repo: ws.repo,
            writes: Err(say("mcp-draft-read-only", &[])),
            _draft: Some(folder),
        });
        self.untold = true;
        Ok(map)
    }

    fn answer(
        &mut self,
        name: &str,
        args: &Value,
        access: &McpAccess,
        code: &mut Option<Index>,
    ) -> Result<String, String> {
        let writes = WRITABLE.iter().any(|(n, _)| *n == name);
        if self.existing()?.is_none() {
            // Nothing is drawn only to say it can't be written to.
            if writes {
                return Err(say("mcp-draft-read-only", &[]));
            }
            let lang = if name == "first_map" {
                if !(args.is_null()
                    || args
                        .as_object()
                        .is_some_and(|a| a.keys().all(|k| k == "lang")))
                {
                    return Err("工具参数与 inputSchema 不一致".into());
                }
                super::first_map_language(args.get("lang"))?
            } else {
                archmap_infra::first_map::DEFAULT_LANGUAGE
            };
            let map = self.draw(code, lang)?;
            if name == "first_map" {
                return Ok(archmap_infra::python_json(&map));
            }
        }
        let serving = self
            .serving
            .as_ref()
            .ok_or_else(|| say("code-facts-code-couldn-t-be", &[]))?;
        if writes {
            serving.writes.clone()?;
            return Journal::open(&serving.map, &serving.repo, access.activity_root)
                .and_then(|j| j.tool(&access.actor, name, args, access.host_events))
                .map(|v| archmap_infra::python_json(&v));
        }
        invoke(&serving.map, &serving.repo, name, args, code)
    }
}

impl super::Maps for Anywhere {
    fn tools(&mut self, access: &McpAccess) -> Value {
        match self.existing() {
            Ok(Some(serving)) => available(access.read_only || serving.writes.is_err()),
            Ok(None) => drawn_on_first_use(available(true)),
            // Every call says why; the tools are listed all the same.
            Err(_) => available(true),
        }
    }

    fn call(
        &mut self,
        name: &str,
        args: &Value,
        access: &McpAccess,
        code: &mut Option<Index>,
    ) -> (Result<String, String>, Option<String>) {
        // The reader's and the binding's codes (WORKSPACE_MISMATCH, ENGINE_ERROR, ...) and the system's error numbers
        // are not for the agent's person.
        let answer = self.answer(name, args, access, code).map_err(|e| {
            if coded(&e) {
                plain(&e)
            } else {
                without_number(&e)
            }
        });
        let note = std::mem::take(&mut self.untold).then(|| say("mcp-draft-note", &[]));
        (answer, note)
    }
}

/// The tools of a project without a map yet: each says that its first call draws one.
fn drawn_on_first_use(mut list: Value) -> Value {
    let note = say("mcp-draft-tools", &[]);
    for tool in list["tools"].as_array_mut().into_iter().flatten() {
        if tool["name"] != "first_map" {
            if let Some(text) = tool["description"].as_str() {
                tool["description"] = format!("{text} {note}").into();
            }
        }
    }
    list
}

/// The project's own map (`docs/arch-map.json` in the folder the agent is in or above it, up to the project's top),
/// else the one Coevon keeps for the project. Writing tools work on it as they do with `--map`, unless the task the
/// agent runs in is bound elsewhere (see `map_edit::check_scope`): it is then only read.
fn found(bound: &Bound) -> Result<Option<Serving>, String> {
    use archmap_infra::repo_group::file::{kept_map, settings_path};
    let own = bound
        .start
        .ancestors()
        .take_while(|dir| dir.starts_with(&bound.folder))
        .map(|dir| (dir, dir.join("docs/arch-map.json")))
        .find(|(_, map)| map.is_file());
    // The project's own map and the folder holding its docs/, or the kept map (no such folder).
    let (map, holder) = match own {
        Some((dir, map)) => (map, Some(dir.to_owned())),
        None => match kept_map(&bound.folder, &settings_path()).filter(|m| m.is_file()) {
            Some(map) => (map, None),
            None => return Ok(None),
        },
    };
    let full = std::path::absolute(&map).map_err(|e| e.to_string())?;
    let bytes = fs::read(&full).map_err(|e| format!("{}: {}", full.display(), plain_io(&e)))?;
    let doc: MapDocument =
        serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", full.display()))?;
    // The code read is this session's project, whatever folder the map was drawn in: a kept map is the project's by
    // where it is filed, the project's own by where it sits (see `own_repo`).
    let requested = match &holder {
        None => Some(bound.folder.clone()),
        Some(holder) => own_repo(bound, holder, &doc, task_bound()),
    };
    let ws = Workspace::bind(&full, &doc, requested.as_deref()).map_err(|e| without_number(&e))?;
    let writes = archmap_infra::map_edit::check_scope(&full, Some(&ws.repo));
    Ok(Some(Serving {
        map: full,
        repo: ws.repo,
        writes,
        _draft: None,
    }))
}

/// Whether a task binds this session to its checkout: `Workspace::bind` then reads the task's own.
fn task_bound() -> bool {
    std::env::var_os("ARCHMAP_TASK_REPO").is_some_and(|v| !v.is_empty())
}

/// The folder whose code the project's own map describes, in this session's checkout. A map records the folder it was
/// drawn in (`repo`, an absolute path); in another worktree or clone, or on another computer, that is another
/// checkout's folder or none, and reading it would answer from code the agent is not working on. So the recorded folder
/// counts only when it is the folder holding `docs/` or one above it here. Otherwise the map is read where it sits:
/// maps record the Git top with their code folder (`root`) under it, so this checkout's top when that folder is there,
/// else the folder holding `docs/`. A map that records no folder already reads where it sits, and a task's checkout is
/// `Workspace::bind`'s to choose: both get None.
fn own_repo(bound: &Bound, holder: &Path, doc: &MapDocument, task: bool) -> Option<PathBuf> {
    let recorded = doc
        .extra
        .get("repo")
        .and_then(Value::as_str)
        .filter(|r| !task && !r.is_empty())
        .map(Path::new)?;
    // From the folder holding docs/ up to the project's top.
    let places: Vec<&Path> = holder
        .ancestors()
        .take_while(|dir| dir.starts_with(&bound.folder))
        .collect();
    if let Ok(same) = dunce::canonicalize(recorded) {
        if places.contains(&same.as_path()) {
            return Some(same);
        }
    }
    let root = Path::new(doc.extra.get("root").and_then(Value::as_str).unwrap_or("."));
    let root = if root.is_absolute() {
        root.strip_prefix(recorded).unwrap_or(Path::new("."))
    } else {
        root
    };
    let place = places
        .iter()
        .rev()
        .find(|dir| dir.join(root).is_dir())
        .copied()
        .unwrap_or(holder);
    Some(place.to_owned())
}

/// Whether an error starts with one of the program's codes (`WORKSPACE_MISMATCH: ...`, `CANCELLED`) rather than words.
fn coded(e: &str) -> bool {
    let head = e.split(':').next().unwrap_or_default();
    head.len() >= 4 && head.chars().all(|c| c.is_ascii_uppercase() || c == '_')
}

/// A failed read of the code in plain words, without the reader's codes.
fn plain(e: &str) -> String {
    // On macOS and Linux the reader says after its code what is missing and how to get it, in the person's words.
    #[cfg(not(windows))]
    for code in ["ENGINE_UNAVAILABLE: ", "ENGINE_ERROR: "] {
        if let Some(words) = e
            .strip_prefix(code)
            .filter(|w| w.contains(archmap_infra::facts::INSTALL_COMMAND))
        {
            return words.to_owned();
        }
    }
    archmap_infra::facts::plain_failure(e)
        .unwrap_or_else(|| say("code-facts-code-couldn-t-be", &[]))
}

/// An error from the file system, without the system's error number.
fn plain_io(e: &std::io::Error) -> String {
    without_number(&e.to_string())
}

/// A message that ends with the system's error number (`... (os error 3)`), without it.
fn without_number(text: &str) -> String {
    match text.rfind(" (os error ") {
        Some(at) if text.ends_with(')') => text[..at].to_owned(),
        _ => text.to_owned(),
    }
}

/// What a drawn map's private folder is called, in the folder for drawn maps.
const DRAFT: &str = "draft-";

/// A private folder for a map drawn in this session, never inside the project. A session that ends removes its own;
/// one that was killed leaves it to the next session's `sweep`.
fn draft_folder(project: &Path) -> Result<tempfile::TempDir, String> {
    let outside = |place: &Path| {
        archmap_infra::activity::resolved(place).is_ok_and(|p| !p.starts_with(project))
    };
    let mut problem = None;
    for base in draft_places() {
        if !outside(&base) {
            continue;
        }
        if let Err(e) = create_private(&base) {
            problem = Some(plain_io(&e));
            continue;
        }
        sweep(&base);
        match tempfile::Builder::new().prefix(DRAFT).tempdir_in(&base) {
            Ok(dir) => return Ok(dir),
            Err(e) => problem = Some(plain_io(&e)),
        }
    }
    // The shared temporary folder, last: a private folder of its own there, and nothing else touched.
    #[cfg(not(windows))]
    {
        let temp = std::env::temp_dir();
        if outside(&temp) {
            match tempfile::Builder::new()
                .prefix("coevon-draft-")
                .tempdir_in(&temp)
            {
                Ok(dir) => return Ok(dir),
                Err(e) => problem = Some(plain_io(&e)),
            }
        }
    }
    Err(say(
        "mcp-draft-no-place",
        &[("problem", &problem.unwrap_or_default())],
    ))
}

/// Where drawn maps go: Coevon's cache folder on macOS and Linux; the person's temporary folder on Windows, as the code
/// reader's own copies do, and Coevon's folder under LOCALAPPDATA when that is inside the project.
fn draft_places() -> Vec<PathBuf> {
    let mut places = Vec::new();
    #[cfg(not(windows))]
    if let Ok(cache) = archmap_infra::paths::cache_dir() {
        places.push(cache.join("mcp-drafts"));
    }
    #[cfg(windows)]
    {
        places.push(std::env::temp_dir().join("coevon-mcp-drafts"));
        if let Some(local) = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()) {
            places.push(PathBuf::from(local).join("ArchMap").join("mcp-drafts"));
        }
    }
    places
}

fn create_private(dir: &Path) -> std::io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(dir)
}

/// Removes drawn maps more than a day old that killed sessions left behind. A live session whose map went this way
/// draws it again when it next needs it.
fn sweep(base: &Path) {
    sweep_older(base, std::time::Duration::from_secs(24 * 60 * 60));
}

fn sweep_older(base: &Path, limit: std::time::Duration) {
    let Ok(entries) = fs::read_dir(base) else {
        return;
    };
    for entry in entries.flatten() {
        let old = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age >= limit);
        if old && entry.file_name().to_string_lossy().starts_with(DRAFT) {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn place_in<'a>(
        cwd: &'a Path,
        repo: Option<&'a OsStr>,
        home: Option<&'a Path>,
        var: &'a dyn Fn(&str) -> Option<OsString>,
    ) -> Place<'a> {
        Place {
            repo,
            var,
            cwd,
            home,
        }
    }

    fn vars(pairs: &[(&str, &OsStr)]) -> impl Fn(&str) -> Option<OsString> {
        let map: HashMap<String, OsString> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_os_string()))
            .collect();
        move |name| map.get(name).cloned()
    }

    fn folders(root: &Path, names: &[&str]) -> Vec<PathBuf> {
        names
            .iter()
            .map(|name| {
                let dir = root.join(name);
                fs::create_dir_all(&dir).unwrap();
                dunce::canonicalize(dir).unwrap()
            })
            .collect()
    }

    #[test]
    fn the_folder_comes_from_the_first_named_place_then_the_current_folder() {
        let temp = tempfile::tempdir().unwrap();
        let [cwd, repo, task, claude, cursor] =
            &folders(temp.path(), &["cwd", "repo", "task", "claude", "cursor"])[..]
        else {
            unreachable!()
        };
        let all = vars(&[
            ("ARCHMAP_TASK_REPO", task.as_os_str()),
            ("CLAUDE_PROJECT_DIR", claude.as_os_str()),
            ("WORKSPACE_FOLDER_PATHS", cursor.as_os_str()),
        ]);
        let start = |repo: Option<&OsStr>, var: &dyn Fn(&str) -> Option<OsString>| {
            start_folder(&place_in(cwd, repo, None, var)).unwrap()
        };
        assert_eq!(&start(Some(repo.as_os_str()), &all), repo);
        assert_eq!(&start(None, &all), task);
        let no_task = vars(&[
            ("ARCHMAP_TASK_REPO", OsStr::new("")),
            ("CLAUDE_PROJECT_DIR", claude.as_os_str()),
            ("WORKSPACE_FOLDER_PATHS", cursor.as_os_str()),
        ]);
        assert_eq!(
            &start(None, &no_task),
            claude,
            "an empty value is passed over"
        );
        let cursor_only = vars(&[("WORKSPACE_FOLDER_PATHS", cursor.as_os_str())]);
        assert_eq!(&start(None, &cursor_only), cursor);
        assert_eq!(&start(None, &vars(&[])), cwd);
        // A relative --repo is from the current folder.
        assert_eq!(
            dunce::canonicalize(start(Some(OsStr::new("../repo")), &vars(&[]))).unwrap(),
            *repo
        );
    }

    #[test]
    fn unexpanded_values_are_passed_over_and_a_missing_folder_is_said() {
        let temp = tempfile::tempdir().unwrap();
        let [cwd, claude] = &folders(temp.path(), &["cwd", "claude"])[..] else {
            unreachable!()
        };
        let literal = OsStr::new("${workspaceFolder}");
        let env = vars(&[
            ("ARCHMAP_TASK_REPO", OsStr::new("${env:TASK}")),
            ("CLAUDE_PROJECT_DIR", claude.as_os_str()),
        ]);
        assert_eq!(
            &start_folder(&place_in(cwd, Some(literal), None, &env)).unwrap(),
            claude
        );
        let env = vars(&[("WORKSPACE_FOLDER_PATHS", literal)]);
        assert_eq!(
            &start_folder(&place_in(cwd, Some(literal), None, &env)).unwrap(),
            cwd
        );
        let gone = temp.path().join("gone");
        let error =
            start_folder(&place_in(cwd, Some(gone.as_os_str()), None, &vars(&[]))).unwrap_err();
        assert_eq!(
            error,
            say("mcp-folder-missing", &[("folder", &gone.display())])
        );
    }

    #[test]
    fn a_repo_other_than_the_tasks_is_refused() {
        let temp = tempfile::tempdir().unwrap();
        let [task, other] = &folders(temp.path(), &["task", "other"])[..] else {
            unreachable!()
        };
        // The task sits inside a parent Git repository, but may not read sibling folders.
        assert!(std::process::Command::new("git")
            .arg("-C")
            .arg(temp.path())
            .args(["init", "-q"])
            .status()
            .unwrap()
            .success());
        assert_eq!(
            archmap_infra::git::checkout_root(task).unwrap(),
            dunce::canonicalize(temp.path()).unwrap()
        );
        let env = vars(&[("ARCHMAP_TASK_REPO", task.as_os_str())]);
        let bound = |repo: &Path| bind(&place_in(temp.path(), Some(repo.as_os_str()), None, &env));
        assert_eq!(
            bound(other).unwrap_err(),
            say("mcp-task-elsewhere", &[("folder", &other.display())])
        );
        assert_eq!(&bound(task).unwrap().folder, task);
        assert_eq!(
            &bound(Path::new("${workspaceFolder}")).unwrap().folder,
            task
        );
    }

    #[test]
    fn an_invalid_task_path_does_not_fall_back_to_another_folder() {
        let temp = tempfile::tempdir().unwrap();
        let gone = temp.path().join("gone");
        let env = vars(&[("ARCHMAP_TASK_REPO", gone.as_os_str())]);
        let result = bind(&place_in(temp.path(), None, None, &env));
        assert_eq!(
            result.unwrap_err(),
            say("mcp-folder-missing", &[("folder", &gone.display())])
        );
    }

    #[test]
    fn cursor_folders_count_only_when_they_are_clearly_one_existing_folder() {
        let temp = tempfile::tempdir().unwrap();
        let [one, two] = &folders(temp.path(), &["one", "two"])[..] else {
            unreachable!()
        };
        let single = serde_json::to_string(&[one]).unwrap();
        let both = serde_json::to_string(&[one, two]).unwrap();
        let joined = std::env::join_paths([one, two]).unwrap();
        let with_comma = format!("{},{}", one.display(), two.display());
        assert_eq!(only_folder(one.as_os_str()).as_ref(), Some(one));
        assert_eq!(only_folder(OsStr::new(&single)).as_ref(), Some(one));
        for unclear in [
            OsStr::new(&both),
            joined.as_os_str(),
            OsStr::new(&with_comma),
            OsStr::new(""),
            OsStr::new("   "),
            OsStr::new("[]"),
            OsStr::new("relative/folder"),
            temp.path().join("missing").as_os_str(),
            OsStr::new("${workspaceFolder}"),
        ] {
            assert_eq!(only_folder(unclear), None, "{unclear:?}");
        }
    }

    #[test]
    fn a_project_is_its_git_work_tree_and_home_or_a_root_is_none() {
        let temp = tempfile::tempdir().unwrap();
        let [home, project, plain_folder] =
            &folders(temp.path(), &["home", "home/code/shop", "home/notes"])[..]
        else {
            unreachable!()
        };
        let deep = project.join("src/orders");
        fs::create_dir_all(&deep).unwrap();
        let git = |dir: &Path, args: &[&str]| {
            assert!(std::process::Command::new("git")
                .arg("-C")
                .arg(dir)
                .args(args)
                .output()
                .unwrap()
                .status
                .success());
        };
        git(project, &["init", "-q"]);
        let none = vars(&[]);
        let bound = |cwd: &Path| bind(&place_in(cwd, None, Some(home), &none));
        assert_eq!(
            bound(&deep).unwrap(),
            Bound {
                start: dunce::canonicalize(&deep).unwrap(),
                folder: project.clone(),
            }
        );
        assert_eq!(&bound(plain_folder).unwrap().folder, plain_folder);
        let refusal = |folder: &Path| say("mcp-open-a-project", &[("folder", &folder.display())]);
        assert_eq!(bound(home).unwrap_err(), refusal(home));
        let above = home.parent().unwrap();
        assert_eq!(bound(above).unwrap_err(), refusal(above));
        let root = home.ancestors().last().unwrap();
        assert_eq!(
            bind(&place_in(root, None, None, &none)).unwrap_err(),
            refusal(root)
        );
        // A home folder kept in Git: a project under it without a Git of its own is still a project.
        git(home, &["init", "-q"]);
        assert_eq!(&bound(plain_folder).unwrap().folder, plain_folder);
        assert_eq!(&bound(&deep).unwrap().folder, project);
        assert_eq!(bound(home).unwrap_err(), refusal(home));
    }

    /// The project's own map is read in this checkout, whichever folder it records.
    #[test]
    fn an_own_map_reads_the_code_of_the_checkout_it_sits_in() {
        let temp = tempfile::tempdir().unwrap();
        let [main, here, sub, _] = &folders(
            temp.path(),
            &["main", "here", "here/services/api", "here/code"],
        )[..] else {
            unreachable!()
        };
        let bound = Bound {
            start: sub.clone(),
            folder: here.clone(),
        };
        let map = |repo: Option<&Path>, root: &str| -> MapDocument {
            let mut doc = serde_json::json!({"stages": [], "root": root});
            if let Some(repo) = repo {
                doc["repo"] = repo.to_str().unwrap().into();
            }
            serde_json::from_value(doc).unwrap()
        };
        let gone = temp.path().join("elsewhere/shop");
        // At the top: another checkout (a worktree's main one), a folder not on this computer, or this one.
        for recorded in [main, &gone, here] {
            assert_eq!(
                own_repo(&bound, here, &map(Some(recorded), "."), false).as_ref(),
                Some(here),
                "{recorded:?}"
            );
        }
        assert_eq!(
            own_repo(&bound, here, &map(Some(main), "code"), false).as_ref(),
            Some(here)
        );
        // In a sub-folder: the Git top with the code folder under it, or the sub-folder that records itself.
        assert_eq!(
            own_repo(&bound, sub, &map(Some(&gone), "services/api"), false).as_ref(),
            Some(here)
        );
        assert_eq!(
            own_repo(&bound, sub, &map(Some(sub), "."), false).as_ref(),
            Some(sub)
        );
        let deep = gone.join("services/api");
        assert_eq!(
            own_repo(&bound, sub, &map(Some(&deep), "src"), false).as_ref(),
            Some(sub),
            "the code folder is under neither: where the map sits"
        );
        // An absolute code folder (older maps) is taken under the recorded one.
        let absolute = gone.join("code");
        assert_eq!(
            own_repo(
                &bound,
                here,
                &map(Some(&gone), absolute.to_str().unwrap()),
                false
            )
            .as_ref(),
            Some(here)
        );
        // No folder recorded, or a task's checkout: Workspace::bind's own rules.
        assert_eq!(own_repo(&bound, here, &map(None, "."), false), None);
        assert_eq!(own_repo(&bound, here, &map(Some(main), "."), true), None);
    }

    #[test]
    fn tools_of_a_project_without_a_map_say_the_first_call_draws_one() {
        let listed = drawn_on_first_use(available(true));
        let note = say("mcp-draft-tools", &[]);
        let tools = listed["tools"].as_array().unwrap();
        assert!(tools.iter().all(|t| t["name"] != "progress"), "read only");
        for tool in tools {
            let text = tool["description"].as_str().unwrap();
            assert_eq!(text.ends_with(&note), tool["name"] != "first_map", "{tool}");
        }
    }

    #[test]
    fn old_drawn_maps_are_swept_and_others_stay() {
        let temp = tempfile::tempdir().unwrap();
        let draft = temp.path().join(format!("{DRAFT}x"));
        let other = temp.path().join("other");
        for dir in [&draft, &other] {
            fs::create_dir_all(dir).unwrap();
            fs::write(dir.join("arch-map.json"), "{}").unwrap();
        }
        sweep_older(temp.path(), std::time::Duration::from_secs(3600));
        assert!(draft.exists() && other.exists(), "fresh");
        sweep_older(temp.path(), std::time::Duration::ZERO);
        assert!(!draft.exists() && other.exists(), "only drawn maps go");
    }

    #[test]
    fn file_system_errors_lose_their_numbers() {
        let e = std::io::Error::from_raw_os_error(2);
        assert!(!plain_io(&e).contains("os error"), "{}", plain_io(&e));
        assert_eq!(plain_io(&std::io::Error::other("plain")), "plain");
        assert_eq!(
            without_number("系统找不到指定的路径。 (os error 3)"),
            "系统找不到指定的路径。"
        );
        assert_eq!(without_number("(os error 3) said"), "(os error 3) said");
    }

    #[test]
    fn coded_errors_are_told_from_words() {
        for e in [
            "WORKSPACE_MISMATCH: x",
            "CANCELLED",
            "INDEX_STALE",
            "ENGINE_ERROR: 3",
        ] {
            assert!(coded(e), "{e}");
        }
        for e in [
            "代码位置越界",
            "src/a.c: no such step",
            "Unknown tool",
            "OK",
            "C:\\x: y",
        ] {
            assert!(!coded(e), "{e}");
        }
    }

    #[test]
    fn reader_failures_are_said_in_plain_words() {
        assert_eq!(
            plain("ENGINE_UNAVAILABLE: expected CBM Windows amd64 0.9.0"),
            say("code-facts-code-reading-component-installed", &[])
        );
        assert_eq!(
            plain("ENGINE_ERROR: 0xC0000005"),
            say("code-facts-code-couldn-t-be", &[])
        );
        #[cfg(not(windows))]
        {
            let words = format!("no reader; run {}", archmap_infra::facts::INSTALL_COMMAND);
            assert_eq!(plain(&format!("ENGINE_UNAVAILABLE: {words}")), words);
        }
    }
}
