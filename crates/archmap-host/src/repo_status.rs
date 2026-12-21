//! State of the main checkout for the status bar. A failed check never reads as a clean one.
use crate::wake::Wake;
use archmap_infra::git;
use archmap_infra::i18n::say;
use std::{
    path::{Path, PathBuf},
    sync::mpsc,
};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Unchecked,
    /// The directory is not a Git checkout, so there is nothing to verify.
    Unversioned,
    Failed(String),
    Known {
        branch: Option<String>,
        head: Option<String>,
        dirty: usize,
    },
}

#[derive(Default)]
pub struct RepoStatus {
    pub state: State,
    /// Milliseconds since the Unix epoch.
    pub checked_at: Option<u64>,
    pending: Option<(PathBuf, mpsc::Receiver<State>)>,
    stale: bool,
}

/// One `git status` call, so the commit and the change count describe the same moment.
fn read(repo: &Path) -> State {
    let raw = match git::text(
        repo,
        &[
            // A background check must not contend for the index lock with the user's own Git.
            "--no-optional-locks",
            "status",
            "--porcelain=v2",
            "--branch",
            // Count files like the Changes page. A new directory can contain
            // many files, even when the user's default status hides them.
            "--untracked-files=all",
        ],
    ) {
        Ok(raw) => raw,
        Err(error) if error.contains("not a git repository") => return State::Unversioned,
        Err(error) => return State::Failed(error),
    };
    let field = |name: &str| {
        raw.lines()
            .find_map(|line| line.strip_prefix(name))
            .map(str::trim)
            .filter(|value| !value.starts_with('('))
            .map(str::to_owned)
    };
    State::Known {
        branch: field("# branch.head "),
        head: field("# branch.oid ").map(|oid| oid.chars().take(7).collect()),
        dirty: raw
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .count(),
    }
}

impl RepoStatus {
    pub fn reset(&mut self) {
        *self = Self {
            stale: true,
            ..Self::default()
        };
    }
    pub fn refresh(&mut self) {
        self.stale = true;
    }
    pub fn checking(&self) -> bool {
        self.pending.is_some()
    }
    /// Runs after project loads, host operations and whenever the window asks, such as when it
    /// regains focus. There is no timer, so an idle window stays idle.
    pub fn poll(&mut self, repo: Option<&Path>, wake: &Wake) {
        let Some(repo) = repo else {
            self.pending = None;
            return;
        };
        if let Some((asked, rx)) = &self.pending {
            let result = match rx.try_recv() {
                Err(mpsc::TryRecvError::Empty) if asked == repo => return,
                Ok(state) if asked == repo => Some(state),
                Err(mpsc::TryRecvError::Disconnected) if asked == repo => {
                    Some(State::Failed(say("repo-status-git-status-thread-has", &[])))
                }
                // The answer belongs to a project that is no longer open.
                _ => None,
            };
            self.pending = None;
            if let Some(state) = result {
                self.state = state;
                self.checked_at = Some(crate::timeline::epoch_millis());
            }
        }
        if !self.stale {
            return;
        }
        self.stale = false;
        let (tx, rx) = mpsc::channel();
        let (asked, wake) = (repo.to_path_buf(), wake.clone());
        self.pending = Some((asked.clone(), rx));
        std::thread::spawn(move || {
            let _ = tx.send(read(&asked));
            wake.now();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_successful_check_can_report_a_clean_checkout() {
        let temp = tempfile::tempdir().unwrap();
        let missing = temp.path().join("missing");
        assert!(matches!(read(&missing), State::Failed(_)));

        let plain = temp.path().join("plain");
        std::fs::create_dir(&plain).unwrap();
        // Keep discovery inside the fixture even if the temp directory sits under a checkout.
        std::fs::write(plain.join(".git"), "gitdir: missing").unwrap();
        assert!(matches!(
            read(&plain),
            State::Unversioned | State::Failed(_)
        ));

        let repo = temp.path().join("repo");
        std::fs::create_dir(&repo).unwrap();
        let run = |args: &[&str]| git::run(&repo, args).unwrap();
        run(&["init", "-q", "-b", "work"]);
        let State::Known { head, dirty, .. } = read(&repo) else {
            panic!("a new repository is still a readable checkout");
        };
        assert_eq!((head, dirty), (None, 0));

        std::fs::write(repo.join("a.txt"), "one").unwrap();
        run(&["add", "."]);
        run(&[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-qm",
            "base",
        ]);
        let expected = git::text(&repo, &["rev-parse", "HEAD"]).unwrap();
        let State::Known {
            branch,
            head,
            dirty,
        } = read(&repo)
        else {
            panic!("expected a readable checkout");
        };
        assert_eq!(branch.as_deref(), Some("work"));
        assert_eq!(head.as_deref(), Some(&expected[..7]));
        assert_eq!(dirty, 0);

        std::fs::write(repo.join("a.txt"), "two").unwrap();
        std::fs::write(repo.join("# new.txt"), "untracked").unwrap();
        assert!(matches!(read(&repo), State::Known { dirty: 2, .. }));

        std::fs::create_dir_all(repo.join("features/orders")).unwrap();
        std::fs::write(repo.join("features/orders/page.tsx"), "page").unwrap();
        std::fs::write(repo.join("features/orders/api.ts"), "api").unwrap();
        run(&["config", "--local", "status.showUntrackedFiles", "no"]);
        let changes = archmap_infra::changes::uncommitted(&repo);
        assert_eq!(changes.len(), 4);
        assert!(matches!(read(&repo), State::Known { dirty, .. } if dirty == changes.len()));
    }
}
