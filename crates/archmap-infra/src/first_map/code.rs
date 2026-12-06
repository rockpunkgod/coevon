//! The code as a first map sees it: the functions that can become steps (functions, methods and constructors outside
//! tests and set-aside folders), the calls between them, how many there are per file, and what the scanner recognised on
//! them: entry points and execution contexts, which also decide a stage's lane.
use super::{
    aside::{is_test_function, why},
    input::Input,
    names::{last_segment_dot, short},
};
use crate::facts::Function;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Steps are made from these kinds of definition, as the index names them.
const CALLABLE: [&str; 3] = ["function", "method", "constructor"];
/// Names an entry point has in many languages.
const MAIN: [&str; 6] = ["main", "Main", "WinMain", "wWinMain", "wmain", "app_main"];
/// Scanner contexts that make an execution lane, with the lane's id and name.
const LANES: [(&str, &str, &str); 6] = [
    ("中断", "isr", "中断"),
    ("中断回调", "isr", "中断"),
    ("任务/线程", "task", "任务和线程"),
    ("定时", "timer", "定时"),
    ("帧循环", "frame", "帧循环"),
    ("宿主扩展点", "host", "宿主扩展点"),
];

/// The functions that can become steps, by index; everything below refers to them by that index.
pub(super) struct Code<'a> {
    pub defs: Vec<&'a Function>,
    by_file: HashMap<&'a str, Vec<usize>>,
    pub callers: Vec<Vec<usize>>,
    /// In file and line order.
    pub callees: Vec<Vec<usize>>,
    /// Calls between files, counted: what puts small parts together.
    pub file_calls: HashMap<(String, String), usize>,
    /// How many functions each file has.
    pub weights: BTreeMap<String, usize>,
    /// What the scanner recognised each function as (入口, 中断 …).
    pub contexts: Vec<BTreeSet<&'a str>>,
    /// Entry points: recognised as one, or named like one.
    pub entries: Vec<usize>,
}

impl<'a> Code<'a> {
    pub fn new(input: &'a Input) -> Self {
        let defs: Vec<&Function> = input
            .definitions
            .iter()
            .filter(|f| CALLABLE.contains(&f.kind.as_str()) && !f.file.is_empty() && f.line > 0)
            .filter(|f| {
                why(&f.file, &input.others).is_none()
                    && !is_test_function(f)
                    && !input.tests.contains(&f.key)
            })
            .collect();
        let mut weights: BTreeMap<String, usize> = BTreeMap::new();
        for f in &defs {
            *weights.entry(f.file.clone()).or_default() += 1;
        }
        let mut by_key: HashMap<&str, usize> = HashMap::new();
        let mut by_file: HashMap<&str, Vec<usize>> = HashMap::new();
        for (i, f) in defs.iter().enumerate() {
            by_key.entry(f.key.as_str()).or_insert(i);
            by_file.entry(f.file.as_str()).or_default().push(i);
        }
        let n = defs.len();
        let (mut callers, mut callees) = (vec![Vec::new(); n], vec![Vec::new(); n]);
        let mut file_calls: HashMap<(String, String), usize> = HashMap::new();
        for (a, b) in &input.calls {
            if let (Some(&x), Some(&y)) = (by_key.get(a.as_str()), by_key.get(b.as_str())) {
                if x != y && !callees[x].contains(&y) {
                    callees[x].push(y);
                    callers[y].push(x);
                    *file_calls
                        .entry((defs[x].file.clone(), defs[y].file.clone()))
                        .or_default() += 1;
                }
            }
        }
        for list in callees.iter_mut() {
            list.sort_by_key(|&i| (defs[i].file.clone(), defs[i].line));
        }
        let mut code = Self {
            defs,
            by_file,
            callers,
            callees,
            file_calls,
            weights,
            contexts: vec![BTreeSet::new(); n],
            entries: Vec::new(),
        };
        for (kind, file, line) in &input.contexts {
            if let Some(i) = code.around(file, *line) {
                code.contexts[i].insert(kind.as_str());
            }
        }
        code.entries = (0..n)
            .filter(|&i| {
                code.contexts[i].contains("入口")
                    || MAIN.contains(&last_segment_dot(&code.defs[i].name))
            })
            .collect();
        code
    }

    pub fn len(&self) -> usize {
        self.defs.len()
    }

    /// The function a line belongs to: the innermost one around it.
    pub fn around(&self, file: &str, line: u64) -> Option<usize> {
        let defs = &self.defs;
        self.by_file
            .get(file)?
            .iter()
            .copied()
            .filter(|&i| defs[i].line <= line && line <= defs[i].end_line.max(defs[i].line))
            .min_by_key(|&i| defs[i].end_line.saturating_sub(defs[i].line))
    }

    /// A function's code location as the map writes it.
    pub fn anchor(&self, i: usize) -> String {
        format!("{}:{}", self.defs[i].file, short(&self.defs[i].name))
    }

    /// The lane most of these functions run in, when the scanner recognised one; otherwise the main program's.
    pub fn lane(&self, picks: &[usize]) -> &'static str {
        let mut votes: BTreeMap<&'static str, usize> = BTreeMap::new();
        for &i in picks {
            if let Some((_, id, _)) = LANES.iter().find(|(k, _, _)| self.contexts[i].contains(k)) {
                *votes.entry(*id).or_default() += 1;
            }
        }
        votes
            .iter()
            .max_by_key(|(_, v)| **v)
            .filter(|(_, v)| **v * 2 > picks.len())
            .map_or("main", |(k, _)| *k)
    }
}

/// The lanes the stages use, in a fixed order, as the map lists them.
pub(super) fn lanes(used: &BTreeSet<&str>) -> Vec<Value> {
    std::iter::once(("main", "主程序"))
        .chain(LANES.iter().map(|(_, id, label)| (*id, *label)))
        .filter(|(id, _)| used.contains(id))
        .fold(Vec::new(), |mut out: Vec<(&str, &str)>, l| {
            if !out.iter().any(|(id, _)| *id == l.0) {
                out.push(l);
            }
            out
        })
        .into_iter()
        .map(|(id, label)| json!({"id": id, "label": label}))
        .collect()
}
