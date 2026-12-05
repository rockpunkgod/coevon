use crate::wake::Wake;
use archmap_infra::i18n::say;
use archmap_infra::{change_diff, worktree::Worktree};
use archmap_runtime::Plan;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
    sync::mpsc,
};

#[derive(Clone)]
struct Compared {
    base: String,
    snapshot: String,
    touched: BTreeSet<String>,
}

fn calculate(work: &Worktree, cached: Option<Compared>) -> Result<Option<Compared>, String> {
    let snapshot = work.snapshot()?;
    if let Some(hit) = cached.filter(|entry| entry.base == work.base && entry.snapshot == snapshot)
    {
        return Ok(Some(hit));
    }
    let touched = change_diff::touched_steps(work)?;
    // Discard a result computed across an edit and let the worker try the current snapshot.
    Ok((work.snapshot()? == snapshot).then_some(Compared {
        base: work.base.clone(),
        snapshot,
        touched,
    }))
}

struct Job {
    repo: PathBuf,
    rx: mpsc::Receiver<Result<Option<Compared>, String>>,
}

#[derive(Default)]
pub struct Comparisons {
    // Each worktree has an immutable dispatch baseline. Keep its last completed snapshot.
    cached: BTreeMap<PathBuf, Compared>,
    job: Option<Job>,
    refreshed: bool,
    finished: bool,
}

impl Comparisons {
    pub fn refresh(&mut self) {
        self.refreshed = true;
        self.finished = false;
    }

    pub fn poll(&mut self, work: &Worktree, wake: &Wake) -> Result<(), String> {
        if let Some(job) = &self.job {
            let result = match job.rx.try_recv() {
                Ok(result) => result,
                Err(mpsc::TryRecvError::Empty) => return Ok(()),
                Err(mpsc::TryRecvError::Disconnected) => Err(say(
                    "task-view-compare-step-comparison-was-interrupted",
                    &[],
                )),
            };
            let current = !self.refreshed && job.repo == work.repo;
            match result {
                Ok(Some(entry)) => {
                    self.cached.insert(job.repo.clone(), entry);
                    self.finished = current;
                }
                Err(_) if current => {
                    self.cached.remove(&job.repo);
                    self.job = None;
                    self.finished = true;
                    return Err(say("task-view-compare-steps-actually-changed-can", &[]));
                }
                _ => {}
            }
            self.job = None;
        }
        if !self.finished {
            let work = work.clone();
            let cached = self.cached.get(&work.repo).cloned();
            let (tx, rx) = mpsc::channel();
            self.job = Some(Job {
                repo: work.repo.clone(),
                rx,
            });
            self.refreshed = false;
            let wake = wake.clone();
            std::thread::spawn(move || {
                let _ = tx.send(calculate(&work, cached));
                wake.now();
            });
        }
        Ok(())
    }

    pub fn view(&self, work: &Worktree, plan: &Plan, running: bool) -> Value {
        let pending = running || !self.finished;
        let planned: BTreeSet<_> = plan
            .assignments
            .values()
            .flat_map(|a| a.steps.iter().cloned())
            .collect();
        if pending {
            return json!({"pending":true,"planned":planned,"touched":[],"extra":[]});
        }
        let Some(entry) = self.cached.get(&work.repo) else {
            return Value::Null;
        };
        json!({"pending":false, "planned":planned, "touched":entry.touched,
            "extra":entry.touched.difference(&planned).collect::<Vec<_>>()})
    }
}
