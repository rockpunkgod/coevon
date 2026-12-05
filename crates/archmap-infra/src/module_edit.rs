//! Add a stable interface or classify functions under the same map transaction as ordinary edits.
use super::{
    anchors,
    facts::{safe_file, Index},
    git, map_edit, source_code, Workspace,
};
use archmap_core::MapDocument;
use serde_json::{json, Value};
use std::{collections::HashSet, path::Path};
fn module_id(id: &str) -> bool {
    !id.is_empty()
        && !id.starts_with('-')
        && id
            .bytes()
            .all(|v| v.is_ascii_lowercase() || v.is_ascii_digit() || v == b'-')
}
fn references(ws: &Workspace, refs: &[String]) -> Result<(Vec<String>, Vec<Value>), String> {
    let has_symbols = refs.iter().any(|r| r.contains(':'));
    let idx = if has_symbols {
        Some(Index::refresh(&Index::installed(), ws)?)
    } else {
        None
    };
    let mut codes = vec![];
    let mut values = vec![];
    let clean = git::run(
        &ws.repo,
        &["status", "--porcelain=v1", "-z", "--untracked-files=all"],
    )
    .is_ok_and(|v| v.is_empty());
    let head = if clean {
        git::text(&ws.repo, &["rev-parse", "HEAD"]).ok()
    } else {
        None
    };
    for raw in refs {
        let normalized = raw.trim().replace('\\', "/");
        let (file, symbol) = archmap_core::anchor_text::split_anchor(&normalized);
        let path = safe_file(&ws.source, file)?;
        if !path.is_file() {
            return Err(format!("找不到文件 {file}"));
        }
        let actual = dunce::canonicalize(path).map_err(|e| e.to_string())?;
        let relative = actual
            .strip_prefix(&ws.source)
            .map_err(|_| "越出源码目录")?
            .to_string_lossy()
            .replace('\\', "/");
        if normalized.contains(':')
            && (symbol.is_empty()
                || symbol
                    .split("::")
                    .flat_map(|p| p.split('.'))
                    .any(str::is_empty))
        {
            return Err(format!("请填写完整的符号名：{raw}"));
        }
        let aid = format!("a{}", codes.len() + 1);
        let mut anchor = if let Some(index) = idx.as_ref() {
            anchors::bind_code_in_snapshot(ws, index, &aid, &normalized)?
        } else {
            json!({"kind":"file","file":actual.strip_prefix(&ws.repo).map_err(|_|"越出工作树")?.to_string_lossy().replace('\\',"/"),"id":aid})
        };
        let code = match anchor["symbol"].as_str() {
            Some(n) if !n.is_empty() => format!("{relative}:{n}"),
            _ => relative,
        };
        if codes.contains(&code) {
            continue;
        }
        if let Some(rev) = head.as_ref() {
            if anchor["file"].as_str().is_some_and(|p| {
                git::text(&ws.repo, &["cat-file", "-t", &format!("{rev}:{p}")])
                    .is_ok_and(|s| s == "blob")
            }) {
                anchor["last_verified_commit"] = rev.clone().into();
            }
        }
        codes.push(code);
        values.push(anchor);
    }
    if let Some(index) = idx {
        index.ensure_fresh()?
    }
    Ok((codes, values))
}
#[derive(Clone, Default)]
pub struct ModuleOptions {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub group: String,
    pub what: String,
    pub code: Vec<String>,
    pub steps: Vec<String>,
}
pub fn add_module(
    path: &Path,
    requested: Option<&Path>,
    o: &ModuleOptions,
) -> Result<String, String> {
    if requested.is_some() {
        return Err("--repo 只用于核对和查看。添加模块时请用 --map 选择要写入的地图。".into());
    }
    add(path, None, None, o)?;
    Ok(format!("已添加模块 {}", o.id.trim()))
}

/// A desktop edit is bound to the map and workspace that were visible when its form opened.
pub fn add_module_bound(
    path: &Path,
    workspace: &Workspace,
    revision: &str,
    options: &ModuleOptions,
) -> Result<String, String> {
    add(path, Some(workspace), Some(revision), options)
}

fn add(
    path: &Path,
    workspace: Option<&Workspace>,
    revision: Option<&str>,
    o: &ModuleOptions,
) -> Result<String, String> {
    let id = o.id.trim();
    let name = o.name.trim();
    if !module_id(id) {
        return Err(
            "模块 ID 必须以小写英文字母或数字开头，只能包含小写英文字母、数字和连字符。".into(),
        );
    }
    if name.is_empty() {
        return Err("请填写模块名称。".into());
    }
    map_edit::mutate(
        path,
        workspace.map(|ws| ws.repo.as_path()),
        revision,
        |doc| {
            let typed: MapDocument =
                serde_json::from_value(doc.clone()).map_err(|e| e.to_string())?;
            if typed.nodes().any(|n| n.id == id)
                || typed.stages.iter().any(|s| s.id == id)
                || typed.modules.iter().any(|m| m.id == id)
            {
                return Err(format!("地图上已存在 ID {id}，请换一个模块 ID。"));
            }
            if doc["retired"].get(id).is_some() {
                return Err(format!("模块 ID {id} 已经退役，请使用新 ID。"));
            }
            for step in &o.steps {
                if !typed.nodes().any(|n| &n.id == step) {
                    return Err(format!("找不到关联步骤 {step}，请刷新地图并重新选择。"));
                }
            }
            let mut module = json!({"id":id,"name":name});
            for (k, v) in [("kind", &o.kind), ("group", &o.group), ("what", &o.what)] {
                if !v.trim().is_empty() {
                    module[k] = v.trim().into()
                }
            }
            if !o.code.is_empty() {
                let inferred;
                let ws = match workspace {
                    Some(bound) => bound,
                    None => {
                        inferred = Workspace::bind(path, &typed, None)?;
                        &inferred
                    }
                };
                let (c, a) = references(ws, &o.code)?;
                module["code"] = c.into();
                module["anchors"] = a.into();
            }
            if doc["modules"].is_null() {
                doc["modules"] = json!([])
            }
            doc["modules"]
                .as_array_mut()
                .ok_or("modules 需要列表")?
                .push(module);
            for stage in doc["stages"].as_array_mut().ok_or("缺少 stages")? {
                for n in stage["nodes"].as_array_mut().ok_or("缺少 nodes")? {
                    if o.steps.iter().any(|s| n["id"] == *s) {
                        if n["modules"].is_null() {
                            n["modules"] = json!([])
                        }
                        let links = n["modules"].as_array_mut().ok_or("modules 需要列表")?;
                        if !links
                            .iter()
                            .any(|v| v.as_str().and_then(|x| x.split(':').next()) == Some(id))
                        {
                            links.push(id.into());
                        }
                    }
                }
            }
            Ok(())
        },
        |_| Ok(()),
    )
}
pub fn classify(
    path: &Path,
    requested: Option<&Path>,
    expected: &str,
    step: Option<&str>,
    code: &str,
) -> Result<String, String> {
    map_edit::mutate(
        path,
        requested,
        Some(expected),
        |doc| {
            let typed: MapDocument =
                serde_json::from_value(doc.clone()).map_err(|e| e.to_string())?;
            if step.is_some_and(|id| !typed.nodes().any(|n| n.id == id)) {
                return Err("找不到步骤".into());
            }
            if code.trim().is_empty() {
                return Err("code 需要非空文字".into());
            }
            let ws = Workspace::bind(path, &typed, requested)?;
            let raw = code.trim().replace('\\', "/");
            let (f, symbol) = archmap_core::anchor_text::split_anchor(&raw);
            let location = safe_file(&ws.source, f)?;
            if !location.is_file() {
                return Err(format!("找不到文件 {f}"));
            }
            if symbol.is_empty()
                || location
                    .extension()
                    .and_then(|s| s.to_str())
                    .is_some_and(|suffix| {
                        matches!(
                            suffix.to_ascii_lowercase().as_str(),
                            "ioc" | "s" | "asm" | "ld" | "dts" | "dtsi" | "overlay"
                        )
                    })
            {
                return Err("请选择一个函数".into());
            }
            let qualified = symbol.replace("::", ".");
            if qualified.split('.').any(str::is_empty) {
                return Err(format!("请填写完整的符号名：{raw}"));
            }
            let canonical = dunce::canonicalize(&location).map_err(|e| e.to_string())?;
            let file = canonical
                .strip_prefix(&ws.source)
                .map_err(|_| "越出源码范围")?
                .to_string_lossy()
                .replace('\\', "/");
            let projection = format!("{file}:{symbol}");
            if let Some(s) = step {
                if typed
                    .nodes()
                    .any(|n| n.id == s && n.code.contains(&projection))
                {
                    return Ok(());
                }
            } else if typed.nodes().any(|n| n.code.contains(&projection))
                || typed.modules.iter().any(|m| m.code.contains(&projection))
            {
                return Err("函数已在地图上".into());
            }
            let modern = step.is_some_and(|id| {
                typed
                    .nodes()
                    .any(|n| n.id == id && n.extra.contains_key("anchors"))
            });
            let (reference, mut bound) = if modern {
                let (refs, mut anchors) = references(&ws, &[projection])?;
                (
                    refs.into_iter().next().ok_or("代码引用缺失")?,
                    anchors.pop(),
                )
            } else {
                let bytes = std::fs::read(&location).map_err(|e| e.to_string())?;
                let source = String::from_utf8_lossy(&bytes);
                let mut parts: Vec<_> = qualified.split('.').collect();
                let name = parts.pop().ok_or("请选择一个函数")?;
                let mut missing: Vec<_> = parts
                    .into_iter()
                    .filter(|s| !super::module_links::contains_token(&source, s))
                    .collect();
                let exists = source_code::language(&location).map_or_else(
                    || super::module_links::contains_token(&source, name),
                    |lang| {
                        source_code::definitions(&source, lang)
                            .iter()
                            .any(|d| d.name == name)
                    },
                );
                if !exists {
                    missing.push(name);
                }
                if !missing.is_empty() {
                    return Err(format!(
                        "函数：{file} 里找不到 {}（{projection}）",
                        missing.join("、")
                    ));
                }
                (projection, None)
            };
            if let Some(s) = step {
                let n = doc["stages"]
                    .as_array_mut()
                    .ok_or("缺少 stages")?
                    .iter_mut()
                    .filter_map(|s| s["nodes"].as_array_mut())
                    .flatten()
                    .find(|n| n["id"] == s)
                    .ok_or("找不到步骤")?;
                if let Some(a) = n.get_mut("anchors") {
                    let a = a.as_array_mut().ok_or("anchors 需要列表")?;
                    let used: HashSet<_> = a.iter().filter_map(|v| v["id"].as_str()).collect();
                    let mut i = 1;
                    while used.contains(format!("a{i}").as_str()) {
                        i += 1
                    }
                    let mut anchor = bound.take().ok_or("新式符号锚点需要源码复核")?;
                    anchor["id"] = format!("a{i}").into();
                    a.push(anchor);
                }
                if n["code"].is_null() {
                    n["code"] = json!([]);
                }
                let refs = n["code"].as_array_mut().ok_or("code 需要列表")?;
                if !refs.contains(&Value::String(reference.clone())) {
                    refs.push(reference.clone().into());
                }
                if let Some(a) = doc
                    .get_mut("excluded_functions")
                    .and_then(Value::as_array_mut)
                {
                    a.retain(|v| v != &reference);
                }
            } else {
                if doc["excluded_functions"].is_null() {
                    doc["excluded_functions"] = json!([]);
                }
                let a = doc["excluded_functions"]
                    .as_array_mut()
                    .ok_or("excluded_functions 需要列表")?;
                if !a.iter().any(|v| v == &reference) {
                    a.push(reference.clone().into());
                }
            }
            Ok(())
        },
        |_| Ok(()),
    )
}
