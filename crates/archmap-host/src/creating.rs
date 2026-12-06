//! Giving a repository its first map. The code is read and the draft composed in the background (seconds on a large
//! repository), so the host keeps answering meanwhile; the window follows along through the `creating` scope. When the
//! code gives nothing to draw (no supported language, or the code engine is missing), the repository still gets a map:
//! one with no steps yet, as before, for an agent to draw.
use crate::wake::Wake;
use archmap_infra::i18n::say;
use archmap_infra::{facts::Index, first_map};
use serde_json::{Value, json};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::Instant,
};

type Made = Result<(Value, Index), String>;

struct Job {
    repo: PathBuf,
    name: String,
    target: PathBuf,
    replace: bool,
    started: Instant,
    cancel: Arc<AtomicBool>,
    done: mpsc::Receiver<Made>,
}

/// What came of a read: the map to save and open (with the index it was made from, when there is one), or why the map
/// has no steps.
pub struct Finished {
    pub repo: PathBuf,
    pub name: String,
    pub target: PathBuf,
    /// The map at `target` has no steps and is drawn over (see `project::maps::replace_empty`), not a new one.
    pub replace: bool,
    pub seconds: f64,
    pub made: Made,
}

#[derive(Default)]
pub struct Creating {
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
        repo: PathBuf,
        name: String,
        target: PathBuf,
        replace: bool,
        wake: &Wake,
    ) -> u64 {
        let cancel = Arc::new(AtomicBool::new(false));
        let (tx, done) = mpsc::channel();
        let (dir, project, flag, wake) = (repo.clone(), name.clone(), cancel.clone(), wake.clone());
        std::thread::spawn(move || {
            let _ = tx.send(first_map::build(&dir, &project, flag));
            wake.now();
        });
        self.asked += 1;
        self.view = json!({"asked": self.asked, "state": "reading"});
        self.job = Some(Job {
            repo,
            name,
            target,
            replace,
            started: Instant::now(),
            cancel,
            done,
        });
        self.asked
    }

    /// Stops the read under way: nothing is saved or opened when it ends, and another map can be asked for at once.
    pub fn cancel(&mut self) -> bool {
        let Some(job) = self.job.take() else {
            return false;
        };
        job.cancel.store(true, Ordering::Release);
        self.view = json!({"asked": self.asked, "state": "cancelled"});
        true
    }

    /// The read that just finished, if one did.
    pub fn poll(&mut self) -> Option<Finished> {
        let job = self.job.as_ref()?;
        let made = match job.done.try_recv() {
            Err(mpsc::TryRecvError::Empty) => return None,
            Ok(made) => made,
            Err(mpsc::TryRecvError::Disconnected) => {
                Err(say("creating-code-reading-thread-ended", &[]))
            }
        };
        let job = self.job.take()?;
        Some(Finished {
            repo: job.repo,
            name: job.name,
            target: job.target,
            replace: job.replace,
            seconds: job.started.elapsed().as_secs_f64(),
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
        "files": map["draft"]["coverage"]["files"], "covered": map["draft"]["coverage"]["covered"],
    })
}
