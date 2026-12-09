use super::{
    config::{Client, Permission},
    handoff::SCHEMA,
    runner::{Adapter, Control, Receipt, TurnRequest},
};
use archmap_infra::agents::{self, Access, AgentEvent, Provider};
use serde_json::{json, Value};

pub struct Clients;
impl Adapter for Clients {
    fn turn(
        &mut self,
        r: &TurnRequest,
        control: &Control<'_>,
        raw: &mut dyn FnMut(&Value) -> Result<(), String>,
    ) -> Result<Receipt, String> {
        if std::env::var("ARCHMAP_TEAM_NO_CLIENTS").as_deref() == Ok("1") {
            return Err("TEAM_CLIENT_UNAVAILABLE".into());
        }
        let provider = match r.client {
            Client::Codex => Provider::Codex,
            Client::Claude => Provider::Claude,
            Client::Antigravity => Provider::Gemini,
        };
        // The material clients receive only the host's brief and routing contract.
        // Even on a repair their stdin contains no checkout or executable path.
        let prompt = format!("Complete the assigned work and return one team handoff. Only use the listed routes. Do not commit or switch branches. For format repair only correct the previous handoff.\n{}",
            json!({"member":r.member,"role":r.role,"routes":r.routes,"requireReview":r.require_review,"permission":r.permission,"allow":r.allow,"deny":r.deny,"brief":r.brief,"repair":r.repair}));
        let turn = agents::team::Turn {
            provider,
            model: &r.model,
            effort: (r.effort != "default").then_some(r.effort.as_str()),
            access: if r.permission == Permission::Ws {
                Access::WorkspaceWrite
            } else {
                Access::ReadOnly
            },
            cwd: &r.cwd,
            resume: r.resume.as_deref(),
            schema: SCHEMA,
            prompt: &prompt,
            timeout: control.timeout,
        };
        let mut journal = Ok(());
        let reply = agents::team::invoke(&turn, control.cancel, |event| {
            control.observe(&event);
            let observed = match event {
                AgentEvent::Model(model) => json!({"type":"model","model":model}),
                AgentEvent::Usage {
                    counts,
                    duration_ms,
                } => json!({"type":"usage","counts":counts,"durationMs":duration_ms}),
                AgentEvent::Activity(action) => json!({"type":"action","action":action.payload()}),
                _ => return,
            };
            if journal.is_ok() {
                journal = raw(&observed);
                if journal.is_err() {
                    control
                        .cancel
                        .store(true, std::sync::atomic::Ordering::Release);
                }
            }
        });
        journal?;
        let (session, content) = reply?;
        Ok(Receipt {
            client: r.client,
            session,
            content,
        })
    }
}
