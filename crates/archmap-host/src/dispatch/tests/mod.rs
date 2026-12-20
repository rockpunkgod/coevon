//! Reviews and freezing on real checkouts, the map's own work, and business requirements.
use super::*;
use super::{prepare::conflict_text, roles::manual};
// What the tests and their submodules use, as the module had in scope before it was split.
#[allow(unused_imports)]
use crate::project::{Prefs, Project, Todo};
#[allow(unused_imports)]
use archmap_infra::{
    git,
    proposal::approval::{self, Change},
    worktree::Worktree,
};
#[allow(unused_imports)]
use archmap_runtime::{
    Assignment, Plan,
    acceptance::AcceptanceItem,
    run_host::{MAP_CHECK, RequirementOrigin, Reviewer, StageInput, TaskHost},
};
#[allow(unused_imports)]
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use serde_json::{Value, json};
#[allow(unused_imports)]
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};
mod maps;
mod requirements;

#[test]
fn a_scope_conflict_names_the_task_without_raw_json() {
    let conflict = serde_json::json!({"task": "run-1", "steps": ["B1"], "files": ["a.py", "b.py"]});
    let text = conflict_text(&conflict);
    assert!(
        text.starts_with("任务 run-1 还占用步骤 B1和文件 a.py、b.py。"),
        "{text}"
    );
    assert!(!text.contains('{'));
}

#[test]
fn trial_freezes_only_selected_files_and_leaves_the_saved_queue_alone() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("shop");
    let storage = tmp.path().join("tasks");
    fs::create_dir_all(repo.join("docs")).unwrap();
    let map = repo.join("docs/arch-map.json");
    fs::write(&map,r#"{"schema":2,"project":"Shop","root":".","stages":[
        {"id":"A","main":true,"name":"Login","nodes":[{"id":"A1","title":"Login","code":["login.py:run","shared.py:run"]}]},
        {"id":"B","name":"Checkout","nodes":[{"id":"B1","title":"Pay","code":["pay.py:run","shared.py:run"]}]}
    ]}"#).unwrap();
    for f in ["login.py", "pay.py", "shared.py"] {
        fs::write(repo.join(f), "def run(): pass\n").unwrap();
    }
    git(&repo, &["init", "-b", "fixture"]);
    git(&repo, &["config", "core.autocrlf", "true"]);
    git(&repo, &["config", "user.name", "Coevon test"]);
    git(&repo, &["config", "user.email", "fixture@localhost"]);
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-m", "fixture baseline"]);
    let project = Project::open(&map).unwrap();
    let mut prefs = Prefs {
        todos: vec![Todo {
            step: "B1".into(),
            checked: true,
            ..Default::default()
        }],
        ..Default::default()
    };
    for (role, _) in team(&project.doc).unwrap() {
        prefs.roles.insert(
            role,
            RoleSetting {
                provider: "codex".into(),
                review_agent: manual(),
                review_model: String::new(),
                review_effort: String::new(),
                model: "offline".into(),
                effort: "standard".into(),
                reviewer: "human".into(),
            },
        );
    }
    let mut request = Trial {
        map: project.path.clone(),
        repo: project.repo.clone(),
        revision: project.revision.clone(),
        groups: vec!["stage:A".into()],
        note: "Show the sign-in message".into(),
        files: BTreeSet::from(["login.py".to_string()]),
    };
    let mut review = request.prepare(&project, &prefs, &storage).unwrap();
    assert_eq!(review.entries[0].targets(), vec!["A1"]);
    assert_eq!(
        review.assignments.values().next().unwrap().files,
        request.files
    );
    assert_eq!(prefs.todos[0].step, "B1");
    assert!(prefs.todos[0].checked);
    request.files.insert("shared.py".into());
    assert!(request.prepare(&project, &prefs, &storage).is_err());
    request.groups.push("stage:B".into());
    request.files.insert("pay.py".into());
    assert!(request.prepare(&project, &prefs, &storage).is_ok());
    request.revision.push('0');
    assert!(request.prepare(&project, &prefs, &storage).is_err());
    for choice in review.choices.values_mut() {
        choice.model = "trial-only".into();
    }
    for assignment in review.assignments.values_mut() {
        assignment.model = "trial-only".into();
    }
    let id = review.freeze(&project, &prefs, &storage).unwrap();
    assert!(prefs.roles.values().all(|c| c.model == "offline"));
    let cards = list_in(&map, &repo, &storage).unwrap();
    assert_eq!(cards[0].id, id);
    assert_ne!(cards[0].work.repo, project.repo);
    let detail = crate::task_view::Detail::open(&cards[0]).unwrap();
    assert_eq!(
        detail.inputs.values().next().unwrap().trial_goal.as_deref(),
        Some("Show the sign-in message")
    );
    let host = TaskHost::open(cards[0].folder()).unwrap();
    let scope = || {
        host.redlines()
            .unwrap()
            .into_iter()
            .find(|r| r.kind == archmap_runtime::run_host::RedlineKind::Scope)
            .unwrap()
    };
    fs::write(cards[0].work.repo.join("login.py"), "def run(): return 1\n").unwrap();
    assert_eq!(scope().result, archmap_runtime::TestResult::Passed);
    fs::write(
        cards[0].work.repo.join("shared.py"),
        "def run(): return 2\n",
    )
    .unwrap();
    let blocked = scope();
    assert_eq!(blocked.result, archmap_runtime::TestResult::Failed);
    assert_eq!(blocked.outside, vec!["shared.py"]);
    assert!(
        archmap_infra::git::run(&repo, &["status", "--porcelain"])
            .unwrap()
            .is_empty()
    );
    assert_eq!(prefs.todos[0].step, "B1");
}
use crate::task_view::{Detail, list_in};
fn git(repo: &Path, args: &[&str]) {
    archmap_infra::git::run(repo, args).unwrap();
}
#[test]
fn file_scope_rejects_ancestors_absolute_and_git_files() {
    let root = tempfile::tempdir().unwrap();
    let nested = root.path().join("src");
    let inside = nested.join("lib.rs");
    let control = root.path().join(".git");
    fs::create_dir_all(&nested).unwrap();
    fs::create_dir_all(&control).unwrap();
    fs::write(&inside, "// sample").unwrap();
    fs::write(control.join("config"), "").unwrap();
    assert_eq!(
        scope_file(&nested, root.path(), "lib.rs").unwrap(),
        "src/lib.rs"
    );
    assert!(scope_file(&nested, root.path(), "../src/lib.rs").is_err());
    assert!(scope_file(&nested, root.path(), inside.to_str().unwrap()).is_err());
    assert!(scope_file(root.path(), root.path(), ".git/config").is_err());
}
#[cfg(windows)]
#[test]
fn file_scope_checks_real_target_of_a_directory_junction() {
    let temp = tempfile::tempdir().unwrap();
    let repo = temp.path().join("project");
    let outside = temp.path().join("other");
    fs::create_dir(&repo).unwrap();
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("private.txt"), "fixture").unwrap();
    let status = std::process::Command::new("cmd.exe")
        .current_dir(temp.path())
        .args(["/d", "/c", "mklink", "/j", r"project\alias", "other"])
        .status()
        .unwrap();
    assert!(status.success());
    assert!(scope_file(&repo, &repo, "alias/private.txt").is_err());
}
#[test]
fn business_work_without_targets_keeps_its_role_explicit_files_and_version() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("project");
    fs::create_dir_all(repo.join("docs")).unwrap();
    let map = repo.join("docs/arch-map.json");
    fs::write(&map, r#"{"schema":2,"project":"fixture","stages":[]}"#).unwrap();
    git(&repo, &["init", "-b", "fixture"]);
    git(&repo, &["add", "."]);
    git(
        &repo,
        &[
            "-c",
            "user.name=GUI fixture",
            "-c",
            "user.email=gui@localhost",
            "commit",
            "-m",
            "fixture",
        ],
    );
    let project = Project::open(&map).unwrap();
    let raw=json!({"goal":"添加看板","journey":["打开看板"],"acceptance":["看到交付状态"],"work":[{"role":"backend","title":"接入状态","detail":"补充状态来源","targets":[],"mapAction":"evidence"}]}).to_string();
    let plan =
        archmap_core::business::BusinessProposal::parse(&raw, &project.doc, &repo, &map).unwrap();
    let turn:crate::chat::Exchange=serde_json::from_value(json!({"session":1,"steps":[],"mode":"Business","user":"看板","model":"offline","actual":"offline","response":raw,"failed":false,"plan":plan})).unwrap();
    let mut prefs = Prefs::default();
    prefs.chat.turns.push(turn.clone());
    prefs.todos.push(Todo {
        map: None,
        legacy_item: None,
        step: plan.work[0].title.clone(),
        checked: true,
        note: plan.work_note("看板", 0).unwrap(),
        proposal: Some(0),
        turn: None,
        work: Some(crate::project::BusinessItem {
            index: 0,
            item: plan.work[0].clone(),
            allowed_files: "new.rs".into(),
        }),
    });
    let review = Review::prepare(&project, &prefs).unwrap();
    assert_eq!(
        review.assignments["backend"].files,
        BTreeSet::from(["new.rs".into()])
    );
    assert!(review.assignments["backend"].steps.is_empty());
    assert!(review.entries[0].note.contains("不写地图结构"));
    let storage = tmp.path().join("tasks");
    prefs.todos.push(Todo {
        step: "unrelated".into(),
        checked: true,
        ..Todo::default()
    });
    let direct = Review::prepare_source(&project, &prefs, &storage, Some(0)).unwrap();
    assert_eq!(direct.entries.len(), 1);
    assert_eq!(direct.assignments, review.assignments);
    let prompt = direct
        .stage_input("backend", &direct.assignments["backend"])
        .prompt;
    assert!(prompt.contains("response_sha256") && prompt.contains("offline"));
    assert!(!prompt.contains("unrelated"));
    prefs.chat.turns.push(turn);
    assert!(Review::prepare(&project, &prefs).is_err());
    assert!(direct.freeze(&project, &prefs, &storage).is_err());
}
#[test]
fn acceptance_keys_follow_basket_order_and_are_shared_only_by_responsible_stages() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("repo");
    let storage = tmp.path().join("tasks");
    fs::create_dir_all(repo.join("docs")).unwrap();
    fs::create_dir(&storage).unwrap();
    let map = repo.join("docs/arch-map.json");
    fs::write(&map, r#"{"schema":2,"project":"fixture","stages":[]}"#).unwrap();
    git(&repo, &["init", "-b", "fixture"]);
    git(&repo, &["add", "."]);
    git(
        &repo,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@localhost",
            "commit",
            "-m",
            "fixture",
        ],
    );
    let p = Project::open(&map).unwrap();
    let mut prefs = Prefs::default();
    for (index, (criteria, roles)) in [
        (vec!["独立条件"], vec!["backend"]),
        (vec!["第一项", "第二项"], vec!["design", "backend"]),
    ]
    .into_iter()
    .enumerate()
    {
        let work = roles
            .iter()
            .map(|role| json!({"title":"实现","detail":"核对交付","role":role,"targets":[]}))
            .collect::<Vec<_>>();
        let proposal = json!({"goal":"交付","journey":["查看"],"acceptance":criteria,"work":work});
        let typed = archmap_core::business::BusinessProposal::parse(
            &proposal.to_string(),
            &p.doc,
            &repo,
            &map,
        )
        .unwrap();
        prefs.chat.turns.push(serde_json::from_value(json!({"session":index+1,"steps":[],"mode":"Business","user":"交付","model":"offline","actual":"offline","response":proposal.to_string(),"failed":false,"plan":typed})).unwrap());
        let mut entries = prefs.chat.dispatch_entries(index, &[]).unwrap();
        for entry in &mut entries {
            let work = entry.work.as_mut().unwrap();
            work.allowed_files = format!("{}.txt", work.item.role);
        }
        prefs.todos.splice(0..0, entries);
    }
    let review = Review::prepare_in(&p, &prefs, &storage).unwrap();
    let expected = |texts: &[&str]| {
        texts
            .iter()
            .enumerate()
            .map(|(i, text)| json!({"key":(i+1).to_string(),"text":text}))
            .collect::<Vec<_>>()
    };
    let backend = expected(&["第一项", "第二项", "独立条件"]);
    let design = expected(&["第一项", "第二项"]);
    let mut edited = review.clone();
    edited.acceptance[0].1[0].text = "仅改结构化条目".into();
    assert_eq!(
        review
            .stage_input("backend", &review.assignments["backend"])
            .prompt,
        edited
            .stage_input("backend", &edited.assignments["backend"])
            .prompt
    );
    assert_ne!(
        crate::view::review_revision(&review),
        crate::view::review_revision(&edited)
    );
    assert!(edited.freeze(&p, &prefs, &storage).is_err());
    let mut limited = review.clone();
    limited.limits.actions = Some(40);
    limited.limits.minutes = Some(30);
    assert_ne!(
        crate::view::review_revision(&review),
        crate::view::review_revision(&limited)
    );
    let id = limited.freeze(&p, &prefs, &storage).unwrap();
    let h = TaskHost::open(&storage.join(id)).unwrap();
    for stage in ["backend", "design"] {
        assert_eq!(h.frozen_stage(stage).unwrap().limits, limited.limits);
    }
    assert_eq!(
        json!(h.frozen_stage("backend").unwrap().acceptance),
        json!(backend)
    );
    assert_eq!(
        json!(h.frozen_stage("design").unwrap().acceptance),
        json!(design)
    );
}

#[test]
fn reviewed_subset_freezes_to_real_journal_and_diff_while_drafts_survive() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("repo");
    let storage = tmp.path().join("tasks");
    fs::create_dir_all(repo.join("docs")).unwrap();
    let map = repo.join("docs/arch-map.json");
    fs::write(&map,r#"{"schema":2,"project":"fixture","root":".","stages":[{"id":"A","main":true,"name":"主路","nodes":[{"id":"A1","title":"一","code":["lib.rs:run"]},{"id":"A2","title":"二","code":["lib.rs:run"]}]}]}"#).unwrap();
    fs::write(repo.join("lib.rs"), "pub fn run() {}").unwrap();
    git(&repo, &["init", "-b", "fixture"]);
    git(&repo, &["config", "user.name", "ArchMap test"]);
    git(&repo, &["config", "user.email", "fixture@localhost"]);
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-m", "fixture baseline"]);
    let p = Project::open(&map).unwrap();
    let mut prefs = Prefs {
        todos: vec![
            Todo {
                map: None,
                legacy_item: None,
                step: "A1".into(),
                note: "迁移".into(),
                checked: true,
                proposal: None,
                turn: None,
                work: None,
            },
            Todo {
                map: None,
                legacy_item: None,
                step: "A2".into(),
                note: "以后".into(),
                checked: false,
                proposal: None,
                turn: None,
                work: None,
            },
        ],
        ..Prefs::default()
    };
    for (role, _) in team(&p.doc).unwrap() {
        prefs.roles.insert(
            role,
            RoleSetting {
                provider: "codex".into(),
                review_agent: manual(),
                review_model: String::new(),
                review_effort: String::new(),
                model: "offline".into(),
                effort: "standard".into(),
                reviewer: "human".into(),
            },
        );
    }
    let r = Review::prepare_in(&p, &prefs, &storage).unwrap();
    r.readiness().unwrap();
    fs::write(repo.join("lib.rs"), "changed").unwrap();
    assert!(r.freeze(&p, &prefs, &storage).is_err());
    fs::write(repo.join("lib.rs"), "pub fn run() {}").unwrap();
    let id = r.freeze(&p, &prefs, &storage).unwrap();
    prefs.todos.retain(|t| !r.entries.contains(t));
    assert_eq!(prefs.todos.len(), 1);
    assert_eq!(prefs.todos[0].step, "A2");
    let cards = list_in(&map, &repo, &storage).unwrap();
    let other = tempfile::tempdir().unwrap();
    let foreign = list_in(&map, other.path(), &storage).unwrap();
    assert!(foreign.is_empty() && foreign.step_states().next().is_none());
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].id, id);
    let mut detail = Detail::open(&cards[0]).unwrap();
    let stages = &detail.plan.as_ref().unwrap().assignments;
    assert!(stages.values().all(|s| s.steps.iter().all(|id| id == "A1")));
    assert!(matches!(
        detail.logs[0].event.source,
        archmap_runtime::journal::Source::Manual
    ));
    assert_eq!(detail.logs[0].attempt, 1);
    fs::write(cards[0].work.repo.join("lib.rs"), "pub fn changed() {}").unwrap();
    fs::write(cards[0].work.repo.join("new.rs"), "draft").unwrap();
    detail.diff().unwrap();
    let (files, diff, truncated) = detail.changes.as_ref().unwrap();
    assert!(!truncated);
    assert!(files.contains(&"new.rs".into()));
    assert!(diff.contains("fn changed"));
    assert!(
        archmap_infra::git::run(&repo, &["status", "--porcelain"])
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        archmap_infra::git::text(&repo, &["rev-parse", "HEAD"]).unwrap(),
        r.base
    );
}
