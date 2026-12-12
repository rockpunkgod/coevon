//! The code as a first map sees it: the functions that can become steps (functions, methods and constructors outside
//! tests and set-aside folders), the calls between them, how many there are per file, and what the scanner recognised on
//! them: entry points and execution contexts, which also decide a stage's lane.
use super::{
    aside::{is_test_function, why},
    input::Input,
    names::{last_segment_dot, short},
};
use crate::facts::Function;
use regex::Regex;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::{cmp::Reverse, sync::LazyLock};

/// Steps are made from these kinds of definition, as the index names them.
const CALLABLE: [&str; 3] = ["function", "method", "constructor"];
/// Names an entry point has in many languages.
const MAIN: [&str; 6] = ["main", "Main", "WinMain", "wWinMain", "wmain", "app_main"];
/// Scanner contexts that make an execution lane, with the lane's id.
const LANES: [(&str, &str); 6] = [
    ("中断", "isr"),
    ("中断回调", "isr"),
    ("任务/线程", "task"),
    ("定时", "timer"),
    ("帧循环", "frame"),
    ("宿主扩展点", "host"),
];

/// The functions that can become steps, by index; everything below refers to them by that index.
pub(super) struct Code<'a> {
    pub defs: Vec<&'a Function>,
    pub input: &'a Input,
    /// Selected only for a program without an ordinary entry point.
    pub start: Option<usize>,
    pub by_key: HashMap<&'a str, usize>,
    by_file: HashMap<&'a str, Vec<usize>>,
    /// Graph used to rank and group steps. Recovered direct calls are added back in step descriptions.
    pub callers: Vec<Vec<usize>>,
    /// In file and line order.
    pub callees: Vec<Vec<usize>>,
    /// Only the additional direct edges needed when describing a selected step.
    pub extra_callers: HashMap<usize, Vec<usize>>,
    pub extra_callees: HashMap<usize, Vec<usize>>,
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
        let mut extra_callers = HashMap::<_, Vec<_>>::new();
        let mut extra_callees = HashMap::<_, Vec<_>>::new();
        for pair @ (from, to) in &input.calls {
            let (Some(&x), Some(&y)) = (by_key.get(from.as_str()), by_key.get(to.as_str())) else {
                continue;
            };
            if x == y {
                continue;
            }
            if input.adapter_calls.contains(pair) {
                extra_callers.entry(y).or_default().push(x);
                extra_callees.entry(x).or_default().push(y);
            } else if !callees[x].contains(&y) {
                callees[x].push(y);
                callers[y].push(x);
                *file_calls
                    .entry((defs[x].file.clone(), defs[y].file.clone()))
                    .or_default() += 1;
            }
        }
        for list in &mut callees {
            list.sort_by_key(|&i| (defs[i].file.as_str(), defs[i].line));
        }
        let mut code = Self {
            extra_callers,
            extra_callees,
            input,
            start: None,
            defs,
            by_file,
            by_key,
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
        static STRONG: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^(HAL_\w+Callback|\w+_irq_handler|\w+(?:Isr|ISR))$").unwrap()
        });
        static WEAK: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^\w+_(?:cb|callback)$|^\w+Callback$").unwrap());
        // Traverse only interrupt-to-callback chains. Cycles without a seed stay unmarked.
        let mut keep = vec![false; n];
        let mut queue = Vec::new();
        for (i, kept) in keep.iter_mut().enumerate() {
            let name = last_segment_dot(&code.defs[i].name);
            *kept = code.contexts[i].contains("中断回调") && STRONG.is_match(name);
            if *kept || code.contexts[i].contains("中断") || crate::scanner::TIMER.is_match(name)
            {
                queue.push(i);
            }
        }
        while let Some(caller) = queue.pop() {
            for &i in &code.callees[caller] {
                if !keep[i]
                    && code.contexts[i].contains("中断回调")
                    && WEAK.is_match(last_segment_dot(&code.defs[i].name))
                {
                    keep[i] = true;
                    queue.push(i);
                }
            }
        }
        for (contexts, kept) in code.contexts.iter_mut().zip(keep) {
            if !kept {
                contexts.remove("中断回调");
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

    pub fn select_start(&self, valid: &mut dyn FnMut(&str) -> bool) -> Option<usize> {
        if let Some(&i) = self
            .input
            .preferred_start
            .as_deref()
            .and_then(|key| self.by_key.get(key))
        {
            if valid(&self.anchor(i)) {
                return Some(i);
            }
        }
        // Test and set-aside code is already excluded from defs. Build tools can have
        // their own stages, but do not determine the implementation language of the project.
        let mut c = 0;
        let mut other = 0;
        for f in &self.defs {
            if f.file
                .split('/')
                .any(|part| matches!(part, "scripts" | "tools" | "tool" | "build"))
            {
                continue;
            }
            if f.file.ends_with(".c") || f.file.ends_with(".h") {
                c += 1;
            } else {
                other += 1;
            }
        }
        if !self.entries.is_empty() || c == 0 || c < other {
            return None;
        }
        let candidates = (0..self.len()).filter_map(|i| {
            let registered = self.callers[i].is_empty()
                && self.input.registrations.contains_key(&self.defs[i].key);
            (registered || self.contexts[i].contains("启动")).then_some((!registered, i))
        });
        let mut ranked = Vec::new();
        let mut visited = vec![None; self.len()];
        for (fallback, i) in candidates {
            let mut count = 0;
            let mut todo = vec![i];
            visited[i] = Some(i);
            while let Some(caller) = todo.pop() {
                for &callee in &self.callees[caller] {
                    if visited[callee] != Some(i) {
                        visited[callee] = Some(i);
                        count += 1;
                        todo.push(callee);
                    }
                }
            }
            ranked.push((
                fallback,
                Reverse(count),
                &self.defs[i].file,
                self.defs[i].line,
                i,
            ));
        }
        ranked.sort_unstable();
        ranked
            .into_iter()
            .map(|(_, _, _, _, i)| i)
            .find(|&i| valid(&self.anchor(i)))
    }

    pub fn scored_contexts(&self, i: usize) -> usize {
        self.contexts[i].len() - usize::from(self.contexts[i].contains("启动"))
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
            if let Some((_, id)) = LANES.iter().find(|(k, _)| self.contexts[i].contains(k)) {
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
pub(super) fn lanes(used: &BTreeSet<&str>, words: &super::Words) -> Vec<Value> {
    let mut seen = BTreeSet::new();
    std::iter::once("main")
        .chain(LANES.iter().map(|(_, id)| *id))
        .filter(|id| used.contains(id) && seen.insert(*id))
        .map(|id| json!({"id": id, "label": words.lane(id)}))
        .collect()
}
