//! End-to-end offline team acceptance with a real repository and a new child per turn.
#[path = "../../../tests/fixtures/team/launcher.rs"]
mod launcher;
use archmap_infra::git::{self, Identity};
use archmap_runtime::team::{
    config::{Client, Config, Kind, Permission},
    machine::Phase,
    runner::{Adapter, Control, Receipt, TurnRequest},
    templates::{edge, member, Template},
    Project,
};
use launcher::Fake;
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
    time::{Duration, Instant},
};
struct CrashAfterRef {
    db: PathBuf,
    id: String,
}
impl Adapter for CrashAfterRef {
    fn turn(
        &mut self,
        q: &TurnRequest,
        c: &Control<'_>,
        raw: &mut dyn FnMut(&Value) -> Result<(), String>,
    ) -> Result<Receipt, String> {
        self.id = q.run.clone();
        self.db = q.cwd.ancestors().nth(3).unwrap().join("runs.sqlite");
        let db = rusqlite::Connection::open(&self.db).unwrap();
        db.execute_batch("CREATE TRIGGER crash BEFORE INSERT ON events WHEN NEW.kind='roundAccepted' BEGIN SELECT RAISE(ABORT,'simulated crash'); END;").unwrap();
        Fake.turn(q, c, raw)
    }
}
#[test]
fn journal_reconciles_round_ref_and_authorized_merge_by_oid() {
    let f = Fixture::new();
    let p = f.configured(Template::Solo.config());
    let mut crash = CrashAfterRef {
        db: PathBuf::new(),
        id: String::new(),
    };
    assert!(p
        .drive("edit", &AtomicBool::new(false), &mut crash)
        .unwrap_err()
        .contains("simulated crash"));
    let id = crash.id;
    let candidate = git::text(
        &f.repo,
        &["rev-parse", &format!("refs/heads/archmap/team/{id}")],
    )
    .unwrap();
    assert_ne!(
        candidate,
        git::text(&f.repo, &["rev-parse", "HEAD"]).unwrap()
    );
    let db = rusqlite::Connection::open(crash.db).unwrap();
    db.execute_batch("DROP TRIGGER crash").unwrap();
    drop(p);
    let p = f.open();
    assert_eq!(p.recover(&id).unwrap(), Phase::AwaitingConfirmation);
    let shown = p.prepare_merge(&id).unwrap();
    assert_eq!(candidate, shown.tip);
    db.execute_batch("CREATE TRIGGER crash BEFORE INSERT ON events WHEN NEW.kind='merged' BEGIN SELECT RAISE(ABORT,'simulated crash'); END;").unwrap();
    assert!(p
        .confirm_merge(&shown)
        .unwrap_err()
        .contains("simulated crash"));
    assert_eq!(
        git::text(&f.repo, &["rev-parse", "HEAD"]).unwrap(),
        candidate
    );
    db.execute_batch("DROP TRIGGER crash").unwrap();
    drop(p);
    let p = f.open();
    fs::write(f.repo.join("recovery-draft"), "user edit").unwrap();
    assert!(p
        .recover(&id)
        .unwrap_err()
        .starts_with("TEAM_CHECKOUT_DIRTY:"));
    assert_eq!(p.phase(&id).unwrap(), Phase::Merging);
    fs::remove_file(f.repo.join("recovery-draft")).unwrap();
    assert_eq!(p.recover(&id).unwrap(), Phase::Merged);
    assert_eq!(p.confirm_merge(&shown).unwrap(), candidate);
    for kind in ["roundAccepted", "merged", "dispatched", "mergeAuthorized"] {
        assert_eq!(
            p.events(&id)
                .unwrap()
                .iter()
                .filter(|e| e.kind == kind)
                .count(),
            1,
            "{kind}"
        );
    }
}
struct Fixture {
    _temp: tempfile::TempDir,
    repo: PathBuf,
    settings: PathBuf,
}
impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let repo = temp.path().join("repo");
        fs::create_dir(&repo).unwrap();
        for d in ["backend", "frontend", "tests", "docs"] {
            fs::create_dir(repo.join(d)).unwrap();
        }
        git::run(&repo, &["init", "-qb", "target"]).unwrap();
        git::run(&repo, &["config", "user.name", "Fixture"]).unwrap();
        git::run(&repo, &["config", "user.email", "fixture@example.invalid"]).unwrap();
        for (p, s) in [
            ("docs/arch-map.json", "{}"),
            ("backend/logic", "base"),
            ("backend/staged", "base"),
            ("backend/delete", "delete me"),
            ("backend/move", "unique rename payload"),
            ("frontend/view", "base"),
            ("tests/result", "base"),
            ("forbidden", "original"),
        ] {
            fs::write(repo.join(p), s).unwrap();
        }
        git::run(&repo, &["add", "."]).unwrap();
        git::run(&repo, &["commit", "-qm", "base"]).unwrap();
        let settings = temp.path().join("data/workspace.json");
        fs::create_dir(settings.parent().unwrap()).unwrap();
        fs::write(
            settings.with_file_name("extensions.json"),
            r#"{"team":true}"#,
        )
        .unwrap();
        Self {
            _temp: temp,
            repo,
            settings,
        }
    }
    fn open(&self) -> Project {
        Project::open(&self.repo, &self.settings).unwrap()
    }
    fn configured(&self, c: Config) -> Project {
        let p = self.open();
        p.import(&serde_json::to_vec(&c).unwrap()).unwrap();
        p
    }
    fn dispatch(&self, p: &Project, brief: &str) -> String {
        p.drive(brief, &AtomicBool::new(false), &mut Fake).unwrap()
    }
}
fn five() -> Config {
    let mut c = Template::default().config();
    c.members = vec![
        member("lead", "Lead", Client::Claude, Permission::Ro),
        member("backend", "Backend", Client::Codex, Permission::Ws),
        member("frontend", "Frontend", Client::Codex, Permission::Ws),
        member("tester", "Tests", Client::Codex, Permission::Ws),
        member("review", "Review", Client::Antigravity, Permission::Ro),
    ];
    for (i, rule) in [(1, "backend/**"), (2, "frontend/**"), (3, "tests/**")] {
        c.members[i].allow = vec![rule.into()];
    }
    c.members[3].require_review = true;
    c.edges = vec![
        edge("lead", Kind::Assign, "backend"),
        edge("backend", Kind::Handoff, "frontend"),
        edge("frontend", Kind::Handoff, "tester"),
        edge("tester", Kind::Review, "review"),
        edge("review", Kind::Rework, "backend"),
        edge("backend", Kind::Review, "review"),
        edge("review", Kind::Handoff, "lead"),
    ];
    c
}

#[test]
fn discard_preserves_the_user_checkout_other_worktrees_and_run_evidence() {
    let f = Fixture::new();
    let mut config = Template::Solo.config();
    config.members[0].allow = vec!["backend/**".into()];
    let p = f.configured(config);
    let failed = f.dispatch(&p, "bad");
    assert!(matches!(p.phase(&failed).unwrap(), Phase::Failed(_)));
    let events = p.events(&failed).unwrap();
    let dispatched = events.iter().find(|e| e.kind == "dispatched").unwrap();
    let work = Path::new(dispatched.body["cwd"].as_str().unwrap());
    fs::write(work.join("untracked"), "team draft").unwrap();

    let waiting = f.dispatch(&p, "scope");
    let waiting_events = p.events(&waiting).unwrap();
    let accepted = waiting_events
        .iter()
        .find(|e| e.kind == "roundAccepted")
        .unwrap();
    let rejected = &accepted.body["rejected"];
    let patch = Path::new(rejected["patch"].as_str().unwrap());
    let sheet = p.prepare_merge(&waiting).unwrap();
    let stopped = p
        .drive(
            "silent",
            &AtomicBool::new(false),
            &mut Intervene {
                f: &f,
                action: Intervention::Stop,
            },
        )
        .unwrap();
    assert!(matches!(p.phase(&stopped).unwrap(), Phase::Stopped(_)));
    // Leave a stale registration and an already-removed branch.
    let stopped_events = p.events(&stopped).unwrap();
    let stopped_round = stopped_events
        .iter()
        .find(|e| e.kind == "dispatched")
        .unwrap();
    let saved_copy = f._temp.path().join("saved-copy");
    fs::rename(stopped_round.body["cwd"].as_str().unwrap(), &saved_copy).unwrap();
    git::run(
        &f.repo,
        &["branch", "-D", &format!("archmap/team/{stopped}")],
    )
    .unwrap();

    // Even a registered replacement at the same path as a released round is the user's.
    let other = patch.parent().unwrap().join("work");
    let prefix = format!("archmap/team/{failed}-other");
    git::run(
        &f.repo,
        &["worktree", "add", "-b", &prefix, other.to_str().unwrap()],
    )
    .unwrap();
    fs::write(other.join("draft"), "other draft").unwrap();
    fs::write(f.repo.join("backend/logic"), "staged edit").unwrap();
    git::run(&f.repo, &["add", "backend/logic"]).unwrap();
    fs::write(f.repo.join("backend/logic"), "working edit").unwrap();
    let before = Identity::capture(&f.repo).unwrap();
    let other_before = Identity::capture(&other).unwrap();
    // Exercise a pre-reservation journal and a crash after Git cleanup but before the final event.
    let db =
        rusqlite::Connection::open(work.ancestors().nth(3).unwrap().join("runs.sqlite")).unwrap();
    db.execute(
        "DELETE FROM events WHERE run=? AND kind='roundReserved'",
        [&failed],
    )
    .unwrap();
    let retained = p.events(&failed).unwrap().len();
    db.execute_batch("CREATE TRIGGER crash BEFORE INSERT ON events WHEN NEW.kind='discarded' BEGIN SELECT RAISE(ABORT,'simulated crash'); END;").unwrap();
    assert!(p.discard(&failed).unwrap_err().contains("simulated crash"));
    assert!(!work.exists());
    db.execute_batch("DROP TRIGGER crash").unwrap();
    for (id, dirty) in [(&failed, true), (&waiting, false), (&stopped, false)] {
        p.discard(id).unwrap();
        p.discard(id).unwrap();
        assert_eq!(p.phase(id).unwrap(), Phase::Discarded);
        let records = p.events(id).unwrap();
        let cleanup: Vec<_> = records.iter().filter(|e| e.kind == "discarded").collect();
        assert_eq!(cleanup.len(), 1);
        assert_eq!(cleanup[0].body["hadUncommittedChanges"], dirty);
        assert!(git::run(
            &f.repo,
            &[
                "show-ref",
                "--verify",
                &format!("refs/heads/archmap/team/{id}")
            ]
        )
        .is_err());
    }
    assert!(p.confirm_merge(&sheet).is_err());
    assert!(!work.exists());
    assert_eq!(
        git::text(&f.repo, &["worktree", "list", "--porcelain"])
            .unwrap()
            .lines()
            .filter(|line| line.starts_with("worktree "))
            .count(),
        2
    );
    assert_eq!(
        git::text(&other, &["symbolic-ref", "--short", "HEAD"]).unwrap(),
        prefix
    );
    assert_eq!(
        git::text(&f.repo, &["symbolic-ref", "--short", "HEAD"]).unwrap(),
        "target"
    );
    assert_eq!(Identity::capture(&f.repo).unwrap(), before);
    assert_eq!(Identity::capture(&other).unwrap(), other_before);
    assert_eq!(git::digest_file(patch).unwrap(), rejected["sha256"]);
    assert_eq!(p.events(&failed).unwrap().len(), retained + 1);
    assert!(saved_copy.join("backend/logic").exists());
}
#[test]
fn five_members_repair_rework_reopen_and_confirm_only_shown_tip() {
    struct Recorded;
    impl Adapter for Recorded {
        fn turn(
            &mut self,
            q: &TurnRequest,
            c: &Control<'_>,
            raw: &mut dyn FnMut(&Value) -> Result<(), String>,
        ) -> Result<Receipt, String> {
            if q.round == 4 {
                let command = format!("python -m unittest {}", q.cwd.display());
                for action in [
                    json!({"protocol_event":"command_execution","target":"still running","started":true,"exit_code":0}),
                    json!({"protocol_event":"file_change","target":"file","exit_code":0}),
                    json!({"protocol_event":"command_execution","target":"unfinished"}),
                    json!({"protocol_event":"command_execution","target":command,"exit_code":0,"output":"private output"}),
                    json!({"protocol_event":"command_execution","target":"测".repeat(250),"exit_code":17}),
                ] {
                    raw(&json!({"type":"action","action":action}))?;
                }
                for n in 3..=21 {
                    raw(
                        &json!({"type":"action","action":{"protocol_event":"command_execution","target":format!("check {n}"),"exit_code":0}}),
                    )?;
                }
            }
            Fake.turn(q, c, raw)
        }
    }
    let f = Fixture::new();
    let base = Identity::capture(&f.repo).unwrap();
    let p = f.configured(five());
    let id = p
        .drive("five", &AtomicBool::new(false), &mut Recorded)
        .unwrap();
    let events = p.events(&id).unwrap();
    assert_eq!(
        p.phase(&id).unwrap(),
        Phase::AwaitingConfirmation,
        "{:?}",
        events.last()
    );
    let ledger: Vec<_> = events
        .iter()
        .filter_map(|e| e.body.pointer("/event/ledger"))
        .collect();
    assert_eq!(
        ledger
            .iter()
            .map(|v| v["member"].as_str().unwrap())
            .collect::<Vec<_>>(),
        [
            "lead", "backend", "frontend", "tester", "review", "review", "backend", "review",
            "lead"
        ]
    );
    for (i, e) in events.iter().enumerate() {
        assert_eq!(e.seq, i as u64 + 1);
    }
    assert_eq!(ledger[4]["cwd"], ledger[5]["cwd"]);
    let section = "上一轮 Coevon 记下的命令和结果";
    assert!(ledger[0]["brief"].get(section).is_none());
    assert!(ledger[1]["brief"].get(section).is_none());
    assert!(ledger[6]["brief"].get(section).is_none());
    assert!(ledger[2]["brief"][section]
        .as_str()
        .unwrap()
        .contains("没有记录到命令"));
    let lines: Vec<_> = ledger[4]["brief"][section]
        .as_str()
        .unwrap()
        .lines()
        .collect();
    assert_eq!(lines.len(), 21);
    assert_eq!(lines[0], "来源：Coevon 的执行记录，非成员自报。");
    assert_eq!(lines[1], "python -m unittest <工作目录>（退出码 0）");
    assert_eq!(lines[2], format!("{}（退出码 17）", "测".repeat(200)));
    assert_eq!(lines[20], "check 20（退出码 0）");
    assert_eq!(ledger[4]["brief"][section], ledger[5]["brief"][section]);
    assert_eq!(ledger[4]["round"], ledger[5]["round"]);
    assert!(ledger[4]["resume"].is_null());
    assert_eq!(ledger[5]["resume"], format!("{id}-review-5"));
    assert!(!ledger[5]["repair"].is_null());
    assert_eq!(ledger[6]["resume"], format!("{id}-backend-2"));
    assert_ne!(ledger[1]["cwd"], ledger[6]["cwd"]);
    let accepted: Vec<_> = events
        .iter()
        .filter(|e| e.kind == "roundAccepted")
        .map(|e| &e.body)
        .collect();
    assert_eq!(accepted.len(), 8);
    assert_eq!(
        accepted[1]["files"],
        json!(["backend/logic", "backend/unreported"])
    );
    assert_eq!(accepted[1]["rejected"]["paths"], json!(["forbidden"]));
    let patch = Path::new(accepted[1]["rejected"]["patch"].as_str().unwrap());
    assert!(!patch.starts_with(&f.repo));
    assert_eq!(
        git::digest_file(patch).unwrap(),
        accepted[1]["rejected"]["sha256"]
    );
    assert_eq!(ledger[6]["start"], accepted[4]["tip"]);
    assert_eq!(ledger[2]["start"], accepted[1]["tip"]);
    assert!(ledger[2]["brief"]["diff"]
        .as_str()
        .unwrap()
        .contains("Rejected changes"));
    assert_eq!(ledger[2]["brief"]["files"], accepted[1]["files"]);
    assert!(!ledger[2]["brief"].to_string().contains("fiction"));
    assert!(ledger[4]["brief"]["diff"]
        .as_str()
        .unwrap()
        .contains("backend/logic"));
    assert_eq!(ledger[0]["permission"], "ro");
    assert!(ledger[8]["brief"]["files"]
        .as_array()
        .unwrap()
        .contains(&json!("frontend/view")));
    assert!(ledger[8]["brief"]["diff"]
        .as_str()
        .unwrap()
        .contains("revised"));
    assert!(Path::new(ledger[0]["cwd"].as_str().unwrap()).ends_with("materials"));
    assert_eq!(base, Identity::capture(&f.repo).unwrap());
    assert!(!Path::new(ledger[1]["cwd"].as_str().unwrap()).exists());
    let shown = p.prepare_merge(&id).unwrap();
    assert!(!shown.original_checkout_changed);
    drop(p);
    let reopened = f.open();
    assert_eq!(reopened.recover(&id).unwrap(), Phase::AwaitingConfirmation);
    assert_eq!(shown, reopened.prepare_merge(&id).unwrap());
    assert_eq!(base, Identity::capture(&f.repo).unwrap());
    let mut wrong = shown.clone();
    wrong.tip = base.head.clone();
    assert!(reopened.confirm_merge(&wrong).is_err());
    assert_eq!(reopened.confirm_merge(&shown).unwrap(), shown.tip);
    assert_eq!(
        git::text(&f.repo, &["rev-parse", "HEAD"]).unwrap(),
        shown.tip
    );
    assert_eq!(
        fs::read_to_string(f.repo.join("backend/logic")).unwrap(),
        "revised"
    );
    assert_eq!(
        fs::read_to_string(f.repo.join("forbidden")).unwrap(),
        "original"
    );
    assert_eq!(reopened.confirm_merge(&shown).unwrap(), shown.tip);
    assert_eq!(
        reopened
            .events(&id)
            .unwrap()
            .iter()
            .filter(|e| e.kind == "merged")
            .count(),
        1
    );
}
#[test]
fn staged_only_delete_add_binary_and_cross_scope_rename() {
    let f = Fixture::new();
    let mut c = Template::Solo.config();
    c.members[0].allow = vec!["backend/**".into()];
    let p = f.configured(c);
    let id = f.dispatch(&p, "scope");
    let shown = p.prepare_merge(&id).unwrap();
    assert_eq!(
        shown.files,
        ["backend/delete", "backend/new", "backend/staged"]
    );
    p.confirm_merge(&shown).unwrap();
    assert!(f.repo.join("backend/move").exists());
    assert!(!f.repo.join("private-moved").exists());
    assert_eq!(
        fs::read_to_string(f.repo.join("backend/staged")).unwrap(),
        "staged-only"
    );
    let events = p.events(&id).unwrap();
    let rejected = &events
        .iter()
        .find(|e| e.kind == "roundAccepted")
        .unwrap()
        .body["rejected"];
    assert_eq!(
        rejected["paths"],
        json!(["backend/move", "forbidden", "private-moved"])
    );
    git::run(
        &f.repo,
        &["apply", "--binary", rejected["patch"].as_str().unwrap()],
    )
    .unwrap();
    assert_eq!(fs::read(f.repo.join("forbidden")).unwrap(), [0, 1, 2, 255]);
    assert!(!f.repo.join("backend/move").exists());
    assert_eq!(
        fs::read_to_string(f.repo.join("private-moved")).unwrap(),
        "rewritten after rename"
    );
}
#[test]
fn simultaneous_confirmations_land_only_one_candidate_on_the_target() {
    let f = Fixture::new();
    let p = f.configured(Template::Solo.config());
    let first = p.prepare_merge(&f.dispatch(&p, "edit")).unwrap();
    let second = p.prepare_merge(&f.dispatch(&p, "second edit")).unwrap();
    assert_eq!(first.base, second.base);
    assert_ne!(first.tip, second.tip);
    let barrier = std::sync::Barrier::new(2);
    let result = std::thread::scope(|s| {
        let a = s.spawn(|| {
            barrier.wait();
            p.confirm_merge(&first)
        });
        barrier.wait();
        let b = p.confirm_merge(&second);
        [a.join().unwrap(), b]
    });
    let winners: Vec<_> = result.into_iter().filter_map(Result::ok).collect();
    assert_eq!(winners.len(), 1);
    assert_eq!(
        git::text(&f.repo, &["rev-parse", "HEAD"]).unwrap(),
        winners[0]
    );
    for shown in [first, second] {
        assert_eq!(
            git::text(
                &f.repo,
                &[
                    "rev-parse",
                    &format!("refs/heads/archmap/team/{}", shown.run)
                ]
            )
            .unwrap(),
            shown.tip
        );
    }
}
#[test]
fn stale_target_dirty_checkout_and_changed_candidate_preserved() {
    for mode in ["target", "dirty", "candidate"] {
        let f = Fixture::new();
        let p = f.configured(Template::Solo.config());
        let id = f.dispatch(&p, "edit");
        let shown = p.prepare_merge(&id).unwrap();
        match mode {
            "target" => {
                git::run(&f.repo, &["commit", "--allow-empty", "-qm", "user commit"]).unwrap();
            }
            "dirty" => fs::write(f.repo.join("draft"), "user draft").unwrap(),
            _ => {
                git::run(
                    &f.repo,
                    &[
                        "update-ref",
                        &format!("refs/heads/archmap/team/{id}"),
                        &shown.base,
                    ],
                )
                .unwrap();
            }
        }
        let before = Identity::capture(&f.repo).unwrap();
        let error = p.confirm_merge(&shown).unwrap_err();
        let expected = match mode {
            "target" => "TEAM_TARGET_MOVED",
            "dirty" => "TEAM_CHECKOUT_DIRTY",
            _ => "TEAM_CANDIDATE_MOVED",
        };
        assert_eq!(error.split(':').next(), Some(expected));
        assert_eq!(before, Identity::capture(&f.repo).unwrap());
        assert_eq!(p.phase(&id).unwrap(), Phase::AwaitingConfirmation);
        assert_eq!(
            git::text(&f.repo, &["cat-file", "-t", &shown.tip]).unwrap(),
            "commit"
        );
    }
}
#[test]
fn bad_receipts_protocol_failures_and_git_tampering() {
    for (mode, reason) in [
        ("bad", "TEAM_HANDOFF_INVALID"),
        ("illegal", "TEAM_ROUTE_INVALID"),
        ("wrong-session", "TEAM_SESSION_MISMATCH"),
        ("nonzero", "TEAM_AGENT_ERROR"),
        ("no-terminal", "TEAM_AGENT_ERROR"),
        ("invalid-event", "TEAM_AGENT_ERROR"),
        ("branch", "TEAM_ROUND_CHANGED"),
        ("commit", "TEAM_ROUND_CHANGED"),
        ("readonly-write", "TEAM_ROUND_CHANGED"),
    ] {
        let f = Fixture::new();
        let base = Identity::capture(&f.repo).unwrap();
        let p = f.configured(if mode == "readonly-write" {
            Template::default().config()
        } else {
            Template::Solo.config()
        });
        let id = f.dispatch(&p, mode);
        assert!(
            matches!(p.phase(&id).unwrap(),Phase::Failed(s) if s.split(':').next()==Some(reason)),
            "{mode}: {:?}",
            p.phase(&id)
        );
        if mode == "bad" {
            assert_eq!(
                p.events(&id)
                    .unwrap()
                    .iter()
                    .filter(|e| e.kind == "invalidHandoff")
                    .count(),
                2
            );
        }
        assert!(p.prepare_merge(&id).is_err());
        assert_eq!(Identity::capture(&f.repo).unwrap(), base);
    }
}
#[test]
fn staged_link_is_returned_and_preview_is_bounded_independently_of_patch() {
    let f = Fixture::new();
    let mut config = Template::Solo.config();
    config.members[0].allow = vec!["backend/**".into()];
    let p = f.configured(config);
    let id = f.dispatch(&p, "link-and-preview");
    let shown = p.prepare_merge(&id).unwrap();
    assert_eq!(shown.files, ["backend/logic"]);
    let log = p.events(&id).unwrap();
    let rejected = &log.iter().find(|e| e.kind == "roundAccepted").unwrap().body["rejected"];
    assert_eq!(rejected["paths"], json!(["backend/link", "large-denied"]));
    assert!(rejected["bytes"].as_u64().unwrap() > 65536);
    let preview = rejected["preview"].as_str().unwrap();
    assert!(preview.ends_with("[truncated]") && preview.len() < 25 * 1024);
    p.confirm_merge(&shown).unwrap();
    git::run(
        &f.repo,
        &[
            "apply",
            "--cached",
            "--binary",
            rejected["patch"].as_str().unwrap(),
        ],
    )
    .unwrap();
    assert!(
        git::text(&f.repo, &["ls-files", "--stage", "--", "backend/link"])
            .unwrap()
            .starts_with("120000 ")
    );
    assert_eq!(
        git::run(&f.repo, &["show", ":large-denied"]).unwrap(),
        vec![b'x'; 65536]
    );
}
struct BudgetFixture {
    unknown: bool,
    calls: Vec<(String, bool)>,
}
impl Adapter for BudgetFixture {
    fn turn(
        &mut self,
        q: &TurnRequest,
        c: &Control<'_>,
        _: &mut dyn FnMut(&Value) -> Result<(), String>,
    ) -> Result<Receipt, String> {
        use archmap_infra::agents::{AgentEvent, UsageCounts};
        self.calls.push((q.member.clone(), q.repair.is_some()));
        let mut handoff = json!({"status":"done","summary":"ok","files":[],"next":[]});
        if q.round == 1 {
            handoff["next"] = json!([{"to":"implement","kind":"assign","task":"edit","files":[]}]);
        }
        let mut content = handoff.to_string();
        if q.member == "implement" {
            fs::write(q.cwd.join("backend/logic"), "worker").unwrap();
            c.observe(&AgentEvent::Usage {
                counts: UsageCounts {
                    input_tokens: Some(7),
                    output_tokens: (!self.unknown).then_some(3),
                    ..Default::default()
                },
                duration_ms: None,
            });
            if q.repair.is_none() {
                content = "{".into();
            }
        }
        if q.round == 3 && !self.unknown {
            assert_eq!(q.brief.upstream_summary, "TEAM_TOKEN_LIMIT");
        }
        Ok(Receipt {
            client: q.client,
            session: format!("s-{}", q.member),
            content,
        })
    }
}
#[test]
fn member_budget_counts_repairs_and_returns_only_measured_work() {
    for unknown in [false, true] {
        let f = Fixture::new();
        let mut config = Template::LeadTwoWorkers.config();
        config.members[1].max_tokens = Some(20);
        let p = f.configured(config);
        let mut adapter = BudgetFixture {
            unknown,
            calls: vec![],
        };
        let id = p
            .drive("budget", &AtomicBool::new(false), &mut adapter)
            .unwrap();
        assert_eq!(p.phase(&id).unwrap(), Phase::AwaitingConfirmation);
        assert_eq!(
            adapter.calls,
            vec![
                ("lead".into(), false),
                ("implement".into(), false),
                ("implement".into(), true),
                ("lead".into(), false)
            ]
        );
        let detail = p.detail(&id).unwrap();
        let counts = &detail["usage"]["implement"];
        assert_eq!(counts["input_tokens"], 14);
        assert_eq!(counts["output_tokens"].as_u64(), (!unknown).then_some(6));
        assert_eq!(
            p.events(&id)
                .unwrap()
                .iter()
                .filter(|e| e.kind == "memberBlocked")
                .count(),
            usize::from(!unknown)
        );
        assert_eq!(!p.prepare_merge(&id).unwrap().files.is_empty(), unknown);
    }
}
#[test]
fn total_deadline_ends_a_silent_dispatch_without_returning_to_upstream() {
    let f = Fixture::new();
    let mut c = Template::Solo.config();
    // Include repository setup and still exercise an in-flight silent child
    // when all workspace test binaries compete for the Windows Git process.
    c.guards.max_seconds = 5;
    let p = f.configured(c);
    let id = f.dispatch(&p, "silent");
    assert_eq!(
        p.phase(&id).unwrap(),
        Phase::Stopped("TEAM_DEADLINE".into())
    );
    assert_eq!(
        p.events(&id)
            .unwrap()
            .iter()
            .filter(|e| e.kind == "dispatched")
            .count(),
        1
    );
}

struct ReturningWorker {
    timeout: bool,
}
impl Adapter for ReturningWorker {
    fn turn(
        &mut self,
        q: &TurnRequest,
        c: &Control<'_>,
        _: &mut dyn FnMut(&Value) -> Result<(), String>,
    ) -> Result<Receipt, String> {
        use archmap_infra::agents::{AgentEvent, UsageCounts};
        let mut next = vec![];
        if q.member == "lead" && (q.round == 1 || q.round == 3 && !self.timeout) {
            next.push(json!({"to":"implement","kind":"assign","task":"edit","files":[]}));
        } else if q.member == "implement" {
            fs::write(q.cwd.join("backend/logic"), q.round.to_string()).unwrap();
            if self.timeout {
                while !c.cancel.load(std::sync::atomic::Ordering::Acquire) {
                    std::thread::sleep(Duration::from_millis(10));
                }
            } else {
                c.observe(&AgentEvent::Usage {
                    counts: UsageCounts {
                        input_tokens: Some(4),
                        output_tokens: Some(2),
                        ..Default::default()
                    },
                    duration_ms: None,
                });
            }
        } else {
            assert_eq!(
                q.brief.upstream_summary,
                if self.timeout {
                    "TEAM_MEMBER_TIMEOUT"
                } else {
                    "TEAM_TOKEN_LIMIT"
                }
            );
        }
        Ok(Receipt {
            client: q.client,
            session: format!("s-{}", q.member),
            content: json!({"status":"done","summary":"reviewed","files":[],"next":next})
                .to_string(),
        })
    }
}
#[test]
fn limits_return_to_the_upstream_and_preserve_prior_rounds() {
    for timeout in [true, false] {
        let f = Fixture::new();
        let mut c = Template::LeadTwoWorkers.config();
        c.members[1].max_tokens = Some(12);
        if timeout {
            c.members[1].max_seconds = 1;
        }
        let p = f.configured(c);
        let id = p
            .drive(
                "edit",
                &AtomicBool::new(false),
                &mut ReturningWorker { timeout },
            )
            .unwrap();
        assert_eq!(p.phase(&id).unwrap(), Phase::AwaitingConfirmation);
        let sheet = p.prepare_merge(&id).unwrap();
        p.confirm_merge(&sheet).unwrap();
        assert_eq!(
            fs::read_to_string(f.repo.join("backend/logic")).unwrap(),
            if timeout { "base" } else { "2" }
        );
    }
}

enum Intervention {
    Stop,
    Edit,
    MoveHead,
    SwitchBranch,
}
struct Intervene<'a> {
    f: &'a Fixture,
    action: Intervention,
}
impl Adapter for Intervene<'_> {
    fn turn(
        &mut self,
        q: &TurnRequest,
        c: &Control<'_>,
        raw: &mut dyn FnMut(&Value) -> Result<(), String>,
    ) -> Result<Receipt, String> {
        let repo = &self.f.repo;
        match self.action {
            Intervention::Stop => {
                let p = self.f.open();
                let id = q.run.clone();
                assert!(p.discard(&id).unwrap_err().starts_with("TEAM_BUSY"));
                return std::thread::scope(|s| {
                    s.spawn(move || {
                        std::thread::sleep(Duration::from_millis(400));
                        p.stop(&id).unwrap()
                    });
                    Fake.turn(q, c, raw)
                });
            }
            Intervention::Edit if q.round == 2 => {
                fs::write(repo.join("draft"), "untracked").unwrap();
                fs::write(repo.join("forbidden"), "first save").unwrap();
            }
            Intervention::Edit if q.round == 3 => {
                fs::write(repo.join("forbidden"), "second save").unwrap()
            }
            Intervention::MoveHead => {
                git::run(repo, &["commit", "--allow-empty", "-qm", "user commit"]).unwrap();
            }
            Intervention::SwitchBranch => {
                git::run(repo, &["switch", "-qc", "user-branch"]).unwrap();
            }
            Intervention::Edit => {}
        }
        Fake.turn(q, c, raw)
    }
}
#[test]
fn silent_child_deadline_and_manual_stop() {
    for stop in [false, true] {
        let f = Fixture::new();
        let mut config = Template::Solo.config();
        if !stop {
            config.members[0].max_seconds = 1;
        }
        let p = f.configured(config);
        let start = Instant::now();
        let id = if stop {
            p.drive(
                "silent",
                &AtomicBool::new(false),
                &mut Intervene {
                    f: &f,
                    action: Intervention::Stop,
                },
            )
            .unwrap()
        } else {
            f.dispatch(&p, "silent")
        };
        let phase = p.phase(&id).unwrap();
        if stop {
            assert_eq!(phase, Phase::Stopped("TEAM_STOPPED".into()))
        } else {
            assert_eq!(phase, Phase::Blocked("TEAM_MEMBER_TIMEOUT".into()))
        }
        assert!(start.elapsed() < Duration::from_secs(40));
        assert_eq!(
            p.prepare_merge(&id).unwrap_err(),
            "TEAM_NOT_AWAITING_CONFIRMATION"
        );
    }
}
#[test]
fn unavailable_stop_check_cancels_and_preserves_the_store_error() {
    struct UnavailableStop;
    impl Adapter for UnavailableStop {
        fn turn(
            &mut self,
            q: &TurnRequest,
            control: &Control<'_>,
            _: &mut dyn FnMut(&Value) -> Result<(), String>,
        ) -> Result<Receipt, String> {
            // Make only the watchdog's stop query fail, then restore it before
            // the final read-back. No child or real provider is needed.
            let db =
                rusqlite::Connection::open(q.cwd.ancestors().nth(3).unwrap().join("runs.sqlite"))
                    .unwrap();
            db.execute_batch("ALTER TABLE runs RENAME COLUMN stop TO hidden_stop")
                .unwrap();
            let deadline = Instant::now() + Duration::from_secs(10);
            while !control.cancel.load(std::sync::atomic::Ordering::Acquire)
                && Instant::now() < deadline
            {
                std::thread::sleep(Duration::from_millis(10));
            }
            db.execute_batch("ALTER TABLE runs RENAME COLUMN hidden_stop TO stop")
                .unwrap();
            assert!(control.cancel.load(std::sync::atomic::Ordering::Acquire));
            Err("Agent cancelled".into())
        }
    }

    let f = Fixture::new();
    let p = f.configured(Template::Solo.config());
    let id = p
        .drive(
            "offline stop-check fixture",
            &AtomicBool::new(false),
            &mut UnavailableStop,
        )
        .unwrap();
    let phase = p.phase(&id).unwrap();
    assert!(
        matches!(&phase, Phase::Failed(reason) if reason.starts_with("TEAM_STORE_ERROR:")
            && reason.contains("no such column: stop")),
        "{phase:?}"
    );
    let events = p.events(&id).unwrap();
    assert!(events.iter().all(|event| event.kind != "roundAccepted"));
    assert_eq!(
        p.prepare_merge(&id).unwrap_err(),
        "TEAM_NOT_AWAITING_CONFIRMATION"
    );
}

// Inject known rollback-journal locks through the real runner, not a replay of
// the timing-dependent Windows failure. No agent child or provider is launched.
mod controlled_sqlite_contention {
    use super::*;
    use rusqlite::{Connection, TransactionBehavior};
    use std::{
        sync::{atomic::Ordering, mpsc},
        thread,
    };

    const LOCK_READY_LIMIT: Duration = Duration::from_secs(10);
    const CANCELLATION_LIMIT: Duration = Duration::from_secs(10);
    const LOCK_HOLD_LIMIT: Duration = Duration::from_secs(12);

    #[derive(Clone, Copy)]
    enum Block {
        RawAppend,
        WatchdogRead,
    }

    struct LockedTurn {
        block: Block,
        calls: usize,
    }

    impl Adapter for LockedTurn {
        fn turn(
            &mut self,
            q: &TurnRequest,
            control: &Control<'_>,
            raw: &mut dyn FnMut(&Value) -> Result<(), String>,
        ) -> Result<Receipt, String> {
            self.calls += 1;
            assert_eq!(q.round, 1);
            assert!(control.timeout > LOCK_READY_LIMIT + LOCK_HOLD_LIMIT);
            let db_path = q.cwd.ancestors().nth(3).unwrap().join("runs.sqlite");
            assert!(db_path.is_file());
            let behavior = match self.block {
                // RESERVED excludes another writer but leaves the Stop read usable.
                Block::RawAppend => TransactionBehavior::Immediate,
                // EXCLUSIVE blocks the watchdog's read without any adapter SQL.
                Block::WatchdogRead => TransactionBehavior::Exclusive,
            };
            thread::scope(|scope| {
                let (locked, ready) = mpsc::channel();
                let (release, finish) = mpsc::channel();
                let holder = scope.spawn(move || {
                    let mut db = Connection::open(&db_path).unwrap();
                    let journal: String = db
                        .query_row("PRAGMA journal_mode", [], |row| row.get(0))
                        .unwrap();
                    assert_eq!(
                        journal, "delete",
                        "fresh fixture must use a rollback journal"
                    );
                    let lock = db.transaction_with_behavior(behavior).unwrap();
                    locked.send(()).unwrap();
                    // Release even if the observed operation is unexpectedly slow.
                    let released = finish.recv_timeout(LOCK_HOLD_LIMIT);
                    lock.rollback().unwrap();
                    released
                });
                ready
                    .recv_timeout(LOCK_READY_LIMIT)
                    .expect("fixture lock was not acquired");
                let raw_result = match self.block {
                    Block::RawAppend => Some(raw(&json!({"type":"synthetic-lock-canary"}))),
                    Block::WatchdogRead => {
                        let until = Instant::now() + CANCELLATION_LIMIT;
                        while !control.cancel.load(Ordering::Acquire) && Instant::now() < until {
                            thread::sleep(Duration::from_millis(10));
                        }
                        None
                    }
                };
                let watchdog_cancelled = control.cancel.load(Ordering::Acquire);
                let requested = release.send(());
                let released = holder.join().unwrap();
                assert!(
                    requested.is_ok() && released.is_ok(),
                    "fixture lock hold deadline expired before the observed operation completed"
                );
                match raw_result {
                    Some(result) => {
                        assert!(!watchdog_cancelled, "RESERVED must not block the Stop read");
                        Err(result.expect_err("raw event was written despite the RESERVED lock"))
                    }
                    None => {
                        assert!(
                            watchdog_cancelled,
                            "EXCLUSIVE must cancel the watchdog-controlled turn"
                        );
                        // The runner must preserve the watchdog store error over this fallback.
                        Err("synthetic adapter interrupted by watchdog".into())
                    }
                }
            })
        }
    }

    fn assert_failed_before_acceptance(block: Block, locus: &str) {
        let f = Fixture::new();
        let base = Identity::capture(&f.repo).unwrap();
        let p = f.configured(Template::Solo.config());
        let mut adapter = LockedTurn { block, calls: 0 };
        let id = p
            .drive(
                "offline SQLite contention fixture",
                &AtomicBool::new(false),
                &mut adapter,
            )
            .unwrap();
        assert_eq!(adapter.calls, 1, "failed turns must not be replayed");

        drop(p);
        let reopened = f.open();
        let phase = reopened.phase(&id).unwrap();
        let Phase::Failed(reason) = &phase else {
            panic!("expected a persisted failure, got {phase:?}")
        };
        let prefix = format!("TEAM_STORE_ERROR: database is locked [sqlite {locus} code=");
        let extended: i32 = reason
            .strip_prefix(&prefix)
            .and_then(|code| code.strip_suffix(']'))
            .and_then(|code| code.parse().ok())
            .unwrap_or_else(|| panic!("unexpected failure stage: {reason}"));
        assert_eq!(extended & 0xff, rusqlite::ffi::SQLITE_BUSY);
        let events = reopened.events(&id).unwrap();
        for (index, event) in events.iter().enumerate() {
            assert_eq!(event.seq, index as u64 + 1);
            assert!(!matches!(
                event.kind.as_str(),
                "raw"
                    | "handoff"
                    | "candidatePrepared"
                    | "roundAccepted"
                    | "mergeAuthorized"
                    | "merged"
                    | "stop"
            ));
        }
        assert_eq!(events.iter().filter(|e| e.kind == "dispatched").count(), 1);
        let failed = events.last().unwrap();
        assert_eq!(
            (failed.source.as_str(), failed.kind.as_str()),
            ("host", "roundEnded")
        );
        assert_eq!(failed.body["reason"].as_str(), Some(reason.as_str()));
        assert_eq!(
            reopened.prepare_merge(&id).unwrap_err(),
            "TEAM_NOT_AWAITING_CONFIRMATION"
        );
        assert_eq!(Identity::capture(&f.repo).unwrap(), base);
        assert_eq!(
            git::text(
                &f.repo,
                &[
                    "rev-parse",
                    "--verify",
                    &format!("refs/heads/archmap/team/{id}")
                ]
            )
            .unwrap(),
            base.head,
        );
    }

    #[test]
    fn reserved_writer_blocks_raw_append_without_accepting() {
        assert_failed_before_acceptance(Block::RawAppend, "raw-journal/insert");
    }

    #[test]
    fn exclusive_holder_cancels_watchdog_without_accepting() {
        assert_failed_before_acceptance(Block::WatchdogRead, "stop-watchdog/read");
    }
}

#[test]
fn original_edits_are_observed_across_rounds_and_only_block_a_dirty_merge() {
    let f = Fixture::new();
    // Either line ending is clean in Git, but the raw working-file fingerprints differ.
    fs::write(f.repo.join(".gitattributes"), "notes.txt text eol=lf\n").unwrap();
    fs::write(f.repo.join("notes.txt"), "one\n").unwrap();
    git::run(&f.repo, &["add", ".gitattributes", "notes.txt"]).unwrap();
    git::run(&f.repo, &["commit", "-qm", "normalized text"]).unwrap();
    let base = Identity::capture(&f.repo).unwrap();
    let p = f.configured(five());
    let id = p
        .drive(
            "five",
            &AtomicBool::new(false),
            &mut Intervene {
                f: &f,
                action: Intervention::Edit,
            },
        )
        .unwrap();
    assert_eq!(p.phase(&id).unwrap(), Phase::AwaitingConfirmation);
    let events = p.events(&id).unwrap();
    let changes: Vec<_> = events
        .iter()
        .filter(|e| e.kind == "originalCheckoutChanged")
        .collect();
    assert_eq!(changes.len(), 2);
    for (event, round) in changes.iter().zip([2, 3]) {
        assert_eq!(event.source, "git");
        assert_eq!(event.body["round"], round);
        assert_eq!(event.body["checkpoint"], "verify");
        assert!(event.body["observedAtMs"].as_u64().unwrap() > 0);
    }
    assert_eq!(
        events.iter().filter(|e| e.kind == "roundAccepted").count(),
        8
    );
    let shown = p.prepare_merge(&id).unwrap();
    assert!(shown.original_checkout_changed);
    drop(p);
    let p = f.open();
    assert_eq!(shown, p.prepare_merge(&id).unwrap());
    let mut tampered = shown.clone();
    tampered.original_checkout_changed = false;
    assert_eq!(
        p.confirm_merge(&tampered).unwrap_err(),
        "TEAM_CONFIRMATION_MISMATCH"
    );
    let error = p.confirm_merge(&shown).unwrap_err();
    assert!(
        error.starts_with("TEAM_CHECKOUT_DIRTY:")
            && error.contains("draft")
            && error.contains("forbidden"),
        "{error}"
    );
    assert_eq!(p.phase(&id).unwrap(), Phase::AwaitingConfirmation);
    assert_eq!(
        git::text(&f.repo, &["rev-parse", "HEAD"]).unwrap(),
        base.head
    );
    assert_eq!(
        git::text(
            &f.repo,
            &["rev-parse", &format!("refs/heads/archmap/team/{id}")]
        )
        .unwrap(),
        shown.tip
    );
    assert_eq!(
        fs::read_to_string(f.repo.join("draft")).unwrap(),
        "untracked"
    );
    assert_eq!(
        fs::read_to_string(f.repo.join("forbidden")).unwrap(),
        "second save"
    );
    fs::remove_file(f.repo.join("draft")).unwrap();
    fs::write(f.repo.join("forbidden"), "original").unwrap();
    fs::write(f.repo.join("notes.txt"), "one\r\n").unwrap();
    // Refresh Git's stat cache after normalization; the staged blob stays identical.
    git::run(&f.repo, &["add", "notes.txt"]).unwrap();
    assert_ne!(
        Identity::capture(&f.repo).unwrap().fingerprint,
        base.fingerprint
    );
    assert!(git::run(&f.repo, &["status", "--porcelain"])
        .unwrap()
        .is_empty());
    assert_eq!(p.confirm_merge(&shown).unwrap(), shown.tip);
    assert_eq!(
        fs::read_to_string(f.repo.join("backend/logic")).unwrap(),
        "revised"
    );
}
#[test]
fn changing_target_head_or_branch_during_a_turn_stops_dispatch() {
    for action in [Intervention::MoveHead, Intervention::SwitchBranch] {
        let f = Fixture::new();
        let p = f.configured(Template::Solo.config());
        let id = p
            .drive(
                "edit",
                &AtomicBool::new(false),
                &mut Intervene { f: &f, action },
            )
            .unwrap();
        assert!(
            matches!(p.phase(&id).unwrap(),Phase::Failed(s) if s.starts_with("TEAM_TARGET_MOVED:"))
        );
        let events = p.events(&id).unwrap();
        assert!(!events.iter().any(|e| e.kind == "roundAccepted"));
        let cwd = &events.iter().find(|e| e.kind == "dispatched").unwrap().body["cwd"];
        assert!(Path::new(cwd.as_str().unwrap()).is_dir());
    }
}
#[test]
fn configs_are_atomic_per_canonical_project_and_disabled_runs_are_inert() {
    let f = Fixture::new();
    let c = Template::Solo.config();
    let p = f.configured(c.clone());
    let original = p.export().unwrap();
    let mut invalid = c;
    invalid.guards.worktree = false;
    assert!(p.import(&serde_json::to_vec(&invalid).unwrap()).is_err());
    assert_eq!(p.export().unwrap(), original);
    assert_eq!(
        Project::open(&f.repo.join("."), &f.settings)
            .unwrap()
            .export()
            .unwrap(),
        original
    );
    let other = f._temp.path().join("other");
    fs::create_dir(&other).unwrap();
    let other = Project::open(&other, &f.settings).unwrap();
    assert_ne!(other.export().unwrap(), original);
    fs::write(
        f.settings.with_file_name("extensions.json"),
        r#"{"strict":true}"#,
    )
    .unwrap();
    assert!(other
        .drive("off", &AtomicBool::new(false), &mut Fake)
        .is_err());
    assert_eq!(p.run("off").unwrap_err(), "TEAM_DISABLED");
    assert_eq!(
        fs::read_dir(f.settings.parent().unwrap().join("teams"))
            .unwrap()
            .count(),
        1
    );
}

/// Generates an isolated, durable fixture for native-window acceptance. No client
/// executable is used. The caller supplies a new directory that must not exist.
#[test]
#[ignore = "writes an explicitly requested native-window fixture"]
fn make_window_fixture() {
    struct WindowAdapter {
        original: PathBuf,
        fail: bool,
    }
    impl Adapter for WindowAdapter {
        fn turn(
            &mut self,
            request: &TurnRequest,
            _control: &Control<'_>,
            _raw: &mut dyn FnMut(&Value) -> Result<(), String>,
        ) -> Result<Receipt, String> {
            if self.fail {
                return Err("TEAM_CLIENT_UNAVAILABLE".into());
            }
            fs::write(
                request.cwd.join("src/order.py"),
                "def create():\n    return 2\n",
            )
            .unwrap();
            fs::write(request.cwd.join("forbidden"), "out of scope").unwrap();
            // Git normalizes line endings, but the checkout fingerprint observes the change.
            fs::write(self.original.join("notes.txt"), "one\r\n").unwrap();
            Ok(Receipt {
                client: request.client,
                session: "window-fixture-session".into(),
                content:
                    json!({"status":"done","summary":"Updated order handling","files":[],"next":[]})
                        .to_string(),
            })
        }
    }
    let root = PathBuf::from(
        std::env::var_os("ARCHMAP_TEAM_FIXTURE_DIR").expect("ARCHMAP_TEAM_FIXTURE_DIR"),
    );
    fs::create_dir(&root).expect("fixture directory must be new");
    let repo = root.join("repo");
    fs::create_dir_all(repo.join("src")).unwrap();
    fs::create_dir_all(repo.join("docs")).unwrap();
    fs::write(repo.join("src/order.py"), "def create():\n    return 1\n").unwrap();
    fs::write(repo.join("forbidden"), "original").unwrap();
    fs::write(repo.join(".gitattributes"), "notes.txt text eol=lf\n").unwrap();
    fs::write(repo.join("notes.txt"), "one\n").unwrap();
    fs::write(repo.join("docs/arch-map.json"), json!({"schema":2,"project":"Team fixture","root":".","stages":[{"id":"A","name":"Orders","main":true,"nodes":[{"id":"A1","title":"Create order","what":"Create an order","code":["src/order.py:create"]}]}],"modules":[],"history":[]}).to_string()).unwrap();
    git::run(&repo, &["init", "-qb", "target"]).unwrap();
    git::run(&repo, &["config", "user.name", "Window fixture"]).unwrap();
    git::run(&repo, &["config", "user.email", "fixture@example.invalid"]).unwrap();
    git::run(&repo, &["add", "."]).unwrap();
    git::run(&repo, &["commit", "-qm", "base"]).unwrap();
    let base = git::text(&repo, &["rev-parse", "HEAD"]).unwrap();
    let app = root.join("app");
    fs::create_dir(&app).unwrap();
    let settings = app.join("desktop.json");
    fs::write(app.join("extensions.json"), r#"{"team":true}"#).unwrap();
    let p = Project::open(&repo, &settings).unwrap();
    let mut config = Template::Solo.config();
    config.members[0].allow = vec!["src/**".into()];
    p.import(&serde_json::to_vec(&config).unwrap()).unwrap();
    let waiting = p
        .drive(
            "Update order",
            &AtomicBool::new(false),
            &mut WindowAdapter {
                original: repo.clone(),
                fail: false,
            },
        )
        .unwrap();
    assert_eq!(p.phase(&waiting).unwrap(), Phase::AwaitingConfirmation);
    let events = p.events(&waiting).unwrap();
    assert!(events.iter().any(|e| e.kind == "originalCheckoutChanged"));
    assert!(events
        .iter()
        .any(|e| e.kind == "roundAccepted" && e.body["rejected"]["paths"] == json!(["forbidden"])));
    fs::write(repo.join("notes.txt"), "one\n").unwrap();
    let shown = p.prepare_merge(&waiting).unwrap();
    assert_eq!(shown.files, vec!["src/order.py"]);
    assert!(shown.original_checkout_changed);
    p.cancel_merge(&waiting).unwrap();
    let failed = p
        .drive(
            "No client",
            &AtomicBool::new(false),
            &mut WindowAdapter {
                original: repo.clone(),
                fail: true,
            },
        )
        .unwrap();
    assert_eq!(
        p.phase(&failed).unwrap(),
        Phase::Failed("TEAM_CLIENT_UNAVAILABLE".into())
    );
    assert_eq!(git::text(&repo, &["rev-parse", "HEAD"]).unwrap(), base);
    fs::write(
        root.join("fixture.json"),
        json!({"waiting":waiting,"failed":failed,"base":base,"candidate":shown.tip}).to_string(),
    )
    .unwrap();
}
