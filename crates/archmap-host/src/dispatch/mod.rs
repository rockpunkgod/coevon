//! Handing work to agents, in the strict workflow: the person reviews what each role will be given (files, tests,
//! acceptance, agents), and once confirmed a task is frozen in its own worktree before the to-do entries are consumed.
//!
//! How it is put together: `roles` says who does what (each role's agent, model and reviewer, from the map's team and the
//! person's choices); `scope` checks every file a role may change; `prepare` builds the review from the checked to-do
//! entries or an approved plan; `review` holds it while the person edits it and says when it is ready; `freeze` checks
//! everything again against the checkout and makes the worktree and the task.
mod freeze;
mod prepare;
mod review;
mod roles;
mod scope;
mod trial;
pub use trial::Trial;

pub use review::Review;
pub use roles::{Field, RoleSetting};
pub(crate) use roles::{default_model, setting, team};
pub(crate) use scope::scope_file;

use std::path::PathBuf;

pub fn task_root() -> Result<PathBuf, String> {
    archmap_infra::board::task_root()
}

#[cfg(test)]
mod tests;
