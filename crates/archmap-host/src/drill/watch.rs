//! What is being changed, for the marks below the map and the changes page: the open checkout and each running task's
//! worktree, looked at with Git off the main loop every few seconds, and at once when a task starts or ends.
use crate::Session;
use archmap_infra::tree_watch::TreeWatch;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

/// How long a look at what is being changed is reused before Git is asked again, at least; a repository where Git takes
/// long is asked less often (five times as long as the last look took, up to a minute), so watching never keeps it busy.
const CHANGES_FOR: Duration = Duration::from_secs(3);
const CHANGES_AT_MOST: Duration = Duration::from_secs(60);

/// Lines being changed, by repository-relative file, as inclusive ranges, each with where the change is: "work" for
/// anything not yet committed in the open checkout, whoever wrote it, and "task" for a running Coevon task's worktree.
pub type Changes = HashMap<String, Vec<(u64, u64, &'static str)>>;

/// Where to look for changes: the open checkout, and each running task's worktree with the commit it was sent out from.
pub struct Places {
    pub(super) repo: PathBuf,
    pub(super) tasks: Vec<(PathBuf, String)>,
    /// The running tasks, so a task starting or ending is looked at at once.
    pub(super) who: String,
}

pub fn places(s: &Session, repo: &Path) -> Places {
    let running = s.work.running();
    let tasks = match &s.tasks {
        Ok(listing) => running
            .iter()
            .filter_map(|r| listing.card(r.id))
            .map(|card| (card.work.repo.to_path_buf(), card.work.base.to_string()))
            .collect(),
        Err(_) => Vec::new(),
    };
    let who = running
        .iter()
        .map(|r| r.id.to_owned())
        .collect::<Vec<_>>()
        .join("|");
    Places {
        repo: repo.to_owned(),
        tasks,
        who,
    }
}

/// What is being changed now: the open checkout against its last commit (new files in full) and each running task's
/// worktree against its base. File names come back as written, not quoted, so names in any language match the index.
pub(super) fn scan(places: &Places) -> Changes {
    let mut out = Changes::new();
    let mut add = |kind: &'static str, ranges: archmap_infra::changes::Ranges| {
        for (file, list) in ranges {
            out.entry(file)
                .or_default()
                .extend(list.into_iter().map(|(a, b)| (a, b, kind)));
        }
    };
    add("work", archmap_infra::changes::uncommitted(&places.repo));
    for (worktree, base) in &places.tasks {
        add("task", archmap_infra::changes::diff(worktree, base));
    }
    out
}

/// What is being changed, looked at in the background when something in the checkout (or a running task's worktree)
/// changed, at most every few seconds, and at once when a task starts or ends. The system tells when a folder changes,
/// so a window left open on a quiet project asks Git nothing. Git runs off the main loop, so nothing waits for it.
#[derive(Default)]
pub struct Watch {
    latest: Arc<Changes>,
    pending: Option<mpsc::Receiver<(Changes, Duration)>>,
    asked: Option<(Instant, String)>,
    /// How long the last look took.
    took: Duration,
    /// The folders being watched; None for one that cannot be, which is then looked at every few seconds.
    folders: Vec<(PathBuf, Option<TreeWatch>)>,
    /// Something changed since the last look.
    changed: Arc<AtomicBool>,
}

impl Watch {
    /// `places` is None while no project is open.
    pub fn poll(&mut self, places: Option<Places>, wake: &crate::wake::Wake) {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok((found, took)) => {
                    self.pending = None;
                    self.took = took;
                    if *self.latest != found {
                        self.latest = Arc::new(found);
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => self.pending = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        let Some(places) = places else {
            // No project: nothing old is shown next time, and nothing is watched.
            self.latest = Arc::default();
            self.asked = None;
            self.pending = None;
            self.folders.clear();
            return;
        };
        self.follow(&places, wake);
        let blind = self.folders.iter().any(|(_, w)| w.is_none());
        let wanted = self.changed.load(Ordering::Acquire) || blind;
        let due = self
            .asked
            .as_ref()
            .is_none_or(|(at, who)| *who != places.who || (wanted && at.elapsed() >= self.every()));
        if self.pending.is_some() || !due {
            return;
        }
        self.changed.store(false, Ordering::Release);
        self.asked = Some((Instant::now(), places.who.clone()));
        let (tx, rx) = mpsc::channel();
        let wake = wake.clone();
        std::thread::spawn(move || {
            let started = Instant::now();
            let found = scan(&places);
            let _ = tx.send((found, started.elapsed()));
            wake.now();
        });
        self.pending = Some(rx);
    }

    fn every(&self) -> Duration {
        (self.took * 5).clamp(CHANGES_FOR, CHANGES_AT_MOST)
    }

    pub fn latest(&self) -> Arc<Changes> {
        self.latest.clone()
    }

    /// Watches the checkout and each running task's worktree, and stops watching what is no longer among them.
    fn follow(&mut self, places: &Places, wake: &crate::wake::Wake) {
        let mut wanted: Vec<&PathBuf> = vec![&places.repo];
        wanted.extend(places.tasks.iter().map(|(worktree, _)| worktree));
        self.folders.retain(|(dir, _)| wanted.contains(&dir));
        for dir in wanted {
            if self.folders.iter().any(|(d, _)| d == dir) {
                continue;
            }
            let (flag, wake) = (self.changed.clone(), wake.clone());
            let watch = TreeWatch::start(dir, move || {
                flag.store(true, Ordering::Release);
                wake.now();
            });
            self.folders.push((dir.clone(), watch));
        }
    }

    /// When to look again: soon after something changed (no sooner than the last look allows), or every few seconds
    /// for a folder that cannot be watched. Nothing while all is quiet.
    pub fn next_tick(&self) -> Option<Duration> {
        let wanted =
            self.changed.load(Ordering::Acquire) || self.folders.iter().any(|(_, w)| w.is_none());
        match (&self.asked, &self.pending) {
            (Some((at, _)), None) if wanted => Some(self.every().saturating_sub(at.elapsed())),
            _ => None,
        }
    }
}
