//! Structural checks. Modern anchor diagnostics require a bound fact-provider snapshot.
use crate::source_code;
use archmap_core::{Fields, MapDocument};
use serde_json::Value;
use std::{
    borrow::Cow,
    collections::{hash_map::Entry, HashMap, HashSet},
    fmt::Write,
    fs,
    path::{Component, Path, PathBuf},
};

fn txt(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}
fn list<'a>(f: &'a Fields, k: &str) -> &'a [Value] {
    f.get(k)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default()
}
fn nonempty(v: &Value) -> bool {
    v.as_str().is_some_and(|s| !s.trim().is_empty())
}
fn strings(v: &Value, k: &str) -> Result<(), String> {
    let a = v.as_array().ok_or_else(|| format!("{k} 需要文字列表"))?;
    if !a.iter().all(nonempty) {
        return Err(format!("{k} 需要非空文字"));
    }
    Ok(())
}
fn word_in(s: &str, w: &str) -> bool {
    if w.is_empty() {
        return false;
    }
    let is_word = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
    s.match_indices(w).any(|(i, _)| {
        !s[..i].chars().next_back().is_some_and(is_word)
            && !s[i + w.len()..].chars().next().is_some_and(is_word)
    })
}
fn valid_file(file: &str) -> bool {
    let p = Path::new(file);
    !file.is_empty()
        && !p.is_absolute()
        && !p.components().any(|c| {
            matches!(
                c,
                Component::ParentDir | Component::Prefix(_) | Component::RootDir
            )
        })
}
pub(crate) struct LegacySource {
    text: String,
    definitions: Option<HashSet<String>>,
    words: HashMap<String, bool>,
}

impl LegacySource {
    fn read(path: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let definitions = source_code::language(path).map(|lang| {
            let source = source_code::normalize_standalone_cr(Cow::Borrowed(&text));
            source_code::definitions(&source, lang)
                .into_iter()
                .map(|definition| definition.name)
                .collect()
        });
        Ok(Self {
            text,
            definitions,
            words: HashMap::new(),
        })
    }

    fn has_word(&mut self, word: &str) -> bool {
        if let Some(&found) = self.words.get(word) {
            return found;
        }
        let found = word_in(&self.text, word);
        self.words.insert(word.to_owned(), found);
        found
    }
}

pub(crate) fn legacy_refs(
    id: &str,
    refs: &[String],
    root: &Path,
    read: &mut HashMap<PathBuf, LegacySource>,
    issues: &mut Vec<String>,
) -> Result<(), String> {
    for anchor in refs {
        let (file, name) = anchor.split_once(':').unwrap_or((anchor, ""));
        let file = file.trim();
        let candidate = root.join(file);
        if !valid_file(file) || candidate.canonicalize().is_ok_and(|p| !p.starts_with(root)) {
            issues.push(format!("{id}：越出源码范围 {file}"));
            continue;
        }
        if !candidate.is_file() {
            issues.push(format!("{id}：找不到文件 {file}"));
            continue;
        }
        let parts: Vec<_> = name
            .trim()
            .split("::")
            .flat_map(|p| p.split('.'))
            .filter(|p| !p.is_empty())
            .collect();
        if let Some((last, prefix)) = parts.split_last() {
            let source = match read.entry(candidate) {
                Entry::Occupied(entry) => entry.into_mut(),
                Entry::Vacant(entry) => {
                    let source = LegacySource::read(entry.key())?;
                    entry.insert(source)
                }
            };
            let exists = match &source.definitions {
                Some(names) => names.contains(*last),
                None => source.has_word(last),
            };
            let mut missing: Vec<_> = prefix
                .iter()
                .copied()
                .filter(|q| !source.has_word(q))
                .collect();
            if !exists {
                missing.push(last);
            }
            if !missing.is_empty() {
                issues.push(format!(
                    "{id}：{file} 里找不到 {}（{anchor}）",
                    missing.join("、")
                ));
            }
        }
    }
    Ok(())
}
/// The step is recorded where the check runs, even when its text mentions other ids.
#[derive(Debug)]
pub struct Problem {
    pub step: Option<String>,
    pub text: String,
}

#[derive(Default)]
struct Problems(Vec<Problem>);

impl Problems {
    fn push(&mut self, text: String) {
        self.0.push(Problem { step: None, text });
    }

    fn step(&mut self, id: &str, text: String) {
        self.0.push(Problem {
            step: Some(id.to_owned()),
            text,
        });
    }
}

fn schema_extensions(map: &MapDocument, issues: &mut Problems) {
    for n in map.nodes() {
        let validate = || {
            if let Some(v) = n.extra.get("criteria") {
                let allowed = ["io", "invariants", "budget", "red_lines"];
                let c = v
                    .as_object()
                    .filter(|m| m.keys().all(|k| allowed.contains(&k.as_str())))
                    .ok_or("criteria 仅接受 io, invariants, budget, red_lines")?;
                for (k, v) in c {
                    if !nonempty(v) {
                        return Err(format!("{k} 需要非空文字"));
                    }
                }
            }
            if let Some(v) = n.extra.get("tests") {
                strings(v, "tests")?;
            }
            Ok::<_, String>(())
        };
        if let Err(e) = validate() {
            issues.step(&n.id, format!("{} · {e}", n.id));
        }
    }
    let refs: HashSet<_> = map
        .nodes()
        .flat_map(|n| &n.code)
        .chain(map.modules.iter().flat_map(|m| &m.code))
        .map(String::as_str)
        .collect();
    if let Some(v) = map.extra.get("excluded_functions") {
        match strings(v, "excluded_functions") {
            Err(e) => issues.push(e),
            Ok(()) => {
                for r in v.as_array().unwrap() {
                    let r = txt(r);
                    if !r
                        .split_once(':')
                        .is_some_and(|(file, symbol)| valid_file(file) && !symbol.is_empty())
                    {
                        issues.push(format!("需要 文件:符号 · {r}"));
                        break;
                    }
                    if refs.contains(r) {
                        issues.push(format!("函数同时属于流程并标记为流程外：{r}"));
                    }
                }
            }
        }
    }
    for entry in &map.history {
        if entry["kind"] == "decision" {
            let validate = || {
                strings(&entry["ids"], "ids")?;
                if entry["ids"].as_array().is_none_or(|a| {
                    a.is_empty()
                        || a.iter().any(|i| {
                            !map.nodes().any(|n| i == &n.id)
                                && map
                                    .extra
                                    .get("retired")
                                    .and_then(|r| r.get(txt(i)))
                                    .is_none()
                        })
                }) {
                    return Err("决策需要有效的步骤编号".into());
                }
                for k in ["question", "answer", "agent"] {
                    if !nonempty(&entry[k]) {
                        return Err(format!("{k} 需要非空文字"));
                    }
                }
                if let Some(v) = entry.get("options") {
                    strings(v, "options")?
                }
                Ok::<_, String>(())
            };
            if let Err(e) = validate() {
                issues.push(e)
            }
        }
    }
}
pub fn run(map: &MapDocument, repo: &Path, root: &Path) -> Result<(bool, String), String> {
    problems(map, repo, root).map(report)
}

pub fn problems(map: &MapDocument, repo: &Path, root: &Path) -> Result<Vec<Problem>, String> {
    run_with_rows(map, repo, root, None)
}
/// Run structural checks against the anchor evidence already collected for this projection.
pub fn run_with_diagnostics(
    map: &MapDocument,
    ws: &crate::Workspace,
    rows: &[Value],
) -> Result<(bool, String), String> {
    run_with_rows(map, &ws.repo, &ws.source, Some(rows)).map(report)
}
fn run_with_rows(
    map: &MapDocument,
    repo: &Path,
    root: &Path,
    rows: Option<&[Value]>,
) -> Result<Vec<Problem>, String> {
    let mut issues = Problems::default();
    if map.nodes().next().is_none() {
        issues.push("地图上还没有步骤".into());
    }
    schema_extensions(map, &mut issues);
    for role in map
        .extra
        .get("team")
        .and_then(|t| t["roles"].as_array())
        .into_iter()
        .flatten()
    {
        let id = txt(&role["id"]);
        if role["agent"]
            .as_str()
            .is_some_and(|k| !k.is_empty() && !["codex", "claude", "gemini"].contains(&k))
        {
            issues.push(format!("分工 {id}：agent 只能是 codex、claude、gemini"));
        }
        if let Some(brief) = role["brief"].as_str().filter(|s| !s.is_empty()) {
            if !repo.join(brief).is_file() {
                issues.push(format!("分工 {id}：交接文档 {brief} 不存在"));
            }
        }
    }
    if map.project.is_empty() {
        issues.push("缺少 project（项目名）".into());
    }
    if !root.is_dir() {
        issues.push(format!("代码根目录不存在：{}", root.display()));
        return Ok(issues.0);
    }
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let (mut stages, mut nodes, mut modules) = (HashSet::new(), HashSet::new(), HashSet::new());
    let retired = |id: &str| map.extra.get("retired").and_then(|r| r.get(id)).is_some();
    for m in &map.modules {
        let id = m.id.as_str();
        if !id.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
            || !id
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        {
            issues.push(format!("模块编号 '{id}' 只能用小写字母、数字和连字符"));
        }
        if !modules.insert(id) {
            issues.push(format!("模块编号 {id} 重复"));
        }
        if m.name.is_empty() {
            issues.push(format!("模块 {id} 缺少 name"));
        }
    }
    for s in &map.stages {
        let sid = s.id.as_str();
        if !(1..=2).contains(&sid.len()) || !sid.bytes().all(|c| c.is_ascii_uppercase()) {
            issues.push(format!("段编号 '{sid}' 要用一到两个大写字母"));
        }
        if !stages.insert(sid) {
            issues.push(format!("段编号 {sid} 重复"));
        }
        if s.name.is_empty() {
            issues.push(format!("段 {sid} 缺少 name"));
        }
        for (k, group) in [("lane", "lanes"), ("system", "systems")] {
            let expected = list(&map.extra, group);
            let actual = s.extra.get(k).and_then(Value::as_str);
            let used = if k == "lane" {
                !expected.is_empty()
            } else {
                actual.is_some_and(|s| !s.is_empty())
            };
            if used && !expected.iter().any(|e| e["id"].as_str() == actual) {
                let shown = actual.map_or("None".into(), |v| format!("'{v}'"));
                issues.push(format!("段 {sid} 的 {k} {shown} 不在 {group} 里"));
            }
        }
        for n in &s.nodes {
            let id = n.id.as_str();
            let numeric = id.strip_prefix(sid).unwrap_or("");
            let digits = numeric.trim_end_matches(|c: char| c.is_ascii_lowercase());
            if digits.is_empty()
                || !digits.bytes().all(|c| c.is_ascii_digit())
                || numeric.len() - digits.len() > 1
            {
                issues.step(
                    id,
                    format!("步骤编号 '{id}' 要以所在段的字母 {sid} 开头、后面跟数字"),
                );
            }
            if !nodes.insert(id) {
                issues.step(id, format!("步骤编号 {id} 重复"));
            }
            if retired(id) {
                issues.step(id, format!("步骤编号 {id} 已经退役（retired），不能再用"));
            }
            for (k, x) in [("title", &n.title), ("what", &n.what)] {
                if x.is_empty() {
                    issues.step(id, format!("{id} 缺少 {k}"));
                }
            }
            if n.code.is_empty() {
                issues.step(id, format!("{id} 没有写代码位置 code"));
            }
            for r in &n.modules {
                let mid = r.split(':').next().unwrap_or("");
                if !modules.contains(mid) {
                    issues.step(id, format!("{id} 引用的模块 {mid} 不在 modules 里"));
                }
            }
        }
    }
    for k in ["loops", "exits", "links"] {
        for link in list(&map.extra, k) {
            for end in ["from", "to"] {
                if let Some(v) = link.get(end) {
                    let id = txt(v);
                    if !stages.contains(id) && !nodes.contains(id) && !modules.contains(id) {
                        issues.push(format!("{k} 里的 {end} '{id}' 不是段、步骤或模块编号"));
                    }
                }
            }
        }
    }
    for m in &map.modules {
        for v in &m.via {
            if !modules.contains(v.as_str()) {
                issues.push(format!("模块 {} 的 via '{v}' 不是模块编号", m.id));
            }
        }
    }
    for h in &map.history {
        if !h.is_object() || h.get("ids").is_some_and(|v| !v.is_array()) {
            issues.push("历史条目需要对象和编号列表".into());
            continue;
        }
        for id in h["ids"].as_array().into_iter().flatten().map(txt) {
            if !nodes.contains(id) && !modules.contains(id) && !retired(id) {
                issues.push(format!("改动记录 {} 里的 {id} 不在地图上", txt(&h["at"])));
            }
        }
    }
    let mut sources = HashMap::new();
    for (step, id, code, extra) in map
        .nodes()
        .map(|n| (Some(n.id.as_str()), n.id.to_string(), &n.code, &n.extra))
        .chain(
            map.modules
                .iter()
                .map(|m| (None, format!("模块 {}", m.id), &m.code, &m.extra)),
        )
    {
        if extra.contains_key("anchors") {
            continue;
        }
        let mut missing = Vec::new();
        legacy_refs(&id, code, &root, &mut sources, &mut missing)?;
        issues.0.extend(missing.into_iter().map(|text| Problem {
            step: step.map(str::to_owned),
            text,
        }));
    }
    let collected;
    let rows = match rows {
        Some(rows) => rows,
        None => {
            let ws = crate::Workspace {
                repo: dunce::canonicalize(repo).map_err(|e| e.to_string())?,
                source: dunce::canonicalize(&root).map_err(|e| e.to_string())?,
            };
            collected = crate::anchors::diagnostics(map, &ws)?;
            &collected
        }
    };
    for row in rows {
        if row["status"] != "verified"
            && !row["flags"]
                .as_array()
                .is_some_and(|a| a.iter().any(|v| v == "legacy"))
        {
            let owner = txt(&row["owner_id"]);
            let text = format!(
                "{owner} · {} · {}",
                txt(&row["status"]),
                txt(&row["reason"])
            );
            if nodes.contains(owner) {
                issues.step(owner, text);
            } else {
                issues.push(text);
            }
        }
    }
    let mut settings_text = String::new();
    let files = match map.extra.get("settings_source") {
        Some(Value::String(s)) => vec![s.as_str()],
        Some(Value::Array(a)) => a.iter().map(txt).collect(),
        _ => vec![],
    };
    for file in &files {
        let p = root.join(file);
        if !valid_file(file) || p.canonicalize().is_ok_and(|p| !p.starts_with(&root)) {
            issues.push(format!("settings_source 越出源码范围：{file}"));
        } else if p.is_file() {
            settings_text += &fs::read_to_string(p).map_err(|e| e.to_string())?;
        } else {
            issues.push(format!("settings_source 里的文件不存在：{file}"));
        }
    }
    if !files.is_empty() {
        let mut settings = HashMap::new();
        let files = files.join("、");
        for n in map.nodes() {
            for k in list(&n.extra, "settings").iter().map(txt) {
                if !*settings
                    .entry(k)
                    .or_insert_with(|| word_in(&settings_text, k))
                {
                    issues.step(&n.id, format!("{}：设置 {k} 在 {files} 里找不到", n.id));
                }
            }
        }
    }
    Ok(issues.0)
}
fn report(issues: Vec<Problem>) -> (bool, String) {
    if issues.is_empty() {
        return (
            true,
            "结构检查通过。旧版 code 采用兼容检查，未验证的锚点可用 anchors status 查看。\n".into(),
        );
    }
    let mut text = String::from("地图和代码对不上：\n");
    for issue in issues {
        writeln!(text, "  {}", issue.text).unwrap();
    }
    (false, text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn legacy_python_definitions_support_standalone_cr() -> Result<(), String> {
        let repo = tempfile::tempdir().unwrap();
        let root = repo.path();
        fs::write(
            root.join("worker.py"),
            b"def first():\r    return 1\rdef second():\r    return 2\r",
        )
        .unwrap();
        let map = serde_json::from_value(json!({
            "project": "Fixture",
            "stages": [{"id": "A", "name": "Run", "nodes": [
                {"id": "A1", "title": "Run", "what": "Run worker", "code": [
                    "worker.py:first", "worker.py:second"
                ]}
            ]}]
        }))
        .unwrap();

        let (ok, report) = run(&map, root, root)?;
        assert!(ok, "{report}");
        Ok(())
    }
}
