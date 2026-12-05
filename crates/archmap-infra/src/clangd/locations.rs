use super::{fault, read_bounded, Result};
use serde_json::{json, Value};
use std::path::Path;
use url::Url;
fn location(repo: &Path, l: &Value) -> Result<Value> {
    let uri = Url::parse(
        l["uri"]
            .as_str()
            .ok_or_else(|| fault("ENGINE_ERROR", "Missing compiler location"))?,
    )
    .map_err(|e| fault("ENGINE_ERROR", e))?;
    if uri.host().is_some() || uri.scheme() != "file" {
        return Ok(json!({"unresolved":"external URI"}));
    }
    let path = uri
        .to_file_path()
        .map_err(|_| fault("ENGINE_ERROR", "Invalid file URI"))?;
    let p = dunce::canonicalize(&path).map_err(|e| fault("ENGINE_ERROR", e))?;
    let Ok(rel) = p.strip_prefix(repo) else {
        return Ok(
            json!({"unresolved":format!("external compiler input: {}",p.file_name().unwrap_or_default().to_string_lossy())}),
        );
    };
    let range = &l["range"];
    let value = |end: &str, key: &str| {
        range[end][key]
            .as_u64()
            .ok_or_else(|| fault("ENGINE_ERROR", "Invalid compiler range"))
    };
    let sl = value("start", "line")? + 1;
    let sc = value("start", "character")? + 1;
    let el = value("end", "line")?;
    let ec = value("end", "character")?;
    Ok(
        json!({"file":rel.to_string_lossy().replace('\\',"/"),"range":{"start_line":sl,"start_column":sc,"end_line":sl.max(el+u64::from(ec>0)),"end_column":if ec==0{Value::Null}else{ec.into()}}}),
    )
}
fn list(v: &Value) -> Vec<&Value> {
    match v {
        Value::Array(a) => a.iter().collect(),
        Value::Object(_) => vec![v],
        _ => vec![],
    }
}
pub(super) fn facts(
    repo: &Path,
    tu: &str,
    outline: Value,
    definitions: Value,
    pos: Option<(u32, u32)>,
) -> Result<(Vec<Value>, Vec<Value>, Vec<Value>)> {
    let lang = if Path::new(tu)
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("c"))
    {
        "c"
    } else {
        "cpp"
    };
    let mut symbols = vec![];
    let mut targets = vec![];
    let mut rels = vec![];
    for s in list(&outline) {
        let mut loc = location(repo, &s["location"])?;
        if loc.get("file").is_none() {
            continue;
        }
        let name = s["name"].as_str().unwrap_or("");
        loc["qualified_name"] = match s["containerName"].as_str().filter(|s| !s.is_empty()) {
            Some(c) => format!("{c}.{name}"),
            None => name.into(),
        }
        .into();
        loc["kind"] = match s["kind"].as_u64() {
            Some(5) => "class",
            Some(6) => "method",
            Some(10) => "enum",
            Some(11) => "interface",
            Some(12) => "function",
            Some(13) => "variable",
            Some(14) => "constant",
            Some(23) => "struct",
            _ => "symbol",
        }
        .into();
        loc["language"] = lang.into();
        loc["evidence"] = "compiler".into();
        symbols.push(loc);
    }
    for def in list(&definitions) {
        targets.push(location(repo, def)?);
    }
    if let Some((line, _)) = pos {
        let n = line as u64;
        let caller = symbols
            .iter()
            .filter_map(|s| {
                let a = s["range"]["start_line"].as_u64()?;
                let b = s["range"]["end_line"].as_u64()?;
                (s["file"] == tu && a <= n && n <= b).then_some((b.saturating_sub(a), s))
            })
            .min_by_key(|(span, _)| *span)
            .map(|(_, s)| s.clone())
            .unwrap_or_else(|| json!({"unresolved":"source position"}));
        for loc in &targets {
            let mut to = loc.clone();
            let mut certainty = "unknown";
            if let Some(file) = loc["file"].as_str() {
                to["unresolved"] = "definition at compiler location".into();
                let r = &loc["range"];
                if lang == "c" && r["start_line"] == r["end_line"] {
                    let offset = |n: &str| r[n].as_u64().and_then(|v| usize::try_from(v).ok());
                    if let (Some(l), Some(c), Some(end)) = (
                        offset("start_line"),
                        offset("start_column"),
                        offset("end_column"),
                    ) {
                        let raw = read_bounded(&repo.join(file), 32 * 1024 * 1024)?;
                        if let Ok(body) = std::str::from_utf8(&raw) {
                            if let Some(text) =
                                body.trim_start_matches('\u{feff}').lines().nth(l - 1)
                            {
                                let units: Vec<_> = text.encode_utf16().collect();
                                if let Some(name) = units
                                    .get(c - 1..end)
                                    .and_then(|units| String::from_utf16(units).ok())
                                    .filter(|s| {
                                        s.chars()
                                            .next()
                                            .is_some_and(|ch| ch == '_' || ch.is_alphabetic())
                                            && s.chars().all(|ch| ch == '_' || ch.is_alphanumeric())
                                    })
                                {
                                    to.as_object_mut().unwrap().remove("unresolved");
                                    to["qualified_name"] = name.into();
                                    to["kind"] = "symbol".into();
                                    to["language"] = lang.into();
                                    if targets.len() == 1 {
                                        certainty = "resolved";
                                    }
                                }
                            }
                        }
                    }
                }
            } else {
                to = json!({"unresolved":"definition outside checkout"});
            }
            rels.push(json!({"from":caller,"to":to,"kind":"references","evidence":"compiler","certainty":certainty,"source":tu,"line":line}));
        }
    }
    Ok((symbols, targets, rels))
}
