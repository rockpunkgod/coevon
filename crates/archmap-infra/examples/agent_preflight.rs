//! Exercise each supported local role without authenticating or sending a prompt.
use archmap_infra::agents::{preflight, Access, Provider};
use std::sync::atomic::AtomicBool;

fn main() {
    let cancel = AtomicBool::new(false);
    for (provider, model) in [
        (Provider::Codex, "gpt-6.2-astra"),
        (Provider::Claude, "claude-opus-5-5"),
        (Provider::Gemini, "Gemini 4 Neon"),
        (Provider::Gemini, "Claude Opus 5.5 High"),
    ] {
        for access in [Access::ReadOnly, Access::WorkspaceWrite] {
            let p = preflight(provider, model, access, &std::env::temp_dir(), &cancel);
            println!(
                "{}",
                serde_json::json!({"provider":format!("{provider:?}"),
              "access":format!("{access:?}"), "model":model, "available":p.available,
              "version":p.version,"guard_verified":p.guard_verified,
              "containment_verified":p.containment_verified,"detail":p.detail})
            );
        }
    }
}
