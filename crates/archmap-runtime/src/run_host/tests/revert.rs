use super::*;
use crate::run_host::RevertPreparation;

fn merged(ide: bool) -> (tempfile::TempDir, TaskHost, String) {
    let (tmp, h) = fixture_with(|plan, _| {
        let stage = plan.assignments.get_mut("build").unwrap();
        stage.required_tests.clear();
        stage.files.insert("second.txt".into());
    });
    git_cmd(&h.work.main, &["config", "user.name", "Fixture"]);
    git_cmd(&h.work.main, &["config", "user.email", "fixture@localhost"]);
    h.implement_with("build", &AtomicBool::new(false), &mut |_, _, _| {
        for file in ["delivery.txt", "second.txt"] {
            fs::write(h.work.repo.join(file), b"reviewed").unwrap();
        }
        Ok("Delivered both files".into())
    })
    .unwrap();
    h.review_with("build", &[], &AtomicBool::new(false), &mut |_, _, _| {
        Ok(verdict())
    })
    .unwrap();
    h.accept().unwrap();
    if ide {
        for file in ["delivery.txt", "second.txt"] {
            git_cmd(&h.work.repo, &["add", file]);
            git_cmd(&h.work.repo, &["commit", "-qm", file]);
        }
    }
    let mut form = h.prepare_integration().unwrap();
    form.message = "Integrate reviewed files".into();
    let crate::integration::MergeOutcome::Merged { commit } = h.integrate(&form).unwrap() else {
        panic!("expected a real fast-forward");
    };
    (tmp, h, commit)
}

fn preview(h: &TaskHost) -> (RevertPreparation, String) {
    let p = h.prepare_revert_with_name("「退款进度页」").unwrap();
    let view = json!(p);
    assert_eq!(view["ready"], true, "{view}");
    assert_eq!(view["message"], "撤回「退款进度页」");
    (p, view["form"].as_str().unwrap().into())
}

fn head(h: &TaskHost) -> String {
    git::text(&h.work.main, &["rev-parse", "HEAD"]).unwrap()
}

#[test]
fn revert_adds_one_commit_preserves_later_work_and_records_only_host_evidence() {
    let (_temp, h, commit) = merged(false);
    let later = h.work.main.join("later.txt");
    fs::write(&later, b"keep").unwrap();
    git_cmd(&h.work.main, &["add", "later.txt"]);
    git_cmd(&h.work.main, &["commit", "-qm", "Independent later work"]);
    let parent = head(&h);
    let worktrees = || {
        git::text(&h.work.main, &["worktree", "list", "--porcelain"])
            .unwrap()
            .lines()
            .filter(|line| line.starts_with("worktree "))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let before = worktrees();
    let (p, form) = preview(&h);
    assert_eq!(head(&h), parent);
    assert_eq!(json!(p)["files"], json!(["delivery.txt", "second.txt"]));
    assert_eq!(worktrees().len(), before.len() + 1);
    h.revert(Some(&p), &form, "保留后续工作，撤回本次合入")
        .unwrap();
    assert_revert_message(&h, &p, &commit);
    drop(p);
    assert_eq!(worktrees(), before);
    assert_eq!(
        git::text(&h.work.main, &["rev-parse", "HEAD^"]).unwrap(),
        parent
    );
    assert_eq!(fs::read(later).unwrap(), b"keep");
    assert!(!h.work.main.join("delivery.txt").exists() && !h.work.main.join("second.txt").exists());
    assert_eq!(
        fs::read(h.work.repo.join("delivery.txt")).unwrap(),
        b"reviewed"
    );
    let reopened = TaskHost::open(&h.folder).unwrap();
    let denied = json!(reopened.prepare_revert().unwrap());
    assert_eq!(denied["why"], "这次合入已经撤回");
    let s = reopened.session().unwrap();
    let id = &s.state.plan().task;
    let events = s.journal.events(id, None, 3).unwrap();
    assert_eq!(
        events
            .iter()
            .map(|e| e.event.kind.as_str())
            .collect::<Vec<_>>(),
        ["revert_refused", "merge_reverted", "revert_requested"]
    );
    assert_eq!(
        events[1].event.payload,
        json!({"commit":commit,"revert":head(&h),"target":h.work.target,"files":["delivery.txt","second.txt"]})
    );
    assert_eq!(
        events[2].event.payload["message"],
        "保留后续工作，撤回本次合入"
    );
    assert!(events[2].event.payload.get("form").is_none());
    assert_eq!(
        s.journal.terminal(id).unwrap().unwrap().kind,
        "merge_reverted"
    );
    assert!(reopened
        .prepare_integration()
        .unwrap_err()
        .contains("已撤回"));
    let board =
        archmap_infra::board::scan_in(&h.work.original_map, None, h.folder.parent().unwrap())
            .unwrap();
    assert!(board.warnings.is_empty());
    assert_eq!(board.tasks[0]["status"], "reverted");
    assert_eq!(board.tasks[0]["phase"], "reverted");
    assert_eq!(board.tasks[0]["scope_reserved"], false);
}

#[test]
fn revert_checks_dirty_checkout_branch_and_ancestry_before_touching_the_target() {
    let (_temp, h, commit) = merged(false);
    let (p, form) = preview(&h);
    fs::write(h.work.main.join("later draft.txt"), b"mine").unwrap();
    fs::write(h.work.main.join("delivery.txt"), b"staged").unwrap();
    git_cmd(&h.work.main, &["add", "delivery.txt"]);
    let dirty = json!(h.prepare_revert().unwrap());
    assert_eq!(dirty["ready"], false);
    assert!(dirty.get("form").is_none());
    assert!(dirty["why"].as_str().unwrap().contains("未提交"));
    assert_eq!(dirty["files"], json!(["delivery.txt", "later draft.txt"]));
    assert!(h
        .revert(Some(&p), &form, "撤回")
        .unwrap_err()
        .contains("未提交"));
    assert_eq!(head(&h), commit);
    assert_eq!(
        fs::read(h.work.main.join("later draft.txt")).unwrap(),
        b"mine"
    );
    assert_eq!(
        git::text(&h.work.main, &["show", ":delivery.txt"]).unwrap(),
        "staged"
    );
    git_cmd(&h.work.main, &["add", "-A"]);
    git_cmd(&h.work.main, &["commit", "-qm", "Preserve drafts"]);
    git_cmd(&h.work.main, &["branch", "-m", "elsewhere"]);
    let detached = json!(h.prepare_revert().unwrap());
    assert!(detached["why"].as_str().unwrap().contains("不在"));
    git_cmd(
        &h.work.main,
        &["switch", "-c", &h.work.target, &h.work.base],
    );
    let absent = json!(h.prepare_revert().unwrap());
    assert!(absent["why"].as_str().unwrap().contains("没有这次合入"));
    assert_eq!(head(&h), h.work.base);
}

#[test]
fn revert_conflicts_list_only_the_file_subject_and_time_and_remove_the_preview() {
    let (_temp, h, _) = merged(false);
    git_cmd(&h.work.main, &["config", "rerere.enabled", "true"]);
    fs::write(h.work.main.join("delivery.txt"), b"later work").unwrap();
    git_cmd(
        &h.work.main,
        &[
            "commit",
            "-qam",
            "Later change\nsecond line\n\nprivate body",
        ],
    );
    let later = head(&h);
    let when = git::text(&h.work.main, &["log", "-1", "--format=%cI"]).unwrap();
    let trees = git::text(&h.work.main, &["worktree", "list", "--porcelain"]).unwrap();
    let refused = json!(h.prepare_revert().unwrap());
    assert_eq!(refused["ready"], false, "{refused}");
    assert_eq!(
        refused["conflicts"],
        json!([{"file":"delivery.txt","commits":[{"subject":"Later change","when":when}]}])
    );
    assert!(!refused.to_string().contains(&later));
    assert_eq!(
        git::text(&h.work.main, &["worktree", "list", "--porcelain"]).unwrap(),
        trees
    );
    assert_eq!(head(&h), later);
    assert_eq!(
        fs::read(h.work.main.join("delivery.txt")).unwrap(),
        b"later work"
    );
    assert!(git::run(&h.work.main, &["status", "--porcelain", "-z"])
        .unwrap()
        .is_empty());
}

#[test]
fn revert_revalidates_the_exact_form_message_and_target_head() {
    let (_temp, h, commit) = merged(false);
    let (p, form) = preview(&h);
    for (draft, token, message) in [
        (None, form.as_str(), "撤回"),
        (Some(&p), "old", "撤回"),
        (Some(&p), &form, "  "),
    ] {
        assert_eq!(
            h.revert(draft, token, message).unwrap_err(),
            "撤回表单已变化，请重新准备"
        );
    }
    assert_eq!(head(&h), commit);
    git_cmd(
        &h.work.main,
        &["commit", "--allow-empty", "-qm", "Later commit"],
    );
    let later = head(&h);
    assert_eq!(
        h.revert(Some(&p), &form, "撤回").unwrap_err(),
        "撤回表单已变化，请重新准备"
    );
    assert_eq!(head(&h), later);
    let (new, token) = preview(&h);
    assert_ne!(form, token);
    h.revert(Some(&new), &token, "撤回").unwrap();
    assert_eq!(
        git::text(&h.work.main, &["rev-parse", "HEAD^"]).unwrap(),
        later
    );
}

#[test]
fn revert_requires_a_git_merge_and_explains_a_commit_that_did_not_land() {
    let (_temp, h) = fixture();
    let initial = head(&h);
    let mut s = h.session().unwrap();
    s.log(
        "",
        ("agent", "fixture"),
        Source::SelfReport,
        "merged",
        json!({"commit":initial}),
    )
    .unwrap();
    assert_eq!(
        json!(h.prepare_revert().unwrap())["why"],
        "这个任务还没有合入记录"
    );
    let mut s = h.session().unwrap();
    s.log(
        "",
        ("host", "git"),
        Source::Git,
        "committed_only",
        json!({"commit":initial}),
    )
    .unwrap();
    s.log(
        "",
        ("host", "git"),
        Source::Git,
        "merge_refused",
        json!({"reason":"later"}),
    )
    .unwrap();
    assert_eq!(
        json!(h.prepare_revert().unwrap())["why"],
        "这次合入没有落到目标分支，不需要撤回"
    );
    assert_eq!(head(&h), initial);
}

#[test]
fn revert_undoes_the_whole_reviewed_ide_range_in_one_commit() {
    let (_temp, h, commit) = merged(true);
    let (p, form) = preview(&h);
    h.revert(Some(&p), &form, "撤回两次提交的交付").unwrap();
    assert_revert_message(&h, &p, &commit);
    assert_eq!(
        git::text(&h.work.main, &["rev-parse", "HEAD^"]).unwrap(),
        commit
    );
    assert_eq!(
        git::text(&h.work.main, &["rev-parse", "HEAD^{tree}"]).unwrap(),
        git::text(
            &h.work.main,
            &["rev-parse", &format!("{}^{{tree}}", h.work.base)]
        )
        .unwrap()
    );
}
