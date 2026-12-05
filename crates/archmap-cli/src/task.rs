//! Native worktask commands. Board and inspector read v2 tasks; state-changing commands use TaskHost.
use archmap_core::MapDocument;
use archmap_infra::{board, git, map_edit, preview, worktree::Worktree, Workspace};
use archmap_runtime::{
    integration::{Confirmation, MergeOutcome},
    run_host::{StageInput, TaskExchange, TaskHost},
    Assignment, Plan,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

#[derive(clap::Args)]
pub struct Request {
    #[command(subcommand)]
    action: Action,
}
#[derive(clap::Subcommand)]
enum Action {
    /// Print the current baseline for explicitly reviewed technical dispatch.
    Baseline,
    Board,
    Conflicts {
        #[arg(long)]
        data: String,
    },
    /// Freeze an explicitly reviewed native technical plan; no agent is launched.
    Create {
        #[arg(long)]
        plan: String,
    },
    /// Emit a portable status summary and external board references.
    Export(Task),
    /// Import only manual references from a task exchange JSON file.
    Import {
        #[command(flatten)]
        target: Task,
        #[arg(long)]
        input: PathBuf,
    },
    /// Attach a human-entered company board reference to this task.
    Link {
        #[command(flatten)]
        target: Task,
        #[arg(long)]
        system: String,
        #[arg(long)]
        reference: String,
    },
    Inspect(Task),
    Checkpoint {
        #[command(flatten)]
        target: Task,
        #[arg(long)]
        previous: Option<String>,
    },
    Verify(Task),
    Observe {
        #[command(flatten)]
        target: Task,
        #[arg(long)]
        data: String,
    },
    Accept {
        #[command(flatten)]
        target: Task,
        #[arg(long)]
        proof: String,
    },
    Prepare(Task),
    /// Integrate exactly the displayed target/files using a nonempty commit message.
    Merge {
        #[command(flatten)]
        target: Task,
        #[arg(long, alias = "data")]
        confirmation: String,
        /// Explicitly approve replacing the original external map shown by prepare.
        #[arg(long)]
        confirm_external: bool,
    },
}
#[derive(clap::Args)]
struct Task {
    #[arg(long)]
    task: PathBuf,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scope {
    steps: BTreeSet<String>,
    files: BTreeSet<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Observation {
    phase: String,
    read_paths: Vec<String>,
    status: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TechnicalPlan {
    #[serde(default)]
    approved: Vec<archmap_infra::proposal::approval::Change>,
    map_revision: String,
    base: String,
    branch: String,
    assignments: BTreeMap<String, Assignment>,
    inputs: BTreeMap<String, StageInput>,
}

fn parse<T: serde::de::DeserializeOwned>(s: &str) -> Result<T, String> {
    serde_json::from_str(s).map_err(|e| format!("无效 JSON：{e}"))
}
fn document(map: &Path) -> Result<(Vec<u8>, MapDocument), String> {
    let bytes = fs::read(map).map_err(|e| e.to_string())?;
    let doc = serde_json::from_slice(bytes.strip_prefix(&[239, 187, 191]).unwrap_or(&bytes))
        .map_err(|e| format!("无效地图：{e}"))?;
    Ok((bytes, doc))
}
fn map_path(path: Option<&Path>) -> Result<PathBuf, String> {
    super::find_map(path.map(Path::to_owned))
}
fn folder(task: &Task, storage: &Path) -> Result<PathBuf, String> {
    let storage = dunce::canonicalize(storage).map_err(|e| e.to_string())?;
    let arg = if task.task.components().count() == 1 {
        storage.join(&task.task)
    } else {
        task.task.clone()
    };
    let folder = dunce::canonicalize(arg).map_err(|e| e.to_string())?;
    if folder.parent() != Some(&storage)
        || !folder
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with("run-"))
    {
        return Err("任务目录不在登记目录中".into());
    }
    Ok(folder)
}
fn inspect(
    folder: &Path,
    storage: &Path,
    selected: Option<&Path>,
    requested_repo: Option<&Path>,
) -> Result<Value, String> {
    let metadata = if folder.join("v31-worktree.json").is_file() {
        "v31-worktree.json"
    } else {
        "task.json"
    };
    let path = dunce::canonicalize(folder.join(metadata)).map_err(|e| e.to_string())?;
    if path.parent() != Some(folder) {
        return Err("任务元数据越界".into());
    }
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    let meta: Value =
        serde_json::from_slice(bytes.strip_prefix(&[239, 187, 191]).unwrap_or(&bytes))
            .map_err(|e| e.to_string())?;
    let original = Path::new(meta["original_map"].as_str().ok_or("缺少原地图")?);
    if let Some(map) = selected {
        let expected = map_path(Some(map))?;
        let actual = dunce::canonicalize(expected).map_err(|e| e.to_string())?;
        let original = dunce::canonicalize(original).map_err(|e| e.to_string())?;
        let work = dunce::canonicalize(meta["map"].as_str().ok_or("缺少任务地图")?)
            .map_err(|e| e.to_string())?;
        if actual != original && actual != work {
            return Err("任务与请求的地图不匹配".into());
        }
    }
    if let Some(repo) = requested_repo {
        let actual = dunce::canonicalize(repo).map_err(|e| e.to_string())?;
        if !["main", "repo"].iter().any(|k| {
            meta[*k]
                .as_str()
                .and_then(|p| dunce::canonicalize(p).ok())
                .as_ref()
                == Some(&actual)
        }) {
            return Err("任务与请求的仓库不匹配".into());
        }
    }
    let scan = board::scan_in(original, None, storage)?;
    let id = folder
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("无效任务编号")?;
    scan.tasks
        .into_iter()
        .find(|t| t["id"] == id)
        .ok_or_else(|| format!("无法读取任务 {id}：{}", scan.warnings.join("；")))
}
fn host(
    task: &Task,
    storage: &Path,
    map: Option<&Path>,
    repo: Option<&Path>,
) -> Result<TaskHost, String> {
    let dir = folder(task, storage)?;
    if !dir.join("v31-worktree.json").is_file() {
        return Err(
            "v2 任务支持只读 board、conflicts、inspect 和 verify；历史记录不能授权新验收或合入"
                .into(),
        );
    }
    if map.is_some() || repo.is_some() {
        inspect(&dir, storage, map, repo)?;
    }
    TaskHost::open(&dir)
}
fn conflict_rows(
    map: &Path,
    repo: &Path,
    storage: &Path,
    steps: &BTreeSet<String>,
    files: &BTreeSet<String>,
) -> Result<Vec<Value>, String> {
    let scan = board::scan_project(map, repo, None, storage)?;
    if !scan.warnings.is_empty() {
        return Err(format!(
            "任务范围无法完整核验：{}",
            scan.warnings.join("；")
        ));
    }
    let files = files.iter().map(String::as_str).collect();
    Ok(preview::task_conflicts(&scan.tasks, steps, &files))
}

fn create(
    spec: TechnicalPlan,
    map: &Path,
    repo: Option<&Path>,
    storage: &Path,
) -> Result<Value, String> {
    let (bytes, doc) = document(map)?;
    let ws = Workspace::bind(map, &doc, repo)?;
    let _guard = board::dispatch_lock(storage, &ws.repo)?;
    let map_revision = map_edit::revision(map, &bytes)?;
    if spec.map_revision != map_revision
        || spec.base != git::text(&ws.repo, &["rev-parse", "HEAD"])?
        || spec.branch != git::text(&ws.repo, &["symbolic-ref", "--short", "HEAD"])?
    {
        return Err("地图、分支或基线已变化，请重新审阅计划".into());
    }
    let mut plan = Plan {
        task: "pending".into(),
        branch: spec.branch,
        base: spec.base,
        map_revision,
        assignments: spec.assignments,
    };
    plan.validate()?;
    if plan.assignments.keys().ne(spec.inputs.keys()) {
        return Err("缺少阶段输入或验收人".into());
    }
    archmap_infra::proposal::approval::confirm(map, &ws.repo, &doc, &spec.approved, storage)?;
    let mut steps = BTreeSet::new();
    let mut files = BTreeSet::new();
    for (id, a) in &plan.assignments {
        let input = &spec.inputs[id];
        if a.steps.is_empty()
            || a.files.is_empty()
            || input.prompt.trim().is_empty()
            || !["codex", "claude", "gemini"].contains(&a.provider.as_str())
            || !(input.reviewer.provider == "manual"
                || ["codex", "claude", "gemini"].contains(&input.reviewer.provider.as_str())
                    && !input.reviewer.model.trim().is_empty()
                    && (input.reviewer.provider != a.provider
                        || !input.reviewer.model.eq_ignore_ascii_case(&a.model)))
        {
            return Err(format!("{id} 的范围、模型或独立验收身份不完整"));
        }
        for file in &a.files {
            if file == archmap_infra::worktree::EXTERNAL_MAP {
                if dunce::canonicalize(map)
                    .map_err(|e| e.to_string())?
                    .starts_with(&ws.repo)
                {
                    return Err("@external-map 只对应仓库以外的已选原地图".into());
                }
                continue;
            }
            let target = ws.repo.join(file);
            let mut ancestor = target.as_path();
            while fs::symlink_metadata(ancestor)
                .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
            {
                ancestor = ancestor.parent().ok_or("无效文件范围")?;
            }
            if !dunce::canonicalize(ancestor)
                .map_err(|e| e.to_string())?
                .starts_with(&ws.repo)
                || target.is_dir()
            {
                return Err(format!("不在仓库文件范围：{file}"));
            }
        }
        for step in &a.steps {
            if spec.approved.iter().any(|c| {
                matches!(c.item["op"].as_str(), Some("add_step" | "add_module"))
                    && c.item["id"] == *step
            }) {
                continue;
            }
            let object = doc
                .nodes()
                .find(|n| &n.id == step)
                .map(|n| &n.extra)
                .or_else(|| doc.modules.iter().find(|m| &m.id == step).map(|m| &m.extra))
                .ok_or_else(|| format!("未知业务编号 {step}"))?;
            if object
                .get("tests")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .any(|t| !a.required_tests.contains(t))
            {
                return Err(format!("{step} 的地图必需测试未完整冻结"));
            }
        }
        steps.extend(a.steps.iter().cloned());
        files.extend(a.files.iter().cloned());
    }
    let conflicts = conflict_rows(map, &ws.repo, storage, &steps, &files)?;
    if !conflicts.is_empty() {
        return Err(format!("任务范围冲突：{}", json!(conflicts)));
    }
    let w = Worktree::create(&ws.repo, map, storage)?;
    let dir = w.repo.parent().ok_or("无效工作树")?;
    let id = dir
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("无效任务编号")?
        .to_owned();
    plan.task = id.clone();
    TaskHost::initialize_approved(w.clone(), plan, spec.inputs, spec.approved)
        .map_err(|e| format!("{e}；已保留工作树 {}", dir.display()))?;
    let mut result = serde_json::to_value(&w).map_err(|e| e.to_string())?;
    result["id"] = id.into();
    result["folder"] = json!(dir);
    result["status"] = "waiting".into();
    result["plan"] = json!({"steps":steps,"files":files});
    Ok(result)
}

fn verify(
    task: &Task,
    storage: &Path,
    selected: Option<&Path>,
    requested_repo: Option<&Path>,
) -> Result<Value, String> {
    let dir = folder(task, storage)?;
    if dir.join("v31-worktree.json").is_file() {
        return host(task, storage, selected, requested_repo)?.verify_task();
    }
    let meta = inspect(&dir, storage, selected, requested_repo)?;
    let work = Path::new(meta["repo"].as_str().ok_or("缺少旧任务工作树")?);
    let map = Path::new(meta["map"].as_str().ok_or("缺少旧任务地图")?);
    let previous = git::Identity::capture(work)?;
    let map_hash = git::digest_file(map)?;
    let (_, doc) = document(map)?;
    let ws = Workspace::bind(map, &doc, Some(work))?;
    let mut issues = vec![
        json!({"owner_id":"","status":"legacy_unverified","reason":"历史任务的交付、人工验收和测试没有 v3.1 当前轮次回执"}),
    ];
    match archmap_infra::check::run(&doc, &ws.repo, &ws.source) {
        Ok((true, _)) => {}
        Ok((false, report)) | Err(report) => {
            issues.push(json!({"owner_id":"","status":"unverified","reason":report}))
        }
    }
    if git::Identity::capture(work)? != previous || git::digest_file(map)? != map_hash {
        return Err("核查期间旧任务发生变化".into());
    }
    Ok(
        json!({"snapshot":{"engine":"git","commit":previous.head,"content":previous.fingerprint},
        "content":previous.fingerprint,"delivery":null,"approved":null,"tests":null,
        "map_hash":map_hash,"issues":issues,"legacy_read_only":true}),
    )
}

fn prepared(host: &TaskHost) -> Result<(Confirmation, Value), String> {
    let confirmation = host.prepare_integration()?;
    let mut named = json!(&confirmation);
    named["task"] = host.state()?.plan().task.clone().into();
    Ok((confirmation, named))
}

pub fn run(req: Request, map: Option<&Path>, repo: Option<&Path>) -> Result<(), String> {
    let storage = board::task_root()?;
    let value = match req.action {
        Action::Baseline => {
            let map = map_path(map)?;
            let (bytes, doc) = document(&map)?;
            let ws = Workspace::bind(&map, &doc, repo)?;
            json!({"map_revision":map_edit::revision(&map,&bytes)?,"branch":git::text(&ws.repo,&["symbolic-ref","--short","HEAD"])?,"base":git::text(&ws.repo,&["rev-parse","HEAD"])?})
        }
        Action::Board => {
            let map = map_path(map)?;
            let ws = Workspace::bind(&map, &document(&map)?.1, repo)?;
            let mut scan = board::scan_project(&map, &ws.repo, None, &storage)?;
            for warn in scan.warnings {
                eprintln!("{warn}")
            }
            for t in &mut scan.tasks {
                if let Some(o) = t.as_object_mut() {
                    o.remove("overlay");
                }
            }
            json!(scan.tasks)
        }
        Action::Conflicts { data } => {
            let s: Scope = parse(&data)?;
            let map = map_path(map)?;
            let ws = Workspace::bind(&map, &document(&map)?.1, repo)?;
            json!(conflict_rows(&map, &ws.repo, &storage, &s.steps, &s.files)?)
        }
        Action::Create { plan } => create(parse(&plan)?, &map_path(map)?, repo, &storage)?,
        Action::Export(t) => json!(host(&t, &storage, map, repo)?.export_exchange()?),
        Action::Import { target, input } => {
            use std::io::Read;
            let mut raw = vec![];
            fs::File::open(input)
                .and_then(|f| f.take(65537).read_to_end(&mut raw))
                .map_err(|e| e.to_string())?;
            if raw.len() > 65536 {
                return Err("外部引用文件超过64 KiB".into());
            }
            let packet: TaskExchange = serde_json::from_slice(&raw).map_err(|e| e.to_string())?;
            json!({"added":host(&target,&storage,map,repo)?.import_links(&packet)?})
        }
        Action::Link {
            target,
            system,
            reference,
        } => {
            json!({"added":host(&target,&storage,map,repo)?.link_board(system,reference)?})
        }
        Action::Inspect(t) => inspect(&folder(&t, &storage)?, &storage, map, repo)?,
        Action::Checkpoint { target, previous } => {
            host(&target, &storage, map, repo)?.checkpoint(previous.as_deref())?
        }
        Action::Observe { target, data } => {
            let obs: Observation = parse(&data)?;
            host(&target, &storage, map, repo)?.observe_paths(
                &obs.phase,
                &obs.read_paths,
                &obs.status,
            )?
        }
        Action::Verify(t) => verify(&t, &storage, map, repo)?,
        Action::Accept { target, proof } => {
            let host = host(&target, &storage, map, repo)?;
            let mut verified = host.verify_task()?;
            if verified["content"] != proof {
                return Err("内容与用户已审阅的 proof 不同".into());
            }
            let receipt = host.accept_checked(Some(&proof))?;
            verified["receipt"] = json!(receipt);
            verified
        }
        Action::Prepare(t) => prepared(&host(&t, &storage, map, repo)?)?.1,
        Action::Merge {
            target,
            confirmation,
            confirm_external,
        } => {
            let host = host(&target, &storage, map, repo)?;
            let (mut c, expected) = prepared(&host)?;
            let mut submitted: Value = parse(&confirmation)?;
            c.message = submitted["message"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .ok_or("请填写显式合入消息")?
                .into();
            submitted["message"] = "".into();
            // A caller editing the displayed JSON cannot authorize an external map write.
            submitted["confirm_external"] = false.into();
            if submitted != expected {
                return Err("终审单已变化，请重新 prepare 并核对任务、分支、文件与快照".into());
            }
            c.confirm_external = confirm_external;
            match host.integrate(&c)? {
                MergeOutcome::ExternalMapApplied {
                    commit,
                    backup,
                    code_merged,
                } => {
                    json!({"status":"external_map_applied","commit":commit,"backup":backup,"code_merged":code_merged})
                }
                MergeOutcome::Merged { commit } => json!({"status":"merged","commit":commit}),
                MergeOutcome::CommittedOnly { commit, reason } => {
                    json!({"status":"committed_only","commit":commit,"reason":reason})
                }
                MergeOutcome::MergedWithWarning { commit, reason } => {
                    json!({"status":"merged_with_warning","commit":commit,"reason":reason})
                }
            }
        }
    };
    println!("{}", archmap_infra::python_json(&value));
    Ok(())
}
