//! Giving a repository its first map. The code is read and the draft composed in the background (seconds, minutes on a
//! project with large libraries), so the host keeps answering meanwhile; the window follows along through the `creating`
//! scope, which says which step the reading is at. When the code gives nothing to draw (no supported language, or the
//! code engine is missing), the repository still gets a map: one with no steps yet, as before, for an agent to draw.
//! Stopping is asked for and then confirmed: the reading stops at its next step, and only then can another map be made.
use crate::wake::Wake;
use archmap_infra::i18n::say;
use archmap_infra::{Workspace, facts::Index, first_map};
use serde_json::{Value, json};
use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::Instant,
};

type Made = Result<(Value, Option<Index>), String>;

#[derive(serde::Deserialize)]
pub struct DraftSource {
    pub map: PathBuf,
    pub repo: PathBuf,
}

pub enum Destination {
    New,
    /// The settings key before the empty map is replaced, including its checkout binding.
    PickedEmpty {
        key: PathBuf,
        revision: String,
    },
    RedrawOpen {
        key: PathBuf,
        revision: String,
        repo: PathBuf,
    },
    RebuildCopy {
        source: DraftSource,
    },
}

struct Job {
    ws: Workspace,
    name: String,
    target: PathBuf,
    destination: Destination,
    aside: bool,
    started: Instant,
    cancel: Arc<AtomicBool>,
    /// Which step the reading is at, as `first_map::build` says it.
    stage: Arc<Mutex<&'static str>>,
    done: mpsc::Receiver<Made>,
}

/// What came of a read: the map to save and open (with the index it was made from, when there is one), or why the map
/// has no steps.
pub struct Finished {
    pub ws: Workspace,
    pub name: String,
    pub target: PathBuf,
    /// Picking a saved empty map can still open it when there is nothing to draw.
    pub destination: Destination,
    pub aside: bool,
    pub seconds: f64,
    /// Stopping was asked for: whatever came of the reading is not saved or opened.
    pub stopped: bool,
    pub made: Made,
}

#[derive(Default)]
pub struct Creating {
    /// The custom map and checkout of the last retryable redraw. A retry never depends on which project is open.
    pub retry_redraw: Option<(DraftSource, bool)>,
    job: Option<Job>,
    /// Counts the maps asked for, so the window can tell this one from an earlier one.
    pub asked: u64,
    pub view: Value,
}

impl Creating {
    pub fn busy(&self) -> bool {
        self.job.is_some()
    }

    pub fn start(
        &mut self,
        place: (Workspace, String, PathBuf),
        destination: Destination,
        aside: bool,
        lang: &'static str,
        wake: &Wake,
    ) -> Value {
        let (ws, name, target) = place;
        let cancel = Arc::new(AtomicBool::new(false));
        let stage = Arc::new(Mutex::new("listing"));
        let (tx, done) = mpsc::channel();
        let (workspace, project, flag, at, wake) = (
            ws.clone(),
            name.clone(),
            cancel.clone(),
            stage.clone(),
            wake.clone(),
        );
        std::thread::spawn(move || {
            let report = |now: &'static str| {
                let mut stage = at.lock().unwrap_or_else(|e| e.into_inner());
                if *stage != now {
                    *stage = now;
                    wake.now();
                }
            };
            let _ = tx.send(first_map::build_in(
                &workspace, &project, lang, flag, &report,
            ));
            wake.now();
        });
        self.retry_redraw = None;
        self.asked += 1;
        self.view = json!({"asked": self.asked, "state": "reading", "stage": "listing",
            "name": name, "started": crate::timeline::epoch_millis(), "aside": aside});
        let response = reply(&ws, json!({"asked": self.asked}));
        self.job = Some(Job {
            ws,
            name,
            target,
            destination,
            aside,
            started: Instant::now(),
            cancel,
            stage,
            done,
        });
        response
    }

    pub fn set_aside(&mut self, asked: u64, aside: bool) -> bool {
        let Some(job) = &mut self.job else {
            return false;
        };
        if asked != self.asked {
            return false;
        }
        job.aside = aside;
        self.view["aside"] = aside.into();
        true
    }

    /// Asks the read under way to stop, when it is the one meant. It stops at its next
    /// step; until then the window says it is stopping, and nothing is saved or opened when it ends.
    pub fn cancel(&mut self, asked: u64) -> bool {
        let Some(job) = &self.job else {
            return false;
        };
        if asked != self.asked {
            return false;
        }
        job.cancel.store(true, Ordering::Release);
        self.view["state"] = "stopping".into();
        true
    }

    /// The read that just finished, if one did; otherwise the step the one under way is at goes into the view.
    pub fn poll(&mut self) -> Option<Finished> {
        let job = self.job.as_ref()?;
        let made = match job.done.try_recv() {
            Err(mpsc::TryRecvError::Empty) => {
                let stage = *job.stage.lock().unwrap_or_else(|e| e.into_inner());
                self.view["stage"] = stage.into();
                return None;
            }
            Ok(made) => made,
            Err(mpsc::TryRecvError::Disconnected) => {
                Err(say("creating-code-reading-thread-ended", &[]))
            }
        };
        let job = self.job.take()?;
        Some(Finished {
            ws: job.ws,
            name: job.name,
            target: job.target,
            destination: job.destination,
            aside: job.aside,
            seconds: job.started.elapsed().as_secs_f64(),
            stopped: job.cancel.load(Ordering::Acquire),
            made,
        })
    }
}

impl Drop for Creating {
    fn drop(&mut self) {
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Release);
        }
    }
}

/// The picker names the source folder. Only a nested folder needs a different checkout for opening the map.
pub fn reply(ws: &Workspace, mut value: Value) -> Value {
    if ws.repo != ws.source {
        value["repo"] = json!(ws.repo);
    }
    value
}

pub fn finished(asked: u64, done: &Finished, state: &str) -> Value {
    let mut view = json!({"asked": asked, "state": state, "name": done.name, "aside": done.aside,
        "repo": done.ws.repo, "map": done.target, "opened": false});
    if done.ws.repo != done.ws.source {
        view["source"] = json!(done.ws.source);
    }
    view
}

/// What the window says about a finished first map: how many stages and steps, and how much code it reaches.
pub fn summary(map: &Value) -> Value {
    let stages = map["stages"].as_array().map_or(0, Vec::len);
    let steps: usize = map["stages"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|s| s["nodes"].as_array().map_or(0, Vec::len))
        .sum();
    json!({
        "stages": stages, "steps": steps,
        "overview": map["overview"]["kind"] == "source_tree",
        "files": map["draft"]["coverage"]["files"].as_u64().unwrap_or_default(),
        "covered": map["draft"]["coverage"]["covered"].as_u64().unwrap_or_default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_current_read_can_be_set_aside() {
        let mut creating = Creating::default();
        let dir = tempfile::tempdir().unwrap();
        let (_, _, wake) = Wake::channel();
        let request = creating.start(
            (
                Workspace::for_source(dir.path()).unwrap(),
                "board".into(),
                dir.path().join("map.json"),
            ),
            Destination::New,
            false,
            first_map::DEFAULT_LANGUAGE,
            &wake,
        );
        let asked = request["asked"].as_u64().unwrap();
        assert_eq!(creating.view["name"], "board");
        assert!(creating.view["started"].as_u64().unwrap() > 0);
        let initial = creating.view.clone();
        assert!(!creating.set_aside(asked + 1, true));
        assert_eq!(creating.view, initial);
        assert!(creating.set_aside(asked, true));
        assert_eq!(creating.view["aside"], true);
        assert!(creating.set_aside(asked, false));
        assert_eq!(creating.view, initial);
        assert!(creating.set_aside(asked, true));
        creating.cancel(asked);
        let deadline = Instant::now() + std::time::Duration::from_secs(10);
        loop {
            if let Some(done) = creating.poll() {
                assert!(done.aside && done.stopped);
                break;
            }
            assert!(Instant::now() < deadline);
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(!creating.set_aside(asked, false));
    }

    #[test]
    fn stopping_keeps_the_job_busy_until_its_result_arrives() {
        let (tx, done) = mpsc::channel();
        let mut creating = Creating {
            retry_redraw: None,
            asked: 7,
            view: json!({"asked":7, "state":"reading", "stage":"reading"}),
            job: Some(Job {
                ws: Workspace {
                    repo: PathBuf::new(),
                    source: PathBuf::new(),
                },
                name: String::new(),
                target: PathBuf::new(),
                destination: Destination::New,
                aside: false,
                started: Instant::now(),
                cancel: Arc::default(),
                stage: Arc::new(Mutex::new("reading")),
                done,
            }),
        };
        assert!(!creating.cancel(6));
        assert!(creating.cancel(7));
        assert!(creating.poll().is_none());
        assert!(creating.busy());
        assert_eq!(creating.view["state"], "stopping");
        tx.send(Err("CANCELLED".into())).unwrap();
        assert!(creating.poll().unwrap().stopped);
        assert!(!creating.busy());
    }
}
