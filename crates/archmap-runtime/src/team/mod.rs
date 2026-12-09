//! The first token of a team error or terminal failure reason is a stable code.
//! A colon separates optional diagnostic details (paths, Git OIDs or the underlying error).
//!
//! - `TEAM_DISABLED`, `TEAM_CLIENT_UNAVAILABLE`, `TEAM_ISOLATION_UNVERIFIED`: extension switch and adapter availability.
//! - `TEAM_CONFIG_INVALID`, `TEAM_HANDOFF_INVALID`: invalid configuration or delivery; details identify the field.
//! - `TEAM_CONFIG_CHANGED`: the confirmed team preview no longer matches the saved configuration.
//! - `TEAM_TARGET_MOVED`, `TEAM_CHECKOUT_DIRTY`, `TEAM_CANDIDATE_MOVED`, `TEAM_ROUND_CHANGED`: Git identity and scope checks.
//! - `TEAM_CONFIRMATION_MISMATCH`, `TEAM_NOT_AWAITING_CONFIRMATION`, `TEAM_BUSY`: confirmation and exclusive access.
//! - `TEAM_STATE_INVALID`, `TEAM_STORE_ERROR`, `TEAM_IO_ERROR`, `TEAM_GIT_ERROR`: run state, persistence, files and Git.
//! - `TEAM_SESSION_MISMATCH`, `TEAM_AGENT_ERROR`, `TEAM_AGENT_BLOCKED`, `TEAM_AGENT_FAILED`: turn and session outcomes.
//! - `TEAM_MEMBER_TIMEOUT`, `TEAM_TOKEN_LIMIT`, `TEAM_ACTION_LIMIT`: a member returned to its upstream.
//! - `TEAM_PROJECT_REQUIRED`, `TEAM_BRIEF_EMPTY`, `TEAM_REDACTED`: host project, input and view codes.
//! - `TEAM_ROUTE_INVALID`, `TEAM_REVIEW_REQUIRED`: routing and mandatory review.
//! - `TEAM_STOPPED`, `TEAM_DEADLINE`, `TEAM_HANDOFF_LIMIT`, `TEAM_PAIR_LIMIT`, `TEAM_INTERRUPTED`: dispatch guardrails.

pub mod brief;
pub mod clients;
pub mod config;
mod discard;
pub mod handoff;
pub mod integration;
pub mod machine;
pub mod runner;
pub mod store;
pub mod templates;
#[cfg(test)]
mod tests;
mod workspace;
pub use store::Project;

fn io_error(e: impl std::fmt::Display) -> String {
    format!("TEAM_IO_ERROR: {e}")
}
fn git_error(e: impl std::fmt::Display) -> String {
    format!("TEAM_GIT_ERROR: {e}")
}

fn checkout_error(e: crate::integration::CheckoutError) -> String {
    use crate::integration::CheckoutError;
    match e {
        CheckoutError::Moved {
            target,
            expected,
            branch,
            head,
        } => format!("TEAM_TARGET_MOVED: expected {target}@{expected}, found {branch}@{head}"),
        CheckoutError::Dirty(paths) => format!(
            "TEAM_CHECKOUT_DIRTY: {} paths: {}",
            paths.len(),
            paths
                .iter()
                .take(32)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        ),
        CheckoutError::Git(detail) => git_error(detail),
    }
}
