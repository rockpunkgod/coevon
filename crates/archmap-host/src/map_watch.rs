//! Follow atomic file replacements as well as ordinary saves, retaining the user's view and drafts.
use crate::{Session, project::Project, wake::Wake};
use archmap_infra::i18n::say;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::mpsc,
    time::{Duration, Instant, SystemTime},
};

pub struct Watcher {
    updates: mpsc::Receiver<(String, Result<Project, String>)>,
    _shutdown: mpsc::Sender<()>,
}

#[derive(Clone, PartialEq)]
struct Stamp {
    time: SystemTime,
    size: u64,
}

fn stamp(path: &Path) -> Option<Stamp> {
    let m = fs::metadata(path).ok()?;
    Some(Stamp {
        time: m.modified().ok()?,
        size: m.len(),
    })
}

fn changed(
    path: &Path,
    requested: Option<&Path>,
    previous: &str,
) -> Result<Option<Project>, String> {
    let raw = fs::read(path).map_err(|e| e.to_string())?;
    if archmap_infra::map_edit::revision(path, &raw)? == previous {
        return Ok(None);
    }
    Project::open_bound(path, requested).map(Some)
}

impl Watcher {
    fn start(p: &Project, wake: Wake) -> Self {
        let (stop_tx, stop_rx) = mpsc::channel();
        let (tx, rx) = mpsc::channel();
        let path: PathBuf = p.path.clone();
        let requested = p.requested_repo.clone();
        let mut rev = p.revision.clone();
        // A map update an agent hands in beside the map wakes the host too; the session reads it.
        let proposal = archmap_infra::map_update::proposal_path(&path);
        std::thread::spawn(move || {
            let mut previous_stamp = None;
            let mut previous_update = stamp(&proposal);
            let mut last_hash = Instant::now();
            let mut last_error = None;
            while let Err(mpsc::RecvTimeoutError::Timeout) =
                stop_rx.recv_timeout(Duration::from_millis(650))
            {
                let update = stamp(&proposal);
                if update != previous_update {
                    previous_update = update;
                    wake.now();
                }
                let now = stamp(&path);
                // Some editors preserve both size and mtime. Periodically check bytes even then.
                if now == previous_stamp
                    && last_error.is_none()
                    && last_hash.elapsed() < Duration::from_secs(12)
                {
                    continue;
                }
                previous_stamp = now;
                last_hash = Instant::now();
                let base = rev.clone();
                let result = match changed(&path, requested.as_deref(), &rev) {
                    Ok(Some(project)) => {
                        rev = project.revision.clone();
                        last_error = None;
                        Ok(project)
                    }
                    Ok(None) if last_error.take().is_some() => {
                        Project::open_bound(&path, requested.as_deref())
                    }
                    Ok(None) => continue,
                    Err(e) => {
                        if last_error.as_ref() == Some(&e) {
                            continue;
                        }
                        last_error = Some(e.clone());
                        Err(e)
                    }
                };
                if tx.send((base, result)).is_err() {
                    break;
                }
                wake.now();
            }
        });
        Self {
            updates: rx,
            _shutdown: stop_tx,
        }
    }
}

pub fn poll(s: &mut Session) {
    let Some(current) = &s.project else {
        return;
    };
    let watch = s
        .watcher
        .get_or_insert_with(|| Watcher::start(current, s.wake.clone()));
    let Ok((base, update)) = watch.updates.try_recv() else {
        return;
    };
    if base != current.revision {
        s.watcher = None;
        s.wake.now();
        return;
    }
    match update {
        Err(e) => s.notice = say("map-watch-outside-change-can-t", &[("e", &e)]),
        Ok(next) => {
            if next.key != current.key || next.repo != current.repo || next.source != current.source
            {
                s.error = say("map-watch-outside-change-switched-map", &[]);
                return;
            }
            if next.revision == current.revision {
                return;
            }
            let evidence = s.decision_evidence.load_main(&next);
            crate::checks::discard_trial(s);
            s.project = Some(next);
            crate::chat::refresh_context(s);
            s.notice = say("map-watch-loaded-map-changed-outside", &[]);
            if evidence.is_err() {
                s.notice
                    .push_str(&say("map-watch-map-activity-waiting-for", &[]));
            }
        }
    }
}

/// Reads the map again right after the host itself wrote it (a reviewed draft, a taken map update), so the next action
/// works on what is on disk instead of waiting for the watcher's next look. The watcher starts over from this revision.
pub fn reload(s: &mut Session) -> Result<(), String> {
    let Some(current) = &s.project else {
        return Ok(());
    };
    let next = Project::open_bound(&current.path, current.requested_repo.as_deref())?;
    if next.revision == current.revision {
        return Ok(());
    }
    let _ = s.decision_evidence.load_main(&next);
    crate::checks::discard_trial(s);
    s.project = Some(next);
    s.watcher = None;
    crate::chat::refresh_context(s);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn replacement_invalid_intermediate_and_return_to_original_bytes() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("arch-map.json");
        let make = |title: &str| {
            serde_json::to_vec(&json!({"project":"test","root":".","stages":[{"id":"A","nodes":[{"id":"A1","title":title}]}]})).unwrap()
        };
        let old = make("旧");
        fs::write(&path, &old).unwrap();
        let p = Project::open_bound(&path, Some(temp.path())).unwrap();
        assert!(
            changed(&path, Some(temp.path()), &p.revision)
                .unwrap()
                .is_none()
        );
        fs::write(&path, "{").unwrap();
        assert!(changed(&path, Some(temp.path()), &p.revision).is_err());
        fs::write(&path, make("新")).unwrap();
        let next = changed(&path, Some(temp.path()), &p.revision)
            .unwrap()
            .unwrap();
        assert_eq!(next.doc.nodes().next().unwrap().title, "新");
        fs::write(&path, old).unwrap();
        assert_eq!(
            changed(&path, Some(temp.path()), &next.revision)
                .unwrap()
                .unwrap()
                .revision,
            p.revision
        );
    }
}
