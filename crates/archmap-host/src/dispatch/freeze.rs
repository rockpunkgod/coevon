//! Freezing a confirmed review: everything is built again from the checkout and must match what the person confirmed;
//! then the task's worktree is made and the task written, before any to-do entry is used up.
use super::Review;
use crate::project::{Prefs, Project};
use archmap_infra::i18n::say;
use archmap_infra::{map_edit, worktree::Worktree};
use archmap_runtime::run_host::{MAP_CHECK, TaskHost};
use std::{fs, path::Path};

// Git for Windows may check out CRLF even when the reviewed working file used LF.
// Keep the revision check byte-exact on the original, including for external maps.
fn matches_review(wt: &Worktree, original: &Path, revision: &str) -> Result<bool, String> {
    let before = fs::read_to_string(original).map_err(|e| e.to_string())?;
    if map_edit::revision(original, before.as_bytes())? != revision {
        return Ok(false);
    }
    let checked_out = fs::read_to_string(&wt.map).map_err(|e| e.to_string())?;
    Ok(checked_out == before
        || (wt.map.starts_with(&wt.repo)
            && checked_out.replace("\r\n", "\n") == before.replace("\r\n", "\n")))
}

impl Review {
    pub fn freeze(&self, p: &Project, prefs: &Prefs, storage: &Path) -> Result<String, String> {
        self.readiness()?;
        let _lock = archmap_infra::board::dispatch_lock(storage, &self.repo)?;
        let mut current = match &self.trial {
            Some(trial) => {
                // Reapply only the reviewed role settings. Files and dependencies
                // still have to pass the same independent checks below.
                let mut local = Prefs::default();
                for (id, assignment) in &self.assignments {
                    let choice = self
                        .choices
                        .get(id)
                        .ok_or_else(|| say("dispatch-freeze-roles-have-changed-review", &[]))?;
                    local.roles.insert(assignment.role.clone(), choice.clone());
                }
                trial.prepare(p, &local, storage)?
            }
            None => Self::prepare_source(p, prefs, storage, self.proposal)?,
        };
        if !current.blockers.is_empty() {
            return Err(current.blockers.join("\n"));
        }
        if current.candidate_files != self.candidate_files {
            return Err(say("dispatch-freeze-scope-map-covers-has", &[]));
        }
        for (id, a) in &self.assignments {
            let b = current
                .assignments
                .get_mut(id)
                .ok_or(say("dispatch-freeze-roles-have-changed-review", &[]))?;
            if !a.files.is_subset(&b.files) {
                return Err(say("dispatch-freeze-some-files-weren-t", &[]));
            }
            if b.files.contains(&self.map_file)
                && !a.files.contains(&self.map_file)
                && !current.explicit_map_tests.contains(id)
            {
                b.required_tests.remove(MAP_CHECK);
            }
            b.files = a.files.clone();
            b.depends_on = a.depends_on.clone();
            if !a.required_tests.is_superset(&b.required_tests) {
                return Err(say("dispatch-freeze-required-tests-set-by", &[]));
            }
            b.required_tests = a.required_tests.clone();
        }
        if current.dirty
            || current.map_material != self.map_material
            || current.acceptance != self.acceptance
            || current.entry_roles != self.entry_roles
            || current.origins != self.origins
            || current.entries != self.entries
            || current.choices != self.choices
            || current.plan("review") != self.plan("review")
            || current.repo != self.repo
        {
            return Err(say("dispatch-freeze-do-items-roles-branch", &[]));
        }
        let wt = Worktree::create(&self.repo, &self.map, storage)?;
        let folder = wt
            .repo
            .parent()
            .ok_or(say("dispatch-freeze-review-sheet-doesn-t", &[]))?;
        let id = folder
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or(say("dispatch-freeze-review-sheet-doesn-t", &[]))?;
        let save = || {
            if wt.target != self.branch
                || wt.base != self.base
                || !matches_review(&wt, &self.map, &self.revision)?
            {
                return Err(say("dispatch-freeze-review-sheet-doesn-t", &[]).to_string());
            }
            let inputs = self
                .assignments
                .iter()
                .map(|(stage, role)| (stage.clone(), self.stage_input(stage, role)))
                .collect();
            TaskHost::initialize_with_origins(
                wt.clone(),
                self.plan(id),
                inputs,
                self.approved.clone(),
                self.requirements.values().cloned().collect(),
            )?;
            Ok(())
        };
        save().map_err(|e| {
            say(
                "dispatch-freeze-worktree-kept-at",
                &[("e", &e), ("folder", &folder.display())],
            )
        })?;
        Ok(id.to_owned())
    }
}
