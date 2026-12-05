//! Says in plain words what the user can do next about a stage. The title is the next step, not the state: the state is
//! already beside the task's name, and saying it again here only repeats it.
use crate::{
    host_actions::Running,
    next::{Facts, Next},
    tone::Tone,
};

pub fn text(
    next: &Next,
    stage: &str,
    running: Option<&Running<'_>>,
    facts: &Facts<'_>,
    name: &dyn Fn(&str) -> String,
) -> (Tone, String, &'static str) {
    // A space only next to Latin names: "可以启动后端", "可以启动 build".
    let after = |id: &str| {
        let name = name(id);
        if name.starts_with(|c: char| c.is_ascii()) {
            format!(" {name}")
        } else {
            name
        }
    };
    match next {
        Next::Wait => (
            Tone::Accent,
            match running {
                Some(running) if running.stopping => "正在停止，等它收尾".into(),
                Some(running) if running.stage.is_some() => "等它做完，需要时可以停止".into(),
                _ => "等这一步做完".into(),
            },
            "活动记录会持续更新每个动作。执行期间不能修改任务。",
        ),
        Next::Recover => (
            Tone::Warn,
            "先核对没有正常结束的那次执行".into(),
            "执行它的程序已经退出，工作树里可能有半成品。核对以后，再决定是否新开一轮。",
        ),
        Next::Start(target) if target == stage => (
            Tone::Accent,
            format!("可以启动{}", after(stage)),
            "启动后，Agent 只能修改冻结的文件。你可以随时停止，改动会保留。",
        ),
        Next::Start(target) => (
            Tone::Accent,
            format!("下一步是启动{}", after(target)),
            "选择这个阶段，再启动实施。",
        ),
        Next::Review(target) if target == stage => (
            Tone::Warn,
            format!("验收{}", after(stage)),
            "先看红线、交付单和差异，再进行验收。",
        ),
        Next::Review(target) => (
            Tone::Warn,
            format!("下一步是验收{}", after(target)),
            "选择这个阶段，再进行验收。",
        ),
        Next::Rework if facts.stopped => (
            Tone::Warn,
            "写清理由，新开一轮".into(),
            "停止后不能接着原来的轮次执行，工作树里的改动会保留。",
        ),
        Next::Rework => (
            Tone::Danger,
            "看退回的原因，新开一轮".into(),
            "验收证据里写着哪里没过。写清要改什么，再新开一轮。",
        ),
        Next::Accept => (
            Tone::Accent,
            "审阅要合入的内容".into(),
            "各阶段都已通过验收。审阅时会先核验一次回执；你确认之前，不会提交。",
        ),
        Next::Merge => (
            Tone::Success,
            "审阅要合入的内容".into(),
            "你确认之前，不会提交，也不会改动目标分支。",
        ),
        Next::Resolve => (
            Tone::Warn,
            "处理原因，再审阅一次".into(),
            "还没有合入目标分支。按下面的原因处理后，可以重新审阅并确认同一份内容。",
        ),
        Next::Inspect => (
            Tone::Warn,
            "查看合入后发现的异常".into(),
            "代码已经在目标分支上。请查看原因并尽快处理。",
        ),
        Next::Done if facts.merged == Some("merge_reverted") => (
            Tone::Neutral,
            "没有要你做的事了".into(),
            "还原内容已核对，可以在活动记录中回看这次撤回。",
        ),
        Next::Done => (
            Tone::Success,
            "没有要你做的事了".into(),
            "记录和证据会一直保留，可以随时回看。",
        ),
    }
}
