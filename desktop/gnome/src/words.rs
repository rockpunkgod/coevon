//! Words made from codes the engine and the background service answer with.

use crate::tr;

/// A refusal of the shared team, said in words; anything else already is.
pub fn error(text: &str) -> String {
    if !text.starts_with("TEAM_") {
        return text.into();
    }
    let code = text.split(':').next().unwrap_or("").trim().to_lowercase().replace('_', "-");
    let id = format!("collab-{code}");
    let said = tr!(id);
    if said == id { tr!("collab-issue-invalid") } else { said }
}
