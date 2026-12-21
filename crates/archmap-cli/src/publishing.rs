use archmap_core::{graph::BusinessGraph, team::Ownership, Direction, MapDocument};
use archmap_infra::{activity::Journal, anchors, evidence, git, map_edit, Workspace};
use serde_json::{json, Map, Value};
#[cfg(windows)]
use std::process::Command;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
mod markdown;
fn text(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}
fn tool() -> Result<PathBuf, String> {
    dunce::canonicalize(std::env::current_exe().map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())
}
fn location(path: &Path) -> Result<PathBuf, String> {
    let absolute = std::path::absolute(path).map_err(|e| e.to_string())?;
    if absolute.exists() {
        return dunce::canonicalize(absolute).map_err(|e| e.to_string());
    }
    let name = absolute.file_name().ok_or("需要文件名")?;
    Ok(location(absolute.parent().ok_or("无法定位父目录")?)?.join(name))
}
pub(super) fn scoped_write(path: &Path, create: bool, data: &[u8]) -> Result<(), String> {
    let full = within_task(path)?;
    let parent = full.parent().ok_or("输出路径缺少目录")?;
    if fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err("输出路径指向链接".into());
    }
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let mut f = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
    f.write_all(data)
        .and_then(|_| f.as_file().sync_all())
        .map_err(|e| e.to_string())?;
    if create {
        f.persist_noclobber(full)
    } else {
        f.persist(full)
    }
    .map_err(|e| e.error.to_string())?;
    Ok(())
}
/// Where `path` is, when an agent's task may write there: inside the task's repository (`ARCHMAP_TASK_REPO`), or the
/// task's own map and its pages. Anywhere, outside a task.
pub(super) fn within_task(path: &Path) -> Result<PathBuf, String> {
    let full = location(path)?;
    if let Some(raw) = std::env::var_os("ARCHMAP_TASK_REPO") {
        let root = location(Path::new(&raw))?;
        let is_task_artifact = std::env::var_os("ARCHMAP_TASK_MAP")
            .map(PathBuf::from)
            .map(|m| location(&m))
            .transpose()?
            .is_some_and(|m| {
                [m.clone(), m.with_extension("md"), m.with_extension("html")].contains(&full)
            });
        if !full.starts_with(root) && !is_task_artifact {
            return Err("WORKSPACE_MISMATCH: 输出目录越出当前任务".into());
        }
    }
    Ok(full)
}
pub fn init(
    path: Option<&Path>,
    project: Option<String>,
    root: Option<String>,
    override_repo: Option<&Path>,
) -> Result<(), String> {
    if override_repo.is_some() {
        return Err("init 请用 --map 选择写入位置".into());
    }
    let mut p = location(path.unwrap_or(Path::new("docs/arch-map.json")))?;
    if p.is_dir() {
        p = p.join("docs/arch-map.json")
    }
    if p.exists() {
        return Err(format!("{} 已经存在，不覆盖", p.display()));
    }
    let name = project.filter(|p| !p.is_empty()).unwrap_or_else(|| {
        p.parent()
            .and_then(Path::parent)
            .and_then(Path::file_name)
            .unwrap_or_default()
            .to_string_lossy()
            .into()
    });
    let v = json!({"schema":2,"project":name,"summary":"","root":root.unwrap_or_else(||".".into()),"version":"","rules":"动手前先读项目的 AGENTS.md / CLAUDE.md","systems":[],"lanes":[{"id":"main","label":"主流程","note":""},{"id":"side","label":"旁路与底座","note":""}],"stages":[],"modules":[],"links":[],"loops":[],"exits":[],"settings_source":[],"retired":{},"history":[]});
    let mut data = serde_json::to_vec_pretty(&v).map_err(|e| e.to_string())?;
    data.push(b'\n');
    scoped_write(&p, true, &data)?;
    println!(
        "已建立 {}。先 scan 和 import，再按 SKILL.md 读代码、填 stages，然后 build。",
        p.display()
    );
    Ok(())
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Format {
    Export,
    Markdown,
    Html,
}

fn with_project<T>(
    path: &Path,
    doc: &MapDocument,
    bytes: &[u8],
    requested: Option<&Path>,
    format: Format,
    render: impl FnOnce(Value) -> Result<T, String>,
) -> Result<T, String> {
    let ws = Workspace::bind(path, doc, requested)?;
    let raw: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let bound = Bound {
        ws: &ws,
        bytes,
        code: anchors::Code::Read,
        checked: false,
        rebind_root: requested.is_some(),
    };
    project_page(path, doc, raw, &bound, format, render)
}

/// A map bound to its code, for `project_page`.
pub struct Bound<'a> {
    pub ws: &'a Workspace,
    /// The map file as it is on disk.
    pub bytes: &'a [u8],
    /// The code the anchors are checked against: read now, read already (an index of `ws`), or not read.
    pub code: anchors::Code<'a>,
    /// The map was drawn and checked against the code just now, so it is not checked again.
    pub checked: bool,
    /// The map's code root is said relative to `ws`, which was asked for instead of the map's own place.
    pub rebind_root: bool,
}

fn project_page<T>(
    path: &Path,
    doc: &MapDocument,
    mut raw: Value,
    bound: &Bound,
    format: Format,
    render: impl FnOnce(Value) -> Result<T, String>,
) -> Result<T, String> {
    let ws = bound.ws;
    let ids = doc
        .nodes()
        .map(|n| &n.id)
        .chain(doc.modules.iter().map(|m| &m.id))
        .cloned()
        .collect::<Vec<_>>();
    let owners = Ownership::from_map(doc)?.owners(doc, &ws.repo, &ws.source, &ids);
    let mut team = archmap_core::team::profile(doc, Some(&ws.repo))?;
    team["owners"] = owners;
    anchors::with_diagnostics_using(doc, ws, bound.code, |rows| {
        let (links, warning) = match archmap_infra::module_links::resolve(doc, ws, &rows) {
            Ok(v) => (v, None),
            Err(e) => (json!({}), Some(format!("连接接口模块时出错：{e}"))),
        };
        let mut resolved = Map::new();
        let mut problems = if bound.checked {
            vec![]
        } else {
            match archmap_infra::check::run_with_diagnostics(doc, ws, &rows) {
                Ok((true, _)) => vec![],
                Ok((false, s)) => s.lines().skip(1).map(|s| s.trim().to_string()).collect(),
                Err(e) => {
                    resolved.insert("check_incomplete".into(), true.into());
                    vec![e]
                }
            }
        };
        problems.extend(warning);
        if format == Format::Export {
            resolved.insert("anchors".into(), Value::Array(rows));
        }
        let edges = if format == Format::Markdown {
            Vec::new()
        } else {
            archmap_infra::module_links::edges(doc, &links)
        };
        resolved.insert("links".into(), links);
        if format != Format::Markdown {
            let mut serialized = Vec::with_capacity(edges.len());
            for e in &edges {
                let mut v = Value::Object(e.metadata.clone());
                v["source"] = e.source.clone().into();
                v["target"] = e.target.clone().into();
                v["kind"] = e.kind.clone().into();
                if e.kind != "seq" {
                    v["label"] = e.label.clone().into()
                }
                if e.trace_only {
                    v["trace_only"] = true.into()
                }
                serialized.push(v);
            }
            resolved.insert("edges".into(), Value::Array(serialized));
        }
        resolved.insert("problems".into(), json!(problems));
        if format == Format::Export {
            let graph = BusinessGraph::new(&edges);
            let mut traces = Map::new();
            for id in &ids {
                let reach = |dir| {
                    Value::Object(
                        graph
                            .trace(id, dir)
                            .into_iter()
                            .map(|(n, d)| (n, d.into()))
                            .collect(),
                    )
                };
                traces.insert(
                    id.clone(),
                    json!({"down":reach(Direction::Down),"up":reach(Direction::Up)}),
                );
            }
            resolved.insert("traces".into(), Value::Object(traces));
            raw["revision"] = map_edit::revision(path, bound.bytes)?.into();
            raw["activity"] = evidence::view(&Journal::open(path, &ws.repo, None)?, ws, doc)?;
        } else if format == Format::Html {
            // Keep the embedded JSON's historical field order when private fields are removed.
            raw["revision"] = Value::Null;
            raw["activity"] = Value::Null;
        }
        if format != Format::Markdown {
            for role in team["roles"].as_array_mut().into_iter().flatten() {
                let original = role["label"].clone();
                archmap_infra::i18n::role_shown(role);
                if format == Format::Export && role["label"] != original {
                    role["source_label"] = original;
                }
            }
        }
        resolved.insert("team".into(), team);
        if raw["project"].as_str().unwrap_or_default().is_empty() {
            raw["project"] = ws
                .repo
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
                .into()
        }
        raw["repo"] = ws.repo.to_string_lossy().into_owned().into();
        raw["map"] = location(path)?.to_string_lossy().into_owned().into();
        raw["tool"] = tool()?.to_string_lossy().into_owned().into();
        if bound.rebind_root {
            let rel = ws
                .source
                .strip_prefix(&ws.repo)
                .map_err(|_| "WORKSPACE_MISMATCH")?;
            raw["root"] = if rel.as_os_str().is_empty() {
                ".".into()
            } else {
                rel.to_string_lossy().into_owned().into()
            };
        }
        if raw["root"].is_null() {
            raw["root"] = ".".into()
        }
        raw["resolved"] = Value::Object(resolved);
        render(raw)
    })
}
pub fn export(
    path: &Path,
    doc: &MapDocument,
    bytes: &[u8],
    repo: Option<&Path>,
    out: Option<&Path>,
) -> Result<(), String> {
    let data = with_project(path, doc, bytes, repo, Format::Export, |raw| {
        Ok(archmap_infra::python_json(&raw))
    })?;
    if let Some(out) = out {
        if location(path)? == location(out)? {
            return Err("导出目标与地图文件相同".into());
        }
        scoped_write(out, false, data.as_bytes())?;
    } else {
        print!("{data}")
    }
    Ok(())
}
fn check_page(raw: &Value) -> Result<(), String> {
    if let Some(issues) = raw["resolved"]["problems"]
        .as_array()
        .filter(|a| !a.is_empty())
    {
        if raw["resolved"]["check_incomplete"] == true {
            return Err(issues.iter().map(text).collect::<Vec<_>>().join("\n"));
        }
        return Err(format!(
            "地图和代码对不上：\n  {}",
            issues.iter().map(text).collect::<Vec<_>>().join("\n  ")
        ));
    }
    Ok(())
}

/// The shareable page for the map at `path` (`raw` is its JSON, `doc` the same read as a map), bound to its code, without
/// the publisher's paths, in `lang`. `strict` refuses a map the code no longer matches. Otherwise the page is made anyway
/// (a draft) and `extend` finds the problems under `"problems"`, to say them; they are not written into the page.
/// `extend` adds what the caller has (subdirectory maps, functions to go down to, where to start) before the page is
/// rendered.
// `build` shares `finish_page` within its own pass (it also writes the Markdown); the one-shot map command renders
// through this, with the code it has already read.
pub fn html_page(
    path: &Path,
    doc: &MapDocument,
    raw: Value,
    bound: &Bound,
    strict: bool,
    lang: &str,
    extend: impl FnOnce(&mut Value) -> Result<(), String>,
) -> Result<String, String> {
    project_page(path, doc, raw, bound, Format::Html, |raw| {
        finish_page(raw, &doc.project, strict, lang, extend)
    })
}

fn finish_page(
    raw: Value,
    project: &str,
    strict: bool,
    lang: &str,
    extend: impl FnOnce(&mut Value) -> Result<(), String>,
) -> Result<String, String> {
    let problems = raw["resolved"]["problems"].clone();
    if strict {
        check_page(&raw)?;
    }
    let mut page = public_page(raw);
    let told = !strict && problems.as_array().is_some_and(|p| !p.is_empty());
    if told {
        page["problems"] = problems;
    }
    extend(&mut page)?;
    if told {
        if let Some(fields) = page.as_object_mut() {
            fields.remove("problems");
        }
    }
    super::offline_viewer::render(project, &page, lang)
}

/// The functions and calls a page can go down to, from a fresh read of the map's code. A first map's index already
/// holds them; `build --html --drill` reads the code again.
fn drill_data(path: &Path, doc: &MapDocument, repo: Option<&Path>) -> Result<Value, String> {
    use archmap_infra::{
        facts::Index,
        map_code::root_of,
        offline_drill::{offline_drill, DrillBudget},
    };
    let ws = Workspace::bind(path, doc, repo)?;
    let index = Index::refresh(&Index::installed(), &ws)?;
    index.warm()?;
    offline_drill(
        doc,
        &root_of(&ws),
        &index.definitions()?,
        &index.call_pairs()?,
        &index,
        &DrillBudget::default(),
    )
}

fn public_page(mut raw: Value) -> Value {
    let mut resolved = raw["resolved"].take();
    raw["module_links"] = resolved["links"].take();
    raw["edges"] = resolved["edges"].take();
    raw["built_at"] = chrono::Local::now()
        .format("%Y-%m-%d %H:%M")
        .to_string()
        .into();
    // The portable viewer uses relative code paths and the recipient's CLI.
    // Never embed the publisher's checkout, executable or unvalidated submaps.
    for key in [
        "activity", "resolved", "revision", "plan", "map", "repo", "tool", "submaps",
    ] {
        raw.as_object_mut().unwrap().remove(key);
    }
    raw
}

/// What `build` makes besides the Markdown.
#[derive(Default)]
pub struct PageOptions<'a> {
    /// Write the shareable web page too.
    pub html: bool,
    /// Maps of subdirectories of the same repository, for an overview page.
    pub submaps: &'a [PathBuf],
    /// Read the code and put its functions and calls in the page, so it goes below the steps.
    pub drill: bool,
    /// The steps and interfaces the page opens on, joined by `--` as in the page's address.
    pub start: Option<&'a str>,
}

pub fn build(
    path: &Path,
    doc: &MapDocument,
    bytes: &[u8],
    repo: Option<&Path>,
    options: &PageOptions,
) -> Result<(), String> {
    let PageOptions {
        html,
        submaps,
        drill,
        start,
    } = *options;
    let format = if html { Format::Html } else { Format::Markdown };
    let (md, raw, count) = with_project(path, doc, bytes, repo, format, |raw| {
        check_page(&raw)?;
        let md = markdown::render(doc, &raw)?;
        let count = raw["resolved"]["links"]
            .as_object()
            .into_iter()
            .flat_map(|m| m.values())
            .filter_map(Value::as_object)
            .map(Map::len)
            .sum::<usize>();
        Ok((md, html.then_some(raw), count))
    })?;
    // The functions are read only once the map is known to match its code: a map that no longer does is refused above
    // without a second read of the code.
    let mut functions = None;
    if raw.is_some() && drill {
        match drill_data(path, doc, repo) {
            Ok(data) => functions = Some(data),
            Err(problem) => {
                let say = archmap_infra::i18n::say;
                let problem = archmap_infra::facts::plain_failure(&problem)
                    .unwrap_or_else(|| say("code-facts-code-couldn-t-be", &[]));
                eprintln!(
                    "{}",
                    say("build-drill-unavailable", &[("problem", &problem)])
                )
            }
        }
    }
    let drawn = functions
        .as_ref()
        .and_then(|d| d["n"].as_array())
        .map(Vec::len);
    let lang = archmap_infra::i18n::current();
    let html_data = raw
        .map(|raw| {
            finish_page(raw, &doc.project, true, lang, |raw| {
                add_submaps(path, doc, repo, submaps, raw)?;
                if let Some(functions) = functions {
                    raw["drill"] = functions;
                }
                if let Some(ids) = start {
                    // Openers that drop a file address's fragment still open on the selection.
                    raw["start"] = ids.into();
                }
                Ok(())
            })
        })
        .transpose()?;
    let md_path = path.with_extension("md");
    let html_path = path.with_extension("html");
    if [md_path.as_path(), html_path.as_path()].contains(&path) {
        return Err("地图路径与输出文件冲突".into());
    }
    if fs::read(path).map_err(|e| e.to_string())? != bytes {
        return Err("地图在生成期间变更，请重试".into());
    }
    scoped_write(&md_path, false, md.as_bytes())?;
    if let Some(page) = html_data {
        scoped_write(&html_path, false, page.as_bytes())?;
    }
    println!(
        "核对通过：{} 段 {} 步，{} 个接口模块，{} 条步骤与模块的连接，代码位置都在。",
        doc.stages.len(),
        doc.nodes().count(),
        doc.modules.len(),
        count
    );
    println!("已写入 {}", md_path.display());
    if html {
        println!("已写入 {}（网页版，可分享）", html_path.display())
    }
    if let Some(count) = drawn {
        println!(
            "{}",
            archmap_infra::i18n::say("build-drill-included", &[("count", &count)])
        );
    }
    Ok(())
}

/// Subdirectory maps of the same repository, each checked and made shareable, under the overview's folders.
fn add_submaps(
    path: &Path,
    doc: &MapDocument,
    repo: Option<&Path>,
    submaps: &[PathBuf],
    raw: &mut Value,
) -> Result<(), String> {
    if submaps.is_empty() {
        return Ok(());
    }
    let parent = Workspace::bind(path, doc, repo)?;
    let mut pages = Map::new();
    for file in submaps {
        let bytes = fs::read(file).map_err(|e| e.to_string())?;
        let child: MapDocument = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        let ws = Workspace::bind(file, &child, repo)?;
        let rel = ws
            .source
            .strip_prefix(&parent.source)
            .map_err(|_| "WORKSPACE_MISMATCH")?
            .to_string_lossy()
            .replace('\\', "/");
        if ws.repo != parent.repo
            || rel.is_empty()
            || !raw["overview"]["tree"][&rel].is_array()
            || pages.contains_key(&rel)
        {
            return Err(format!(
                "子图必须对应总览中未重复的目录。{}",
                file.display()
            ));
        }
        let page = with_project(file, &child, &bytes, repo, Format::Html, |page| {
            check_page(&page)?;
            Ok(public_page(page))
        })?;
        pages.insert(rel, page);
    }
    raw["submaps"] = Value::Object(pages);
    Ok(())
}
/// The steps and interfaces a `--select` names, read as the window reads it: ids separated by commas or spaces, a range
/// of steps (`C6-C9`, `C6--C9`, `C6..C9`, `C6~C9`, `C6–C9`) or a stage's id for all of its steps. What the map doesn't
/// have is left out.
fn selection(doc: &MapDocument, spec: &str) -> Vec<String> {
    let steps: Vec<&str> = doc.nodes().map(|n| n.id.as_str()).collect();
    let has = |id: &str| steps.contains(&id) || doc.modules.iter().any(|m| m.id == id);
    let place = |id: &str| steps.iter().position(|s| *s == id);
    let mut ids: Vec<String> = Vec::new();
    for token in spec
        .split([',', ' ', '，', '、'])
        .map(str::trim)
        .filter(|t| !t.is_empty())
    {
        let joined = token.replace(['–', '~'], "--").replace("..", "--");
        let mut parts: Vec<&str> = joined.split("--").collect();
        // A single hyphen separates a range only when the whole is not itself an id (an interface may be `rx-dma`).
        if parts.len() != 2 && token.matches('-').count() == 1 && !has(token) {
            parts = token.split('-').collect();
        }
        let range = match parts[..] {
            [first, last] => place(first).zip(place(last)),
            _ => None,
        };
        if let Some((a, b)) = range {
            ids.extend(steps[a.min(b)..=a.max(b)].iter().map(|s| s.to_string()));
        } else if has(token) {
            ids.push(token.to_owned());
        } else if let Some(stage) = doc.stages.iter().find(|s| s.id == token) {
            ids.extend(stage.nodes.iter().map(|n| n.id.clone()));
        }
    }
    let mut seen = std::collections::HashSet::new();
    ids.retain(|id| seen.insert(id.clone()));
    ids
}

/// Writes the map's web page for `open` and gives its `file://` address. A page made with the functions keeps them when
/// it is opened again (read afresh, so they match the code). The selection is expanded into the page's own form, so the
/// address and the page data name the same places.
fn web_page(
    path: &Path,
    doc: &MapDocument,
    bytes: &[u8],
    repo: Option<&Path>,
    select: Option<&str>,
    drill: bool,
) -> Result<(PathBuf, url::Url), String> {
    let page = path.with_extension("html");
    let drill = drill
        || fs::read_to_string(&page)
            .is_ok_and(|html| super::offline_viewer::carries_functions(&html));
    let start = select
        .map(|spec| selection(doc, spec).join("--"))
        .filter(|ids| !ids.is_empty());
    let options = PageOptions {
        html: true,
        drill,
        start: start.as_deref(),
        ..PageOptions::default()
    };
    build(path, doc, bytes, repo, &options)?;
    let page = location(&page)?;
    let mut uri = url::Url::from_file_path(&page).map_err(|_| "无法构造本地地图地址")?;
    uri.set_fragment(start.as_deref());
    Ok((page, uri))
}
#[cfg(windows)]
pub fn open(
    path: &Path,
    doc: &MapDocument,
    bytes: &[u8],
    repo: Option<&Path>,
    select: Option<&str>,
    web: bool,
    drill: bool,
) -> Result<(), String> {
    let mut command = if web {
        let (_, uri) = web_page(path, doc, bytes, repo, select, drill)?;
        // Pass the URI, including the selected business ID, as a single argument.
        let mut c = Command::new("rundll32");
        c.arg("url.dll,FileProtocolHandler").arg(uri.as_str());
        c
    } else {
        let desktop =
            tool()?.with_file_name(format!("coevon-desktop{}", std::env::consts::EXE_SUFFIX));
        let mut c = Command::new(desktop);
        c.arg("--map").arg(location(path)?);
        if let Some(r) = repo {
            c.arg("--repo").arg(location(r)?);
        }
        if let Some(id) = select {
            c.arg("--select").arg(id);
        }
        c
    };
    command.spawn().map_err(|e| format!("无法打开地图：{e}"))?;
    Ok(())
}
/// On macOS and Linux there is no desktop window: the map opens as its web page, with or without `--web`. A page no
/// browser could open (an SSH session, a container) is still written; where it is is said, and that is not an error.
#[cfg(not(windows))]
pub fn open(
    path: &Path,
    doc: &MapDocument,
    bytes: &[u8],
    repo: Option<&Path>,
    select: Option<&str>,
    _web: bool,
    drill: bool,
) -> Result<(), String> {
    let (page, uri) = web_page(path, doc, bytes, repo, select, drill)?;
    if !super::browser::open_in_browser(uri.as_str())? {
        let page = page.display();
        println!(
            "{}",
            archmap_infra::i18n::say("open-no-browser", &[("path", &page)])
        );
    }
    Ok(())
}
pub fn touched(
    path: &Path,
    doc: &MapDocument,
    repo: Option<&Path>,
    since: Option<&str>,
    only: bool,
) -> Result<(), String> {
    let ws = Workspace::bind(path, doc, repo)?;
    let v = archmap_infra::change_diff::difference(path, &ws, doc, since)?;
    let ids = v["touched"]
        .as_array()
        .ok_or("缺少受影响步骤")?
        .iter()
        .map(text)
        .collect::<Vec<_>>();
    if only {
        println!("{}", ids.join(","));
        return Ok(());
    }
    let files = v["files"].as_array().ok_or("缺少变更文件")?;
    if files.is_empty() {
        println!("没有改动。");
        return Ok(());
    }
    println!(
        "对比 {}，改了 {} 个文件。",
        since.unwrap_or("HEAD"),
        files.len()
    );
    if ids.is_empty() {
        println!("没有动到地图上的步骤或模块。");
    } else {
        println!("动到的步骤和接口模块：");
    }
    for id in ids {
        let title = doc
            .nodes()
            .find(|n| n.id == id)
            .map(|n| n.title.clone())
            .or_else(|| {
                doc.modules
                    .iter()
                    .find(|m| m.id == id)
                    .map(|m| format!("接口模块 {}", m.name))
            })
            .unwrap_or_default();
        let names = v["touched_names"][id]
            .as_array()
            .into_iter()
            .flatten()
            .map(text)
            .collect::<Vec<_>>();
        println!("  {id} {title}：{}", names.join("、"));
    }
    if let Some(new) = v["unmapped_functions"].as_array().filter(|a| !a.is_empty()) {
        println!("改动里没在地图上的函数（如果它属于流程的一步，补进地图）：");
        for name in new.iter().take(40) {
            println!("  {}", text(name));
        }
        if new.len() > 40 {
            println!("  ……还有 {} 个", new.len() - 40);
        }
    }
    Ok(())
}
#[allow(clippy::too_many_arguments)]
pub fn record(
    path: &Path,
    doc: &MapDocument,
    bytes: &[u8],
    repo: Option<&Path>,
    raw_ids: &str,
    note: &str,
    rev: Option<String>,
    by: Option<String>,
) -> Result<(), String> {
    let ws = Workspace::bind(path, doc, repo)?;
    let expected = map_edit::revision(path, bytes)?;
    let mut ids = vec![];
    for token in raw_ids
        .split(|c: char| c.is_whitespace() || matches!(c, ',' | '，' | '、'))
        .filter(|t| !t.is_empty())
    {
        let found = doc.expand(token);
        if !found.is_empty() {
            ids.extend(found)
        } else if doc.modules.iter().any(|m| m.id == token)
            || doc
                .extra
                .get("retired")
                .is_some_and(|r| r.get(token).is_some())
        {
            ids.push(token)
        } else {
            return Err(format!("{token} 不在地图上"));
        }
    }
    let (ok, report) = super::check::run(doc, &ws.repo, &ws.source)?;
    if !ok {
        return Err(report);
    }
    let mut entry = json!({"at":chrono::Local::now().format("%Y-%m-%d %H:%M").to_string(),"ids":ids,"note":note.trim()});
    if let Some(r) = rev
        .or_else(|| git::text(&ws.repo, &["rev-parse", "--short", "HEAD"]).ok())
        .filter(|r| !r.is_empty())
    {
        entry["rev"] = r.into();
    }
    if let Some(author) = by.filter(|s| !s.is_empty()) {
        entry["by"] = author.into();
    }
    map_edit::mutate(
        path,
        repo,
        Some(&expected),
        |v| {
            if v["history"].is_null() {
                v["history"] = json!([])
            }
            let log = v["history"].as_array_mut().ok_or("history 需要数组")?;
            log.push(entry);
            let mut drop = log
                .iter()
                .filter(|r| r["kind"] != "decision")
                .count()
                .saturating_sub(60);
            log.retain(|r| {
                if drop > 0 && r["kind"] != "decision" {
                    drop -= 1;
                    false
                } else {
                    true
                }
            });
            Ok(())
        },
        |_| Ok(()),
    )?;
    println!("已记下：{}", ids.join("、"));
    let new = fs::read(path).map_err(|e| e.to_string())?;
    let doc = serde_json::from_slice(&new).map_err(|e| e.to_string())?;
    build(path, &doc, &new, repo, &PageOptions::default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use archmap_infra::{
        facts::{End, Function},
        map_code::Graph,
        offline_drill::{offline_drill, DrillBudget},
    };

    /// The code as the index would name it: one file's definitions, no calls.
    struct Code(Vec<Function>);
    impl Graph for Code {
        fn find(&self, file: &str, name: &str) -> Result<Vec<Function>, String> {
            Ok(self
                .0
                .iter()
                .filter(|f| f.file == file && f.name.rsplit('.').next() == Some(name))
                .cloned()
                .collect())
        }
        fn functions_in(&self, file: &str) -> Result<Vec<Function>, String> {
            Ok(self.0.iter().filter(|f| f.file == file).cloned().collect())
        }
        fn calls_of(&self, _: &str) -> Result<(Vec<End>, Vec<End>), String> {
            Ok((Vec::new(), Vec::new()))
        }
        fn callers_count(&self, _: &str) -> Result<usize, String> {
            Ok(0)
        }
    }

    fn private_page() -> Value {
        json!({
            "project": "Demo", "root": "src",
            "repo": "D:/private/checkout", "tool": "D:/private/coevon.exe",
            "map": "D:/private/map.json", "submaps": {"src": {"repo": "D:/private"}},
            "resolved": {"links": {}, "edges": [], "problems": []}
        })
    }

    #[test]
    fn an_offline_page_keeps_the_relative_scope_without_publisher_paths() {
        let shared = public_page(private_page());
        assert_eq!(shared["root"], "src");
        assert!(!shared.to_string().contains("D:/private"));
        assert!(shared.get("submaps").is_none());

        // The functions a page goes down to name their files relative to the map's code root, as the map does.
        let run = Function {
            key: "demo.server.Server.run".into(),
            name: "Server.run".into(),
            file: "src/server.py".into(),
            kind: "method".into(),
            line: 3,
            end_line: 9,
            linked: true,
        };
        let doc: MapDocument = serde_json::from_value(json!({
            "project": "Demo", "root": "src",
            "stages": [{"id": "A", "nodes": [{"id": "A1", "title": "x", "code": ["server.py:run"]}]}],
        }))
        .unwrap();
        let drill = offline_drill(
            &doc,
            "src",
            std::slice::from_ref(&run),
            &[],
            &Code(vec![run.clone()]),
            &DrillBudget::default(),
        )
        .unwrap();
        let html = finish_page(private_page(), "Demo", true, "en", |page| {
            page["drill"] = drill;
            page["start"] = "A1".into();
            Ok(())
        })
        .unwrap();
        assert!(!html.contains("D:/private") && !html.contains("D:\\private"));
        assert!(html.contains(r#""files":["server.py"]"#), "{html}");
        assert!(html.contains(r#""own":{"A1":[0]}"#));
        assert!(html.contains(r#""start":"A1""#));
    }

    #[test]
    fn a_draft_page_is_made_anyway_and_only_its_caller_hears_what_does_not_match() {
        let mut raw = private_page();
        raw["resolved"]["problems"] = json!(["A1 的代码位置 server.py:gone 找不到"]);
        assert!(finish_page(raw.clone(), "Demo", true, "zh-CN", |_| Ok(())).is_err());
        let mut heard = Value::Null;
        let html = finish_page(raw, "Demo", false, "zh-CN", |page| {
            heard = page["problems"].clone();
            Ok(())
        })
        .unwrap();
        assert_eq!(heard[0], "A1 的代码位置 server.py:gone 找不到");
        assert!(!html.contains("server.py:gone"));
    }

    #[test]
    fn a_selection_is_read_as_the_window_reads_it() {
        let doc: MapDocument = serde_json::from_value(json!({
            "project": "Demo",
            "stages": [
                {"id": "A", "nodes": [{"id": "A1", "title": "a"}, {"id": "A2", "title": "b"}, {"id": "A3", "title": "c"}]},
                {"id": "B", "nodes": [{"id": "B1", "title": "d"}]},
            ],
            "modules": [{"id": "rx-dma", "name": "DMA"}],
        }))
        .unwrap();
        let ids = |spec| selection(&doc, spec);
        assert_eq!(ids("A1-A3"), ["A1", "A2", "A3"]);
        assert_eq!(ids("A3..A2"), ["A2", "A3"]);
        assert_eq!(ids("A1--A2"), ["A1", "A2"]);
        assert_eq!(ids("A2–B1"), ["A2", "A3", "B1"]);
        assert_eq!(ids("B1, rx-dma、A1，A1"), ["B1", "rx-dma", "A1"]);
        assert_eq!(ids("A"), ["A1", "A2", "A3"]);
        assert!(ids("Z9").is_empty());
    }

    #[test]
    fn a_page_is_made_from_a_map_file_in_a_plain_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        fs::create_dir_all(repo.join("docs")).unwrap();
        fs::write(repo.join("main.py"), "def run():\n    return 1\n").unwrap();
        let map = repo.join("docs/arch-map.json");
        let text = json!({
            "schema": 2, "project": "Demo", "root": ".",
            "stages": [{"id": "A", "name": "start", "main": true,
                "nodes": [{"id": "A1", "title": "run", "what": "runs", "code": ["main.py:run"]}]}],
        })
        .to_string();
        fs::write(&map, &text).unwrap();
        let doc: MapDocument = serde_json::from_str(&text).unwrap();
        let ws = Workspace::bind(&map, &doc, None).unwrap();
        let bound = Bound {
            ws: &ws,
            bytes: text.as_bytes(),
            code: anchors::Code::Read,
            checked: false,
            rebind_root: false,
        };
        let raw: Value = serde_json::from_str(&text).unwrap();
        let html = html_page(&map, &doc, raw.clone(), &bound, true, "fr", |_| Ok(())).unwrap();
        assert!(html.starts_with("<html lang=\"fr\" dir=\"ltr\">"));
        let private = repo.to_string_lossy().replace('\\', "/");
        assert!(!html.replace('\\', "/").contains(&private));
        // A map that no longer matches its code: refused when strict, made anyway (and said to the caller) otherwise. A
        // map drawn and checked just now is not checked again.
        fs::write(repo.join("main.py"), "def other():\n    return 1\n").unwrap();
        assert!(html_page(&map, &doc, raw.clone(), &bound, true, "en", |_| Ok(())).is_err());
        let mut heard = Value::Null;
        html_page(&map, &doc, raw.clone(), &bound, false, "en", |page| {
            heard = page["problems"].clone();
            Ok(())
        })
        .unwrap();
        assert_eq!(heard.as_array().map(Vec::len), Some(1), "{heard}");
        let checked = Bound {
            checked: true,
            ..bound
        };
        html_page(&map, &doc, raw, &checked, true, "en", |page| {
            assert!(page.get("problems").is_none());
            Ok(())
        })
        .unwrap();
    }
}
