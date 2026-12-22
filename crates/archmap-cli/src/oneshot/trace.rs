//! `coevon trace "<what went wrong>" [PATH]`: from an error, an address or a stack to the places in the code it leads to,
//! on the folder's map. The search is `guide::signals`, the one the window and `coevon mcp` use; here its places are put
//! with the functions and steps they fall in, for the page and for a short order any AI tool can take. Nothing is run.
use super::Below;
use archmap_core::MapDocument;
use archmap_infra::{
    guide::signals,
    i18n::say,
    map_code::{in_map, root_of},
    Workspace,
};
use serde_json::{json, Value};
use std::{collections::BTreeMap, fmt::Write as _, io::Read, path::PathBuf};

/// Places and links the page carries, at most.
const PLACES: usize = 40;
const LINKS: usize = 120;
/// Places said on the command line and in the order.
const SAID: usize = 8;

/// Finds where an error, an address or a stack comes from in the code and opens it on the map. Reads the code only.
#[derive(clap::Args, Clone, Debug, Default, PartialEq, Eq)]
pub struct Request {
    /// What went wrong, in quotes: an error message, a URL or a button's label. Left out or `-`: read from standard
    /// input, for a stack or a log
    #[arg(value_name = "TEXT")]
    pub text: Option<String>,
    /// The folder of the project (default: --repo, or the current folder)
    #[arg(value_name = "PATH")]
    pub path: Option<PathBuf>,
    #[command(flatten)]
    pub flags: super::Flags,
}

/// What to look for, from the command line or standard input.
pub fn symptom(text: Option<&str>) -> Result<String, String> {
    use std::io::IsTerminal;
    let text = match text {
        Some(text) if text != "-" => text.to_owned(),
        _ => {
            let input = std::io::stdin();
            if text.is_none() && input.is_terminal() {
                return Err(say("trace-need", &[]));
            }
            let mut bytes = Vec::new();
            input
                .lock()
                .take(archmap_infra::guide::TRACE_BYTES as u64 + 1)
                .read_to_end(&mut bytes)
                .map_err(|e| e.to_string())?;
            String::from_utf8_lossy(&bytes).into_owned()
        }
    };
    if text.trim().is_empty() {
        return Err(say("trace-need", &[]));
    }
    Ok(text)
}

/// The places a symptom leads to, for the page (`found`).
pub fn find(
    doc: &MapDocument,
    code: &Workspace,
    project: &str,
    text: &str,
    below: &Below,
) -> Result<Value, String> {
    let raw = signals::inspect(doc, code, text, None, &[])?;
    let root = root_of(code);
    let rows = raw["nodes"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let is_start = |n: &Value| !list(&n["hits"]).is_empty() || !list(&n["frames"]).is_empty();
    // A message's own line in a file of constants says less than the function that uses it.
    let mut order: Vec<&Value> = rows.iter().collect();
    order.sort_by_key(|n| {
        (
            !is_start(n),
            n["symbol"] == "" && list(&n["events"]).is_empty(),
        )
    });
    let mut limited = raw["limited"] == true || order.len() > PLACES;
    order.truncate(PLACES);
    let mut position = BTreeMap::new();
    let mut places = Vec::new();
    for (i, n) in order.iter().enumerate() {
        position.insert(n["id"].as_u64(), i);
        let file = n["file"].as_str().unwrap_or_default();
        let hits: Vec<u64> = list(&n["hits"]).iter().filter_map(Value::as_u64).collect();
        let line = n["line"].as_u64().unwrap_or(1);
        let at = hits.first().copied().unwrap_or(line);
        let function = below
            .function(file, at)
            .or_else(|| below.function(file, line));
        let mut steps: Vec<String> = list(&n["steps"])
            .iter()
            .filter_map(|s| s.as_str().map(str::to_owned))
            .collect();
        for step in function
            .as_ref()
            .map(|f| below.steps(f))
            .unwrap_or_default()
        {
            if !steps.contains(&step) {
                steps.push(step);
            }
        }
        let near = if steps.is_empty() {
            below.near(file)
        } else {
            Vec::new()
        };
        let route = list(&n["events"])
            .iter()
            .find(|e| e["kind"] == "api")
            .and_then(|e| e["key"].as_str().map(str::to_owned));
        let symbol = n["symbol"].as_str().unwrap_or_default();
        let name = [
            Some(symbol),
            route.as_deref(),
            function.as_ref().map(|f| f.name.as_str()),
        ]
        .into_iter()
        .flatten()
        .find(|name| !name.is_empty())
        .unwrap_or_else(|| file.rsplit('/').next().unwrap_or(file))
        .to_owned();
        let risks: Vec<Value> = list(&n["events"])
            .into_iter()
            .filter(|e| {
                ["resource", "earlyExit", "emptyCatch", "untested"]
                    .iter()
                    .any(|kind| e["kind"] == *kind)
            })
            .map(|e| json!({"kind": e["kind"], "line": e["line"]}))
            .take(4)
            .collect();
        places.push(json!({
            "name": name, "file": in_map(&root, file), "line": line, "hits": hits,
            "start": is_start(n), "function": function.map(|f| f.line), "steps": steps, "near": near,
            "route": route, "frames": n["frames"], "risks": risks, "recent": n["recent"], "changed": n["changed"],
        }));
    }
    let mut links: Vec<Value> = Vec::new();
    for e in list(&raw["edges"]) {
        let ends = (
            position.get(&e["from"].as_u64()),
            position.get(&e["to"].as_u64()),
        );
        let (Some(&from), Some(&to)) = ends else {
            continue;
        };
        // One line for each pair: the ones read first are the surer kinds.
        if links.iter().any(|l| l["from"] == from && l["to"] == to) {
            continue;
        }
        if links.len() == LINKS {
            limited = true;
            break;
        }
        links.push(json!({"from": from, "to": to, "kind": e["kind"], "line": e["line"]}));
    }
    let together: Vec<Value> = list(&raw["history"]["warnings"])
        .into_iter()
        .take(6)
        .map(|w| {
            let file = |key: &str| in_map(&root, w[key].as_str().unwrap_or_default());
            json!({"changed": file("changed"), "missing": file("missing")})
        })
        .collect();
    let mut found = json!({
        "headline": signals::headline(text), "assumed": raw["assumed"], "limited": limited,
        "places": places, "links": links, "together": together,
    });
    found["brief"] = brief(project, doc, &found).into();
    Ok(found)
}

fn rows(found: &Value, start: bool) -> impl Iterator<Item = &Value> {
    found["places"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(move |p| (p["start"] == true) == start)
}

fn place(p: &Value, doc: &MapDocument) -> String {
    let text = |key: &str| p[key].as_str().unwrap_or_default();
    let at = p["hits"][0].as_u64().or(p["line"].as_u64()).unwrap_or(1);
    let mut out = format!("{}  {}:{at}", text("name"), text("file"));
    let step = |key: &str| p[key][0].as_str().map(|id| super::step_name(doc, id));
    if let Some(step) = step("steps") {
        let _ = write!(out, "  · {}", say("viewer-found-step", &[("step", &step)]));
    } else if let Some(step) = step("near") {
        let _ = write!(out, "  · {}", say("viewer-found-near", &[("step", &step)]));
    }
    out
}

fn notes(found: &Value) -> Vec<String> {
    let mut out = Vec::new();
    match found["assumed"]["kind"].as_str() {
        Some("mount") => out.push(say(
            "viewer-found-mount",
            &[(
                "prefix",
                &found["assumed"]["prefix"].as_str().unwrap_or("/"),
            )],
        )),
        Some("template") => out.push(say("viewer-found-template", &[])),
        _ => {}
    }
    for w in found["together"].as_array().into_iter().flatten() {
        out.push(say(
            "viewer-found-together",
            &[
                ("changed", &w["changed"].as_str().unwrap_or_default()),
                ("missing", &w["missing"].as_str().unwrap_or_default()),
            ],
        ));
    }
    if found["limited"] == true {
        out.push(say("viewer-found-limited", &[]));
    }
    out
}

/// What the page's button copies for an AI tool: where to read, and nothing it has to search for.
fn brief(project: &str, doc: &MapDocument, found: &Value) -> String {
    let mut lines = vec![say("trace-brief-title", &[("project", &project)])];
    if let Some(headline) = found["headline"].as_str() {
        lines.push(headline.to_owned());
    }
    for (title, start) in [("viewer-found-start", true), ("viewer-found-next", false)] {
        let mut list = rows(found, start).take(SAID).peekable();
        if list.peek().is_some() {
            lines.push(format!("\n{}", say(title, &[])));
            lines.extend(list.map(|p| format!("- {}", place(p, doc))));
        }
    }
    lines.extend(notes(found));
    lines.push(format!("\n{}", say("trace-brief-ask", &[])));
    lines.join("\n")
}

/// What the command line says.
pub fn told(found: &Value, doc: &MapDocument) -> String {
    let mut lines = Vec::new();
    if found["places"].as_array().is_none_or(Vec::is_empty) {
        lines.push(say("viewer-found-none", &[]));
        lines.push(say("viewer-found-none-how", &[]));
    }
    for (title, start) in [("viewer-found-start", true), ("viewer-found-next", false)] {
        let count = rows(found, start).count();
        if count > 0 {
            lines.push(say(title, &[]));
            lines.extend(
                rows(found, start)
                    .take(SAID)
                    .map(|p| format!("  {}", place(p, doc))),
            );
            if count > SAID {
                lines.push(format!(
                    "  {}",
                    say("oneshot-problems-more", &[("count", &(count - SAID))])
                ));
            }
        }
    }
    lines.extend(notes(found));
    if found["places"].as_array().is_some_and(|p| !p.is_empty()) {
        lines.push(say("viewer-found-static", &[]));
    }
    lines.join("\n")
}
