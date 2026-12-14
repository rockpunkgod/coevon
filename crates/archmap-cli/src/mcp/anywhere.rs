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
    // A task binds its agent to its checkout; a --repo naming another folder is refused, as with --map.
    let given = |value: Option<OsString>| {
        value
            .filter(|v| !v.is_empty() && !unexpanded(v))
            .and_then(|v| dunce::canonicalize(place.cwd.join(v)).ok())
    };
    if let (Some(repo), Some(task)) = (
        given(place.repo.map(OsStr::to_owned)),
        given((place.var)("ARCHMAP_TASK_REPO")),
    ) {
        if repo != task {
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
    fn draw(&mut self, code: &mut Option<Index>) -> Result<Value, String> {
        let bound = self.bound()?;
        let ws = Workspace::for_source(&bound.folder).map_err(|e| plain(&e))?;
        let project = bound
            .folder
            .file_name()
            .and_then(OsStr::to_str)
            .map(str::to_owned)
            .unwrap_or_else(|| say("repo-group-file-repository", &[]));
        // Chinese like the `first_map` tool: words for agents stay as they are. Stopping the server stops the reading.
        let (map, index) = archmap_infra::first_map::build_in(
            &ws,
            &project,
            "zh-CN",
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
            if name == "first_map"
                && !(args.is_null() || args.as_object().is_some_and(|a| a.is_empty()))
            {
                return Err("工具参数与 inputSchema 不一致".into());
            }
            let map = self.draw(code)?;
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
        // The reader's and the binding's codes (WORKSPACE_MISMATCH, ENGINE_ERROR, ...) are not for the agent's person.
        let answer =
            self.answer(name, args, access, code)
                .map_err(|e| if coded(&e) { plain(&e) } else { e });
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
        .map(|dir| dir.join("docs/arch-map.json"))
        .find(|map| map.is_file());
    let (map, kept) = match own {
        Some(map) => (map, false),
        None => match kept_map(&bound.folder, &settings_path()).filter(|m| m.is_file()) {
            Some(map) => (map, true),
            None => return Ok(None),
        },
    };
    let full = std::path::absolute(&map).map_err(|e| e.to_string())?;
    let bytes = fs::read(&full).map_err(|e| format!("{}: {}", full.display(), plain_io(&e)))?;
    let doc: MapDocument =
        serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", full.display()))?;
    // A project's own map says where its code is, as with `--map`; a kept map is the project's by where it is filed.
    let ws = Workspace::bind(&full, &doc, kept.then_some(bound.folder.as_path()))?;
    let writes = archmap_infra::map_edit::check_scope(&full, Some(&ws.repo));
    Ok(Some(Serving {
        map: full,
        repo: ws.repo,
        writes,
        _draft: None,
    }))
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
    let text = e.to_string();
    match text.rfind(" (os error ") {
        Some(at) if text.ends_with(')') => text[..at].to_owned(),
        _ => text,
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
