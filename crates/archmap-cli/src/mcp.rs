//! Fixed-workspace, read-only MCP transport. Editing and process execution are not capabilities here.
mod anywhere;
use super::{impact, lookup, Direction, MapDocument, Ownership};
use archmap_infra::activity::{Assignment, Journal, WRITABLE};
use archmap_infra::changes;
use archmap_infra::facts::{End, Function, Index};
use archmap_infra::map_code::{self, Owners};
use archmap_infra::Workspace;
use serde_json::{json, Value};
use std::{
    io::{BufRead, Write},
    path::Path,
};
#[derive(clap::Args)]
pub struct Profile {
    #[arg(long, default_value = "external")]
    pub agent: String,
    #[arg(long)]
    pub read_only: bool,
    /// Advertise only coevon_query and coevon_check. Implies --read-only.
    #[arg(long)]
    pub compact: bool,
}

#[derive(clap::Args)]
pub struct Server {
    #[arg(long, conflicts_with = "compact")]
    pub host_events: bool,
    #[arg(long)]
    pub activity_root: Option<std::path::PathBuf>,
    #[command(flatten)]
    pub profile: Profile,
}

pub struct McpAccess<'a> {
    pub actor: Assignment,
    pub read_only: bool,
    pub compact: bool,
    pub host_events: bool,
    pub activity_root: Option<&'a Path>,
}

pub fn configuration(
    path: &Path,
    repo: &Path,
    agent: &str,
    read_only: bool,
    compact: bool,
) -> Result<Value, String> {
    let map = dunce::canonicalize(path).map_err(|e| e.to_string())?;
    archmap_infra::map_edit::check_scope(&map, Some(repo))?;
    let journal = Journal::open(&map, repo, None)?;
    let executable = dunce::canonicalize(std::env::current_exe().map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let mut args = archmap_infra::activity::stdio_args(
        &map,
        repo,
        agent,
        journal.activity_root(),
        read_only || compact,
    )?;
    if compact {
        args.push("--compact".into());
    }
    let executable = executable.to_str().ok_or("MCP 程序路径需要 UTF-8")?;
    Ok(json!({"mcpServers":{"coevon":{"command":executable,"args":args}}}))
}
fn available(read_only: bool) -> Value {
    let mut tools = list();
    if !read_only {
        for (name, desc) in WRITABLE {
            let mut properties = json!({"steps":{"type":"array","items":{"type":"string"}}});
            let mut required = vec!["steps"];
            if matches!(*name, "module_evidence" | "test_result") {
                properties = json!({"file":{"type":"string"}});
                required = vec!["file"];
                if *name == "module_evidence" {
                    for k in ["module", "format"] {
                        properties[k] = json!({"type":"string"});
                        required.push(k);
                    }
                }
            }
            if *name == "proposal" {
                properties["proposal"] = json!({"type":"string"});
                properties["items"] = json!({"type":"array","items":{"type":"object"}});
                required.extend(["proposal", "items"]);
            }
            if *name == "progress" {
                properties["message"] = json!({"type":"string"});
                properties["reported_status"] = json!({"type":"string","enum":["running","waiting","completed","failed"],"description":"外部 Agent 自报状态，仅用于展示"});
                properties["reported_model"] =
                    json!({"type":"string","description":"外部 Agent 自报的模型名"});
                required.push("message");
            }
            if *name == "question" {
                properties["question"] = json!({"type":"string"});
                properties["options"] = json!({"type":"array","items":{"type":"string"}});
                required.push("question");
            }
            tools["tools"].as_array_mut().unwrap().push(json!({"name":name,"description":desc,"inputSchema":{"type":"object","properties":properties,"required":required,"additionalProperties":false}}));
        }
    }
    tools
}
const TOOLS: [(&str, &str); 4] = [
    ("where", "查步骤、代码和决策"),
    (
        "impact",
        "地图影响；在仓库组里有系统图时，也列出别的仓库里会受影响的步骤",
    ),
    ("owners", "按文件归属查角色"),
    ("criteria", "验收标准与历史决策"),
];
/// Tools that read the code itself (through the code index), not only the map.
const CODE_TOOLS: [(&str, &str); 8] = [
    ("signals", "只读排障。按去敏后的堆栈、接口、文案或状态名查询候选链路、读写点、结构风险和 Git 共变。不会运行项目。"),
    ("locate_error", "只读定位报错文本里的项目文件、行号和引用该文件的步骤。只传必要的调用栈，去掉敏感内容"),
    ("diagnose", "只读核对请求名、字段、可判断的类型和界面翻译，定位未匹配的网页请求、重复接口和检查缺口，列出源码位置"),
    ("feature_map", "只读查看业务功能、页面、组件、接口及可能受影响的功能，包含静态证据和未匹配数量"),
    (
        "library",
        "在模块库里找：仓库组里所有仓库（没有仓库组时是这个项目）的段、步骤和接口，按名字、说明、函数名找，中文英文都行；动手写之前先查有没有现成的",
    ),
    (
        "functions",
        "一步里有哪些函数（给 step）；或者某个函数被谁调用、调用了谁，各属于哪一步（给 file 和 name，写法同地图里的代码位置）",
    ),
    (
        "changes",
            "查看未提交改动对应的步骤和函数。scope 和步骤中的文件相对地图源码目录，outsideMap 和 outOfScope 中的文件相对仓库根目录。",
    ),
    (
        "first_map",
        "从代码推出一张地图草图（几秒到十几秒），只返回内容，不写文件；没有地图或想对照重画时用",
    ),
];
fn list() -> Value {
    let mut tools:Vec<_>=TOOLS.iter().map(|(name,desc)|{
        let mut properties=json!({"ids":{"type":"array","items":{"type":"string"}}});
        if *name=="impact"{properties["direction"]=json!({"type":"string","enum":["up","down","both"]})}
        json!({"name":name,"description":desc,"inputSchema":{"type":"object","properties":properties,"required":["ids"],"additionalProperties":false}})
    }).collect();
    for (name, desc) in CODE_TOOLS {
        let properties = match name {
            "signals" => json!({
                "query": {"type":"string","description":"现象或状态名，空字符串查看全局风险"},
                "commits": {"type":"integer","minimum":1,"maximum":500,"description":"近期提交数，省略时查看最近七天"},
            }),
            "locate_error" => json!({
                "trace": {"type":"string","description":"调用栈文本，最多 256 KiB，不接受日志文件路径"},
            }),
            "functions" => json!({
                "step": {"type": "string", "description": "步骤编号，如 C3"},
                "file": {"type": "string", "description": "文件，相对地图的代码目录"},
                "name": {"type": "string", "description": "函数名，如 create_order 或 Order.pay"},
            }),
            "changes" => json!({
                "scope": {"type": "array", "items": {"type": "string"}, "description": "单子【范围】里的文件"},
            }),
            "library" => json!({
                "query": {"type": "string", "description": "名字、说明里的词，或者函数名"},
            }),
            "first_map" => json!({
                "lang": {"type":"string","enum":["en","fr","es","ru","ar","zh-CN"],"default":archmap_infra::first_map::DEFAULT_LANGUAGE},
            }),
            _ => json!({}),
        };
        let mut schema =
            json!({"type":"object","properties":properties,"additionalProperties":false});
        if name == "locate_error" {
            schema["required"] = json!(["trace"]);
        }
        if name == "signals" {
            schema["required"] = json!(["query"]);
        }
        tools.push(json!({"name":name,"description":desc,"inputSchema":schema}));
    }
    json!({"tools":tools})
}
fn first_map_language(lang: Option<&Value>) -> Result<&'static str, String> {
    let lang = lang
        .map(|value| value.as_str().ok_or("工具参数与 inputSchema 不一致"))
        .transpose()?;
    archmap_infra::first_map::map_language(lang)
}

fn invoke(
    path: &Path,
    repo: &Path,
    name: &str,
    args: &Value,
    code: &mut Option<Index>,
) -> Result<String, String> {
    let none = serde_json::Map::new();
    let args = match args {
        Value::Null => &none,
        v => v.as_object().ok_or("工具参数与 inputSchema 不一致")?,
    };
    let allowed: &[&str] = match name {
        "impact" => &["ids", "direction"],
        "functions" => &["step", "file", "name"],
        "changes" => &["scope"],
        "library" => &["query"],
        "locate_error" => &["trace"],
        "signals" => &["query", "commits"],
        "first_map" => &["lang"],
        "feature_map" | "diagnose" => &[],
        _ => &["ids"],
    };
    if args.keys().any(|k| !allowed.contains(&k.as_str())) {
        return Err("工具参数与 inputSchema 不一致".into());
    }
    let reads_code = CODE_TOOLS.iter().any(|(n, _)| *n == name);
    let mut ids = vec![];
    for v in if reads_code {
        &[][..]
    } else {
        args.get("ids")
            .and_then(Value::as_array)
            .ok_or("ids 需要文字列表")?
    } {
        let id = v
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or("ids 需要非空文字")?
            .to_owned();
        if !ids.contains(&id) {
            ids.push(id)
        }
    }
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let doc: MapDocument = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let ws = Workspace::bind(path, &doc, Some(repo))?;
    if !ws.source.starts_with(&ws.repo) {
        return Err("WORKSPACE_MISMATCH".into());
    }
    // Check both syntactic traversal and existing parent links before exposing locations.
    if name != "criteria" {
        for a in doc
            .nodes()
            .flat_map(|n| &n.code)
            .chain(doc.modules.iter().flat_map(|m| &m.code))
        {
            let file = Path::new(archmap_core::anchor_text::split_anchor(a).0);
            if file.components().any(|c| {
                !matches!(
                    c,
                    std::path::Component::Normal(_) | std::path::Component::CurDir
                )
            }) {
                return Err("代码位置越界".into());
            }
            let full = ws.source.join(file);
            if let Some(parent) = full.ancestors().find(|p| p.exists()) {
                let real = std::fs::canonicalize(parent).map_err(|e| e.to_string())?;
                if !real.starts_with(std::fs::canonicalize(&ws.source).map_err(|e| e.to_string())?)
                {
                    return Err("代码位置越界".into());
                }
            }
        }
    }
    match name {
        "criteria" => Ok(archmap_infra::python_json(&doc.criteria(&ids))),
        "owners" => Ok(archmap_infra::python_json(
            &Ownership::from_map(&doc)?.owners(&doc, &ws.repo, &ws.source, &ids),
        )),
        "where" => lookup::render(&doc, &ws.repo, &ws.source, &ids),
        "functions" | "changes"
            if doc
                .extra
                .get("overview")
                .is_some_and(|v| v["kind"] == "source_tree") =>
        {
            Err(archmap_infra::i18n::say("overview-no-index", &[]))
        }
        "functions" => functions(&doc, &ws, args, code),
        "changes" => changes_now(&doc, &ws, args, code),
        "signals" => {
            let query = args
                .get("query")
                .and_then(Value::as_str)
                .ok_or("请提供现象文本")?;
            let commits = args
                .get("commits")
                .map(|v| {
                    v.as_u64()
                        .filter(|n| (1..=500).contains(n))
                        .map(|n| n as usize)
                        .ok_or("提交数应为 1 至 500")
                })
                .transpose()?;
            let mut result =
                archmap_infra::guide::signals::inspect(&doc, &ws, query, commits, &[])?;
            result["revision"] = archmap_infra::map_edit::revision(path, &bytes)?.into();
            Ok(archmap_infra::python_json(&result))
        }
        "library" => library(path, &doc.project, args),
        "feature_map" => Ok(archmap_infra::python_json(&archmap_infra::guide::for_map(
            &doc, &ws, path, &bytes,
        )?)),
        "locate_error" => {
            let trace = args
                .get("trace")
                .and_then(Value::as_str)
                .ok_or("请提供调用栈文本")?;
            let mut result = archmap_infra::guide::locate_error(&doc, &ws, trace)?;
            result["revision"] = archmap_infra::map_edit::revision(path, &bytes)?.into();
            Ok(archmap_infra::python_json(&result))
        }
        "diagnose" => Ok(archmap_infra::python_json(&archmap_infra::guide::diagnose(
            &doc, &ws, path, &bytes,
        )?)),
        "first_map" => {
            let lang = first_map_language(args.get("lang"))?;
            let cancel = archmap_infra::cancel::flag();
            let (map, index) =
                archmap_infra::first_map::build_in(&ws, &doc.project, lang, cancel, &|_| ())?;
            *code = index;
            Ok(archmap_infra::python_json(&map))
        }
        "impact" => impact(
            path,
            &bytes,
            &doc,
            &ws,
            ids,
            match args.get("direction").and_then(Value::as_str) {
                Some("up") => Direction::Up,
                Some("both") => Direction::Both,
                None | Some("down") => Direction::Down,
                _ => return Err("无效的方向".into()),
            },
        ),
        _ => Err("Unknown or unavailable tool".into()),
    }
}

/// The code index for the workspace, read once and read again when the code changed.
fn code_index<'a>(ws: &Workspace, code: &'a mut Option<Index>) -> Result<&'a Index, String> {
    if code
        .as_ref()
        .is_some_and(|i| !i.matches_workspace(ws) || i.ensure_fresh().is_err())
    {
        *code = None;
    }
    if code.is_none() {
        // A client stopping the server (SIGTERM) stops a reading in progress too.
        let index = Index::refresh_controlled(
            &Index::installed(),
            ws,
            None,
            archmap_infra::cancel::flag(),
        )?;
        index.warm()?;
        *code = Some(index);
    }
    code.as_ref().ok_or_else(|| "代码索引不可用".into())
}

/// A file named by an agent: relative, and inside the code root.
fn relative_file(file: &str) -> Result<&str, String> {
    let file = file.trim();
    let inside = !file.is_empty()
        && Path::new(file).components().all(|c| {
            matches!(
                c,
                std::path::Component::Normal(_) | std::path::Component::CurDir
            )
        });
    if inside {
        Ok(file)
    } else {
        Err("file 需要相对地图代码目录的路径".into())
    }
}

fn function_json(f: &Function, root: &str, owners: &Owners) -> Value {
    json!({
        "name": f.name, "file": map_code::in_map(root, &f.file), "line": f.line, "endLine": f.end_line,
        "steps": owners.of(f),
    })
}

fn end_json(end: &End, root: &str, owners: &Owners) -> Value {
    match end {
        End::Known(f) => function_json(f, root, owners),
        End::Ambiguous(list) => json!({
            "ambiguous": list.iter().map(|f| function_json(f, root, owners)).collect::<Vec<_>>(),
        }),
        End::Outside(name) => json!({"name": name, "outside": true}),
    }
}

/// The module library: the repo group's maps (or, with no group, this map), searched with no model.
fn library(
    path: &Path,
    project: &str,
    args: &serde_json::Map<String, Value>,
) -> Result<String, String> {
    use archmap_infra::repo_group::{
        file::{group_files, map_of, settings_path, Group, Places},
        library::{entries, json as found, search},
    };
    let query = args
        .get("query")
        .and_then(Value::as_str)
        .filter(|q| !q.trim().is_empty())
        .ok_or("给 query：要找的词")?;
    let settings = settings_path();
    let (group_file, places_file) = group_files(&settings);
    let group = Group::read(&group_file).unwrap_or_default();
    let places = Places::read(&places_file).unwrap_or_default();
    let mut all = Vec::new();
    for repo in &group.repos {
        let Some(map) = places.0.get(&repo.name).and_then(|p| map_of(p, &settings)) else {
            continue;
        };
        if let Some(value) = std::fs::read(&map)
            .ok()
            .and_then(|t| serde_json::from_slice::<Value>(&t).ok())
        {
            all.extend(entries(&repo.name, &value));
        }
    }
    if all.is_empty() {
        let raw = std::fs::read(path).map_err(|e| e.to_string())?;
        let value: Value = serde_json::from_slice(&raw).map_err(|e| e.to_string())?;
        all = entries(project, &value);
    }
    let results: Vec<Value> = search(&all, query, 20)
        .into_iter()
        .map(|(e, _)| found(e))
        .collect();
    Ok(archmap_infra::python_json(&json!({"results": results})))
}

/// The functions of a step, or the callers and callees of one function.
fn functions(
    doc: &MapDocument,
    ws: &Workspace,
    args: &serde_json::Map<String, Value>,
    code: &mut Option<Index>,
) -> Result<String, String> {
    let text = |k: &str| args.get(k).and_then(Value::as_str).map(str::trim);
    let root = map_code::root_of(ws);
    let (step, file, name) = (text("step"), text("file"), text("name"));
    if step.is_some() == (file.is_some() || name.is_some()) || file.is_some() != name.is_some() {
        return Err("给 step，或者同时给 file 和 name".into());
    }
    if let Some(step) = step {
        let node = doc
            .nodes()
            .find(|n| n.id == step)
            .ok_or_else(|| format!("地图里没有步骤 {step}"))?;
        let index = code_index(ws, code)?;
        let owners = Owners::of_map(doc, &root, index)?;
        let mut out = vec![];
        for anchor in &node.code {
            let (file, name) = archmap_core::anchor_text::split_anchor(anchor);
            let in_repo = map_code::in_repo(&root, file);
            let found = if name.trim().is_empty() {
                index.functions_in(&in_repo)?
            } else {
                index.find(&in_repo, name.trim())?
            };
            out.push(json!({
                "code": anchor,
                "wholeFile": name.trim().is_empty(),
                "functions": found.iter().map(|f| function_json(f, &root, &owners)).collect::<Vec<_>>(),
            }));
        }
        return Ok(archmap_infra::python_json(
            &json!({"step": node.id, "title": node.title, "code": out}),
        ));
    }
    let (file, name) = (
        relative_file(file.unwrap_or_default())?,
        name.unwrap_or_default(),
    );
    let index = code_index(ws, code)?;
    let owners = Owners::of_map(doc, &root, index)?;
    let found = index.find(&map_code::in_repo(&root, file), name)?;
    if found.is_empty() {
        return Err(format!("{file} 里没有找到 {name}"));
    }
    let mut out = vec![];
    for f in &found {
        let (callers, callees) = if f.linked {
            index.calls_of(&f.key)?
        } else {
            (vec![], vec![])
        };
        out.push(json!({
            "function": function_json(f, &root, &owners),
            "callsKnown": f.linked,
            "callers": callers.iter().map(|e| end_json(e, &root, &owners)).collect::<Vec<_>>(),
            "callees": callees.iter().map(|e| end_json(e, &root, &owners)).collect::<Vec<_>>(),
        }));
    }
    Ok(archmap_infra::python_json(&Value::Array(out)))
}

/// What is not yet committed, by the steps it falls in; with a scope, which of it is outside the order.
fn changes_now(
    doc: &MapDocument,
    ws: &Workspace,
    args: &serde_json::Map<String, Value>,
    code: &mut Option<Index>,
) -> Result<String, String> {
    let root = map_code::root_of(ws);
    let scope: Option<std::collections::BTreeSet<String>> = match args.get("scope") {
        None => None,
        Some(Value::Array(list)) => Some(
            list.iter()
                .map(|v| {
                    let text = v.as_str().ok_or("scope 需要文字列表")?;
                    let file = archmap_core::anchor_text::split_anchor(text).0;
                    Ok(map_code::in_repo(&root, relative_file(file)?))
                })
                .collect::<Result<_, String>>()?,
        ),
        Some(_) => return Err("scope 需要文字列表".into()),
    };
    let ranges = changes::try_uncommitted(&ws.repo)?;
    let index = code_index(ws, code)?;
    let found = changes::by_step(doc, &root, index, &ranges)?;
    let inside = |file: &str| scope.as_ref().map(|s| s.contains(file));
    let steps: serde_json::Map<String, Value> = found
        .steps
        .iter()
        .map(|(id, list)| {
            let touched = list
                .iter()
                .map(|t| {
                    json!({
                        "function": t.name, "file": map_code::in_map(&root, &t.file),
                        "line": t.line, "endLine": t.end_line, "inScope": inside(&t.file),
                    })
                })
                .collect();
            (id.clone(), Value::Array(touched))
        })
        .collect();
    let mut files: Vec<&String> = ranges.keys().collect();
    files.sort();
    let out_of_scope: Option<Vec<String>> = scope.as_ref().map(|s| {
        files
            .iter()
            .filter(|f| !s.contains(f.as_str()))
            .map(|f| f.to_string())
            .collect()
    });
    Ok(archmap_infra::python_json(&json!({
        "changedFiles": files.len(),
        "steps": steps,
        "outsideMap": found.outside.iter().map(|f| json!({"file": f, "inScope": inside(f)})).collect::<Vec<_>>(),
        "outOfScope": out_of_scope,
    })))
}

/// Where a session's map comes from: one named map (`--map`), or whatever the agent's project has (see `anywhere`).
trait Maps {
    /// What `tools/list` answers.
    fn tools(&mut self, access: &McpAccess) -> Value;
    /// The answer to a listed tool, and words to add after it once.
    fn call(
        &mut self,
        name: &str,
        args: &Value,
        access: &McpAccess,
        code: &mut Option<Index>,
    ) -> (Result<String, String>, Option<String>);
}

/// The map named on the command line, served as it always was.
struct Named<'a> {
    path: &'a Path,
    repo: &'a Path,
}

impl Maps for Named<'_> {
    fn tools(&mut self, access: &McpAccess) -> Value {
        if access.compact {
            super::quick::tools()
        } else {
            available(access.read_only)
        }
    }

    fn call(
        &mut self,
        name: &str,
        args: &Value,
        access: &McpAccess,
        code: &mut Option<Index>,
    ) -> (Result<String, String>, Option<String>) {
        if access.compact {
            return (
                super::quick::invoke(self.path, self.repo, access.activity_root, name, args),
                None,
            );
        }
        let writable = !access.read_only && WRITABLE.iter().any(|(n, _)| *n == name);
        let answer = if writable {
            Journal::open(self.path, self.repo, access.activity_root)
                .and_then(|j| j.tool(&access.actor, name, args, access.host_events))
                .map(|v| archmap_infra::python_json(&v))
        } else {
            invoke(self.path, self.repo, name, args, code)
        };
        (answer, None)
    }
}

pub fn serve_with(
    path: &Path,
    repo: &Path,
    access: &McpAccess,
    stream: impl BufRead,
    out: impl Write,
) -> Result<(), String> {
    serve(&mut Named { path, repo }, access, stream, out)
}

/// `coevon mcp` without `--map`, in whatever project the agent started it (see `anywhere`). `repo` is `--repo`.
pub fn serve_anywhere(
    repo: Option<&Path>,
    access: &McpAccess,
    stream: impl BufRead,
    out: impl Write,
) -> Result<(), String> {
    serve(&mut anywhere::Anywhere::new(repo), access, stream, out)
}

/// One request per line, one answer per line, in order: a tool call that draws a map makes the calls after it wait for
/// that one map.
fn serve(
    maps: &mut dyn Maps,
    access: &McpAccess,
    stream: impl BufRead,
    mut out: impl Write,
) -> Result<(), String> {
    let mut ready = false;
    let mut code: Option<Index> = None;
    for line in stream.lines() {
        let line = line.map_err(|e| e.to_string())?;
        let req = serde_json::from_str::<Value>(&line);
        let mut id = Value::Null;
        let reply = match req {
            Err(_) => Err((-32700, "Parse error")),
            Ok(msg) => {
                id = msg["id"].clone();
                if msg["jsonrpc"] != "2.0" || !msg["method"].is_string() {
                    Err((-32600, "Invalid Request"))
                } else if msg.get("id").is_none() {
                    continue;
                } else {
                    match msg["method"].as_str().unwrap() {
                        "initialize" => {
                            ready = true;
                            let ver = msg["params"]["protocolVersion"]
                                .as_str()
                                .filter(|v| {
                                    ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"]
                                        .contains(v)
                                })
                                .unwrap_or("2025-11-25");
                            Ok(
                                json!({"protocolVersion":ver,"capabilities":{"tools":{}},"serverInfo":{"name":"coevon","version":"1"}}),
                            )
                        }
                        "ping" => Ok(json!({})),
                        _ if !ready => Err((-32602, "Initialize first")),
                        "tools/list" => Ok(maps.tools(access)),
                        "tools/call" => {
                            let name = msg["params"]["name"].as_str().unwrap_or("");
                            let writable =
                                !access.read_only && WRITABLE.iter().any(|(n, _)| *n == name);
                            let allowed = if access.compact {
                                matches!(name, "coevon_query" | "coevon_check")
                            } else {
                                writable || TOOLS.iter().chain(&CODE_TOOLS).any(|(n, _)| *n == name)
                            };
                            if !allowed {
                                Err((-32602, "Unknown or unavailable tool"))
                            } else {
                                let (answer, note) =
                                    maps.call(name, &msg["params"]["arguments"], access, &mut code);
                                let mut reply = match answer {
                                    Ok(s) => json!({"content":[{"type":"text","text":s}]}),
                                    Err(s) => {
                                        json!({"isError":true,"content":[{"type":"text","text":s}]})
                                    }
                                };
                                if let (Some(note), Some(content)) =
                                    (note, reply["content"].as_array_mut())
                                {
                                    content.push(json!({"type":"text","text":note}));
                                }
                                Ok(reply)
                            }
                        }
                        _ => Err((-32601, "Method not found")),
                    }
                }
            }
        };
        let row = match reply {
            Ok(v) => json!({"jsonrpc":"2.0","id":id,"result":v}),
            Err((code, message)) => {
                json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
            }
        };
        writeln!(out, "{row}")
            .and_then(|_| out.flush())
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
