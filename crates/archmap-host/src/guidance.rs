//! Says in plain words what the user can do next about a stage. The title is the next step, not the state: the state is
//! already beside the task's name, and saying it again here only repeats it.
use crate::{
    host_actions::Running,
    next::{Facts, Next},
    tone::Tone,
};
use archmap_infra::i18n::say;

pub fn text(
    next: &Next,
    stage: &str,
    running: Option<&Running<'_>>,
    facts: &Facts<'_>,
    name: &dyn Fn(&str) -> String,
) -> (Tone, String, String) {
    // In Chinese a space only next to Latin names: "可以启动后端", "可以启动 build"; other languages space their words.
    let after = |id: &str| {
        let name = name(id);
        if archmap_infra::i18n::current() == "zh-CN" && name.starts_with(|c: char| c.is_ascii()) {
            format!(" {name}")
        } else {
            name
        }
    };
    match next {
        Next::Wait => (
            Tone::Accent,
            match running {
                Some(running) if running.stopping => say("guide-stopping-waiting-for-wrap", &[]),
                Some(running) if running.stage.is_some() => say("guide-wait-for-finish-you", &[]),
                _ => say("guide-wait-for-step-finish", &[]),
            },
            say("guide-activity-log-follows-every", &[]),
        ),
        Next::Recover => (
            Tone::Warn,
            say("guide-first-check-run-didn", &[]),
            say("guide-program-running-has-quit", &[]),
        ),
        Next::Start(target) if target == stage => (
            Tone::Accent,
            say("guide-you-can-start", &[("after", &after(stage))]),
            say("guide-once-started-agent-can", &[]),
        ),
        Next::Start(target) => (
            Tone::Accent,
            say("guide-next-start", &[("after", &after(target))]),
            say("guide-choose-phase-then-start", &[]),
        ),
        Next::Review(target) if target == stage => (
            Tone::Warn,
            say("guide-review", &[("after", &after(stage))]),
            say("guide-look-at-red-lines", &[]),
        ),
        Next::Review(target) => (
            Tone::Warn,
            say("guide-next-review", &[("after", &after(target))]),
            say("guide-choose-phase-then-review", &[]),
        ),
        Next::Rework if facts.stopped => (
            Tone::Warn,
            say("guide-write-reason-start-new", &[]),
            say("guide-after-stopping-round-can", &[]),
        ),
        Next::Rework => (
            Tone::Danger,
            say("guide-see-why-was-sent", &[]),
            say("guide-review-evidence-says-what", &[]),
        ),
        Next::Accept => (
            Tone::Accent,
            say("guide-review-what-will-be", &[]),
            say("guide-every-phase-passed-review", &[]),
        ),
        Next::Merge => (
            Tone::Success,
            say("guide-review-what-will-be", &[]),
            say("guide-nothing-committed-target-branch", &[]),
        ),
        Next::Resolve => (
            Tone::Warn,
            say("guide-deal-with-reason-then", &[]),
            say("guide-not-merged-into-target", &[]),
        ),
        Next::Inspect => (
            Tone::Warn,
            say("guide-see-what-was-found", &[]),
            say("guide-code-already-on-target", &[]),
        ),
        Next::Done if facts.merged == Some("merge_reverted") => (
            Tone::Neutral,
            say("guide-nothing-for-you-do", &[]),
            say("guide-revert-has-been-checked", &[]),
        ),
        Next::Done => (
            Tone::Success,
            say("guide-nothing-for-you-do", &[]),
            say("guide-records-evidence-are-kept", &[]),
        ),
    }
}
