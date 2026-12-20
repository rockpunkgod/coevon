//! Locate pasted stack frames without treating log text as a command, path
//! to open or a diagnosis. Only known project paths ever reach the reader.
use super::{local_name, web, MapDocument, Workspace};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

pub const TRACE_BYTES: usize = 256 * 1024;
const LIMIT: usize = 64;

fn number(s: &str) -> Option<u32> {
    s.parse().ok().filter(|&n| n > 0 && n <= i32::MAX as u32)
}

fn frame(line: &str) -> Option<(&str, u32)> {
    let s = line.trim();
    // Terminal prefixes and trailing messages. Preserve spaces in Python,
    // .NET and parenthesized JS paths by trying the structured forms first.
    structured(s)
        .filter(|(p, _)| {
            !p.contains(' ')
                || s.starts_with("File \"")
                || s.contains(" in ")
                || s.contains(" (")
                || s.contains("):")
                || s.contains(" panicked at ")
        })
        .or_else(|| {
            s.split_whitespace().find_map(|part| {
                let word = part.trim_matches(['(', ')', '[', ']', ',']);
                let (file, line) = structured(word)?;
                file.contains('.').then_some((file, line))
            })
        })
        .or_else(|| structured(s))
}

fn structured(line: &str) -> Option<(&str, u32)> {
    let s = line.trim().trim_start_matches('\u{feff}').trim();
    // Python traceback, including indented frames.
    if let Some(rest) = s.strip_prefix("File \"") {
        let (path, at) = rest.split_once("\", line ")?;
        return Some((path, number(at.split(',').next()?)?));
    }
    // .NET stack traces and compiler diagnostics.
    if let Some((_, location)) = s.split_once(" in ") {
        if let Some((path, at)) = location.rsplit_once(":line ") {
            return Some((path, number(at.trim())?));
        }
    }
    if let Some((location, _)) = s.split_once("):") {
        let (path, at) = location.rsplit_once('(')?;
        return Some((path, number(at.split(',').next()?)?));
    }
    // JavaScript, Rust backtraces and plain file:line[:column].
    let s = s
        .strip_prefix("at ")
        .or_else(|| s.strip_prefix("--> "))
        .or_else(|| s.split_once(" panicked at ").map(|(_, s)| s))
        .unwrap_or(s)
        .trim();
    let s = s
        .strip_suffix(')')
        .and_then(|p| p.split_once(" (").map(|(_, s)| s))
        .unwrap_or(s);
    let (path, last) = s.trim_end_matches(':').rsplit_once(':')?;
    // Some JavaScript tools number columns from zero. Lines start at one.
    if let Some((path, at)) = path.rsplit_once(':') {
        if let Some(line) = number(at) {
            return last.parse::<u32>().ok().map(|_| (path, line));
        }
    }
    Some((path, number(last)?))
}

fn key(s: &str) -> String {
    if cfg!(windows) {
        s.to_ascii_lowercase()
    } else {
        s.to_owned()
    }
}

pub(super) fn dependency(raw: &str) -> bool {
    let p = raw.replace('\\', "/").to_ascii_lowercase();
    p.starts_with("node:")
        || p.starts_with("rustc/")
        || p.split('/').any(|s| {
            matches!(
                s,
                "node_modules"
                    | "site-packages"
                    | "dist-packages"
                    | "vendor"
                    | ".cargo"
                    | "venv"
                    | ".venv"
                    | "rustc"
                    | "__pypackages__"
            )
        })
}

fn relative(raw: &str, source: &str) -> Option<String> {
    let mut raw = raw
        .strip_prefix("webpack:///")
        .unwrap_or(raw)
        .replace('\\', "/");
    if raw.starts_with("file:///") {
        raw = url::Url::parse(&raw)
            .ok()?
            .to_file_path()
            .ok()?
            .to_str()?
            .replace('\\', "/");
    }
    let path = key(raw.trim_start_matches("//?/"));
    let path = path
        .strip_prefix(source)
        .unwrap_or(&path)
        .trim_start_matches("./");
    if path.is_empty()
        || path.len() > 4096
        || path.contains(':')
        || path.chars().any(char::is_control)
        || path.split('/').any(|p| p.is_empty() || p.starts_with('.'))
    {
        return None;
    }
    Some(path.into())
}

pub(super) fn plain(input: &str) -> std::borrow::Cow<'_, str> {
    static ANSI: std::sync::LazyLock<regex::Regex> =
        std::sync::LazyLock::new(|| regex::Regex::new(r"\x1b\[[0-9;]*m").unwrap());
    ANSI.replace_all(input, "")
}

/// Keep the order in the trace. A step refers to the whole file, not
/// necessarily to the failing line. Never return messages or source text.
pub fn locate_error(doc: &MapDocument, ws: &Workspace, trace: &str) -> Result<Value, String> {
    if trace.len() > TRACE_BYTES {
        return Err(crate::i18n::say("guide-trace-long", &[]));
    }
    let source = key(&ws.source.to_string_lossy().replace('\\', "/"));
    let source = format!(
        "{}/",
        source.trim_start_matches("//?/").trim_end_matches('/')
    );
    let prefix = ws
        .source
        .strip_prefix(&ws.repo)
        .map_err(|_| "WORKSPACE_MISMATCH")?
        .to_string_lossy()
        .replace('\\', "/");
    let trace = plain(trace);
    let mut external = 0usize;
    let frames: Vec<_> = trace
        .split(['\r', '\n'])
        .filter_map(frame)
        .filter(|(p, _)| {
            if dependency(p) {
                external += 1;
                false
            } else {
                true
            }
        })
        .filter_map(|(path, line)| Some((relative(path, &source)?, line)))
        .collect();
    let wanted: BTreeSet<_> = frames.iter().map(|(p, _)| p.as_str()).collect();
    if wanted.is_empty() {
        return Ok(json!({"locations":[],"truncated":false,"external":external}));
    }

    let mut paths = BTreeMap::<String, Option<String>>::new();
    let mut steps = BTreeMap::<String, BTreeSet<&str>>::new();
    let mut register = |file: &str| {
        let mut requested = false;
        let mut remember = |alias: String| {
            if wanted.contains(alias.as_str()) {
                requested = true;
                paths
                    .entry(alias)
                    .and_modify(|p| {
                        if p.as_deref() != Some(file) {
                            *p = None;
                        }
                    })
                    .or_insert_with(|| Some(file.into()));
            }
        };
        remember(key(file));
        if !prefix.is_empty() {
            remember(key(&format!("{prefix}/{file}")));
        }
        requested
    };
    for (id, code) in doc
        .nodes()
        .map(|s| (&s.id, &s.code))
        .chain(doc.modules.iter().map(|m| (&m.id, &m.code)))
    {
        for file in code.iter().filter_map(|anchor| local_name(anchor)) {
            if register(&file) {
                steps.entry(file).or_default().insert(id);
            }
        }
    }
    for file in doc
        .extra
        .get("guideSources")
        .and_then(|v| v["files"].as_array())
        .into_iter()
        .flatten()
        .take(2000)
        .filter_map(Value::as_str)
    {
        if local_name(file).as_deref() == Some(file) {
            register(file);
        }
    }
    if ws.repo.join(".git").exists() {
        // Read the index once. Never pass paths from a trace to Git.
        let list = crate::git::run(&ws.source, &["ls-files", "-z", "--cached"])?;
        for name in list
            .split(|&b| b == 0)
            .filter_map(|p| std::str::from_utf8(p).ok())
        {
            register(name);
        }
    }
    let mut ordered = Vec::new();
    let mut seen = BTreeSet::new();
    let mut truncated = false;
    for (name, line) in frames {
        if let Some(Some(file)) = paths.get(&name) {
            if seen.insert((file, line)) {
                if ordered.len() == LIMIT {
                    truncated = true;
                    break;
                }
                ordered.push((file, line));
            }
        }
    }
    let files: BTreeSet<_> = ordered.iter().map(|(f, _)| (f.as_str(), "")).collect();
    let lines = web::parse_files(
        &ws.source,
        &files.into_iter().collect::<Vec<_>>(),
        8 * 1024 * 1024,
        |_, src, _| Some(src.lines().count()),
    );
    let locations: Vec<_> = ordered
        .into_iter()
        .map(|(file, line)| {
            let state = match lines.get(file) {
                Some(&count) if line as usize <= count => "found",
                Some(_) => "outOfRange",
                None => "unavailable",
            };
            let path = if prefix.is_empty() {
                file.clone()
            } else {
                format!("{prefix}/{file}")
            };
            let ids: Vec<_> = steps.get(file).into_iter().flatten().take(12).collect();
            let more = steps.get(file).is_some_and(|s| s.len() > ids.len());
            json!({"file":path,"line":line,"state":state,"steps":ids,"moreSteps":more})
        })
        .collect();
    Ok(json!({"locations":locations,"truncated":truncated,"external":external}))
}
