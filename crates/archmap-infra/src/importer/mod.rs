//! Detect project configuration files and import semantic interface modules without executing project code.
mod cubemx;
mod manifests;
mod packages;
use crate::{map_edit, source_code::RULES, Workspace};
use archmap_core::MapDocument;
use regex::Regex;
use serde_json::{json, Map, Value};
use std::{
    collections::BTreeSet,
    fs,
    path::{Component, Path, PathBuf},
    sync::LazyLock,
};
type Result<T> = std::result::Result<T, String>;
type Object = Map<String, Value>;
static CATALOG: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../../assets/legacy-import-catalog.json"
    ))
    .unwrap()
});
static SLUG: LazyLock<Regex> = LazyLock::new(|| Regex::new("[^a-z0-9]+").unwrap());
fn slug(s: &str) -> String {
    let lower = s.to_lowercase();
    let norm = SLUG.replace_all(&lower, "-");
    let clean = norm.trim_matches('-');
    if clean.is_empty() {
        "module".into()
    } else {
        clean.to_owned()
    }
}
fn obj(v: &Value) -> impl Iterator<Item = (&String, &Value)> {
    v.as_object().into_iter().flatten()
}
fn list(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}
fn val(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn strings(v: &Value) -> Vec<&str> {
    list(v).iter().filter_map(Value::as_str).collect()
}
fn text(path: &Path) -> Result<String> {
    Ok(String::from_utf8_lossy(&fs::read(path).map_err(|e| e.to_string())?).into_owned())
}
fn trim(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}
fn read_json(p: &Path) -> Result<Value> {
    serde_json::from_str(&text(p)?).map_err(|e| e.to_string())
}
fn module(id: &str, name: &str, kind: &str, group: &str, source: &str, extra: Value) -> Value {
    let mut out = json!({"id":slug(id),"name":name,"kind":kind,"group":group});
    for (k, v) in obj(&extra) {
        if !empty(v) {
            out[k] = v.clone();
        }
    }
    out["source"] = source.into();
    out
}
fn empty(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Array(a) => a.is_empty(),
        Value::Object(o) => o.is_empty(),
        Value::String(s) => s.is_empty(),
        _ => false,
    }
}
fn report(summary: String, modules: Vec<Value>, hints: Vec<String>, lanes: Vec<String>) -> Value {
    json!({"summary":summary,"modules":modules,"hints":hints,"lanes":lanes})
}
fn names(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}
fn canonical(p: &Path) -> Result<PathBuf> {
    dunce::canonicalize(p).map_err(|e| e.to_string())
}
fn display(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}
/// Map-derived paths must stay inside the explicit source root even through directory junctions.
fn relative(p: &Path, root: &Path) -> Result<String> {
    let real = if p.exists() {
        canonical(p)?
    } else {
        let ancestor = p
            .ancestors()
            .find(|q| q.exists())
            .ok_or("代码位置缺少父目录")?;
        let suffix = p.strip_prefix(ancestor).map_err(|_| "代码位置无效")?;
        if suffix
            .components()
            .any(|c| !matches!(c, Component::Normal(_)))
        {
            return Err("代码位置越出源码范围".into());
        }
        canonical(ancestor)?.join(suffix)
    };
    Ok(display(
        real.strip_prefix(root)
            .map_err(|_| "代码位置越出源码范围")?,
    ))
}
fn child(base: &Path, path: &str, root: &Path, existing: bool) -> Result<Vec<String>> {
    if path.is_empty() {
        return Ok(vec![]);
    }
    let p = base.join(path);
    let rel = relative(&p, root)?;
    Ok(if !existing || p.exists() {
        vec![rel]
    } else {
        vec![]
    })
}
fn children(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut v = fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .map(|e| e.map(|e| e.path()).map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>>>()?;
    v.sort_by_key(|p| display(p).to_lowercase());
    Ok(v)
}
fn files(root: &Path, max_depth: usize) -> Result<Vec<PathBuf>> {
    let mut todo = vec![(root.to_owned(), 0)];
    let mut out = vec![];
    while let Some((dir, depth)) = todo.pop() {
        for p in children(&dir)? {
            if !p.exists() {
                continue;
            }
            let normalized = canonical(&p)?;
            if !normalized.starts_with(root) {
                continue;
            }
            if p.is_file() {
                out.push(p);
                continue;
            }
            if depth + 1 >= max_depth || normalized != p {
                continue;
            }
            let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
            if RULES.skip.contains(name)
                || RULES.vendor.contains(name)
                || (name.starts_with('.') && name != ".claude-plugin")
            {
                continue;
            }
            todo.push((p, depth + 1));
        }
    }
    out.sort_by_key(|p| display(p).to_lowercase());
    Ok(out)
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Ioc,
    Browser,
    Vscode,
    Obsidian,
    Figma,
    Plugin,
    Node,
    Python,
    Tree,
    Compose,
}
fn kind(path: &Path) -> Option<Kind> {
    let name = path.file_name()?.to_str()?.to_lowercase();
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    if ext == "ioc" {
        return Some(Kind::Ioc);
    }
    if matches!(ext.as_str(), "overlay" | "dts") {
        return Some(Kind::Tree);
    }
    if matches!(
        name.as_str(),
        ".mcp.json" | "mcp.json" | "hooks.json" | "skill.md"
    ) || (name == "plugin.json" && path.parent()?.ends_with(".claude-plugin"))
    {
        return Some(Kind::Plugin);
    }
    static COMPOSE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(docker-)?compose(\.\w+)?\.ya?ml$").unwrap());
    if COMPOSE.is_match(&name) {
        return Some(Kind::Compose);
    }
    if name == "pyproject.toml" {
        return Some(Kind::Python);
    }
    if name != "package.json" && name != "manifest.json" {
        return None;
    }
    let d = read_json(path).ok()?;
    if name == "package.json" {
        return Some(if d["engines"].get("vscode").is_some() {
            Kind::Vscode
        } else {
            Kind::Node
        });
    }
    if d.get("manifest_version").is_some() {
        Some(Kind::Browser)
    } else if d.get("minAppVersion").is_some() {
        Some(Kind::Obsidian)
    } else if d.get("editorType").is_some() || (d.get("api").is_some() && d.get("main").is_some()) {
        Some(Kind::Figma)
    } else {
        None
    }
}
pub fn run(target: &Path, root: &Path) -> Result<Vec<Value>> {
    read_reports(target, root).map(|(rows, _)| rows)
}
fn read_reports(target: &Path, root: &Path) -> Result<(Vec<Value>, bool)> {
    let target = canonical(target)?;
    let root = canonical(root)?;
    let mut detected = vec![];
    if target.is_file() {
        if let Some(k) = kind(&target) {
            detected.push((k, target.clone()));
        }
    } else {
        let mut plugin = false;
        for p in files(&target, 4)? {
            let Some(k) = kind(&p) else { continue };
            if k == Kind::Plugin {
                if plugin {
                    continue;
                }
                plugin = true;
                detected.push((k, target.clone()));
            } else {
                detected.push((k, p));
            }
        }
    }
    let mut rows = vec![];
    let mut failed = false;
    for (k, p) in detected {
        let r = match k {
            Kind::Ioc => cubemx::run(&p, &root),
            Kind::Browser => manifests::browser(&p, &root),
            Kind::Vscode => manifests::vscode(&p, &root),
            Kind::Figma | Kind::Obsidian => manifests::editor(&p, &root, k),
            Kind::Plugin => manifests::plugin(&p, &root),
            Kind::Python | Kind::Tree | Kind::Compose | Kind::Node => packages::run(&p, &root, k),
        };
        let mut row = r.unwrap_or_else(|e| {
            failed = true;
            report(
                p.display().to_string(),
                vec![],
                vec![format!("读取失败：{e}")],
                vec![],
            )
        });
        row["file"] = p.display().to_string().into();
        rows.push(row);
    }
    Ok((rows, failed))
}

/// Use the same merge rules as the CLI, without writing an intermediate map.
pub fn draft_modules(repo: &Path) -> Result<Value> {
    let (rows, failed) = read_reports(repo, repo)?;
    if failed || rows.is_empty() {
        return Err("未能导入项目配置".into());
    }
    let mut doc = json!({"modules": []});
    for row in rows {
        merge(&mut doc, list(&row["modules"]))?;
    }
    Ok(doc["modules"].take())
}
fn merge(doc: &mut Value, modules: &[Value]) -> Result<(usize, usize)> {
    for imported in modules {
        let id = imported["id"].as_str().ok_or("导入模块缺少编号")?;
        if doc["retired"].get(id).is_some() {
            return Err(format!("导入模块编号 {id} 已退役"));
        }
        if list(&doc["stages"]).iter().any(|stage| {
            stage["id"] == id || list(&stage["nodes"]).iter().any(|node| node["id"] == id)
        }) {
            return Err(format!("导入模块编号 {id} 与现有架构编号冲突"));
        }
    }
    if doc["modules"].is_null() {
        doc["modules"] = json!([]);
    }
    let existing = doc["modules"].as_array_mut().ok_or("modules 需要列表")?;
    let mut added = 0;
    let mut updated = 0;
    for item in modules {
        if let Some(old) = existing.iter_mut().rev().find(|m| m["id"] == item["id"]) {
            if old.get("anchors").is_some() && item.get("code").is_some_and(|v| v != &old["code"]) {
                return Err(format!(
                    "接口 {} 已绑定锚点，重新绑定后才能替换代码位置",
                    val(&item["id"])
                ));
            }
            for k in [
                "name", "kind", "group", "config", "pins", "irq", "dma", "code", "source",
            ] {
                if let Some(v) = item.get(k) {
                    old[k] = v.clone();
                }
            }
            if empty(&old["what"]) && !empty(&item["what"]) {
                old["what"] = item["what"].clone();
            }
            for k in ["match", "via"] {
                if k == "match" || !empty(&item[k]) {
                    let merged = strings(&old[k])
                        .into_iter()
                        .chain(strings(&item[k]))
                        .collect::<BTreeSet<_>>();
                    old[k] = json!(merged);
                }
            }
            updated += 1;
        } else {
            existing.push(item.clone());
            added += 1
        }
    }
    Ok((added, updated))
}
pub fn command(
    path: Option<&Path>,
    target: &Path,
    requested_root: Option<&Path>,
    as_json: bool,
) -> Result<String> {
    let target = canonical(target)?;
    let default = if target.is_dir() {
        target.as_path()
    } else {
        target.parent().ok_or("配置文件缺少父目录")?
    };
    let root = if let Some(p) = path {
        let doc: MapDocument = serde_json::from_slice(&fs::read(p).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        Workspace::bind(p, &doc, None)?.source
    } else {
        canonical(requested_root.unwrap_or(default))?
    };
    if let Some(bound) = std::env::var_os("ARCHMAP_TASK_REPO") {
        let repo = canonical(Path::new(&bound))?;
        if !root.starts_with(&repo) || !target.starts_with(&repo) {
            return Err("WORKSPACE_MISMATCH: 导入源超出任务工作树".into());
        }
    }
    let rows = run(&target, &root)?;
    if rows.is_empty() {
        return Err(format!("{} 里没有认得的配置文件（.ioc、manifest.json、package.json、plugin.json、hooks.json、.mcp.json、SKILL.md、pyproject.toml、.overlay/.dts、compose.yml）",target.display()));
    }
    let mut lines = vec![];
    let mut modules = vec![];
    for row in rows {
        lines.push(format!("{}  ← {}", val(&row["summary"]), val(&row["file"])));
        for m in list(&row["modules"]) {
            let mut bits = vec![val(&m["kind"]).to_owned()];
            let pins = list(&m["pins"]);
            if !pins.is_empty() {
                bits.push(format!("{} 个引脚", pins.len()))
            }
            for (k, pre, key) in [("irq", "中断", "name"), ("dma", "DMA", "stream")] {
                let rows = list(&m[k]);
                if !rows.is_empty() {
                    let b = rows
                        .iter()
                        .map(|r| {
                            if k == "irq" {
                                format!("{}:{}", val(&r[key]), val(&r["priority"]))
                            } else {
                                val(&r[key]).to_owned()
                            }
                        })
                        .collect::<Vec<_>>();
                    bits.push(format!("{pre} {}", b.join("、")))
                }
            }
            let code = strings(&m["code"]);
            if !code.is_empty() {
                bits.push(format!(
                    "代码 {}",
                    code.into_iter().take(2).collect::<Vec<_>>().join("、")
                ))
            }
            lines.push(format!(
                "  {:<22} {}：{}",
                val(&m["id"]),
                val(&m["name"]),
                bits.into_iter()
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join("，")
            ));
            modules.push(m.clone());
        }
        for hint in strings(&row["hints"]) {
            lines.push(format!("  · {hint}"))
        }
        lines.push(String::new());
    }
    if let Some(path) = path {
        let mut counts = (0, 0);
        map_edit::mutate(
            path,
            None,
            None,
            |doc| {
                let current: MapDocument =
                    serde_json::from_value(doc.clone()).map_err(|e| e.to_string())?;
                if Workspace::bind(path, &current, None)?.source != root {
                    return Err("导入时源码根已变化".into());
                }
                counts = merge(doc, &modules)?;
                Ok(())
            },
            |_| Ok(()),
        )?;
        lines.push(format!(
            "已写进 {}：新增 {} 个模块，更新 {} 个。接着 build 看哪些步骤连上了。",
            canonical(path)?.display(),
            counts.0,
            counts.1
        ));
    } else if as_json {
        lines.push(serde_json::to_string_pretty(&modules).map_err(|e| e.to_string())?);
    } else {
        lines.push(
            "加 --merge 写进地图（保留手写的 what、via 和额外的 match），或 --json 看完整内容。"
                .into(),
        );
    }
    Ok(lines.join("\n"))
}
