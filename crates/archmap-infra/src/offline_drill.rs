//! What a shared page carries to go below the map without the code index: the functions the map's code is made of (a
//! short name, a file and its lines), the calls among them, and which steps name which. The page draws a step's
//! functions and, around any function, what calls it and what it calls, by the window's rules (`map_code`).
//!
//! It is columnar to stay small: one array per field and positions instead of the index's keys. A large project would
//! make the page too heavy, so past a budget the page carries only the functions the steps name and their nearest
//! callers and callees, and counts the rest.
use crate::{
    facts::Function,
    first_map::{set_aside, short},
    map_code::{in_map, in_repo, is_test, step_matches, Graph, COMMON, SIDE},
};
use archmap_core::{anchor_text::split_anchor, MapDocument};
use serde_json::{json, Map, Value};
use std::collections::{BTreeSet, HashMap};

/// How much of the code a page carries. With at most `full_functions` functions and `full_calls` calls among them it
/// carries them all; past either, the functions the steps name and at most `side` callers and `side` callees of each.
#[derive(Clone, Debug)]
pub struct DrillBudget {
    pub full_functions: usize,
    pub full_calls: usize,
    pub side: usize,
}

impl Default for DrillBudget {
    fn default() -> Self {
        Self {
            full_functions: 25_000,
            full_calls: 120_000,
            side: SIDE,
        }
    }
}

/// Steps are made of these kinds of definition, as the index names them; the same as a first map's.
const CALLABLE: [&str; 3] = ["function", "method", "constructor"];

/// A definition's identity: the index's key alone can be shared by several definitions.
fn id(f: &Function) -> (&str, &str, u64) {
    (f.key.as_str(), f.file.as_str(), f.line)
}

/// The drill data for a page. `defs` and `pairs` are the index's definitions and calls between them
/// (`Index::definitions`, `Index::call_pairs`); `g` says which functions a code location names, as it does for the window.
/// `root` is the map's code root relative to the repository: files in the page are relative to it, as the map writes
/// them, so the page holds no absolute path.
///
/// Counted are functions, methods and constructors with a line, outside tests and outside the folders a first map sets
/// aside (examples, other people's code, generated code); a function a step names is always carried.
pub fn offline_drill(
    doc: &MapDocument,
    root: &str,
    defs: &[Function],
    pairs: &[(String, String)],
    g: &dyn Graph,
    budget: &DrillBudget,
) -> Result<Value, String> {
    // What each step names, in the map's order, and the code locations that name nothing the code has (any more).
    let mut named: Vec<(&str, Vec<Function>)> = Vec::new();
    let mut gone: Vec<(&str, Vec<&str>)> = Vec::new();
    // Files steps name whole, relative to the repository like the index's.
    let mut whole: BTreeSet<String> = BTreeSet::new();
    for node in doc.nodes() {
        let mut mine = Vec::new();
        let mut lost = Vec::new();
        for anchor in &node.code {
            let (file, name) = split_anchor(anchor);
            if name.is_empty() {
                whole.insert(in_repo(root, file));
                continue;
            }
            let found = step_matches(g, root, node, anchor)?;
            if found.is_empty() {
                lost.push(anchor.as_str());
            }
            for f in found {
                if !mine.iter().any(|m: &Function| id(m) == id(&f)) {
                    mine.push(f);
                }
            }
        }
        named.push((node.id.as_str(), mine));
        if !lost.is_empty() {
            gone.push((node.id.as_str(), lost));
        }
    }

    // The table: counted definitions and everything a step names, once each, in file and line order.
    let counted = defs.iter().filter(|f| {
        CALLABLE.contains(&f.kind.as_str())
            && f.line > 0
            && !f.file.is_empty()
            && !is_test(f)
            && set_aside(&in_map(root, &f.file)).is_none()
    });
    let mut table: Vec<&Function> = Vec::new();
    let mut seen = BTreeSet::new();
    for f in counted.chain(named.iter().flat_map(|(_, fs)| fs)) {
        if seen.insert(id(f)) {
            table.push(f);
        }
    }
    let order = |f: &Function| (in_map(root, &f.file), f.line, f.name.clone(), f.key.clone());
    table.sort_by_cached_key(|f| order(f));
    let at: HashMap<(&str, &str, u64), usize> =
        table.iter().enumerate().map(|(i, f)| (id(f), i)).collect();

    // Calls by position. A key several definitions share goes to the first of them, as on a first map.
    let mut by_key: HashMap<&str, usize> = HashMap::new();
    for (i, f) in table.iter().enumerate() {
        by_key.entry(f.key.as_str()).or_insert(i);
    }
    let unique: BTreeSet<(&str, &str)> = pairs
        .iter()
        .filter(|(a, b)| a != b)
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    // How many places call a function, counting every caller the index knows (tests and set-aside code too): what
    // makes it a shared helper.
    let mut called_by: HashMap<&str, usize> = HashMap::new();
    let n = table.len();
    let (mut callers, mut callees) = (vec![Vec::new(); n], vec![Vec::new(); n]);
    let mut calls = 0usize;
    for &(a, b) in &unique {
        *called_by.entry(b).or_default() += 1;
        if let (Some(&x), Some(&y)) = (by_key.get(a), by_key.get(b)) {
            if x != y {
                callees[x].push(y);
                callers[y].push(x);
                calls += 1;
            }
        }
    }

    let own: Vec<(&str, Vec<usize>)> = named
        .iter()
        .map(|(step, fs)| {
            (
                *step,
                fs.iter().filter_map(|f| at.get(&id(f)).copied()).collect(),
            )
        })
        .collect();
    let full = n <= budget.full_functions && calls <= budget.full_calls;
    let keep: Vec<usize> = if full {
        (0..n).collect()
    } else {
        near(&table, &own, &whole, &callers, &callees, root, budget.side)
    };

    // Positions in the page: the kept functions, still in file and line order.
    let mut page_at = vec![usize::MAX; n];
    for (k, &i) in keep.iter().enumerate() {
        page_at[i] = k;
    }
    let mut files: Vec<String> = Vec::new();
    let mut file_at: HashMap<String, usize> = HashMap::new();
    let (mut names, mut file_of, mut lines, mut ends, mut out_calls, mut degree) =
        (vec![], vec![], vec![], vec![], vec![], vec![]);
    let mut cut = Map::new();
    for (k, &i) in keep.iter().enumerate() {
        let f = table[i];
        let file = in_map(root, &f.file);
        let next = files.len();
        let fi = *file_at.entry(file.clone()).or_insert_with(|| {
            files.push(file);
            next
        });
        names.push(short(&f.name));
        file_of.push(fi);
        lines.push(f.line);
        ends.push(f.end_line.max(f.line));
        // What it calls in its own file first, then elsewhere, each in source order (the table's order).
        let mut mine: Vec<(bool, usize)> = callees[i]
            .iter()
            .filter(|&&j| page_at[j] != usize::MAX)
            .map(|&j| (table[j].file != f.file, page_at[j]))
            .collect();
        mine.sort_unstable();
        let shown_in = callers[i]
            .iter()
            .filter(|&&j| page_at[j] != usize::MAX)
            .count();
        let (more_in, more_out) = (callers[i].len() - shown_in, callees[i].len() - mine.len());
        if more_in + more_out > 0 {
            cut.insert(k.to_string(), json!([more_in, more_out]));
        }
        out_calls.push(mine.into_iter().map(|(_, j)| j).collect::<Vec<_>>());
        degree.push(called_by.get(f.key.as_str()).copied().unwrap_or(0));
    }
    let mut owned = Map::new();
    for (step, list) in &own {
        let mut mine: Vec<usize> = Vec::new();
        for &i in list {
            if !mine.contains(&page_at[i]) {
                mine.push(page_at[i]);
            }
        }
        if !mine.is_empty() {
            owned.insert((*step).to_owned(), json!(mine));
        }
    }
    let mut out = json!({
        "v": 1, "mode": if full { "full" } else { "near" }, "side": budget.side, "common": COMMON,
        "files": files, "n": names, "f": file_of, "l": lines, "e": ends, "c": out_calls, "deg": degree,
        "own": owned,
    });
    if !full {
        out["cut"] = Value::Object(cut);
    }
    if !gone.is_empty() {
        out["gone"] = gone
            .into_iter()
            .map(|(step, anchors)| (step.to_owned(), json!(anchors)))
            .collect::<Map<_, _>>()
            .into();
    }
    Ok(out)
}

/// The functions a large project's page keeps: those the steps name, and of each at most `side` callers (those on the
/// map first, in the map's order, then by file and line) and `side` callees (its own file first, then by file and
/// line); and of each file a step names whole, as many functions as the page draws for a file. In the table's order,
/// so the page reads the same every time.
fn near(
    table: &[&Function],
    own: &[(&str, Vec<usize>)],
    whole: &BTreeSet<String>,
    callers: &[Vec<usize>],
    callees: &[Vec<usize>],
    root: &str,
    side: usize,
) -> Vec<usize> {
    // The first step that names each function, by the map's order.
    let mut rank = vec![usize::MAX; table.len()];
    for (r, (_, list)) in own.iter().enumerate() {
        for &i in list {
            rank[i] = rank[i].min(r);
        }
    }
    let place = |j: usize| (in_map(root, &table[j].file), table[j].line, j);
    let mut keep: BTreeSet<usize> = own.iter().flat_map(|(_, l)| l.iter().copied()).collect();
    for i in keep.clone() {
        let mut from = callers[i].clone();
        from.sort_by_cached_key(|&j| (rank[j], place(j)));
        let mut to = callees[i].clone();
        to.sort_by_cached_key(|&j| (table[j].file != table[i].file, place(j)));
        keep.extend(from.into_iter().take(side).chain(to.into_iter().take(side)));
    }
    let mut in_file: HashMap<&str, usize> = HashMap::new();
    for (i, f) in table.iter().enumerate() {
        if whole.contains(&f.file) {
            let drawn = in_file.entry(f.file.as_str()).or_default();
            if *drawn < side * 2 {
                *drawn += 1;
                keep.insert(i);
            }
        }
    }
    keep.into_iter().collect()
}

#[cfg(test)]
mod tests;
