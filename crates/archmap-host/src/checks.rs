//! The user sees the local capability results before confirming a dispatch.
//! Confirmation repeats the same checks for the exact frozen assignments.
use crate::{Session, dispatch::Review, tone::Tone, wake::Wake};
use archmap_infra::agents::{self, Access, Provider};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};

/// What a role's chosen agents cannot do here, by the same rules `agents::preflight` applies.
/// Showing it while choosing saves a check that is certain to fail.
pub fn limits(choice: &crate::dispatch::RoleSetting) -> Vec<(Tone, String)> {
    let name = |agent: &str| match agent {
        "claude" => "Claude Code",
        "gemini" => "Gemini",
        _ => "这个 Agent",
    };
    let mut notes = Vec::new();
    if matches!(choice.provider.as_str(), "claude" | "gemini") {
        notes.push((
            Tone::Danger,
            format!(
                "{} 还不能在这台电脑上改代码：它的文件隔离还没有验证通过，检查会拦下。请改用 Codex 实施。",
                name(&choice.provider)
            ),
        ));
    }
    match choice.review_agent.as_str() {
        "claude" => notes.push((
            Tone::Warn,
            "Claude Code 只看发给它的交付单、差异和测试结果，不打开代码目录。这台电脑要已登录 Claude，并开着 Claude 安全代理（Claude Proxy Guard）。"
                .into(),
        )),
        "gemini" => notes.push((
            Tone::Accent,
            "Gemini 只看发给它的交付单、差异和测试结果，不能用任何工具，也不打开代码目录。".into(),
        )),
        _ => {}
    }
    notes
}

pub struct Report {
    pub passed: bool,
    pub lines: Vec<String>,
}
struct Pending {
    review: Review,
    rx: mpsc::Receiver<Report>,
    stop: Arc<AtomicBool>,
    confirm: bool,
}
impl Drop for Pending {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
    }
}
#[derive(Default)]
pub struct Checks {
    last: Option<(Review, Report)>,
    pending: Option<Pending>,
    prepare: Option<(std::path::PathBuf, mpsc::Receiver<Result<Review, String>>)>,
}
impl Checks {
    pub fn prepare_source(
        &mut self,
        p: &crate::project::Project,
        prefs: &crate::project::Prefs,
        proposal: Option<usize>,
        wake: Wake,
    ) {
        self.last = None;
        self.pending = None;
        let key = p.key.clone();
        let path = p.path.clone();
        let repo = p.repo.clone();
        let prefs = prefs.clone();
        let (tx, rx) = mpsc::channel();
        self.prepare = Some((key, rx));
        std::thread::spawn(move || {
            let result =
                crate::project::Project::open_bound(&path, Some(&repo)).and_then(
                    |p| match proposal {
                        Some(index) => Review::prepare_proposal(&p, &prefs, index),
                        None => Review::prepare(&p, &prefs),
                    },
                );
            let _ = tx.send(result);
            wake.now();
        });
    }
    pub fn preparing(&self) -> bool {
        self.prepare.is_some()
    }
    pub fn result(&self, review: &Review) -> Option<&Report> {
        self.last
            .as_ref()
            .filter(|(r, _)| r == review)
            .map(|(_, v)| v)
    }
    pub fn busy(&self) -> bool {
        self.pending.is_some()
    }
    pub fn start(&mut self, review: &Review, confirm: bool, wake: Wake) -> Result<(), String> {
        review.readiness()?;
        if self.busy() {
            return Err("正在核验本机权限。".into());
        }
        if confirm && !self.result(review).is_some_and(|r| r.passed) {
            return Err("请先检查本机权限。".into());
        }
        let (tx, rx) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let cancel = stop.clone();
        let r = review.clone();
        std::thread::spawn(move || {
            let mut report = Report {
                passed: true,
                lines: vec![],
            };
            for (role, c) in r.choices {
                for (part, agent, model, effort, access) in [
                    (
                        "实施",
                        c.provider,
                        c.model,
                        c.effort,
                        Access::WorkspaceWrite,
                    ),
                    (
                        "验收",
                        c.review_agent,
                        c.review_model,
                        c.review_effort,
                        Access::ReadOnly,
                    ),
                ] {
                    if cancel.load(Ordering::Acquire) {
                        return;
                    }
                    if agent == "manual" && access == Access::ReadOnly {
                        report.lines.push(format!("{role}\t验收 · 由人验收"));
                        continue;
                    }
                    let provider = match agent.as_str() {
                        "codex" => Provider::Codex,
                        "claude" => Provider::Claude,
                        "gemini" => Provider::Gemini,
                        _ => {
                            report.passed = false;
                            report
                                .lines
                                .push(format!("{role}\t{part} · 没有配置 Agent"));
                            continue;
                        }
                    };
                    if provider.material_review() && access == Access::ReadOnly {
                        match agents::material_preflight(provider,&model,(!effort.is_empty()).then_some(&effort), &cancel) {
                            Ok(actual)=>report.lines.push(format!("{role}\t只看发去的内容 · {actual} · 只发交付说明、所选步骤、这个角色的改动和必需测试的结果，不能用工具")),
                            Err(e)=>{report.passed=false;report.lines.push(format!("{role}\t这种验收现在用不了：{e}"));}
                        }
                        continue;
                    }
                    let result =
                        agents::preflight(provider, &model, access, &std::env::temp_dir(), &cancel);
                    report.passed &= result.available;
                    let name = match provider {
                        Provider::Codex => "Codex",
                        Provider::Claude => "Claude",
                        Provider::Gemini => "Gemini",
                    };
                    let version = result.version.as_deref().unwrap_or("版本未取得");
                    // Why it is blocked is something to act on. How it was found available is detail.
                    report.lines.push(if result.available {
                        format!(
                            "{role}\t{part} · {name} {model} · 可用\t{version} · {}",
                            result.detail
                        )
                    } else {
                        format!(
                            "{role}\t{part} · {name} {model} · 受阻：{}\t{version}",
                            result.detail
                        )
                    });
                }
            }
            let _ = tx.send(report);
            wake.now();
        });
        self.pending = Some(Pending {
            review: review.clone(),
            rx,
            stop,
            confirm,
        });
        Ok(())
    }
}
pub fn poll(s: &mut Session) {
    if let Some((key, rx)) = &s.checks.prepare {
        if s.project.as_ref().is_none_or(|p| p.key != *key) {
            s.checks.prepare = None;
        } else {
            let ready = match rx.try_recv() {
                Ok(r) => Some(r),
                Err(mpsc::TryRecvError::Disconnected) => Some(Err("预演线程中断".into())),
                Err(mpsc::TryRecvError::Empty) => None,
            };
            if let Some(result) = ready {
                s.checks.prepare = None;
                match result {
                    Ok(r) => {
                        s.review = Some(r);
                        s.notice.clear();
                    }
                    Err(e) => s.error = e,
                }
            }
        }
    }
    let Some(pending) = s.checks.pending.as_ref() else {
        return;
    };
    if s.review.as_ref() != Some(&pending.review) {
        s.checks.pending = None;
        return;
    }
    let report = match pending.rx.try_recv() {
        Ok(r) => r,
        Err(mpsc::TryRecvError::Empty) => return,
        Err(mpsc::TryRecvError::Disconnected) => Report {
            passed: false,
            lines: vec!["预检线程已关闭。".into()],
        },
    };
    let finish = pending.confirm && report.passed;
    s.checks.last = Some((pending.review.clone(), report));
    s.checks.pending = None;
    if finish {
        s.freeze_confirmed();
    }
}
