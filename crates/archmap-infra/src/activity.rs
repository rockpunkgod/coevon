//! The legacy per-map SQLite schema and an intentionally narrow MCP writer.
//! Authority-bearing fields come only from the trusted caller's frozen assignment.
use archmap_core::MapDocument;
use chrono::{SecondsFormat, Utc};
use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    path::{Path, PathBuf},
    time::Duration,
};

pub const WRITABLE: &[(&str, &str)] = &[
    ("module_evidence", "登记工作区内接口证据文本"),
    ("test_result", "登记工作区内 JUnit XML"),
    ("proposal", "提交地图差异的新版本"),
    ("claim", "认领步骤"),
    ("progress", "报告进度"),
    ("question", "挂起问题并继续独立工作"),
];
#[derive(Clone, Debug)]
pub struct Assignment {
    pub agent: String,
    pub task_id: String,
    pub attempt_id: String,
    pub stage_id: String,
    pub role_id: String,
    pub snapshot: String,
}
impl Assignment {
    pub fn external(agent: &str) -> Self {
        Self {
            agent: agent.into(),
            task_id: String::new(),
            attempt_id: String::new(),
            stage_id: String::new(),
            role_id: String::new(),
            snapshot: String::new(),
        }
    }
}
#[derive(Clone)]
pub struct Journal {
    pub(crate) map: PathBuf,
    pub(crate) repo: PathBuf,
    database: PathBuf,
}
/// Native stdio server arguments used by both external clients and dispatched agents.
pub fn stdio_args(
    map: &Path,
    repo: &Path,
    agent: &str,
    root: &Path,
    read_only: bool,
) -> Result<Vec<String>, String> {
    let utf8 = |path: &Path| path.to_str().map(str::to_owned).ok_or("MCP 路径需要 UTF-8");
    let mut args = vec![
        "--map".into(),
        utf8(map)?,
        "--repo".into(),
        utf8(repo)?,
        "mcp".into(),
        "--agent".into(),
        agent.into(),
        "--activity-root".into(),
        utf8(root)?,
    ];
    if read_only {
        args.push("--read-only".into());
    }
    Ok(args)
}
fn err(e: impl ToString) -> String {
    e.to_string()
}
pub fn resolved(path: &Path) -> Result<PathBuf, String> {
    if path.try_exists().map_err(err)? {
        return dunce::canonicalize(path).map_err(err);
    }
    if fs::symlink_metadata(path).is_ok() {
        return Err("事件目录包含失效的链接".into());
    }
    let parent = path.parent().ok_or("事件目录需要绝对路径")?;
    let name = path.file_name().ok_or("无效事件目录")?;
    Ok(resolved(parent)?.join(name))
}
pub fn inside(path: &Path, root: &Path) -> bool {
    if cfg!(windows) {
        return Path::new(&path.to_string_lossy().to_lowercase())
            .starts_with(root.to_string_lossy().to_lowercase());
    }
    path.starts_with(root)
}
#[cfg(windows)]
pub(crate) const WORKSPACE_MATCH: &str =
    "json_extract(body,'$.workspace') = :workspace COLLATE NOCASE";
#[cfg(not(windows))]
pub(crate) const WORKSPACE_MATCH: &str = "json_extract(body,'$.workspace') = :workspace";
/// The folder that holds every map's activity, for writing it and for watching it.
pub fn root(explicit: Option<&Path>) -> Result<PathBuf, String> {
    let folder = match explicit.map(Path::to_path_buf).or_else(|| {
        env::var_os("ARCHMAP_ACTIVITY_ROOT")
            .filter(|v| !v.is_empty())
            .map(Into::into)
    }) {
        Some(folder) => folder,
        None => super::map_edit::lock_folder()?.with_file_name("activity"),
    };
    std::path::absolute(folder).map_err(err)
}

impl Journal {
    /// Root pinned into a portable MCP configuration so the client reports to this map's journal.
    pub fn activity_root(&self) -> &Path {
        self.database
            .ancestors()
            .nth(2)
            .expect("journal path is root/map-key/events.sqlite")
    }
    pub fn open(map: &Path, repo: &Path, explicit_root: Option<&Path>) -> Result<Self, String> {
        let map = dunce::canonicalize(map).map_err(err)?;
        let repo = dunce::canonicalize(repo).map_err(err)?;
        let key = map.to_str().ok_or("地图路径需要 UTF-8")?;
        let name = if cfg!(windows) {
            key.to_lowercase().replace('/', "\\")
        } else {
            key.into()
        };
        let database = root(explicit_root)?
            .join(format!("{:x}", Sha256::digest(name)))
            .join("events.sqlite");
        if inside(&resolved(&database)?, &repo) {
            return Err("事件目录必须在工作区外".into());
        }
        Ok(Self {
            map,
            repo,
            database,
        })
    }
    pub fn module_evidence(&self, module: &str) -> Result<Vec<Value>, String> {
        self.filtered_events(0, Some(module))
    }
    pub fn events(&self, after: i64) -> Result<Vec<Value>, String> {
        self.filtered_events(after, None)
    }
    fn filtered_events(&self, after: i64, module: Option<&str>) -> Result<Vec<Value>, String> {
        if !self.database.is_file() {
            return Ok(vec![]);
        }
        if inside(&resolved(&self.database)?, &self.repo) {
            return Err("事件目录必须在工作区外".into());
        }
        let db = Connection::open_with_flags(&self.database, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(err)?;
        db.busy_timeout(Duration::from_secs(15)).map_err(err)?;
        if db
            .query_row(
                "SELECT 1 FROM sqlite_master WHERE type='table' AND name='events'",
                [],
                |r| r.get::<_, i32>(0),
            )
            .optional()
            .map_err(err)?
            .is_none()
        {
            return Ok(vec![]);
        }
        let mut query = format!("SELECT seq, body FROM events WHERE seq>?1 AND {WORKSPACE_MATCH}");
        if module.is_some() {
            query.push_str(" AND json_extract(body,'$.kind')='module_evidence' AND json_extract(body,'$.data.module')=?3");
        }
        query.push_str(" ORDER BY seq");
        let mut statement = db.prepare(&query).map_err(err)?;
        let workspace = self.repo.to_str().ok_or("工作区路径需要 UTF-8")?;
        let mut rows = match module {
            Some(module) => statement.query(rusqlite::params![after, workspace, module]),
            None => statement.query(rusqlite::params![after, workspace]),
        }
        .map_err(err)?;
        let mut out = vec![];
        while let Some(r) = rows.next().map_err(err)? {
            let bytes: String = r.get(1).map_err(err)?;
            let mut item: Value = serde_json::from_str(&bytes).map_err(err)?;
            if !item.is_object() {
                return Err("事件记录需要对象".into());
            }
            item["seq"] = r.get::<_, i64>(0).map_err(err)?.into();
            out.push(item);
        }
        Ok(out)
    }
    pub fn tool(
        &self,
        actor: &Assignment,
        name: &str,
        args: &Value,
        host_events: bool,
    ) -> Result<Value, String> {
        if matches!(name, "module_evidence" | "test_result") {
            let keys: &[&str] = if name == "test_result" {
                &["file"]
            } else {
                &["module", "file", "format"]
            };
            if args
                .as_object()
                .is_none_or(|o| o.len() != keys.len() || keys.iter().any(|k| !o.contains_key(*k)))
            {
                return Err("工具参数与 inputSchema 不一致".into());
            }
            let data = self.evidence_payload(name, args)?;
            if host_events {
                return Ok(json!({"archmap_event":1,"kind":name,"data":data}));
            }
            let row = self.record_evidence(actor, name, data, true)?;
            return Ok(json!({"id":row["id"],"recorded":true}));
        }
        let data = self.validate(name, args)?;
        if host_events {
            return Ok(json!({"archmap_event":1,"kind":name,"data":data}));
        }
        if name == "proposal" {
            return self.propose(actor, data);
        }
        self.append(actor, name, data)
    }
    /// Called only by the runner that observed this worker's result. Actor/snapshot never come from its packet.
    pub fn receive(
        &self,
        actor: &Assignment,
        expected: &str,
        packet: &Value,
    ) -> Result<Value, String> {
        if packet["archmap_event"].as_i64() != Some(1)
            || packet["kind"] != expected
            || packet.as_object().is_none_or(|m| m.len() != 3)
        {
            return Err("无效的 Agent 工具事件".into());
        }
        if matches!(expected, "test_result" | "module_evidence") {
            let observed = self.evidence_payload(expected, &packet["data"])?;
            if observed != packet["data"] {
                return Err("证据文件或对应源码快照已变化".into());
            }
            let row = self.record_evidence(actor, expected, observed, true)?;
            return Ok(json!({"id":row["id"],"recorded":true}));
        }
        self.tool(actor, expected, &packet["data"], false)
    }
    fn validate(&self, name: &str, args: &Value) -> Result<Value, String> {
        let exact = "工具参数与 inputSchema 不一致";
        let allowed = match name {
            "claim" => &["steps"][..],
            "proposal" => &["steps", "proposal", "items"][..],
            "progress" => &["steps", "message", "reported_status", "reported_model"][..],
            "question" => &["steps", "question", "options"][..],
            _ => return Err("不是 Agent 可报告的事件".into()),
        };
        let object = args.as_object().ok_or(exact)?;
        if object.keys().any(|k| !allowed.contains(&k.as_str()))
            || allowed.iter().any(|k| {
                !matches!(*k, "options" | "reported_status" | "reported_model")
                    && !object.contains_key(*k)
            })
        {
            return Err(exact.into());
        }
        let required = |v: &Value, k: &str| {
            v.as_str()
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(str::to_owned)
                .ok_or_else(|| format!("{k} 需要非空文字"))
        };
        let strings = |v: &Value, k: &str| -> Result<Vec<String>, String> {
            let mut out = vec![];
            for x in v.as_array().ok_or_else(|| format!("{k} 需要文字列表"))? {
                let s = required(x, k)?;
                if !out.contains(&s) {
                    out.push(s)
                }
            }
            Ok(out)
        };
        let doc: MapDocument =
            serde_json::from_slice(&fs::read(&self.map).map_err(err)?).map_err(err)?;
        let steps = strings(&args["steps"], "steps")?;
        if steps.is_empty() || !steps.iter().all(|id| doc.nodes().any(|n| &n.id == id)) {
            return Err(format!("需要地图上的步骤：{steps:?}").replace('"', "'"));
        }
        let mut out = json!({"steps":steps});
        if name == "progress" {
            out["message"] = required(&args["message"], "message")?.into();
            if let Some(status) = object.get("reported_status") {
                if !matches!(
                    status.as_str(),
                    Some("running" | "waiting" | "completed" | "failed")
                ) {
                    return Err("reported_status 需要有效的自报状态".into());
                }
                out["reported_status"] = status.clone();
            }
            if let Some(model) = object.get("reported_model") {
                let name = required(model, "reported_model")?;
                if name.len() > 256 || name.chars().any(char::is_control) {
                    return Err("自报模型名不能包含控制字符或超过 256 字节".into());
                }
                out["reported_model"] = name.into();
            }
        }
        if name == "proposal" {
            out["proposal"] = required(&args["proposal"], "proposal")?.into();
            if args["items"]
                .as_array()
                .is_none_or(|items| !items.iter().all(Value::is_object))
            {
                return Err("items 需要差异对象列表".into());
            }
            out["items"] = args["items"].clone();
        }
        if name == "question" {
            out["question"] = required(&args["question"], "question")?.into();
            out["options"] = match args.get("options") {
                Some(v) => strings(v, "options")?,
                None => vec![],
            }
            .into()
        }
        Ok(out)
    }
    fn append(&self, actor: &Assignment, kind: &str, data: Value) -> Result<Value, String> {
        let row = self.record(actor, kind, data, true, |_, _| Ok(()))?;
        Ok(json!({"id":row["id"],"recorded":true}))
    }
    pub(crate) fn record(
        &self,
        actor: &Assignment,
        kind: &str,
        mut data: Value,
        own: bool,
        validate: impl FnOnce(&rusqlite::Transaction, &mut Value) -> Result<(), String>,
    ) -> Result<Value, String> {
        if inside(&resolved(&self.database)?, &self.repo) {
            return Err("事件目录必须在工作区外".into());
        }
        let dir = self.database.parent().ok_or("无效数据库路径")?;
        fs::create_dir_all(dir).map_err(err)?;
        let mut db = Connection::open(&self.database).map_err(err)?;
        db.busy_timeout(Duration::from_secs(15)).map_err(err)?;
        let transaction = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(err)?;
        transaction
            .execute(
                "CREATE TABLE IF NOT EXISTS events(seq INTEGER PRIMARY KEY, body TEXT NOT NULL)",
                [],
            )
            .map_err(err)?;
        let id: String = transaction
            .query_row("SELECT lower(hex(randomblob(16)))", [], |r| r.get(0))
            .map_err(err)?;
        let at = Utc::now().to_rfc3339_opts(SecondsFormat::Micros, false);
        let mut row = json!({"id":id,"at":at,"workspace":self.repo,"map":self.map,"kind":kind,"agent":actor.agent,"self_report":own});
        row["source"] = if own { "self_report" } else { "manual" }.into();
        for (k, v) in [
            ("task_id", &actor.task_id),
            ("attempt_id", &actor.attempt_id),
            ("stage_id", &actor.stage_id),
            ("role_id", &actor.role_id),
            ("snapshot", &actor.snapshot),
        ] {
            if !v.is_empty() {
                row[k] = v.clone().into()
            }
        }
        if !actor.attempt_id.is_empty() {
            data["attempt"] = actor.attempt_id.clone().into()
        }
        validate(&transaction, &mut data)?;
        row["data"] = data;
        transaction
            .execute("INSERT INTO events(body) VALUES (?)", [row.to_string()])
            .map_err(err)?;
        transaction.commit().map_err(err)?;
        Ok(row)
    }
}
