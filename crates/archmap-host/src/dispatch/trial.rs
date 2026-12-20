//! A request made from the business map. No saved to-do is checked, unchecked or
//! consumed. The exact map, checkout and permitted files are rechecked at freeze.
use super::Review;
use crate::project::{Prefs, Project, Todo, legacy::Basket};
use archmap_infra::i18n::say;
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

#[derive(Clone, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trial {
    pub map: PathBuf,
    pub repo: PathBuf,
    pub revision: String,
    pub groups: Vec<String>,
    pub files: BTreeSet<String>,
    pub note: String,
}

impl Trial {
    pub fn prepare(&self, p: &Project, prefs: &Prefs, storage: &Path) -> Result<Review, String> {
        if self.map != p.path || self.repo != p.repo || self.revision != p.revision {
            return Err(say("dispatch-prepare-map-has-changed-open", &[]));
        }
        let note = self.note.trim();
        if note.is_empty() || note.chars().count() > 2000 {
            return Err(say("guide-note-required", &[]));
        }
        let (ids, files) = archmap_infra::guide::trial_scope(&p.doc, &p.binding(), &self.groups)?;
        if files != self.files {
            return Err(say("dispatch-freeze-scope-map-covers-has", &[]));
        }
        // In particular, do not copy the project's conversation history into a trial.
        let todo = Todo {
            step: ids[0].clone(),
            note: note.to_owned(),
            checked: true,
            legacy_item: Some(Basket {
                ids,
                note: note.to_owned(),
                ..Basket::default()
            }),
            ..Todo::default()
        };
        let isolated = Prefs {
            todos: vec![todo],
            roles: prefs.roles.clone(),
            ..Default::default()
        };
        let mut review = Review::prepare_filtered(p, &isolated, storage, None, Some(&files))?;
        let actual: BTreeSet<_> = review
            .assignments
            .values()
            .flat_map(|a| a.files.iter().cloned())
            .collect();
        if actual != files {
            return Err(say("dispatch-freeze-scope-map-covers-has", &[]));
        }
        review.trial = Some(self.clone());
        Ok(review)
    }
}
