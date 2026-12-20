//! What each layer below the map shows: inside a step, a stage, a file or an interface, and around a function (what calls
//! it, grouped by step, and what it calls, with shared helpers and tests folded). Pure work on the map, the code index
//! (through `map_code::Graph`) and the files a layer reads; the window's path and the cache are the module's business.
use archmap_core::{MapDocument, Node, anchor_text::split_anchor};
use archmap_infra::i18n::say;
use archmap_infra::{
    facts::{End, Function, HandoffSite},
    first_map::{TestLocations, named_test, short},
    map_code::{Graph, Owners, in_repo},
};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    path::Path,
};

pub(super) struct Handoff {
    pub function: Function,
    pub via: BTreeSet<String>,
    pub guess: bool,
}

/// Function-value transfers are only exposed on the function layer.
pub(super) trait DrillGraph: Graph {
    fn handoffs_of(&self, key: &str) -> Result<(Vec<Handoff>, Vec<Handoff>), String>;
    fn annotations(&self, key: &str) -> Result<Value, String>;
}

impl DrillGraph for archmap_infra::facts::Index {
    fn annotations(&self, key: &str) -> Result<Value, String> {
        self.call_evidence(key, SIDE)
    }

    fn handoffs_of(&self, key: &str) -> Result<(Vec<Handoff>, Vec<Handoff>), String> {
        let (mut incoming, mut outgoing) = (BTreeMap::new(), BTreeMap::new());
        for edge in self.hands_off()? {
            let (side, other) = if edge.from == key {
                (&mut outgoing, &edge.to)
            } else if edge.to == key {
                (&mut incoming, &edge.from)
            } else {
                continue;
            };
            let (via, guess) = side
                .entry(other.as_str())
                .or_insert_with(|| (BTreeSet::new(), true));
            if !edge.via.is_empty() {
                via.insert(edge.via.clone());
            }
            *guess &= edge.site == HandoffSite::Dispatch;
        }
        let known = |side: BTreeMap<&str, (BTreeSet<String>, bool)>| {
            let mut functions = Vec::new();
            for (key, (via, guess)) in side {
                if let End::Known(function) = self.resolve(key)? {
                    functions.push(Handoff {
                        function,
                        via,
                        guess,
                    });
                }
            }
            Ok::<_, String>(functions)
        };
        Ok((known(incoming)?, known(outgoing)?))
    }
}

/// At most this many functions are drawn on each side of a function; the rest are counted.
pub(super) const SIDE: usize = 24;
/// A function called from at least this many places is a shared helper: it is folded, not drawn among the others.
pub(super) const COMMON: usize = 8;
/// At most this many lines of a function's source are sent for the side pane.
const SOURCE_LINES: u64 = 200;

/// The map as a layer sees it: its stages and modules, and where its code root is in the repository.
pub(super) struct MapPart<'a> {
    pub doc: &'a MapDocument,
    /// The code root relative to the repository, with forward slashes; empty when it is the repository itself.
    pub root: String,
}

impl MapPart<'_> {
    /// A map location's file, relative to the repository like the index's.
    fn file(&self, anchor_file: &str) -> String {
        in_repo(&self.root, anchor_file)
    }
    fn node(&self, id: &str) -> Option<&Node> {
        self.doc.nodes().find(|n| n.id == id)
    }
    pub(super) fn step_label(&self, id: &str) -> String {
        self.node(id)
            .map_or_else(|| id.to_owned(), |n| format!("{} {}", n.id, n.title))
    }
    /// A draft can remember which of several bodies the step actually used.
    /// If the chosen line has moved, leave the choice to the user. File and
    /// function views still expose every definition.
    fn step_matches(
        &self,
        g: &dyn Graph,
        node: &Node,
        anchor: &str,
    ) -> Result<Vec<Function>, String> {
        let (file, name) = split_anchor(anchor);
        let mut found = g.find(&self.file(file), name)?;
        if found.len() > 1
            && let Some(line) = node
                .extra
                .get("code_lines")
                .and_then(|v| v[anchor].as_u64())
        {
            let mut matches = found.iter().enumerate().filter(|(_, f)| f.line == line);
            if let (Some((i, _)), None) = (matches.next(), matches.next()) {
                return Ok(vec![found.swap_remove(i)]);
            }
        }
        Ok(found)
    }
    /// The functions a step's code locations name, in the map's order. A file alone names no function.
    fn step_functions(&self, g: &dyn Graph, node: &Node) -> Result<Vec<Function>, String> {
        let mut out = Vec::new();
        for anchor in &node.code {
            let (_, name) = split_anchor(anchor);
            if !name.is_empty() {
                out.extend(self.step_matches(g, node, anchor)?);
            }
        }
        Ok(out)
    }
}

/// Which steps own each function on a layer, worked out once per layer.
pub(super) fn owners(map: &MapPart, g: &dyn Graph) -> Result<Owners, String> {
    Owners::of_map(map.doc, &map.root, g)
}

struct SourceFile {
    lines: Vec<String>,
    tests: TestLocations,
}

/// What a layer tells about every function on it: the steps it belongs to, the interfaces its code names, and its lines.
/// Files are read once per layer.
pub(super) struct Ctx<'a> {
    pub(super) owners: &'a Owners,
    pub(super) repo: &'a Path,
    /// Each interface and the names the code calls it by (its `match`), three characters or longer.
    tokens: Vec<(String, Vec<String>)>,
    files: std::cell::RefCell<HashMap<String, Option<std::rc::Rc<SourceFile>>>>,
}

impl<'a> Ctx<'a> {
    pub(super) fn new(doc: &MapDocument, owners: &'a Owners, repo: &'a Path) -> Self {
        let tokens = doc
            .modules
            .iter()
            .map(|m| {
                let names = m
                    .extra
                    .get("match")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str);
                (
                    m.id.clone(),
                    names
                        .filter(|t| t.chars().count() >= 3)
                        .map(str::to_owned)
                        .collect::<Vec<_>>(),
                )
            })
            .filter(|(_, names)| !names.is_empty())
            .collect();
        Self {
            owners,
            repo,
            tokens,
            files: Default::default(),
        }
    }

    fn file(&self, file: &str) -> Option<std::rc::Rc<SourceFile>> {
        self.files
            .borrow_mut()
            .entry(file.to_owned())
            .or_insert_with(|| {
                std::fs::read_to_string(self.repo.join(file))
                    .ok()
                    .map(|text| {
                        std::rc::Rc::new(SourceFile {
                            tests: TestLocations::new(file, &text),
                            lines: text.lines().map(str::to_owned).collect(),
                        })
                    })
            })
            .clone()
    }

    fn is_test(&self, f: &Function) -> bool {
        named_test(f)
            || (matches!(
                f.file.rsplit('.').next(),
                Some("rs" | "cs" | "py" | "java" | "kt")
            ) && self
                .file(&f.file)
                .is_some_and(|file| file.tests.contains(&file.lines, f.line)))
    }

    /// The lines of a function, first and last included.
    fn body(&self, f: &Function) -> Vec<String> {
        let Some(file) = self.file(&f.file) else {
            return Vec::new();
        };
        let lines = &file.lines;
        let first = f.line.max(1) as usize - 1;
        let last = (f.end_line.max(f.line) as usize).min(lines.len());
        lines
            .get(first..last)
            .map(<[String]>::to_vec)
            .unwrap_or_default()
    }

    /// Interfaces whose names appear in a function's code, outside comment lines.
    fn uses(&self, f: &Function) -> Vec<String> {
        if self.tokens.is_empty() {
            return Vec::new();
        }
        let body: Vec<_> = self
            .body(f)
            .into_iter()
            .filter(|l| {
                let t = l.trim_start();
                !(t.starts_with("//")
                    || t.starts_with('#')
                    || t.starts_with("/*")
                    || t.starts_with('*'))
            })
            .collect();
        let word = |line: &str, token: &str| {
            line.match_indices(token).any(|(at, _)| {
                let before = line[..at].chars().next_back();
                let after = line[at + token.len()..].chars().next();
                let part = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
                !part(before) && !part(after)
            })
        };
        self.tokens
            .iter()
            .filter(|(_, names)| body.iter().any(|line| names.iter().any(|t| word(line, t))))
            .map(|(id, _)| id.clone())
            .collect()
    }

    pub(super) fn function(&self, f: &Function) -> Value {
        let steps = self.owners.of(f);
        json!({
            "name": f.name, "short": short(&f.name), "file": f.file, "line": f.line, "endLine": f.end_line,
            "kind": f.kind, "linked": f.linked, "steps": steps, "test": self.is_test(f), "modules": self.uses(f),
        })
    }

    /// The lines of a function, for the side pane. Long functions are cut and say so.
    pub(super) fn source(&self, f: &Function) -> Value {
        if self.file(&f.file).is_none() {
            return Value::Null;
        }
        let first = f.line.max(1);
        let last = f.end_line.max(first);
        let shown = last.min(first + SOURCE_LINES - 1);
        let body = self.body(f);
        let lines: Vec<_> = body.iter().take((shown - first + 1) as usize).collect();
        json!({"first": first, "lines": lines, "cut": shown < last})
    }
}

/// Calls among a set of functions, as pairs of their positions.
fn calls_among(g: &dyn Graph, functions: &[Function]) -> Result<Vec<[usize; 2]>, String> {
    let at: HashMap<&str, usize> = functions
        .iter()
        .enumerate()
        .map(|(i, f)| (f.key.as_str(), i))
        .collect();
    let mut out = Vec::new();
    for (i, f) in functions.iter().enumerate() {
        if !f.linked {
            continue;
        }
        let (_, callees) = g.calls_of(&f.key)?;
        for callee in callees {
            if let End::Known(c) = callee
                && let Some(&j) = at.get(c.key.as_str())
                && j != i
            {
                out.push([i, j]);
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    Ok(out)
}

fn step_layer(map: &MapPart, g: &dyn Graph, ctx: &Ctx, id: &str) -> Result<Value, String> {
    let node = map
        .node(id)
        .ok_or(say("drill-layers-step-no-longer-on", &[]))?;
    let (mut drawn, mut entries, mut files) = (Vec::new(), Vec::new(), Vec::new());
    for anchor in &node.code {
        let (file, name) = split_anchor(anchor);
        let file = map.file(file);
        if name.is_empty() {
            files.push(json!({"file": file, "functions": g.functions_in(&file)?.len()}));
            continue;
        }
        let found = map.step_matches(g, node, anchor)?;
        match found.as_slice() {
            [] => entries.push(json!({"found": "none", "name": name, "file": file})),
            [one] => {
                entries.push(json!({"found": "one", "at": drawn.len()}));
                drawn.push(one.clone());
            }
            many => entries.push(json!({
                "found": "many", "name": name, "file": file,
                "candidates": many.iter().map(|f| ctx.function(f)).collect::<Vec<_>>(),
            })),
        }
    }
    Ok(json!({
        "kind": "step", "id": node.id, "title": node.title,
        "functions": drawn.iter().map(|f| ctx.function(f)).collect::<Vec<_>>(),
        "calls": calls_among(g, &drawn)?,
        "entries": entries, "files": files,
    }))
}

fn stage_layer(map: &MapPart, g: &dyn Graph, ctx: &Ctx, id: &str) -> Result<Value, String> {
    let stage = map
        .doc
        .stages
        .iter()
        .find(|s| s.id == id)
        .ok_or(say("drill-layers-stage-no-longer-on", &[]))?;
    let mut functions = Vec::new();
    let mut steps = Vec::new();
    for node in &stage.nodes {
        let mine = map.step_functions(g, node)?;
        steps.push(json!({"id": node.id, "title": node.title, "from": functions.len(), "count": mine.len()}));
        functions.extend(mine);
    }
    // A long stage draws as many functions as a file does; the rest are counted, and each step still shows all of its own.
    let more = functions.len().saturating_sub(SIDE * 2);
    functions.truncate(SIDE * 2);
    Ok(json!({
        "kind": "stage", "id": stage.id, "title": stage.name, "steps": steps,
        "functions": functions.iter().map(|f| ctx.function(f)).collect::<Vec<_>>(),
        "calls": calls_among(g, &functions)?, "more": more,
    }))
}

fn file_layer(g: &dyn Graph, ctx: &Ctx, file: &str) -> Result<Value, String> {
    let mut functions = g.functions_in(file)?;
    let more = functions.len().saturating_sub(SIDE * 2);
    functions.truncate(SIDE * 2);
    Ok(json!({
        "kind": "file", "file": file,
        "functions": functions.iter().map(|f| ctx.function(f)).collect::<Vec<_>>(),
        "calls": calls_among(g, &functions)?, "more": more,
    }))
}

/// Where an interface is used: the window passes the places it already knows (a step, how, and a file and line when
/// the map found the use in code). A use with a line becomes the function around it; one without stands for the step.
fn module_layer(map: &MapPart, g: &dyn Graph, ctx: &Ctx, target: &Value) -> Result<Value, String> {
    let id = target["id"].as_str().unwrap_or_default();
    let module = map
        .doc
        .modules
        .iter()
        .find(|m| m.id == id)
        .ok_or(say("drill-layers-interface-no-longer-on", &[]))?;
    let mut by_step: BTreeMap<String, (String, Vec<Function>)> = BTreeMap::new();
    for usage in target["uses"].as_array().into_iter().flatten() {
        let step = usage["step"].as_str().unwrap_or_default().to_owned();
        let how = usage["how"].as_str().unwrap_or("用").to_owned();
        let mut found = Vec::new();
        if let Some((file, line)) = usage["at"].as_str().and_then(|at| at.rsplit_once(':'))
            && let Ok(line) = line.parse::<u64>()
        {
            found.extend(
                g.functions_in(&map.file(file))?
                    .into_iter()
                    .filter(|f| f.line <= line && line <= f.end_line.max(f.line))
                    .min_by_key(|f| f.end_line.saturating_sub(f.line)),
            );
        }
        if found.is_empty()
            && let Some(node) = map.node(&step)
        {
            found = map.step_functions(g, node)?;
        }
        let entry = by_step.entry(step).or_insert_with(|| (how, Vec::new()));
        for f in found {
            if !entry.1.contains(&f) {
                entry.1.push(f);
            }
        }
    }
    let order: HashMap<&str, usize> = map
        .doc
        .nodes()
        .enumerate()
        .map(|(i, n)| (n.id.as_str(), i))
        .collect();
    let mut uses: Vec<_> = by_step.into_iter().collect();
    uses.sort_by_key(|(step, _)| order.get(step.as_str()).copied().unwrap_or(usize::MAX));
    Ok(json!({
        "kind": "module", "id": module.id, "title": module.name,
        "uses": uses.iter().map(|(step, (how, functions))| json!({
            "step": step, "title": map.step_label(step), "how": how,
            "functions": functions.iter().map(|f| ctx.function(f)).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
    }))
}

/// One side of a function: drawn functions, folded ones, and what is only counted.
#[derive(Default)]
struct Side {
    drawn: Vec<Value>,
    common: Vec<Value>,
    tests: Vec<Value>,
    maybe: Vec<Value>,
    outside: usize,
    more: usize,
}

impl Side {
    fn json(self, grouped: bool, map: &MapPart) -> Value {
        // Callers are grouped by the step they belong to, in the map's order; then those not on the map.
        let groups = if grouped {
            let order: HashMap<&str, usize> = map
                .doc
                .nodes()
                .enumerate()
                .map(|(i, n)| (n.id.as_str(), i))
                .collect();
            let mut groups: BTreeMap<(usize, String), Vec<Value>> = BTreeMap::new();
            for f in self.drawn {
                let step = f["steps"][0].as_str().unwrap_or_default().to_owned();
                let rank = order.get(step.as_str()).copied().unwrap_or(usize::MAX);
                groups.entry((rank, step)).or_default().push(f);
            }
            groups
                .into_iter()
                .map(|((_, step), functions)| {
                    let title = if step.is_empty() {
                        say("drill-layers-not-on-map", &[]).to_owned()
                    } else {
                        map.step_label(&step)
                    };
                    json!({"step": step, "title": title, "functions": functions})
                })
                .collect::<Vec<_>>()
        } else {
            vec![json!({"step": "", "title": "", "functions": self.drawn})]
        };
        json!({
            "groups": groups, "common": self.common, "tests": self.tests, "maybe": self.maybe,
            "outside": self.outside, "more": self.more,
        })
    }
}

fn function_layer(
    map: &MapPart,
    g: &dyn DrillGraph,
    ctx: &Ctx,
    target: &Value,
) -> Result<Value, String> {
    let file = target["file"].as_str().unwrap_or_default();
    let name = target["name"].as_str().unwrap_or_default();
    let line = target["line"].as_u64().unwrap_or(0);
    // A name can be defined more than once in a file; the one nearest the line the person chose is meant.
    let center = g
        .find(file, name)?
        .into_iter()
        .min_by_key(|f| f.line.abs_diff(line))
        .ok_or(say("drill-layers-function-can-t-be", &[]))?;
    let mut layer = json!({
        "kind": "function", "function": ctx.function(&center), "source": ctx.source(&center),
    });
    if !center.linked {
        layer["unlinked"] = true.into();
        return Ok(layer);
    }
    let (incoming, outgoing) = g.handoffs_of(&center.key)?;
    let evidence = g.annotations(&center.key)?;
    if !evidence.is_null() {
        layer["callEvidence"] = evidence;
    }
    let (mut callers, callees) = g.calls_of(&center.key)?;
    // When more call it than fit, the callers on the map are drawn first, in the map's order.
    let order: HashMap<&str, usize> = map
        .doc
        .nodes()
        .enumerate()
        .map(|(i, n)| (n.id.as_str(), i))
        .collect();
    let rank = |f: &Function| {
        ctx.owners
            .of(f)
            .iter()
            .filter_map(|s| order.get(s.as_str()))
            .min()
            .copied()
            .unwrap_or(usize::MAX)
    };
    for (side, mut functions) in [("handedFrom", incoming), ("handsTo", outgoing)] {
        functions.sort_by(|a, b| {
            let (a, b) = (&a.function, &b.function);
            (rank(a), &a.file, a.line, &a.key).cmp(&(rank(b), &b.file, b.line, &b.key))
        });
        let mut drawn = Vec::new();
        let mut tests = Vec::new();
        let mut more = 0;
        for handoff in functions {
            let f = &handoff.function;
            if f.key == center.key {
                continue;
            }
            let list = if ctx.is_test(f) {
                &mut tests
            } else if drawn.len() < SIDE {
                &mut drawn
            } else {
                more += 1;
                continue;
            };
            let mut card = ctx.function(f);
            card["via"] = json!(handoff.via);
            card["guess"] = handoff.guess.into();
            list.push(card);
        }
        layer[side] = drawn.into();
        layer[format!("{side}Tests")] = tests.into();
        layer[format!("{side}More")] = more.into();
    }
    callers.sort_by_key(|end| match end {
        End::Known(f) => rank(f),
        _ => usize::MAX,
    });
    let mut left = Side::default();
    for end in callers {
        match end {
            End::Known(f) if f.key == center.key => {}
            End::Known(f) if ctx.is_test(&f) => left.tests.push(ctx.function(&f)),
            End::Known(f) if left.drawn.len() < SIDE => left.drawn.push(ctx.function(&f)),
            End::Known(_) => left.more += 1,
            End::Ambiguous(many) => left.maybe.push(json!(
                many.iter().map(|f| ctx.function(f)).collect::<Vec<_>>()
            )),
            End::Outside(_) => left.outside += 1,
        }
    }
    let mut right = Side::default();
    let mut known = Vec::new();
    for end in callees {
        match end {
            End::Known(f) if f.key == center.key => {}
            End::Known(f) if ctx.is_test(&f) => right.tests.push(ctx.function(&f)),
            End::Known(f) => known.push(f),
            End::Ambiguous(many) => right.maybe.push(json!(
                many.iter().map(|f| ctx.function(f)).collect::<Vec<_>>()
            )),
            End::Outside(_) => right.outside += 1,
        }
    }
    // What it calls in its own file first, then elsewhere, each in source order.
    known.sort_by_key(|f| (f.file != center.file, f.file.clone(), f.line));
    for f in known {
        if g.callers_count(&f.key)? >= COMMON {
            right.common.push(ctx.function(&f));
        } else if right.drawn.len() < SIDE {
            right.drawn.push(ctx.function(&f));
        } else {
            right.more += 1;
        }
    }
    layer["callers"] = left.json(true, map);
    layer["callees"] = right.json(false, map);
    Ok(layer)
}

/// What one place on the path is called in the path bar.
pub(super) fn label(map: &MapPart, target: &Value) -> String {
    let id = target["id"].as_str().unwrap_or_default();
    match target["kind"].as_str() {
        Some("step") => map.step_label(id),
        Some("stage") => map
            .doc
            .stages
            .iter()
            .find(|s| s.id == id)
            .map_or_else(|| id.to_owned(), |s| format!("{} {}", s.id, s.name)),
        Some("module") => map
            .doc
            .modules
            .iter()
            .find(|m| m.id == id)
            .map_or_else(|| id.to_owned(), |m| m.name.clone()),
        Some("file") => {
            let file = target["file"].as_str().unwrap_or_default();
            file.rsplit('/').next().unwrap_or(file).to_owned()
        }
        Some("function") => short(target["name"].as_str().unwrap_or_default()),
        _ => String::new(),
    }
}

/// One layer, for the last place on the path.
pub(super) fn layer(
    map: &MapPart,
    g: &dyn DrillGraph,
    ctx: &Ctx,
    target: &Value,
) -> Result<Value, String> {
    let id = target["id"].as_str().unwrap_or_default();
    match target["kind"].as_str() {
        Some("step") => step_layer(map, g, ctx, id),
        Some("stage") => stage_layer(map, g, ctx, id),
        Some("file") => file_layer(g, ctx, target["file"].as_str().unwrap_or_default()),
        Some("module") => module_layer(map, g, ctx, target),
        Some("function") => function_layer(map, g, ctx, target),
        _ => Err(say("drill-layers-level-isn-t-recognized", &[])),
    }
}
