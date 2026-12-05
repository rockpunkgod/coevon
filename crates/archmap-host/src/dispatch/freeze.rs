//! Freezing a confirmed review: everything is built again from the checkout and must match what the person confirmed;
//! then the task's worktree is made and the task written, before any to-do entry is used up.
use super::Review;
use crate::project::{Prefs, Project};
use archmap_infra::{git, worktree::Worktree};
use archmap_runtime::run_host::{MAP_CHECK, TaskHost};
use std::path::Path;

impl Review {
    pub fn freeze(&self, p: &Project, prefs: &Prefs, storage: &Path) -> Result<String, String> {
        self.readiness()?;
        let _lock = archmap_infra::board::dispatch_lock(storage, &self.repo)?;
        let mut current = Self::prepare_source(p, prefs, storage, self.proposal)?;
        if !current.blockers.is_empty() {
            return Err(current.blockers.join("\n"));
        }
        if current.candidate_files != self.candidate_files {
            return Err("地图涉及的范围变了，请重新审阅。".into());
        }
        for (id, a) in &self.assignments {
            let b = current
                .assignments
                .get_mut(id)
                .ok_or("分工变了，请重新审阅。")?;
            if !a.files.is_subset(&b.files) {
                return Err("有文件没在终审单上给你看过，请重新审阅。".into());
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
                return Err("地图指定的必需测试不能去掉。要改就先改地图。".into());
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
            return Err("待办、分工、分支或地图已变化，请重新审阅。".into());
        }
        let wt = Worktree::create(&self.repo, &self.map, storage)?;
        let folder = wt
            .repo
            .parent()
            .ok_or("终审单和现在的情况对不上，请重新审阅后再派工。")?;
        let id = folder
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or("终审单和现在的情况对不上，请重新审阅后再派工。")?;
        let save = || {
            if wt.target != self.branch
                || wt.base != self.base
                || git::digest_file(&wt.map)? != git::digest_file(&self.map)?
            {
                return Err("终审单和现在的情况对不上，请重新审阅后再派工。".to_string());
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
        save().map_err(|e| format!("{e}。工作树已保留在 {}", folder.display()))?;
        Ok(id.to_owned())
    }
}
