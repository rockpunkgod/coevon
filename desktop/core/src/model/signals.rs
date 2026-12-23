//! Coevon's own reading of the code behind the map: risks, call and exception paths, recorded values and boundary cases.
//! It belongs to one map revision and is never written to disk.

use crate::json::Take;
use crate::{records, tr};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

records! {
    SignalEvent { kind: String, key: String, line: i32 }
    SignalNode {
        id: i32, file: String, symbol: String, line: i32, steps: Vec<String>, events: Vec<SignalEvent>, hits: Vec<i32>,
        frames: Vec<i32>, recent: i32, changed: bool, hot: bool, missing: bool,
    }
    SignalEdge { from: i32, to: i32, kind: String, label: String, line: i32, target: i32 }
    SignalWarning { changed: String, missing: String, together: i32, total: i32 }
    SignalHistory { available: bool, limited: bool, sampled: i32, skipped_bulk: i32, warnings: Vec<SignalWarning> }
    SignalTrace { external: i32, locations: Vec<SignalLocation> }
    SignalLocation { file: String, line: i32, state: String }
    SignalReport {
        revision: String, nodes: Vec<SignalNode>, edges: Vec<SignalEdge>, history: SignalHistory, trace: SignalTrace,
        scanned: i32, limited: bool, commits: Option<i32>, head: Option<String>,
    }
    ProbeSample { target: usize, order: i32, input: Value, output: Option<Value>, exception: Option<String> }
    ProbeRun { success: bool, limited: bool, cleaned: bool, samples: Vec<ProbeSample>, missing: Vec<usize> }
    BoundaryRun {
        head: String, previous: Option<String>, generator: String, proposals: i32, passed: i32, failed: i32, guard_failed: i32,
        blocked: i32, review: i32, skipped: Vec<usize>, cases: Vec<BoundaryCase>, cleaned: bool,
    }
    BoundaryCase {
        target: usize, category: String, input: Value, expected: Value, actual: Value, basis: String, evidence: Option<String>,
        status: String, issue: Option<String>,
    }
}

impl SignalEvent {
    pub fn risk(&self) -> bool {
        matches!(
            self.kind.as_str(),
            "emptyCatch" | "resource" | "earlyExit" | "untested"
        )
    }
}
/// What a kind of event or connection is called.
pub fn kind(kind: &str) -> String {
    match kind {
        "call" => tr!("graph-call"),
        "http" => "HTTP".into(),
        "state" => tr!("signals-shared"),
        "read" | "write" | "emptyCatch" | "resource" | "earlyExit" | "untested" | "candidate"
        | "frame" | "emit" | "on" | "publish" | "subscribe" | "api" | "request" | "page"
        | "event" | "topic" | "env" | "message" => tr!(format!("signals-{}", kind.to_lowercase())),
        _ => kind.into(),
    }
}
impl SignalNode {
    fn ending(&self) -> String {
        std::path::Path::new(&self.file)
            .extension()
            .map_or(String::new(), |e| e.to_string_lossy().into_owned())
    }
    /// Whether what goes in and out of it can be recorded.
    pub fn watchable(&self) -> bool {
        !self.symbol.is_empty()
            && matches!(
                self.ending().as_str(),
                "py" | "js" | "cjs" | "mjs" | "ts" | "cts" | "mts"
            )
    }
    /// Whether it can be tried at the edges of what it accepts.
    pub fn testable(&self) -> bool {
        self.watchable()
            || !self.symbol.is_empty()
                && matches!(
                    self.ending().as_str(),
                    "c" | "h" | "cpp" | "hpp" | "cc" | "cxx" | "hh" | "hxx" | "rs"
                )
    }
    pub fn name(&self) -> String {
        if self.symbol.is_empty() {
            format!("{} · {}", super::file_name(&self.file), self.line)
        } else {
            self.symbol.clone()
        }
    }
}

fn cut(text: String, most: usize) -> String {
    if text.chars().count() <= most {
        text
    } else {
        "…".into()
    }
}

impl ProbeSample {
    fn said(value: &Value) -> String {
        if value.get("$type").is_some_and(|t| t == "undefined") {
            "undefined".into()
        } else {
            value.to_string()
        }
    }
    fn end(&self) -> String {
        self.exception
            .clone()
            .unwrap_or_else(|| self.output.as_ref().map_or("?".into(), Self::said))
    }
    pub fn display(&self) -> String {
        format!("#{} {} → {}", self.order, self.input, self.end())
    }
    pub fn badge(&self) -> String {
        let args = self.input.as_object();
        let start = match args.map_or(0, |a| a.len()) {
            0 => "()".into(),
            1 => args
                .and_then(|a| a.values().next())
                .map(Self::said)
                .unwrap_or_default(),
            _ => "(…)".into(),
        };
        format!("{} → {}", cut(start, 10), cut(self.end(), 12))
    }
}

impl BoundaryRun {
    pub fn summary(&self) -> String {
        let said = tr!(
            "boundary-summary",
            passed = self.passed,
            failed = self.failed,
            review = self.review,
            blocked = self.blocked
        );
        if self.skipped.is_empty() {
            said
        } else {
            said + " · " + &tr!("boundary-skip-count", count = self.skipped.len())
        }
    }
    pub fn source(&self) -> String {
        let said = tr!(format!("boundary-generator-{}", self.generator));
        if self.generator == "agent" {
            format!("{said} · {}", self.proposals)
        } else {
            said
        }
    }
}

/// A driver's two whole numbers as the one decimal they stand for.
fn fixed(kind: i64, whole: i64, fraction: i64) -> String {
    let digits = if kind == 2 { 6 } else { 9 };
    let unit = 10i128.pow(digits);
    let all = (whole as i128).abs() * unit + (fraction as i128).abs();
    let mut said = format!(
        "{}.{:0width$}",
        all / unit,
        all % unit,
        width = digits as usize
    );
    said.truncate(said.trim_end_matches('0').trim_end_matches('.').len());
    if (whole < 0 || fraction < 0) && all != 0 {
        format!("-{said}")
    } else {
        said
    }
}
fn int(value: &Value, key: &str) -> Option<i64> {
    value
        .get(key)?
        .as_i64()
        .filter(|n| i32::try_from(*n).is_ok())
}
fn short(text: &str) -> String {
    match text {
        "-2147483648" | "-9223372036854775808" => "MIN".into(),
        "2147483647" | "4294967295" | "9223372036854775807" | "18446744073709551615" => {
            "MAX".into()
        }
        _ => cut(text.into(), 9),
    }
}

impl BoundaryCase {
    pub fn failed(&self) -> bool {
        self.status == "failed"
    }
    pub fn tone(&self) -> &'static str {
        match self.status.as_str() {
            "failed" => "danger",
            "passed" => "success",
            _ => "warn",
        }
    }
    fn outcome(value: &Value) -> String {
        let word = |k| value.get(k).map(crate::json::word);
        if !value.is_object() {
            return "—".into();
        }
        if let Some(v) = value.get("value") {
            let format = v.get("format").and_then(Value::as_str);
            if let (Some(format), Some(a), Some(b)) = (format, int(v, "val"), int(v, "val2")) {
                match format {
                    "MICRO" => return format!("{} · MICRO({a}, {b})", fixed(2, a, b)),
                    "NANO" => return format!("{} · NANO({a}, {b})", fixed(3, a, b)),
                    "FRACTIONAL" => return format!("{a}/{b}"),
                    "LOG2" => return format!("{a}/2^{b}"),
                    _ => {}
                }
            }
            return v.to_string();
        }
        if let Some(e) = word("exception") {
            return e;
        }
        match (word("kind"), word("error")) {
            (Some(k), _) if k == "guarded" => tr!("boundary-guarded"),
            (Some(k), _) => k,
            (None, Some(e)) => tr!(format!("boundary-error-{e}")),
            _ => "—".into(),
        }
    }
    pub fn basis_text(&self) -> String {
        let basis = tr!(format!("boundary-basis-{}", self.basis));
        self.evidence
            .as_ref()
            .map_or(basis.clone(), |e| format!("{basis} · {e}"))
    }
    fn scale(&self) -> Option<String> {
        let i = |k| int(&self.input, k);
        let kind = i("scale_type").filter(|t| matches!(t, 2 | 3))?;
        if let (Some(whole), Some(fraction)) = (i("scale"), i("scale2")) {
            return if whole > 0 && fraction < 0 {
                None
            } else {
                Some(fixed(kind, whole, fraction))
            };
        }
        Some(format!(
            "{} × {}/{}",
            fixed(kind, i("val")?, i("val2")?),
            i("numerator")?,
            i("denominator")?
        ))
    }
    pub fn details(&self) -> String {
        let scale = self
            .scale()
            .map(|s| format!("IIO  {s}\n"))
            .unwrap_or_default();
        format!(
            "{}  {}\n{scale}{}  {}\n{}  {}",
            tr!("boundary-input"),
            self.input,
            tr!("boundary-expected"),
            Self::outcome(&self.expected),
            tr!("boundary-actual"),
            Self::outcome(&self.actual)
        )
    }
    pub fn badge(&self) -> String {
        let brief = |v: &Value| short(Self::outcome(v).split(" · ").next().unwrap_or(""));
        let input = match self.scale() {
            Some(s) => short(&s.replace(' ', "")),
            None => {
                let args: Vec<String> = self
                    .input
                    .as_object()
                    .into_iter()
                    .flat_map(|o| o.values())
                    .map(|v| short(&v.to_string()))
                    .collect();
                if args.len() > 2 {
                    "(…)".into()
                } else {
                    args.join(", ")
                }
            }
        };
        match self.issue.as_deref() {
            Some(i @ ("divzero" | "overflow" | "shift" | "nullaccess" | "panic")) => {
                format!("{input}  →  {}", tr!(format!("boundary-{i}")))
            }
            _ => format!(
                "{input}  →  {} ≠ {}",
                brief(&self.expected),
                brief(&self.actual)
            ),
        }
    }
}

#[derive(Clone, Default, Debug)]
pub struct SignalOverlay {
    pub report: SignalReport,
    /// Places in `report.nodes`.
    pub nodes: HashMap<i32, usize>,
    pub steps: HashMap<String, Vec<i32>>,
    pub links: Vec<(String, String, String)>,
    pub values: HashMap<i32, Vec<ProbeSample>>,
    pub missed: HashSet<i32>,
    pub run: Option<ProbeRun>,
    pub boundary: Option<BoundaryRun>,
    pub checks: HashMap<i32, Vec<BoundaryCase>>,
    pub skipped: HashSet<i32>,
    pub boundary_focus: Option<String>,
}

impl SignalOverlay {
    pub fn new(report: SignalReport) -> Self {
        let mut o = SignalOverlay {
            nodes: report
                .nodes
                .iter()
                .enumerate()
                .map(|(i, n)| (n.id, i))
                .collect(),
            ..Default::default()
        };
        for n in &report.nodes {
            for s in &n.steps {
                o.steps.entry(s.clone()).or_default().push(n.id);
            }
        }
        for e in &report.edges {
            let of = |id| {
                o.nodes
                    .get(&id)
                    .map(|&i: &usize| report.nodes[i].steps.as_slice())
            };
            // A shared file never becomes a complete graph of unrelated steps.
            if let (Some([a]), Some([b])) = (of(e.from), of(e.to)) {
                if a != b {
                    o.links.push((a.clone(), b.clone(), e.kind.clone()));
                }
            }
        }
        o.report = report;
        o
    }
    pub fn node(&self, id: i32) -> Option<&SignalNode> {
        self.nodes.get(&id).map(|&i| &self.report.nodes[i])
    }
    pub fn of_step(&self, step: &str) -> impl Iterator<Item = &SignalNode> {
        self.steps
            .get(step)
            .into_iter()
            .flatten()
            .filter_map(|id| self.node(*id))
    }
    pub fn attach(&mut self, run: ProbeRun, targets: &[i32]) {
        self.values.clear();
        self.missed = run
            .missing
            .iter()
            .filter_map(|&i| targets.get(i))
            .copied()
            .collect();
        for s in &run.samples {
            if let Some(&id) = targets.get(s.target) {
                self.values.entry(id).or_default().push(s.clone());
            }
        }
        self.run = Some(run);
    }
    pub fn attach_boundary(&mut self, run: BoundaryRun, targets: &[i32]) {
        self.checks.clear();
        self.boundary_focus = None;
        self.skipped = run
            .skipped
            .iter()
            .filter_map(|&i| targets.get(i))
            .copied()
            .collect();
        let mut cases: Vec<&BoundaryCase> = run.cases.iter().collect();
        cases.sort_by_key(|c| (!c.failed(), c.basis == "checked"));
        for c in cases {
            let Some(&id) = targets.get(c.target) else {
                continue;
            };
            self.checks.entry(id).or_default().push(c.clone());
            if c.failed() && self.boundary_focus.is_none() {
                self.boundary_focus = self.node(id).and_then(|n| n.steps.first().cloned());
            }
        }
        self.boundary = Some(run);
    }
}

pub fn report(value: Value) -> SignalOverlay {
    SignalOverlay::new(SignalReport::take(value))
}
