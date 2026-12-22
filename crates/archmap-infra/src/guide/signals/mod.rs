//! On-demand overlays. IDs are local to one response, never dispatch authority.
pub mod boundary;
mod history;
mod isolated;
mod javascript;
pub mod probe;
mod programs;
pub(super) mod scan;
use super::{local_name, split_anchor, trace, web, MapDocument, Workspace};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Serialize, PartialEq, Eq, PartialOrd, Ord, Clone)]
struct Event {
    kind: &'static str,
    key: String,
    line: usize,
}
#[derive(Serialize, PartialEq, Eq, PartialOrd, Ord)]
struct Edge {
    from: usize,
    to: usize,
    kind: &'static str,
    label: String,
    line: usize,
    target: usize,
}
struct Site<'a> {
    file: &'a str,
    block: scan::Block,
    steps: BTreeSet<&'a str>,
    recent: usize,
    hot: bool,
    changed: bool,
    missing: bool,
    frames: Vec<usize>,
}
fn locate(
    nodes: &[Site],
    index: &BTreeMap<&str, Vec<usize>>,
    file: &str,
    line: usize,
) -> Option<usize> {
    index.get(file)?.iter().copied().rev().find(|&i| {
        let b = &nodes[i].block;
        b.start <= line && line <= b.end
    })
}

fn connect(nodes: &mut [Site], edges: &mut BTreeSet<Edge>, limited: &mut bool) {
    let family = |file: &str| match file.rsplit('.').next().unwrap_or_default() {
        "py" => 0,
        "rs" => 1,
        "cs" => 2,
        "c" | "h" | "cc" | "cpp" | "cxx" | "hpp" => 3,
        _ => 4,
    };
    let mut names: BTreeMap<_, Vec<_>> = BTreeMap::new();
    let mut local: BTreeMap<_, Vec<_>> = BTreeMap::new();
    let mut methods: BTreeMap<_, Vec<_>> = BTreeMap::new();
    let mut channels: BTreeMap<_, (Vec<_>, Vec<_>)> = BTreeMap::new();
    for (i, s) in nodes.iter().enumerate() {
        if !s.block.name.is_empty() {
            names
                .entry((family(s.file), s.block.name.as_str()))
                .or_default()
                .push(i);
            local
                .entry((s.file, s.block.name.as_str()))
                .or_default()
                .push(i);
            if !s.block.scope.is_empty() {
                methods
                    .entry((s.file, s.block.scope.as_str(), s.block.name.as_str()))
                    .or_default()
                    .push(i);
            }
        }
        for e in &s.block.events {
            let (kind, send) = match e.kind {
                "emit" => ("event", true),
                "on" => ("event", false),
                "publish" => ("topic", true),
                "subscribe" => ("topic", false),
                "write" => ("state", true),
                "read" => ("state", false),
                _ => continue,
            };
            let pair = channels.entry((kind, e.key.as_str())).or_default();
            if send {
                pair.0.push((i, e.line))
            } else {
                pair.1.push((i, e.line))
            }
        }
    }
    let mut fan = BTreeMap::<usize, BTreeSet<usize>>::new();
    let mut tested = BTreeSet::new();
    for (from, s) in nodes.iter().enumerate() {
        for (name, line, member) in &s.block.calls {
            let defs = if *member {
                methods.get(&(s.file, s.block.scope.as_str(), name.as_str()))
            } else {
                local
                    .get(&(s.file, name.as_str()))
                    .or_else(|| names.get(&(family(s.file), name.as_str())))
            };
            let Some(defs) = defs else {
                continue;
            };
            let &[to] = defs.as_slice() else { continue };
            if from == to || nodes[to].block.test {
                continue;
            }
            if s.block.test {
                tested.insert(to);
                continue;
            }
            fan.entry(to).or_default().insert(from);
            edges.insert(Edge {
                from,
                to,
                kind: if s.file == nodes[to].file {
                    "call"
                } else {
                    "candidate"
                },
                label: name.clone(),
                line: *line,
                target: nodes[to].block.start,
            });
        }
    }
    for ((kind, key), (writers, readers)) in channels {
        // A shared environment key may have no writer in this checkout.
        // Join consumers with an undirected hint, never a claimed data flow.
        let shared = kind == "state" && key.starts_with("ENV.") && writers.is_empty();
        let sources = if shared {
            &readers[..readers.len().min(1)]
        } else {
            &writers
        };
        if sources.len().saturating_mul(readers.len()) > 512 {
            *limited = true;
            continue;
        }
        for &(from, line) in sources {
            for &(to, target) in &readers {
                if from != to {
                    edges.insert(Edge {
                        from,
                        to,
                        kind: if shared { "env" } else { kind },
                        label: key.into(),
                        line,
                        target,
                    });
                }
            }
        }
    }
    for (to, callers) in fan {
        if callers.len() >= 20 && !tested.contains(&to) {
            let b = &mut nodes[to].block;
            b.add("untested", &callers.len().to_string(), b.start);
        }
    }
}

fn select(nodes: &[Site], edges: &BTreeSet<Edge>, browse: bool, limited: &mut bool) -> Vec<usize> {
    let mut found = BTreeSet::new();
    let mut order = Vec::new();
    let mut todo = VecDeque::new();
    let production = nodes
        .iter()
        .any(|s| !s.block.test && !s.block.hits.is_empty());
    let mut seeds: Vec<_> = nodes
        .iter()
        .enumerate()
        .filter(|(_, s)| {
            !s.frames.is_empty()
                || (!s.block.test || !production && !browse)
                    && (!s.block.hits.is_empty()
                        || browse
                            && (s.missing
                                || !s.block.events.is_empty()
                                || s.hot && !s.steps.is_empty()))
        })
        .collect();
    seeds.sort_by_key(|(_, s)| {
        (
            s.frames.first().copied().unwrap_or(usize::MAX),
            !s.missing,
            !s.block
                .events
                .iter()
                .any(|e| matches!(e.kind, "resource" | "earlyExit" | "emptyCatch" | "untested")),
            s.steps.is_empty(),
            !s.changed,
            s.recent == 0,
        )
    });
    for (i, _) in seeds {
        if found.len() >= 512 {
            *limited = true;
            break;
        }
        found.insert(i);
        order.push(i);
        todo.push_back((i, 0, true));
        todo.push_back((i, 0, false));
    }
    if !browse {
        let mut adjacent: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for e in edges {
            adjacent.entry((e.from, true)).or_default().push(e.to);
            adjacent.entry((e.to, false)).or_default().push(e.from);
        }
        let mut seen = BTreeSet::new();
        while let Some((i, depth, down)) = todo.pop_front() {
            if !seen.insert((i, down)) {
                continue;
            }
            for &next in adjacent.get(&(i, down)).into_iter().flatten() {
                if depth == 6 || found.len() >= 512 {
                    *limited |= !found.contains(&next);
                    continue;
                }
                if found.insert(next) {
                    order.push(next);
                }
                todo.push_back((next, depth + 1, down));
            }
        }
    }
    order
}

fn route_matches(pattern: &str, query: &str) -> bool {
    let key = web::route_key(pattern.trim_end_matches('/'));
    let mut path = query.trim_end_matches('/').split('/');
    key.split('/').all(|segment| {
        path.next()
            .is_some_and(|part| segment == part || segment == "{}" && !part.is_empty())
    }) && path.next().is_none()
}

/// How many leading segments of `query` a route is mounted under (`/api/v1` in front of `/users/{id}`), up to three.
/// Frameworks declare a route apart from the prefix it is served at, so the prefix is not in the route's own text.
/// The route must begin with a fixed segment: `/{id}` alone would match anything.
fn mounted_under(pattern: &str, query: &str) -> Option<usize> {
    let first = pattern.trim_start_matches('/').split('/').next()?;
    if first.is_empty() || web::route_key(first) == "{}" {
        return None;
    }
    let mut rest = query;
    for skipped in 1..=3 {
        let next = rest.get(1..)?.find('/')?;
        rest = &rest[next + 1..];
        if route_matches(pattern, rest) {
            return Some(skipped);
        }
    }
    None
}
fn open_segments(pattern: &str) -> usize {
    web::route_key(pattern)
        .split('/')
        .filter(|s| *s == "{}")
        .count()
}

/// What a symptom says, in one short line fit to be shown: the request without its parameters, or the message. `None`
/// for a stack that names no message.
pub fn headline(input: &str) -> Option<String> {
    let plain = trace::plain(input);
    let raw = plain.trim();
    let (query, method) = symptom(raw);
    if query.starts_with('/') {
        return Some(match method {
            Some(method) => format!("{method} {query}"),
            None => query,
        });
    }
    // As it was written: the query is in lower case.
    let line = raw
        .lines()
        .rev()
        .find(|line| !query.is_empty() && line.to_lowercase().contains(&query))
        .or_else(|| {
            raw.lines()
                .rev()
                .find(|line| !line.starts_with([' ', '\t']) && line.contains(": "))
        })?
        .trim();
    let mut short: String = line.chars().take(160).collect();
    if short.len() < line.len() {
        short.push('…');
    }
    Some(short)
}

// With no local frame, prefer a concrete request or error over unrelated log lines.
// Keep methods separate: a POST failure must not select the GET on the same path.
fn symptom(raw: &str) -> (String, Option<&str>) {
    use std::sync::LazyLock;
    static REQUEST: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(
            r#"\b(GET|POST|PUT|PATCH|DELETE|HEAD|OPTIONS)\s+((?:https?://|/)[^\s"']*)"#,
        )
        .unwrap()
    });
    static ERROR: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(r"(?:^|\s)(?:(?:[\w.]*Error|[\w.]*Exception|panic|ERROR|WARN):\s+|\[(?i:error|warn|panic)\]\s+)(.+)$").unwrap()
    });
    let mut text = if raw.contains(['\n', '\r']) { "" } else { raw };
    let mut method = None;
    for line in raw.lines().rev() {
        if let Some(request) = REQUEST.captures(line) {
            method = request.get(1).map(|m| m.as_str());
            text = request.get(2).unwrap().as_str();
            break;
        }
        if let Some(error) = ERROR.captures(line) {
            text = error.get(1).unwrap().as_str().trim();
            break;
        }
    }
    let path = text.split(['?', '#']).next().unwrap_or("");
    let query = if path.starts_with('/') {
        path.to_owned()
    } else if let Some(url) = url::Url::parse(path)
        .ok()
        .filter(|u| matches!(u.scheme(), "http" | "https"))
    {
        url.path().to_owned()
    } else if text.len() <= 1024 {
        text.to_lowercase()
    } else {
        String::new()
    };
    if query.len() > 1024 {
        return (String::new(), None);
    }
    (query, method)
}

pub fn inspect(
    doc: &MapDocument,
    ws: &Workspace,
    input: &str,
    commits: Option<usize>,
    selected: &[String],
) -> Result<Value, String> {
    if input.len() > trace::TRACE_BYTES {
        return Err(crate::i18n::say("guide-trace-long", &[]));
    }
    if commits.is_some_and(|n| !(1..=500).contains(&n)) {
        return Err("Expected 1..500 commits".into());
    }
    let base = ws
        .source
        .strip_prefix(&ws.repo)
        .map_err(|_| "WORKSPACE_MISMATCH")?
        .to_string_lossy()
        .replace('\\', "/");
    let prefix = if base.is_empty() {
        base
    } else {
        format!("{base}/")
    };
    let input = trace::plain(input);
    let trace = trace::locate_error(doc, ws, &input)?;
    let frames = trace["locations"].as_array().unwrap();
    let raw = input.trim();
    let (query, method) = if frames.is_empty() {
        symptom(raw)
    } else {
        (String::new(), None)
    };
    let mut anchors = BTreeMap::<String, Vec<(&str, &str)>>::new();
    for (id, code) in doc
        .nodes()
        .map(|s| (&s.id, &s.code))
        .chain(doc.modules.iter().map(|m| (&m.id, &m.code)))
    {
        for a in code {
            if let Some(file) = local_name(a) {
                anchors
                    .entry(file)
                    .or_default()
                    .push((id, split_anchor(a).1));
            }
        }
    }
    let git = ws.repo.join(".git").exists();
    let head = if git { isolated::head(ws).ok() } else { None };
    let mut history = if git {
        history::read(&ws.source, commits).unwrap_or_default()
    } else {
        history::History::default()
    };
    let missing: BTreeSet<_> = history
        .warnings
        .iter()
        .map(|w| w.missing.as_str())
        .collect();
    let mut paths: BTreeSet<_> = anchors.keys().cloned().collect();
    paths.extend(
        doc.extra
            .get("guideSources")
            .and_then(|g| g["files"].as_array())
            .into_iter()
            .flatten()
            .take(2000)
            .filter_map(Value::as_str)
            .filter_map(local_name),
    );
    if git {
        let names = crate::git::run(&ws.source, &["ls-files", "-z", "--cached"])?;
        paths.extend(
            names
                .split(|&b| b == 0)
                .filter_map(|p| std::str::from_utf8(p).ok())
                .filter(|p| !p.is_empty())
                .map(str::to_owned),
        );
    }
    let wanted: BTreeSet<_> = frames
        .iter()
        .filter_map(|v| v["file"].as_str()?.strip_prefix(&prefix))
        .collect();
    let mut files: Vec<_> = paths
        .iter()
        .filter(|s| {
            !trace::dependency(s)
                && !s.split('/').any(|p| {
                    p.starts_with('.')
                        || matches!(
                            p,
                            "target" | "build" | "dist" | "obj" | "bin" | "__pycache__"
                        )
                })
                && !s.contains(".min.")
        })
        .filter_map(|p| {
            let ext = p.rsplit_once('.')?.1;
            scan::language(ext)?;
            Some((p.as_str(), ext))
        })
        .collect();
    files.sort_by_key(|(f, _)| {
        (
            !wanted.contains(f),
            !anchors.contains_key(*f),
            !history.changed.contains(*f),
            !missing.contains(f),
        )
    });
    let mut limited = files.len() > 2000 || trace["truncated"] == true;
    files.truncate(2000);
    let mut parsed = web::parse_files(&ws.source, &files, 32 * 1024 * 1024, |file, src, ext| {
        scan::parse(file, src, ext, if method.is_none() { &query } else { "" })
    });
    let scanned = parsed.len();
    let carriers: BTreeMap<_, _> = parsed
        .iter()
        .filter(|(_, s)| !s.carriers.is_empty())
        .map(|(f, s)| (f.clone(), s.carriers.clone()))
        .collect();
    limited |= scanned != files.len() || parsed.values().any(|s| s.incomplete);
    let mut nodes = Vec::new();
    let mut index: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for file in &paths {
        let mut blocks = parsed.remove(file).unwrap_or_default().blocks;
        if blocks.is_empty() && (anchors.contains_key(file) || wanted.contains(file.as_str())) {
            blocks.push(scan::Block::default());
            blocks[0].start = 1;
            blocks[0].end = usize::MAX;
        }
        let fallback = blocks.len() == 1;
        let mut counts = BTreeMap::new();
        for b in &blocks {
            *counts.entry(b.name.clone()).or_insert(0usize) += 1;
        }
        for mut block in blocks {
            let mut steps = BTreeSet::new();
            for &(id, sym) in anchors.get(file).into_iter().flatten() {
                let mut parts = sym.rsplit(['.', ':']).filter(|p| !p.is_empty());
                let member = parts.next();
                let owner = parts.next();
                let exact = member == Some(block.name.as_str())
                    && !block.name.is_empty()
                    && match owner {
                        Some(owner) if !block.scope.is_empty() => owner == block.scope,
                        _ => counts[&block.name] == 1,
                    };
                if sym.is_empty() || fallback || exact {
                    steps.insert(id);
                }
            }
            if selected.iter().any(|id| steps.contains(id.as_str()))
                || !query.is_empty()
                    && (block.name.to_lowercase() == query
                        || steps.iter().any(|id| id.to_lowercase() == query))
            {
                block.hits.insert(block.start);
            }
            index.entry(file).or_default().push(nodes.len());
            nodes.push(Site {
                file,
                hot: history.hot(file, &block),
                block,
                steps,
                recent: history.recent.get(file).copied().unwrap_or(0),
                changed: history.changed.contains(file),
                missing: missing.contains(file.as_str()),
                frames: vec![],
            });
        }
    }
    let mut edges = BTreeSet::new();
    let mut links = BTreeSet::new();
    let mut groups = vec![super::Feature::default()];
    let owners = files
        .iter()
        .filter(|(f, _)| {
            web::extension(f).is_some()
                && index.get(*f).is_some_and(|ids| !nodes[ids[0]].block.test)
        })
        .map(|(f, _)| ((*f).into(), vec![0]))
        .collect();
    let coverage = web::scan(
        &ws.source,
        owners,
        &mut groups,
        &mut links,
        &Default::default(),
        &mut Default::default(),
    );
    limited |= coverage["limited"] == true || coverage["skipped"] != 0;
    // Where a route is served under a prefix no route has in its own text, the one with the least prefix left over and
    // the most fixed segments is the likeliest.
    let mut mounted: Option<(_, Vec<_>)> = None;
    let mut declared = false;
    for r in &groups[0].routes {
        if let Some(i) = locate(&nodes, &index, &r.file, r.line) {
            if query.starts_with('/') && method.is_none_or(|m| r.method.eq_ignore_ascii_case(m)) {
                if route_matches(&r.path, &query) {
                    declared = true;
                    nodes[i].block.hits.insert(r.line);
                } else if let Some(skipped) = mounted_under(&r.path, &query) {
                    let rank = (skipped, open_segments(&r.path));
                    match &mut mounted {
                        Some((best, found)) if *best == rank => found.push((i, r.line)),
                        Some((best, _)) if *best < rank => {}
                        _ => mounted = Some((rank, vec![(i, r.line)])),
                    }
                }
            }
            nodes[i]
                .block
                .add(r.kind.name(), &format!("{} {}", r.method, r.path), r.line);
        }
    }
    let mut assumed = None;
    if let Some(((skipped, _), found)) = mounted.filter(|_| !declared) {
        for (i, line) in found {
            nodes[i].block.hits.insert(line);
        }
        let prefix: Vec<_> = query.split('/').skip(1).take(skipped).collect();
        assumed = Some(json!({"kind":"mount", "prefix":format!("/{}", prefix.join("/"))}));
    }
    if !query.is_empty() && !query.starts_with('/') {
        if nodes.iter().all(|s| s.block.hits.is_empty()) {
            // No text holds the query: the messages that read like it with their placeholders filled in. The one with
            // the most fixed text wins, so a general message does not stand beside the exact one.
            let best = nodes
                .iter()
                .filter(|s| !s.block.test)
                .flat_map(|s| s.block.near.iter().map(|n| n.0))
                .max();
            for s in &mut nodes {
                for (fixed, line) in std::mem::take(&mut s.block.near) {
                    if Some(fixed) == best {
                        s.block.hits.insert(line);
                    }
                }
            }
            if best.is_some() {
                assumed = Some(json!({"kind":"template"}));
            }
        }
        // A message kept in a constant is said by the code that uses the constant.
        if !carriers.is_empty() {
            let names: BTreeSet<_> = carriers.values().flatten().cloned().collect();
            let used = web::parse_files(&ws.source, &files, 32 * 1024 * 1024, |_, src, ext| {
                scan::uses(src, ext, &names)
            });
            for (file, lines) in used {
                for line in lines {
                    if let Some(i) = locate(&nodes, &index, &file, line) {
                        if !nodes[i].block.name.is_empty() {
                            nodes[i].block.hits.insert(line);
                        }
                    }
                }
            }
        }
    }
    // Reuse the desktop protocol checks for a query that names a message.
    if !query.is_empty()
        && !query.contains('/')
        && nodes
            .iter()
            .any(|s| s.file.ends_with(".cs") && !s.block.hits.is_empty())
    {
        let owners = files
            .iter()
            .enumerate()
            .filter(|(_, (_, e))| matches!(*e, "rs" | "cs"))
            .map(|(i, (f, _))| ((*f).into(), vec![i]))
            .collect();
        super::diagnostics::messages(
            &ws.source,
            &owners,
            &Default::default(),
            &mut links,
            &mut Default::default(),
        );
    }
    for link in links {
        if let (Some(from), Some(to)) = (
            locate(&nodes, &index, &link.file, link.line),
            locate(&nodes, &index, &link.target_file, link.target_line),
        ) {
            if from == to {
                continue;
            }
            edges.insert(Edge {
                from,
                to,
                kind: link.kind,
                label: link.label,
                line: link.line,
                target: link.target_line,
            });
        }
    }
    connect(&mut nodes, &mut edges, &mut limited);
    let mut last = None;
    for (pos, frame) in frames.iter().enumerate() {
        if frame["state"] != "found" {
            last = None;
            continue;
        }
        let line = frame["line"].as_u64().unwrap() as usize;
        let Some(file) = frame["file"].as_str().unwrap().strip_prefix(&prefix) else {
            continue;
        };
        if let Some(to) = locate(&nodes, &index, file, line) {
            nodes[to].frames.push(pos + 1);
            nodes[to].block.hits.insert(line);
            if let Some((from, prev)) = last {
                if from != to {
                    edges.insert(Edge {
                        from,
                        to,
                        kind: "frame",
                        label: String::new(),
                        line: prev,
                        target: line,
                    });
                }
            }
            last = Some((to, line));
        }
    }
    for s in &mut nodes {
        if !query.is_empty() && !query.starts_with('/') {
            for event in &s.block.events {
                if event.key.to_lowercase().contains(&query) {
                    s.block.hits.insert(event.line);
                }
            }
        }
    }
    let mut order = select(
        &nodes,
        &edges,
        raw.is_empty() && selected.is_empty(),
        &mut limited,
    );
    let implicated: BTreeSet<_> = order.iter().map(|&i| nodes[i].file).collect();
    for w in &history.warnings {
        if implicated.contains(w.changed.as_str()) && !implicated.contains(w.missing.as_str()) {
            for &i in index.get(w.missing.as_str()).into_iter().flatten() {
                if order.len() >= 512 {
                    limited = true;
                    break;
                }
                if !nodes[i].steps.is_empty() && !order.contains(&i) {
                    order.push(i)
                }
            }
        }
    }
    let chosen: BTreeSet<_> = order.iter().copied().collect();
    let mut links: Vec<_> = edges
        .into_iter()
        .filter(|e| chosen.contains(&e.from) && chosen.contains(&e.to))
        .collect();
    links.sort_by_key(|e| (e.kind != "frame", e.kind != "http"));
    limited |= links.len() > 2048;
    links.truncate(2048);
    let sites: Vec<_> = order
        .into_iter()
        .map(|i| {
            let s = &nodes[i];
            let b = &s.block;
            limited |= b.events.len() > 128 || b.hits.len() > 64;
            json!({
                "id":i, "file":format!("{prefix}{}",s.file), "symbol":b.name,
                "line":b.start, "steps":s.steps, "frames":s.frames,
                "events":b.events.iter().take(128).collect::<Vec<_>>(),
                "hits":b.hits.iter().take(64).collect::<Vec<_>>(),
                "recent":s.recent, "changed":s.changed, "hot":s.hot, "missing":s.missing
            })
        })
        .collect();
    if !prefix.is_empty() {
        history.recent = history
            .recent
            .into_iter()
            .map(|(f, n)| (format!("{prefix}{f}"), n))
            .collect();
        history.changed = history
            .changed
            .into_iter()
            .map(|f| format!("{prefix}{f}"))
            .collect();
        for w in &mut history.warnings {
            w.changed.insert_str(0, &prefix);
            w.missing.insert_str(0, &prefix);
        }
    }
    Ok(
        json!({"head":head,"nodes":sites,"edges":links,"history":history,"trace":trace,"scanned":scanned,"limited":limited,"commits":commits,"assumed":assumed}),
    )
}
#[cfg(test)]
mod tests;
