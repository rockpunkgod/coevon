use super::*;
use archmap_infra::agents::RunMeter;
use archmap_infra::i18n::say;
use std::sync::atomic::Ordering;

pub(super) fn invoke(
    s: &mut Session,
    id: &str,
    actor: (&str, &str),
    call: Call<'_>,
    cancel: &AtomicBool,
    limits: RunLimits,
    exec: &mut Exec<'_>,
) -> Result<String, String> {
    let attempt = s.state.attempt();
    let previous = if limits.is_empty() {
        Default::default()
    } else {
        s.journal
            .stage_usage(&s.state.plan().task, Some(attempt), Some(id))?
            .remove(id)
            .unwrap_or_default()
    };
    let mut meter = RunMeter::default();
    let mut journal_error = None;
    let mut reached = None;
    let wall_ms = |elapsed: Duration| u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX);
    let mut observe = |event: AgentEvent| {
        // Keep the actual time to process exit, even after the stop request.
        if cancel.load(Ordering::Acquire) {
            if let AgentEvent::Elapsed(elapsed) = event {
                meter.elapsed = elapsed;
            }
            return;
        }
        meter.observe(&event);
        let entry = match event {
            AgentEvent::Model(m) => Some((Source::SelfReport, "model", json!({"model":m}))),
            AgentEvent::Activity(action) => {
                Some((Source::Runner, "cli_activity", action.payload()))
            }
            AgentEvent::SelfReport(v) => Some((
                Source::SelfReport,
                "report",
                json!({"kind":v["kind"],"steps":v.pointer("/data/steps")}),
            )),
            _ => None,
        };
        if let Some((source, kind, payload)) = entry {
            if let Err(e) = s.log(id, actor, source, kind, payload) {
                journal_error = Some(e);
                cancel.store(true, Ordering::Release);
                return;
            }
        }
        let hit = limits.reached(
            previous.usage.actions.saturating_add(meter.actions),
            previous.wall_ms.saturating_add(wall_ms(meter.elapsed)),
        );
        if let Some(hit) = hit {
            // A concurrent manual stop keeps its own cause.
            if !cancel.swap(true, Ordering::AcqRel) {
                reached = Some(hit);
            }
        }
    };
    observe(AgentEvent::Elapsed(Duration::ZERO));
    let result = if cancel.load(Ordering::Acquire) {
        Err(say("mod-task-has-stopped-current", &[]))
    } else {
        exec(call, cancel, &mut observe)
    };
    if let Some(e) = journal_error {
        return Err(e);
    }
    let mut payload = json!(meter.finish());
    payload["stage"] = id.into();
    payload["attempt"] = attempt.into();
    if limits.minutes.is_some() {
        // Several short runs in one stage/attempt share the same wall-clock allowance.
        payload["wall_ms"] = wall_ms(meter.elapsed).into();
    }
    let mut events = vec![s.event(id, actor, Source::Runner, "usage", payload)];
    if let Some(limit) = reached {
        s.state.stop();
        let mut payload = json!(limit);
        payload["stage"] = id.into();
        payload["attempt"] = attempt.into();
        events.push(s.event(id, actor, Source::Runner, "limit_reached", payload));
    }
    s.seq = s.journal.save_events(s.seq, &s.state, &events)?;
    if let Some(hit) = reached {
        return Err(hit.reason());
    }
    if result.is_ok() && cancel.load(Ordering::Acquire) {
        return Err(say("mod-task-has-stopped-current", &[]));
    }
    result
}
