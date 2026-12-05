//! The repo group as the window works with it: which repositories are in it, which map each has, where each stands
//! against its remote, and the Git work done on them in the background (cloning, checking for updates, pulling), so the
//! window never waits for the network. Opening a repository's map is the window's usual way of opening a map.
use crate::wake::Wake;
use archmap_infra::activity::resolved;
use archmap_infra::i18n::say;
use archmap_infra::repo_group::{
    file::{Group, Places},
    git::{self, Pulled, Standing},
};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::mpsc,
    time::{Duration, Instant},
};

/// How often the remotes are asked when the person wants it done for them: an hour (tests make it shorter).
fn every() -> Duration {
    std::env::var("ARCHMAP_REPO_CHECK_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .map_or(Duration::from_secs(3600), Duration::from_secs)
}

/// What a page that needs the code says for a repository set to "map only".
pub fn map_only() -> String {
    say("rgroup-repository-set-map-only", &[])
}

/// What a repository is doing in the background.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Work {
    Cloning,
    Checking,
    Pulling,
}

impl Work {
    fn name(self) -> &'static str {
        match self {
            Work::Cloning => "cloning",
            Work::Checking => "checking",
            Work::Pulling => "pulling",
        }
    }
}

/// What came back from the background, per repository.
enum Done {
    /// The clone, and whether the repository stays in the group if it failed (one a shared group file names).
    Cloned(Result<PathBuf, String>, bool),
    Checked(Result<Standing, String>),
    Pulled(Result<Pulled, String>),
}

#[derive(Default, Clone)]
struct Status {
    standing: Option<Standing>,
    dirty: bool,
    busy: Option<Work>,
    problem: Option<String>,
    /// The commits the last pull brought, so the window can show what came in.
    pulled: Option<(String, String)>,
}

/// The system map being made, or the last one made, for the window.
type Made = Result<Value, String>;

pub struct RepoGroup {
    system: Option<mpsc::Receiver<Made>>,
    pub system_view: Value,
    group: Group,
    places: Places,
    status: BTreeMap<String, Status>,
    jobs: Vec<mpsc::Receiver<(String, Done)>>,
    group_file: PathBuf,
    places_file: PathBuf,
    /// When the remotes were last asked (or the program started), for the hourly check.
    checked: Instant,
}

impl RepoGroup {
    /// The group kept in the program's data folder, beside the settings.
    pub fn load() -> Self {
        let (group_file, places_file) =
            archmap_infra::repo_group::file::group_files(&crate::project::settings_path());
        let mut out = Self {
            system: None,
            system_view: Value::Null,
            group: Group::read(&group_file).unwrap_or_default(),
            places: Places::read(&places_file).unwrap_or_default(),
            status: BTreeMap::new(),
            jobs: Vec::new(),
            group_file,
            places_file,
            checked: Instant::now(),
        };
        out.look();
        out
    }

    fn save(&self) -> Result<(), String> {
        self.group
            .write(&self.group_file)
            .and_then(|_| self.places.write(&self.places_file))
            .map_err(|e| say("rgroup-repo-group-couldn-t", &[("e", &e)]))
    }

    /// Where each repository stands, from what Git already knows (no network): uncommitted work, behind and ahead.
    fn look(&mut self) {
        for repo in &self.group.repos {
            let status = self.status.entry(repo.name.clone()).or_default();
            if status.busy.is_some() {
                continue;
            }
            match self.places.0.get(&repo.name).filter(|p| p.is_dir()) {
                Some(path) => {
                    status.dirty = archmap_infra::git::run(
                        path,
                        // A background look never takes the index lock, so it never wakes the change watch.
                        &[
                            "--no-optional-locks",
                            "status",
                            "--porcelain=v1",
                            "--untracked-files=no",
                        ],
                    )
                    .is_ok_and(|out| !out.is_empty());
                    status.standing = git::standing(path).ok();
                }
                None => {
                    status.dirty = false;
                    status.standing = None;
                }
            }
        }
        self.status
            .retain(|name, _| self.group.repos.iter().any(|r| &r.name == name));
    }

    /// Adds the repositories in some folders (a folder that is a repository, or one holding several). Says which
    /// folders held none.
    pub fn add_folders(&mut self, folders: &[String]) -> Result<Value, String> {
        let mut added = Vec::new();
        let mut none = Vec::new();
        for folder in folders {
            let found = git::find_repos(Path::new(folder));
            if found.is_empty() {
                none.push(
                    Path::new(folder)
                        .file_name()
                        .map_or_else(|| folder.clone(), |n| n.to_string_lossy().into_owned()),
                );
            }
            for path in found {
                let path = resolved(&path).unwrap_or(path);
                if self.places.0.values().any(|p| *p == path) {
                    continue;
                }
                let folder_name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let url = archmap_infra::git::text(&path, &["remote", "get-url", "origin"]).ok();
                let name = self.group.add(&folder_name, url);
                self.places.0.insert(name.clone(), path);
                added.push(name);
            }
        }
        self.save()?;
        self.look();
        Ok(json!({"added": added, "none": none}))
    }

    /// Saves the group as a file to share: names, short names, colours and Git addresses, never this computer's paths
    /// or this person's choices.
    pub fn export(&self, path: &Path) -> Result<(), String> {
        let shared = Group {
            check_hourly: false,
            ..self.group.clone()
        };
        shared
            .write(path)
            .map_err(|e| say("rgroup-repo-group-file-couldn", &[("e", &e)]))
    }

    /// Takes in a shared group file: repositories not yet in the group join it (keeping their short names and colours);
    /// those not on this computer are listed, to be cloned from their Git addresses.
    pub fn import(&mut self, path: &Path) -> Result<Value, String> {
        let shared =
            Group::read(path).map_err(|e| say("rgroup-repo-group-file-can", &[("e", &e)]))?;
        if self.group.name.is_empty() {
            self.group.name = shared.name.clone();
        }
        let mut added = Vec::new();
        for repo in shared.repos {
            let known = self
                .group
                .repos
                .iter()
                .any(|r| r.name == repo.name || (r.url.is_some() && r.url == repo.url));
            if known {
                continue;
            }
            added.push(repo.name.clone());
            self.group.repos.push(repo);
        }
        self.save()?;
        self.look();
        let missing: Vec<&str> = self
            .group
            .repos
            .iter()
            .filter(|r| !self.places.0.get(&r.name).is_some_and(|p| p.is_dir()))
            .map(|r| r.name.as_str())
            .collect();
        Ok(json!({"added": added, "missing": missing}))
    }

    /// Clones a repository the group names but this computer does not have, into a folder, from its Git address.
    pub fn fetch_missing(&mut self, name: &str, folder: &Path, wake: &Wake) -> Result<(), String> {
        let url = self
            .group
            .repos
            .iter()
            .find(|r| r.name == name)
            .ok_or(say("rgroup-repository-isn-t-in", &[]))?
            .url
            .clone()
            .ok_or(say("rgroup-repository-has-no-git", &[]))?;
        let into = folder.join(git::folder_for(&url));
        if into.exists() {
            return Err(say("rgroup-folder-already-has-folder", &[]));
        }
        self.status.entry(name.to_owned()).or_default().busy = Some(Work::Cloning);
        let key = name.to_owned();
        self.spawn(wake, move |send| {
            let done = git::clone(&url, &into, None).map(|()| into);
            send(key, Done::Cloned(done, true));
        });
        Ok(())
    }

    /// Where a repository of the group is on this computer, and where it was cloned from.
    pub fn place_of(&self, name: &str) -> Option<(PathBuf, Option<String>)> {
        let dir = self.places.0.get(name).filter(|p| p.is_dir())?.clone();
        let url = self
            .group
            .repos
            .iter()
            .find(|r| r.name == name)
            .and_then(|r| r.url.clone());
        Some((dir, url))
    }

    /// Every repository of the group that is on this computer, by name.
    pub fn places(&self) -> BTreeMap<String, PathBuf> {
        self.places
            .0
            .iter()
            .filter(|(_, p)| p.is_dir())
            .map(|(n, p)| (n.clone(), p.clone()))
            .collect()
    }

    /// Takes a repository out of the group. Its folder stays where it is.
    pub fn remove(&mut self, name: &str) -> Result<(), String> {
        if !self.group.remove(name) {
            return Err(say("rgroup-repository-isn-t-in", &[]));
        }
        self.places.0.remove(name);
        self.status.remove(name);
        self.save()
    }

    /// Clones a repository into a folder, in the background, and adds it when it is done.
    pub fn clone_into(
        &mut self,
        url: &str,
        folder: &Path,
        branch: Option<String>,
        wake: &Wake,
    ) -> Result<String, String> {
        if !git::plausible_url(url) {
            return Err(say("rgroup-doesn-t-look-like", &[]));
        }
        let into = folder.join(git::folder_for(url));
        if into.exists() {
            return Err(say("rgroup-folder-already-has-folder", &[]));
        }
        let name = self
            .group
            .add(&git::folder_for(url), Some(url.trim().to_owned()));
        self.status.entry(name.clone()).or_default().busy = Some(Work::Cloning);
        let (url, key) = (url.trim().to_owned(), name.clone());
        self.spawn(wake, move |send| {
            let done = git::clone(&url, &into, branch.as_deref()).map(|()| into);
            send(key, Done::Cloned(done, false));
        });
        self.save()?;
        Ok(name)
    }

    /// Turns the hourly check on or off; the next one is an hour from now.
    pub fn set_hourly(&mut self, on: bool) -> Result<(), String> {
        self.group.check_hourly = on;
        self.checked = Instant::now();
        self.save()
    }

    /// How long until the hourly check is due, when it is on.
    pub fn next_check(&self) -> Option<Duration> {
        self.group
            .check_hourly
            .then(|| every().saturating_sub(self.checked.elapsed()))
    }

    /// Asks the remotes when the hourly check is due.
    pub fn tick(&mut self, wake: &Wake) {
        if self.next_check() == Some(Duration::ZERO) {
            self.check_updates(wake);
        }
    }

    /// Asks each repository's remote what is new (the person's own Git, so their sign-ins), one after another.
    pub fn check_updates(&mut self, wake: &Wake) {
        self.checked = Instant::now();
        let repos = self.idle_places();
        for (name, _) in &repos {
            self.status.entry(name.clone()).or_default().busy = Some(Work::Checking);
        }
        self.spawn(wake, move |send| {
            for (name, path) in repos {
                let done = git::fetch(&path).and_then(|()| git::standing(&path));
                send(name, Done::Checked(done));
            }
        });
    }

    /// Pulls the named repositories, or all of them: each only as a fast-forward of a clean checkout.
    pub fn pull(&mut self, names: &[String], wake: &Wake) {
        let repos: Vec<_> = self
            .idle_places()
            .into_iter()
            .filter(|(name, _)| names.is_empty() || names.contains(name))
            .collect();
        for (name, _) in &repos {
            self.status.entry(name.clone()).or_default().busy = Some(Work::Pulling);
        }
        self.spawn(wake, move |send| {
            for (name, path) in repos {
                send(name, Done::Pulled(git::pull(&path)));
            }
        });
    }

    /// Repositories that are here and not already busy.
    fn idle_places(&self) -> Vec<(String, PathBuf)> {
        self.group
            .repos
            .iter()
            .filter(|r| self.status.get(&r.name).is_none_or(|s| s.busy.is_none()))
            .filter_map(|r| Some((r.name.clone(), self.places.0.get(&r.name)?.clone())))
            .filter(|(_, p)| p.is_dir())
            .collect()
    }

    fn spawn(&mut self, wake: &Wake, work: impl FnOnce(&dyn Fn(String, Done)) + Send + 'static) {
        let (tx, rx) = mpsc::channel();
        let wake = wake.clone();
        std::thread::spawn(move || {
            let send = |name: String, done: Done| {
                let _ = tx.send((name, done));
                wake.now();
            };
            work(&send);
        });
        self.jobs.push(rx);
    }

    /// Two to four steps of the group's repositories side by side, to pick which one to use: size, interfaces, what
    /// each takes from, tests, callers and the last change. Read from the maps and Git, quickly, without a code index.
    pub fn compare(&self, items: &[(String, String)], settings: &Path) -> Result<Value, String> {
        use archmap_infra::repo_group::compare::step_facts;
        if !(2..=4).contains(&items.len()) {
            return Err(say("rgroup-choose-two-four-steps", &[]));
        }
        let mut out = Vec::new();
        for (name, step) in items {
            let r = self
                .group
                .repos
                .iter()
                .find(|r| &r.name == name)
                .ok_or(say("rgroup-repository-isn-t-in-2", &[]))?;
            let repo = self
                .places
                .0
                .get(name)
                .filter(|p| p.is_dir())
                .ok_or_else(|| say("rgroup-isn-t-on-computer", &[("name", &name)]))?;
            let map_file = map_of(repo, settings)
                .ok_or_else(|| say("rgroup-has-no-map-yet", &[("name", &name)]))?;
            let map: Value = std::fs::read(&map_file)
                .ok()
                .and_then(|t| serde_json::from_slice(&t).ok())
                .ok_or_else(|| say("rgroup-s-map-can-t", &[("name", &name)]))?;
            let title = map["stages"]
                .as_array()
                .into_iter()
                .flatten()
                .flat_map(|s| s["nodes"].as_array().into_iter().flatten())
                .find(|n| n["id"] == step.as_str())
                .and_then(|n| n["title"].as_str())
                .unwrap_or_default()
                .to_owned();
            let mut facts = step_facts(repo, &map, step)?;
            facts["repo"] = name.clone().into();
            facts["short"] = r.short.clone().into();
            facts["color"] = r.color.clone().into();
            facts["step"] = step.clone().into();
            facts["title"] = title.into();
            // Whether it may be taken: the repository's license, as far as it can be told.
            let license = archmap_infra::assembly::license::of_repo(repo);
            facts["license"] = match &license {
                Some(l) => json!({"id": l.id, "shareAlike": l.share_alike}),
                None => Value::Null,
            };
            out.push(facts);
        }
        Ok(json!({"items": out}))
    }

    /// Searches the module library: every stage, step and interface of the group's maps, best matches first, with the
    /// map to open each in. Read from the map files each time, which is quick and never stale.
    pub fn search(&self, query: &str, settings: &Path) -> Value {
        use archmap_infra::repo_group::library;
        let mut all = Vec::new();
        let mut opened = BTreeMap::new();
        for r in &self.group.repos {
            let Some(repo) = self.places.0.get(&r.name).filter(|p| p.is_dir()) else {
                continue;
            };
            let Some(map) = map_of(repo, settings) else {
                continue;
            };
            let Some(value) = std::fs::read(&map)
                .ok()
                .and_then(|t| serde_json::from_slice::<Value>(&t).ok())
            else {
                continue;
            };
            all.extend(library::entries(&r.name, &value));
            opened.insert(
                r.name.clone(),
                (repo.clone(), map, r.short.clone(), r.color.clone()),
            );
        }
        let results: Vec<Value> = library::search(&all, query, 30)
            .into_iter()
            .map(|(entry, _)| {
                let mut found = library::json(entry);
                if let Some((repo, map, short, color)) = opened.get(&entry.repo) {
                    found["repoPath"] = json!(repo);
                    found["map"] = json!(map);
                    found["short"] = json!(short);
                    found["color"] = json!(color);
                }
                found
            })
            .collect();
        json!({"results": results, "searched": all.len()})
    }

    /// Makes the system map in the background: each repository's map and the names its code uses, matched across
    /// repositories, written as one read-only map in the data folder for the window to open.
    pub fn build_system(&mut self, settings: &Path, wake: &Wake) -> Result<(), String> {
        let parts: Vec<SystemPart> = self
            .group
            .repos
            .iter()
            .filter_map(|r| {
                let repo = self.places.0.get(&r.name).filter(|p| p.is_dir())?;
                let map = map_of(repo, settings)?;
                Some(SystemPart {
                    name: r.name.clone(),
                    short: r.short.clone(),
                    repo: repo.clone(),
                    map,
                    map_only: r.map_only,
                })
            })
            .collect();
        if parts.len() < 2 {
            return Err(say("rgroup-system-map-needs-at", &[]));
        }
        let folder = settings.with_file_name("system-map");
        let group = self.group.name.clone();
        let (tx, rx) = mpsc::channel();
        let wake = wake.clone();
        std::thread::spawn(move || {
            let _ = tx.send(make_system(&group, &parts, &folder));
            wake.now();
        });
        self.system = Some(rx);
        self.system_view = json!({"state": "building"});
        Ok(())
    }

    /// Takes in what the background finished. Returns whether anything changed.
    pub fn poll(&mut self) -> bool {
        if let Some(rx) = &self.system {
            match rx.try_recv() {
                Ok(made) => {
                    self.system = None;
                    self.system_view = match made {
                        Ok(view) => view,
                        Err(e) => json!({"state": "failed", "problem": e}),
                    };
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.system = None;
                    self.system_view = json!({"state": "failed", "problem": say("rgroup-system-map-thread-ended", &[])});
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        let mut finished = Vec::new();
        self.jobs.retain(|rx| {
            loop {
                match rx.try_recv() {
                    Ok(done) => finished.push(done),
                    Err(mpsc::TryRecvError::Empty) => break true,
                    Err(mpsc::TryRecvError::Disconnected) => break false,
                }
            }
        });
        if finished.is_empty() {
            return false;
        }
        for (name, done) in finished {
            let status = self.status.entry(name.clone()).or_default();
            status.busy = None;
            status.problem = None;
            match done {
                Done::Cloned(Ok(path), _) => {
                    let path = resolved(&path).unwrap_or(path);
                    self.places.0.insert(name, path);
                }
                Done::Cloned(Err(e), true) => status.problem = Some(e),
                Done::Cloned(Err(e), false) => {
                    // Nothing was cloned: the repository leaves the group again, and the window says why.
                    self.group.remove(&name);
                    self.status.remove(&name);
                    self.status.entry(String::new()).or_default().problem = Some(e);
                }
                Done::Checked(Ok(standing)) => status.standing = Some(standing),
                Done::Checked(Err(e)) | Done::Pulled(Err(e)) => status.problem = Some(e),
                Done::Pulled(Ok(Pulled::UpToDate)) => {}
                Done::Pulled(Ok(Pulled::Moved { from, to })) => status.pulled = Some((from, to)),
            }
        }
        let _ = self.save();
        self.look();
        true
    }

    /// Whether this checkout is in the group as "map only": its code is not read.
    pub fn map_only(&self, repo: &Path) -> bool {
        self.holding(repo)
            .and_then(|name| self.group.repos.iter().find(|r| r.name == name))
            .is_some_and(|r| r.map_only)
    }

    /// Shows a repository's map only, without reading its code, or reads it again.
    pub fn set_map_only(&mut self, name: &str, on: bool) -> Result<(), String> {
        let repo = self
            .group
            .repos
            .iter_mut()
            .find(|r| r.name == name)
            .ok_or(say("rgroup-repository-isn-t-in-2", &[]))?;
        repo.map_only = on;
        self.save()
    }

    /// The commits the last pull brought into this checkout, until the person has seen them.
    pub fn pulled_into(&self, repo: &Path) -> Option<(String, String)> {
        self.status.get(self.holding(repo)?)?.pulled.clone()
    }

    /// The person has seen what the last pull brought into this checkout.
    pub fn seen_pulled(&mut self, repo: &Path) {
        if let Some(name) = self.holding(repo).map(str::to_owned)
            && let Some(status) = self.status.get_mut(&name)
        {
            status.pulled = None;
        }
    }

    /// The repository a map's checkout belongs to, if it is in the group.
    fn holding(&self, repo: &Path) -> Option<&str> {
        let repo = resolved(repo).unwrap_or_else(|_| repo.to_owned());
        self.places
            .0
            .iter()
            .find(|(_, p)| **p == repo)
            .map(|(name, _)| name.as_str())
    }

    /// For the window: each repository, its colour and short name, the map to open, and where it stands. Paths are for
    /// opening only; the window does not show them.
    pub fn view(&self, open_repo: Option<&Path>, settings: &Path) -> Value {
        let current = open_repo.and_then(|r| self.holding(r));
        let repos: Vec<Value> = self
            .group
            .repos
            .iter()
            .map(|r| {
                let place = self.places.0.get(&r.name).filter(|p| p.is_dir());
                let status = self.status.get(&r.name).cloned().unwrap_or_default();
                let (behind, ahead, alone) = match status.standing {
                    Some(Standing::Tracking { behind, ahead }) => (behind, ahead, false),
                    _ => (0, 0, true),
                };
                json!({
                    "name": r.name, "short": r.short, "color": r.color, "url": r.url,
                    "here": place.is_some(), "repo": place, "map": place.and_then(|p| map_of(p, settings)),
                    "current": current == Some(r.name.as_str()),
                    "dirty": status.dirty, "behind": behind, "ahead": ahead, "alone": alone, "mapOnly": r.map_only,
                    "busy": status.busy.map(Work::name), "problem": status.problem,
                    "pulled": status.pulled.map(|(from, to)| json!({"from": from, "to": to})),
                })
            })
            .collect();
        json!({
            "name": self.group.name, "repos": repos, "checkHourly": self.group.check_hourly,
            "problem": self.status.get("").and_then(|s| s.problem.clone()),
        })
    }
}

/// A repository going into the system map.
struct SystemPart {
    name: String,
    short: String,
    repo: PathBuf,
    map: PathBuf,
    /// Its code is not read, so no connections are inferred from it.
    map_only: bool,
}

/// Reads each repository's map and scans its code, matches the connections and writes the system map.
fn make_system(group: &str, parts: &[SystemPart], folder: &Path) -> Made {
    use archmap_infra::repo_group::{links, system};
    let mut maps = Vec::new();
    let mut names = Vec::new();
    for part in parts {
        let name = &part.name;
        let text = std::fs::read(&part.map)
            .map_err(|e| say("rgroup-s-map-can-t-2", &[("name", &name), ("e", &e)]))?;
        maps.push(
            serde_json::from_slice::<Value>(&text)
                .map_err(|e| say("rgroup-s-map-isn-t", &[("name", &name), ("e", &e)]))?,
        );
        if part.map_only {
            continue;
        }
        let scan = archmap_infra::scanner::Scan::run(&part.repo, false)?;
        names.push((name.clone(), links::names(&scan, &part.repo)));
    }
    let found = links::links(&names);
    let system_parts: Vec<system::Part> = parts
        .iter()
        .zip(&maps)
        .map(|(part, map)| system::Part {
            name: &part.name,
            short: &part.short,
            map,
        })
        .collect();
    let unread: Vec<&str> = parts
        .iter()
        .filter(|p| p.map_only)
        .map(|p| p.name.as_str())
        .collect();
    let (mut map, lost) = system::compose(group, &system_parts, &found);
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    map["repo"] = folder.to_string_lossy().into_owned().into();
    let path = folder.join("arch-map.json");
    let text = serde_json::to_string_pretty(&map).map_err(|e| e.to_string())?;
    std::fs::write(&path, text).map_err(|e| say("rgroup-system-map-couldn-t", &[("e", &e)]))?;
    let maybe = found.iter().filter(|l| !l.sure).count();
    Ok(json!({
        "state": "ready", "map": path, "repos": parts.len(),
        "links": map["links"].as_array().map_or(0, Vec::len), "maybe": maybe, "lost": lost, "mapOnly": unread,
    }))
}

use archmap_infra::repo_group::file::map_of;
