//! The code index of the open project, kept for going down from the map to functions. It is built in the background the
//! first time someone goes below the map, reused while the code stays the same, and rebuilt when it changes. Nothing here
//! calls a model or the network: the index is the pinned engine that ships with the program.
use crate::wake::Wake;
use archmap_infra::i18n::say;
use archmap_infra::{Workspace, facts::Index};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

/// How often the code is checked for changes while someone is looking below the map.
const RECHECK: Duration = Duration::from_secs(5);
/// The longest wait before reading again code that keeps changing while it is read.
const AGAIN_AT_MOST: Duration = Duration::from_secs(30);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum State {
    /// Nobody has gone below the map yet, so nothing has been read.
    #[default]
    Idle,
    /// Reading the code for the first time, or again after it changed.
    Reading,
    Ready,
    Failed(String),
}

/// A read in progress: its cancel flag and where its index arrives.
type Building = (Arc<AtomicBool>, mpsc::Receiver<Result<Index, String>>);

/// Indexes of repositories looked at recently are kept, so switching back between the repositories of a group is quick.
const KEEP: usize = 3;

fn remember<K: PartialEq, V>(kept: &mut Vec<(K, V)>, key: K, index: V) {
    kept.retain(|(k, _)| *k != key);
    kept.push((key, index));
    if kept.len() > KEEP {
        kept.remove(0);
    }
}

fn switch_index<K: PartialEq, V>(
    kept: &mut Vec<(K, V)>,
    opening: Option<&K>,
    leaving: Option<(K, V)>,
) -> Option<V> {
    // The requested index may be the oldest one when the cache is full.
    let next = kept
        .iter()
        .position(|(key, _)| Some(key) == opening)
        .map(|at| kept.remove(at).1);
    if let Some((key, index)) = leaving {
        remember(kept, key, index);
    }
    next
}

#[derive(Default)]
pub struct CodeFacts {
    /// The repository and code root the index belongs to.
    of: Option<(PathBuf, PathBuf)>,
    /// Indexes of the repositories looked at before, most recent last; checked for freshness again when reused.
    kept: Vec<((PathBuf, PathBuf), Arc<Index>)>,
    pub index: Option<Arc<Index>>,
    pub state: State,
    building: Option<Building>,
    checking: Option<mpsc::Receiver<bool>>,
    /// How long to wait before reading again, after the code changed while it was being read (an agent at work);
    /// doubles each time it happens again, so code that keeps changing is not read over and over.
    again_after: Duration,
    checked_at: Option<Instant>,
}

/// What failed, said so that the person knows what to do.
pub(crate) fn plain(e: &str) -> String {
    if e.starts_with("ENGINE_UNAVAILABLE") {
        say("code-facts-code-reading-component-installed", &[])
    } else if e.starts_with("WORKSPACE_MISMATCH") {
        say("code-facts-project-s-code-folder", &[])
    } else if e.starts_with("INDEX_STALE") {
        say("code-facts-code-folder-has-index", &[])
    } else if e == "CANCELLED" {
        say("code-facts-reading-code-was-cancelled", &[])
    } else if e.starts_with("TIMEOUT") || e.contains("TIMEOUT") {
        say("code-facts-reading-code-timed-out", &[])
    } else if !e.starts_with(|c: char| c.is_ascii())
        || archmap_infra::first_map::is_own_reason(e)
        || archmap_infra::i18n::original(e) != e
    {
        // Already said for a person (the first map's own reasons).
        e.to_owned()
    } else {
        // The engine's own words stay in the log; the page says what to do.
        eprintln!("code index: {e}");
        say("code-facts-code-couldn-t-be", &[])
    }
}

impl CodeFacts {
    /// What is said about the index on the page.
    pub fn status(&self) -> (&'static str, Option<&str>) {
        match &self.state {
            State::Idle => ("idle", None),
            State::Reading => ("reading", None),
            State::Ready => ("ready", None),
            State::Failed(e) => ("failed", Some(e)),
        }
    }

    /// Takes an index someone else just built for this workspace (a first map is made from one), so nothing is read twice.
    pub fn adopt(&mut self, ws: &Workspace, index: Index) {
        self.stop();
        self.of = Some((ws.repo.clone(), ws.source.clone()));
        self.index = Some(Arc::new(index));
        self.state = State::Ready;
        self.checked_at = Some(Instant::now());
    }

    pub fn keep(&mut self, ws: &Workspace, index: Index) {
        let key = (ws.repo.clone(), ws.source.clone());
        if self.of.as_ref() == Some(&key) {
            self.adopt(ws, index);
        } else {
            remember(&mut self.kept, key, Arc::new(index));
        }
    }

    /// Asks for a fresh look at the code soon, for example after the person moves to another layer.
    pub fn recheck(&mut self) {
        self.checked_at = None;
    }

    fn stop(&mut self) {
        if let Some((cancel, _)) = self.building.take() {
            cancel.store(true, Ordering::Release);
        }
        self.checking = None;
    }

    fn start(&mut self, ws: Workspace, wake: &Wake) {
        self.start_after(ws, wake, Duration::ZERO);
    }

    fn start_after(&mut self, ws: Workspace, wake: &Wake, delay: Duration) {
        let cancel = Arc::new(AtomicBool::new(false));
        let (tx, rx) = mpsc::channel();
        let (flag, wake) = (cancel.clone(), wake.clone());
        std::thread::spawn(move || {
            let until = Instant::now() + delay;
            while Instant::now() < until {
                if flag.load(Ordering::Acquire) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            let built =
                Index::refresh_controlled(&Index::installed(), &ws, None, flag).and_then(|index| {
                    index.warm()?;
                    Ok(index)
                });
            let _ = tx.send(built);
            wake.now();
        });
        self.building = Some((cancel, rx));
        self.state = State::Reading;
    }

    /// Runs on every turn of the loop. `wanted` is whether someone is looking below the map.
    pub fn poll(&mut self, ws: Option<Workspace>, wanted: bool, wake: &Wake) {
        let of = ws.as_ref().map(|w| (w.repo.clone(), w.source.clone()));
        if of != self.of {
            // Another project: what was read belongs to the last one, and is kept for a while in case it comes back.
            self.stop();
            let leaving = self.of.take().zip(self.index.take());
            self.index = switch_index(&mut self.kept, of.as_ref(), leaving);
            self.state = if self.index.is_some() {
                State::Ready
            } else {
                State::Idle
            };
            self.of = of;
            // A reused index is looked at again soon, like any other; a stale one is replaced in the background.
            self.checked_at = None;
            self.again_after = Duration::ZERO;
        }
        let Some(ws) = ws else { return };
        if let Some((_, rx)) = &self.building {
            match rx.try_recv() {
                Err(mpsc::TryRecvError::Empty) => {}
                Ok(Ok(index)) => {
                    self.building = None;
                    self.index = Some(Arc::new(index));
                    self.state = State::Ready;
                    self.checked_at = Some(Instant::now());
                    self.again_after = Duration::ZERO;
                }
                Ok(Err(e)) if e.starts_with("SOURCE_CHANGED") => {
                    // The code changed while it was read: read it again once it has had a moment to settle. The
                    // page keeps saying it is reading (and an older index, if any, stays in use).
                    self.again_after =
                        (self.again_after * 2).clamp(Duration::from_secs(1), AGAIN_AT_MOST);
                    let again = Workspace {
                        repo: ws.repo.clone(),
                        source: ws.source.clone(),
                    };
                    let delay = self.again_after;
                    self.start_after(again, wake, delay);
                }
                Ok(Err(e)) => {
                    self.building = None;
                    self.state = State::Failed(plain(&e));
                    self.again_after = Duration::ZERO;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.building = None;
                    self.state = State::Failed(plain(&say("asm-code-reading-thread-ended", &[])));
                }
            }
        }
        if let Some(rx) = &self.checking {
            match rx.try_recv() {
                Err(mpsc::TryRecvError::Empty) => {}
                Ok(fresh) => {
                    self.checking = None;
                    self.checked_at = Some(Instant::now());
                    if !fresh && self.building.is_none() {
                        // The old index stays on the page until the new one is ready.
                        let again = Workspace {
                            repo: ws.repo.clone(),
                            source: ws.source.clone(),
                        };
                        self.start(again, wake);
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => self.checking = None,
            }
        }
        if !wanted || self.building.is_some() {
            return;
        }
        match &self.index {
            None if self.state != State::Ready && !matches!(self.state, State::Failed(_)) => {
                self.start(ws, wake)
            }
            Some(index)
                if self.checking.is_none()
                    && self.checked_at.is_none_or(|t| t.elapsed() >= RECHECK) =>
            {
                let (tx, rx) = mpsc::channel();
                let (index, wake) = (index.clone(), wake.clone());
                std::thread::spawn(move || {
                    let _ = tx.send(index.ensure_fresh().is_ok());
                    wake.now();
                });
                self.checking = Some(rx);
                self.checked_at = Some(Instant::now());
            }
            _ => {}
        }
    }

    /// Reading failed and the person asks to try again.
    pub fn retry(&mut self) {
        if matches!(self.state, State::Failed(_)) {
            self.state = State::Idle;
        }
    }
}

impl Drop for CodeFacts {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_a_background_draft_reuses_the_oldest_kept_index() {
        let mut kept = Vec::new();
        remember(&mut kept, "draft", 10);
        assert_eq!(
            switch_index(&mut kept, Some(&"first"), Some(("original", 11))),
            None
        );
        assert_eq!(
            switch_index(&mut kept, Some(&"second"), Some(("first", 12))),
            None
        );

        let mut after_one_more_project = kept.clone();
        assert_eq!(
            switch_index(&mut kept, Some(&"draft"), Some(("second", 13))),
            Some(10)
        );
        assert_eq!(kept, [("original", 11), ("first", 12), ("second", 13)]);

        assert_eq!(
            switch_index(
                &mut after_one_more_project,
                Some(&"third"),
                Some(("second", 13))
            ),
            None
        );
        assert_eq!(
            switch_index(
                &mut after_one_more_project,
                Some(&"draft"),
                Some(("third", 14))
            ),
            None
        );
    }

    #[test]
    fn plain_keeps_the_drafts_reason_and_explains_engine_errors() {
        let reason = archmap_infra::first_map::nothing_to_draw("en");
        assert_eq!(plain(&reason), reason);
        assert_eq!(
            plain("ENGINE_ERROR: x"),
            say("code-facts-code-couldn-t-be", &[])
        );
    }
}
