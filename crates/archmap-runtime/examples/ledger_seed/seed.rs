use archmap_infra::{git, map_edit, worktree::Worktree};
use archmap_runtime::{
    journal::{Event, Journal, Source},
    run_host::{Reviewer, StageInput, TaskHost, TestCommand, TestRun},
    Assignment, Coordinator, Delivery, Plan,
};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const STAGE: &str = "build";
const CASES: [&str; 5] = [
    "passed",
    "stale",
    "missing",
    "out-of-scope",
    "not-applicable",
];
const LIFECYCLE_CASES: [&str; 2] = ["orphan", "returned"];
// Same report name on two actual worktrees: an accidental cross-task result
// must not go unnoticed simply because the test names are different.
const STAGE_EVIDENCE_CASES: [&str; 2] = ["stage-proof-one", "stage-proof-two"];
const VALIDATE_STAGE: &str = "validate";
const VALIDATE_TEST: &str = "validate-delivery-file";
const BASELINE: &str = "synthetic Git baseline\n";

fn initialize_repo(repo: &Path, title: &str, cases: &[&str]) -> Result<()> {
    fs::create_dir_all(repo.join("docs"))?;
    let nodes: Vec<_> = cases
        .iter()
        .enumerate()
        .map(|(index, case)| {
            json!({"id": format!("B{}", index + 1), "title": case,
                "what": "检查此任务冻结的报告文件。", "code": [format!("{case}.txt")]})
        })
        .collect();
    fs::write(
        repo.join("docs/arch-map.json"),
        serde_json::to_vec(&json!({"schema": 2, "project": title,
            "stages": [{"id": "B", "name": "任务证据", "main": true, "nodes": nodes}]}))?,
    )?;
    for case in cases {
        fs::write(repo.join(format!("{case}.txt")), BASELINE)?;
    }
    git::run(repo, &["init", "-q", "-b", "qa-ledger"])?;
    for (key, value) in [
        ("user.name", "Ledger Fixture"),
        ("user.email", "ledger-fixture@example.invalid"),
        ("core.autocrlf", "false"),
        ("commit.gpgsign", "false"),
    ] {
        git::run(repo, &["config", "--local", key, value])?;
    }
    git::run(repo, &["add", "--", "."])?;
    git::run(repo, &["commit", "-qm", "Synthetic Git baseline"])?;
    Ok(())
}

fn append(
    journal: &mut Journal,
    seq: u64,
    state: &Coordinator,
    source: Source,
    actor: (&str, &str, &str),
    kind: &str,
    payload: Value,
) -> Result<u64> {
    let (stage, role, agent) = actor;
    Ok(journal.save(
        seq,
        state,
        &Event {
            stage_id: stage.into(),
            role_id: role.into(),
            agent: agent.into(),
            steps: state.plan().assignments[stage]
                .steps
                .iter()
                .cloned()
                .collect(),
            source,
            kind: kind.into(),
            payload,
        },
    )?)
}

// A fixture-only runner: use a real local, read-only file-existence command
// instead of dispatching through the installed Codex MXC. The ordinary host
// still configures the command, validates the TestRun, reads the persisted
// evidence, and checks its report hash and snapshot during review/acceptance.
// No fabricated exit code, copied digest, SQL, or product bypass is needed.
fn file_check(file: &str) -> Result<TestCommand> {
    let (program, args) = if cfg!(windows) {
        (
            PathBuf::from(std::env::var_os("SystemRoot").ok_or("Missing SystemRoot")?)
                .join("System32/where.exe"),
            vec!["/q".into(), file.into()],
        )
    } else {
        // Apple ships its external test command in /bin, not /usr/bin.
        let path = if cfg!(target_os = "macos") {
            "/bin/test"
        } else {
            "/usr/bin/test"
        };
        (PathBuf::from(path), vec!["-f".into(), file.into()])
    };
    let program = dunce::canonicalize(&program).map_err(|error| {
        std::io::Error::new(
            error.kind(),
            format!(
                "Cannot resolve fixture test command {}: {error}",
                program.display()
            ),
        )
    })?;
    Ok(TestCommand {
        program,
        args,
        timeout_seconds: 30,
    })
}

fn run_fixture_test(
    host: &TaskHost,
    work: &Worktree,
    folder: &Path,
    id: &str,
    stage: &str,
    name: &str,
    command: TestCommand,
) -> Result<()> {
    host.configure_test(stage, name, command.clone())?;
    let mut journal = Journal::open(&folder.join("v31.sqlite"))?;
    let (command_seq, state) = journal.load(id)?.ok_or("Missing fixture task")?;
    let pending = TestRun::begin(host, stage, name)?;
    let run = command_seq + 1;
    let binary_hash = git::digest_file(&command.program)?;
    let mut binding = json!({"name": name, "run": run, "command_seq": command_seq,
        "snapshot": host.review_snapshot()?, "binary_sha256": binary_hash});
    let seq = append(
        &mut journal,
        command_seq,
        &state,
        Source::Runner,
        (stage, "host", "mxc"),
        "test_started",
        binding.clone(),
    )?;
    let results = folder.join("test-results");
    fs::create_dir(&results)?;
    fs::File::create(results.join(format!("test-{run}.live")))?;
    let log_path = results.join(format!("test-{run}.log"));
    let mut log = fs::File::create(&log_path)?;
    writeln!(
        log,
        "{}",
        json!({"command": command, "binding": binding, "attempt": state.attempt()})
    )?;
    let output = Command::new(&command.program)
        .args(&command.args)
        .current_dir(&work.repo)
        .output()
        .map_err(|error| {
            std::io::Error::new(
                error.kind(),
                format!(
                    "Cannot run fixture test {} in {}: {error}",
                    command.program.display(),
                    work.repo.display()
                ),
            )
        })?;
    log.write_all(&output.stdout)?;
    log.write_all(&output.stderr)?;
    log.sync_all()?;
    drop(log);
    if git::digest_file(&command.program)? != binary_hash {
        return Err("Fixture test executable changed during execution".into());
    }
    pending.finish(host, output.status, &log_path)?;
    binding["exit_code"] = json!(output
        .status
        .code()
        .ok_or("Fixture test did not exit normally")?);
    binding["log_hash"] = json!(git::digest_file(&log_path)?);
    append(
        &mut journal,
        seq,
        &state,
        Source::Runner,
        (stage, "host", "mxc"),
        "test_finished",
        binding,
    )?;
    Ok(())
}

fn create_task(repo: &Path, tasks: &Path, case: &str, name: &str, index: usize) -> Result<Value> {
    let file = format!("{name}.txt");
    let step = format!("B{}", index + 1);
    let test = format!("{name}-check");
    let stage_evidence = STAGE_EVIDENCE_CASES.contains(&name);
    let work = Worktree::create(repo, &repo.join("docs/arch-map.json"), tasks)?;
    let folder = work.repo.parent().ok_or("Missing task directory")?;
    let id = folder
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("Invalid task id")?;
    let files = BTreeSet::from([file.clone()]);
    let mut plan = Plan {
        task: id.into(),
        map_revision: map_edit::revision(&work.original_map, &fs::read(&work.original_map)?)?,
        base: work.base.clone(),
        branch: work.target.clone(),
        assignments: BTreeMap::from([(
            STAGE.into(),
            Assignment {
                role: "implementation".into(),
                provider: "codex".into(),
                model: "offline-fixture".into(),
                effort: "standard".into(),
                steps: BTreeSet::from([step]),
                files: files.clone(),
                depends_on: BTreeSet::new(),
                reviewer: "audit".into(),
                required_tests: if stage_evidence
                    || matches!(name, "not-applicable" | "orphan" | "returned")
                {
                    BTreeSet::new()
                } else {
                    BTreeSet::from([test.clone()])
                },
            },
        )]),
    };
    let mut inputs = BTreeMap::from([(
        STAGE.into(),
        StageInput {
            prompt: format!("创建 {name} 的离线验收夹具。"),
            reviewer: Reviewer {
                provider: "manual".into(),
                model: String::new(),
                effort: String::new(),
            },
            acceptance: vec![],
            trial_goal: None,
            map_work: None,
            map_check: false,
            limits: Default::default(),
        },
    )]);
    let validation_file = format!("{name}-validated.txt");
    if stage_evidence {
        plan.assignments.insert(
            VALIDATE_STAGE.into(),
            Assignment {
                role: "validation".into(),
                files: BTreeSet::from([validation_file.clone()]),
                depends_on: BTreeSet::from([STAGE.into()]),
                required_tests: BTreeSet::from([VALIDATE_TEST.into()]),
                ..plan.assignments[STAGE].clone()
            },
        );
        inputs.insert(
            VALIDATE_STAGE.into(),
            StageInput {
                prompt: format!("检查 {name} 的离线验证交付。"),
                ..inputs[STAGE].clone()
            },
        );
    }
    let host = TaskHost::initialize(work.clone(), plan, inputs)?;
    // Model-free delivery: drive the real state machine and its CAS journal
    // directly, just as the historical offline fixture did.
    let mut journal = Journal::open(&folder.join("v31.sqlite"))?;
    let (seq, mut state) = journal.load(id)?.ok_or("Missing confirmed task")?;
    state.start(STAGE)?;
    let seq = append(
        &mut journal,
        seq,
        &state,
        Source::Manual,
        (STAGE, "fixture", "fixture"),
        "fixture_started",
        json!({"case": name}),
    )?;
    if name == "orphan" {
        // Leave an active journal entry and a partial edit, but no live worker or
        // writer lease. The packaged window must ask the real host to recover it.
        fs::write(
            work.repo.join(&file),
            "synthetic interrupted work: orphan\n",
        )?;
        return Ok(json!({"case": case, "id": id}));
    }
    fs::write(
        work.repo.join(&file),
        format!("synthetic delivery: {name}\n"),
    )?;
    state.deliver(
        STAGE,
        Delivery {
            diff: None,
            scope_hash: None,
            content: work.snapshot()?,
            files,
            note: format!("离线夹具交付 {name}"),
        },
    )?;
    let seq = append(
        &mut journal,
        seq,
        &state,
        Source::Manual,
        (STAGE, "fixture", "fixture"),
        "fixture_delivered",
        json!({"case": name}),
    )?;
    if stage_evidence {
        state.start(VALIDATE_STAGE)?;
        let actor = (VALIDATE_STAGE, "fixture", "fixture");
        let seq = append(
            &mut journal,
            seq,
            &state,
            Source::Manual,
            actor,
            "fixture_started",
            json!({"case": name}),
        )?;
        fs::write(
            work.repo.join(&validation_file),
            format!("synthetic validation delivery: {name}\n"),
        )?;
        state.deliver(
            VALIDATE_STAGE,
            Delivery {
                diff: None,
                scope_hash: None,
                content: work.snapshot()?,
                files: BTreeSet::from([validation_file.clone()]),
                note: format!("离线夹具验证交付 {name}"),
            },
        )?;
        append(
            &mut journal,
            seq,
            &state,
            Source::Manual,
            actor,
            "fixture_delivered",
            json!({"case": name}),
        )?;
    }
    drop(journal);

    if stage_evidence {
        run_fixture_test(
            &host,
            &work,
            folder,
            id,
            VALIDATE_STAGE,
            VALIDATE_TEST,
            file_check(&validation_file)?,
        )?;
        let results = host.required_tests(VALIDATE_STAGE)?;
        if !host.required_tests(STAGE)?.is_empty()
            || !matches!(results.as_slice(), [proof] if proof.name == VALIDATE_TEST
                && proof.status == "passed" && proof.exit_code == Some(0) && proof.report.is_some())
        {
            return Err(
                format!("Missing or invalid second-stage fixture report: {results:?}").into(),
            );
        }
        let snapshot = host.review_snapshot()?;
        for stage in [STAGE, VALIDATE_STAGE] {
            host.manual_review(
                stage,
                &snapshot,
                "Offline readback of this fixture's saved review",
                true,
                &host.persisted_tests(stage)?,
            )?;
        }
        let state = host.state()?;
        if state.reviews().len() != 2
            || state.reviews().values().any(|r| !r.passed)
            || state.receipt().is_some()
        {
            return Err("Two-stage test fixture is not awaiting final acceptance".into());
        }
    }

    if name == "out-of-scope" {
        // Introduce the violation *after* the otherwise valid delivery.
        fs::write(
            work.repo.join("outside.txt"),
            "actual untracked write beyond the frozen assignment\n",
        )?;
    }
    if matches!(name, "passed" | "stale" | "out-of-scope") {
        let argument = if name == "out-of-scope" {
            "not-in-fixture.txt"
        } else {
            &file
        };
        run_fixture_test(
            &host,
            &work,
            folder,
            id,
            STAGE,
            &test,
            file_check(argument)?,
        )?;
        let observed = host.required_tests(STAGE)?;
        let expected = if name == "out-of-scope" {
            "failed"
        } else {
            "passed"
        };
        if observed.len() != 1 || observed[0].status != expected {
            return Err(format!("Unexpected {name} test result: {observed:?}").into());
        }
    }
    if matches!(name, "passed" | "stale") {
        host.manual_review(
            STAGE,
            &host.review_snapshot()?,
            "离线人工核对当前 Git 文件与已执行测试",
            true,
            &host.persisted_tests(STAGE)?,
        )?;
        if name == "passed" {
            host.accept()?;
        } else {
            fs::write(
                work.repo.join(&file),
                "edited after the test and independent review\n",
            )?;
        }
    }
    if name == "returned" {
        host.manual_review(
            STAGE,
            &host.review_snapshot()?,
            "Synthetic reviewer returned this delivery.",
            false,
            &[],
        )?;
    }
    Ok(json!({"case": case, "id": id}))
}

pub fn generate(root: &Path, lifecycle: bool, stage_evidence: bool) -> Result<String> {
    fs::create_dir_all(root)?;
    let root = dunce::canonicalize(root)?;
    if fs::read_dir(&root)?.next().is_some() {
        return Err("Ledger fixture output directory must be empty".into());
    }
    let project = root.join("project");
    let foreign = root.join("foreign");
    let tasks = root.join("tasks");
    fs::create_dir(&tasks)?;
    let mut cases = CASES.to_vec();
    if lifecycle {
        cases.extend(LIFECYCLE_CASES);
    }
    if stage_evidence {
        cases.extend(STAGE_EVIDENCE_CASES);
    }
    initialize_repo(&project, "RC7 任务台账验收", &cases)?;
    initialize_repo(&foreign, "RC7 外部项目对照", &CASES)?;
    let mut fixtures = Vec::new();
    for (index, case) in cases.into_iter().enumerate() {
        fixtures.push(create_task(&project, &tasks, case, case, index)?);
    }
    fixtures.push(create_task(
        &foreign,
        &tasks,
        "foreign",
        "not-applicable",
        4,
    )?);
    Ok(serde_json::to_string(&json!({
        "fixtures": fixtures, "tasks": tasks, "map": project.join("docs/arch-map.json"),
        "project": project,
    }))?)
}
