use super::MapDocument;
use regex::{Regex, RegexBuilder};
use serde_json::{Map, Value};
use std::{
    collections::{HashMap, HashSet},
    path::Path,
};
#[derive(Debug)]
struct Rule {
    pattern: Regex,
    specificity: usize,
}
impl Rule {
    fn compile(pattern: &str) -> Result<Self, String> {
        let mut result = String::from("^");
        let mut rest = pattern;
        while !rest.is_empty() {
            let mut advanced = false;
            for (glob, expression) in [
                ("**/", "(?:.*/)?"),
                ("**", ".*"),
                ("*", "[^/]*"),
                ("?", "[^/]"),
            ] {
                if let Some(tail) = rest.strip_prefix(glob) {
                    result.push_str(expression);
                    rest = tail;
                    advanced = true;
                    break;
                }
            }
            if !advanced {
                let ch = rest.chars().next().unwrap();
                result.push_str(&regex::escape(&ch.to_string()));
                rest = &rest[ch.len_utf8()..];
            }
        }
        result.push_str(r"\z");
        Ok(Self {
            pattern: RegexBuilder::new(&result)
                .case_insensitive(true)
                .build()
                .map_err(|e| e.to_string())?,
            specificity: pattern.chars().filter(|c| *c != '*').count(),
        })
    }
}
struct Role {
    id: String,
    owns: Vec<Rule>,
    excluded: Vec<Rule>,
}
pub struct Ownership(Vec<Role>);
/// The model an agent runs when a role names none. The division names it, and dispatch starts from it.
pub fn default_model(agent: &str) -> &'static str {
    match agent {
        "codex" => "gpt-6.2-astra",
        "claude" => "claude-opus-5-5",
        "gemini" => "gemini-4-neon",
        _ => "",
    }
}
pub fn profile(doc: &MapDocument, project: Option<&Path>) -> Result<Value, String> {
    let general: Value = serde_json::from_str(include_str!("../../../assets/team.json"))
        .map_err(|e| e.to_string())?;
    let mut roles = general["roles"].as_array().ok_or("缺少角色模板")?.clone();
    for change in doc
        .extra
        .get("team")
        .and_then(|v| v["roles"].as_array())
        .into_iter()
        .flatten()
    {
        let fields = change.as_object().ok_or("角色配置不是对象")?;
        if change["id"].as_str().filter(|s| !s.is_empty()).is_none() {
            return Err("缺少角色 ID".into());
        }
        if let Some(role) = roles.iter_mut().find(|r| r["id"] == change["id"]) {
            role.as_object_mut().unwrap().extend(fields.clone());
        } else {
            roles.push(change.clone())
        }
    }
    let mut changed = vec![];
    let own = doc.extra.get("team").cloned().unwrap_or(Value::Null);
    for r in own["roles"].as_array().into_iter().flatten() {
        if let Some(v) = roles.iter().find(|v| v["id"] == r["id"]) {
            changed.push(
                v["label"]
                    .as_str()
                    .or_else(|| v["id"].as_str())
                    .unwrap_or("")
                    .to_owned(),
            );
        }
    }
    let accepting: Vec<_> = roles
        .iter()
        .filter_map(|r| r["accepts"].as_str().map(str::to_owned))
        .collect();
    for role in &mut roles {
        if role["except"].is_null() {
            role["except"] = serde_json::json!([]);
        }
        role["agent_name"] = match role["agent"].as_str().unwrap_or("") {
            "claude" => "Claude Code",
            "codex" => "Codex",
            "gemini" => "Gemini",
            a => a,
        }
        .to_owned()
        .into();
        if let Some(root) = project.filter(|_| {
            role["brief"].as_str().unwrap_or_default().is_empty()
                && accepting.iter().any(|id| role["id"] == *id)
        }) {
            for pattern in general["briefs"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
            {
                let rel = Path::new(pattern);
                let base = root.join(rel.parent().unwrap_or(Path::new("")));
                let name = rel
                    .file_name()
                    .and_then(|s| s.to_str())
                    .ok_or("无效的交接文档路径")?;
                let rule = Rule::compile(name)?;
                let mut found = std::fs::read_dir(&base)
                    .into_iter()
                    .flatten()
                    .filter_map(Result::ok)
                    .filter(|e| {
                        e.path().is_file()
                            && rule.pattern.is_match(&e.file_name().to_string_lossy())
                    })
                    .map(|e| e.path())
                    .collect::<Vec<_>>();
                found.sort();
                if let Some(f) = found.first() {
                    role["brief"] = f
                        .strip_prefix(root)
                        .map_err(|e| e.to_string())?
                        .to_string_lossy()
                        .replace(char::from(92), "/")
                        .into();
                    break;
                }
            }
        }
    }
    let mut source = format!(
        "{}（{}）",
        general["name"].as_str().unwrap_or("通用分工"),
        general["set"].as_str().unwrap_or_default()
    );
    if !changed.is_empty() {
        source.push_str(&format!("，这个项目改了{}的范围", changed.join("、")))
    }
    Ok(
        serde_json::json!({"source":source,"roles":roles,"note":own["note"].as_str().unwrap_or_default(),"user":own["user"].as_str().filter(|s|!s.is_empty()).or_else(||general["user"].as_str()).unwrap_or_default()}),
    )
}

impl Ownership {
    pub fn from_map(doc: &MapDocument) -> Result<Self, String> {
        let profile = profile(doc, None)?;
        let roles = profile["roles"].as_array().ok_or("缺少角色模板")?;
        let mut result = vec![];
        for role in roles {
            let rules = |key: &str| {
                role[key]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|p| Rule::compile(p.as_str().ok_or("无效的路径规则")?))
                    .collect::<Result<Vec<_>, String>>()
            };
            result.push(Role {
                id: role["id"].as_str().ok_or("缺少角色 ID")?.into(),
                owns: rules("owns")?,
                excluded: rules("except")?,
            });
        }
        Ok(Self(result))
    }
    pub fn owner(&self, path: &str) -> &str {
        let path = path.replace('\\', "/");
        let path = path.trim_start_matches("./");
        let mut best = &self.0[0];
        let mut score = None;
        for role in &self.0 {
            if role.excluded.iter().any(|r| r.pattern.is_match(path)) {
                continue;
            }
            for rule in &role.owns {
                if score.is_none_or(|s| rule.specificity > s) && rule.pattern.is_match(path) {
                    best = role;
                    score = Some(rule.specificity)
                }
            }
        }
        &best.id
    }
    pub fn owners(&self, doc: &MapDocument, repo: &Path, root: &Path, ids: &[String]) -> Value {
        let canonical_repo = repo.canonicalize().unwrap_or_else(|_| repo.to_owned());
        let selected: HashSet<_> = ids.iter().collect();
        let mut file_owners = HashMap::new();
        let mut result = Map::new();
        for (id, refs) in doc
            .nodes()
            .map(|n| (&n.id, &n.code))
            .chain(doc.modules.iter().map(|m| (&m.id, &m.code)))
        {
            if !selected.contains(id) {
                continue;
            }
            let mut counts: Vec<(&str, usize)> = vec![];
            for anchor in refs {
                let file = crate::anchor_text::split_anchor(anchor).0;
                let role = *file_owners.entry(file).or_insert_with(|| {
                    let path = root.join(file);
                    let path = path
                        .canonicalize()
                        .unwrap_or_else(|_| path.components().collect());
                    self.owner(
                        &path
                            .strip_prefix(&canonical_repo)
                            .or_else(|_| path.strip_prefix(repo))
                            .unwrap_or(&path)
                            .to_string_lossy(),
                    )
                });
                if let Some((_, n)) = counts.iter_mut().find(|(r, _)| *r == role) {
                    *n += 1
                } else {
                    counts.push((role, 1))
                }
            }
            if counts.is_empty() {
                counts.push((&self.0[0].id, 0))
            }
            counts.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
            result.insert(
                id.to_owned(),
                counts.into_iter().map(|(r, _)| Value::from(r)).collect(),
            );
        }
        result.into()
    }
}
