//! Checks installed client and OS permissions without sending a prompt.
use super::{platform_execution_block, probe, Access, Provider};
use std::{path::Path, sync::atomic::AtomicBool};

#[derive(Debug)]
pub struct Preflight {
    pub available: bool,
    pub version: Option<String>,
    pub guard_verified: bool,
    pub containment_verified: bool,
    pub detail: String,
}

pub(super) fn model_route(provider: Provider, model: &str) -> Result<(), String> {
    if model.trim().is_empty() || model.chars().any(char::is_control) {
        return Err("A frozen model identifier is required".into());
    }
    let lower = model.to_ascii_lowercase();
    let claude_family = lower.contains("claude")
        || lower.contains("anthropic")
        || lower
            .split(|c: char| !c.is_ascii_alphanumeric())
            .any(|part| {
                ["opus", "sonnet", "haiku"]
                    .iter()
                    .any(|name| part.starts_with(name))
            });
    if claude_family && provider == Provider::Codex {
        return Err(
            "Select Claude Code with Proxy Guard or the Antigravity client for this model".into(),
        );
    }
    Ok(())
}

/// Uses the same Guard verifier, executable and MXC sandbox mode as dispatch.
/// Success demonstrates local file-write policy for this access mode. It does
/// not query model availability, account access, or the provider's network.
pub fn preflight(
    provider: Provider,
    model: &str,
    access: Access,
    scratch_root: &Path,
    cancel: &AtomicBool,
) -> Preflight {
    let mut result = Preflight {
        available: false,
        version: None,
        guard_verified: false,
        containment_verified: false,
        detail: String::new(),
    };
    if let Some(reason) = platform_execution_block() {
        result.detail = reason.into();
        return result;
    }
    if let Err(reason) = model_route(provider, model) {
        result.detail = reason;
        return result;
    }
    match probe(provider, cancel) {
        Ok(local) => {
            result.version = Some(local.version);
            result.guard_verified = provider == Provider::Claude;
        }
        Err(reason) => {
            result.detail = reason;
            return result;
        }
    }
    #[cfg(windows)]
    if provider == Provider::Codex {
        match super::confinement::verify_mode(access, scratch_root, cancel) {
            Ok(()) => {
                result.available = true;
                result.containment_verified = true;
                result.detail = format!(
                    "Codex MXC {}: both worktree and sibling file-write probes matched",
                    access.sandbox_mode()
                );
            }
            Err(reason) => result.detail = reason,
        }
        return result;
    }
    #[cfg(not(windows))]
    let _ = scratch_root;
    result.detail = format!("{provider:?} {} unavailable: no independently verified Windows filesystem confinement for this mode", access.sandbox_mode());
    result
}
