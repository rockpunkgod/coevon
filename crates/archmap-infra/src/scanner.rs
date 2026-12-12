//! Read-only source inventory. Rule hits are hypotheses for business review.
use crate::source_code::{self, Definition};
use regex::{Captures, Regex};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    collections::{btree_map::Entry, BTreeMap},
    fs,
    path::{Path, PathBuf},
    sync::LazyLock,
};
pub(crate) static TIMER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:SysTick_Handler|HAL_TIM_PeriodElapsedCallback|vApplicationTickHook|TIM\d+_IRQHandler)$").unwrap()
});
const TOP: &str = "文件顶层";
const PYTHON_LINE_BREAKS: [char; 8] = [
    '\x0b', '\x0c', '\x1c', '\x1d', '\x1e', '\u{85}', '\u{2028}', '\u{2029}',
];
#[derive(Deserialize)]
struct RuleSpec {
    #[serde(rename = "type")]
    kind: String,
    category: String,
    pattern: String,
    #[serde(default)]
    target: String,
    #[serde(default)]
    action: String,
    #[serde(default)]
    only: Vec<String>,
    // Shared when absent, otherwise restricted to the named scanning mode.
    legacy: Option<bool>,
    #[serde(default)]
    future: bool,
    #[serde(default)]
    handoff: bool,
    #[serde(default)]
    carrier: bool,
}
struct Rule {
    spec: RuleSpec,
    rx: Regex,
}
static RULES: LazyLock<Vec<Rule>> = LazyLock::new(|| {
    let specs: Vec<RuleSpec> =
        serde_json::from_str(include_str!("../../../assets/scan-rules.json")).unwrap();
    specs
        .into_iter()
        .map(|spec| Rule {
            rx: Regex::new(&spec.pattern).expect("valid embedded scan rule"),
            spec,
        })
        .collect()
});
pub(crate) fn generic_carrier(ty: &str) -> bool {
    RULES.iter().any(|r| r.spec.carrier && r.rx.is_match(ty))
}

pub(crate) fn has_handoff_registrar(source: &str) -> bool {
    static PATTERNS: LazyLock<regex::RegexSet> = LazyLock::new(|| {
        regex::RegexSet::new(
            RULES
                .iter()
                .filter(|r| r.spec.handoff)
                .map(|r| r.spec.pattern.as_str()),
        )
        .expect("valid registrar patterns")
    });
    PATTERNS.is_match(source)
}

/// Argument positions specified by a registrar rule, shared with the C adapter.
pub(crate) fn handoff_slots(call: &str) -> Option<Vec<usize>> {
    let rule = RULES
        .iter()
        .find(|r| r.spec.handoff && r.rx.is_match(call))?;
    Some(
        rule.spec
            .target
            .split(',')
            .filter_map(|n| n.parse().ok())
            .collect(),
    )
}
fn collect(
    path: &Path,
    root: &Path,
    legacy: bool,
    list: &mut Vec<(PathBuf, bool)>,
) -> Result<(), String> {
    let dir = fs::read_dir(path).map_err(|e| e.to_string())?;
    for e in dir {
        let e = e.map_err(|e| e.to_string())?;
        let p = e.path();
        let ty = e.file_type().map_err(|e| e.to_string())?;
        if ty.is_symlink() {
            if legacy && source_code::language(&p).is_some() {
                // The Python scanner follows file links. Let that caller handle them.
                return Err("源码软链接需要使用 Python 扫描".into());
            }
            continue;
        }
        if dunce::canonicalize(&p).map_err(|e| e.to_string())? != p {
            continue;
        }
        let name = e.file_name();
        let name = name.to_string_lossy();
        if ty.is_dir() {
            if !source_code::RULES.skip.contains(name.as_ref())
                && (!name.starts_with('.') || name == ".claude-plugin")
            {
                collect(&p, root, legacy, list)?;
            }
        } else if ty.is_file() && source_code::language(&p).is_some() {
            let oversized = e.metadata().map_err(|e| e.to_string())?.len() > 2_000_000;
            if !oversized || legacy {
                list.push((p.strip_prefix(root).unwrap().into(), oversized));
            }
        }
    }
    Ok(())
}
fn args(line: &str, start: usize) -> (Vec<&str>, Option<&str>) {
    let mut args = vec![];
    let mut level = 0isize;
    let mut head = start + 1;
    for (i, c) in line[start..].char_indices() {
        let pos = start + i;
        match c {
            '(' | '[' | '{' => level += 1,
            ')' | ']' | '}' => {
                level -= 1;
                if level == 0 {
                    args.push(line[head..pos].trim());
                    return (args, None);
                }
            }
            ',' if level == 1 => {
                args.push(line[head..pos].trim());
                head = pos + 1
            }
            _ => {}
        }
    }
    // Long inline callbacks often extend past the lookahead. The unfinished argument
    // can identify a closure, but is not a complete symbol for the scan report.
    (args, Some(line[head..].trim()))
}
fn ident(s: &str) -> String {
    static NAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[A-Za-z_]\w*").unwrap());
    let value = s.trim();
    if value.len() >= 2
        && value.starts_with(['"', char::from(39)])
        && value.ends_with(['"', char::from(39)])
    {
        value.into()
    } else {
        NAME.find_iter(value)
            .last()
            .map_or(value, |m| m.as_str())
            .into()
    }
}
fn cap<'a>(m: &Captures<'a>, idx: usize) -> &'a str {
    m.get(idx).map_or("", |v| v.as_str())
}
fn name(m: &Captures<'_>, how: &str, index: usize, defs: &[Definition], legacy: bool) -> String {
    let one = cap(m, 1);
    let two = cap(m, 2);
    match how {
        "" => String::new(),
        "next_def" => defs
            .iter()
            .find(|d| d.block && index < d.line && d.line <= index + 4)
            .map(|d| d.name.clone())
            .unwrap_or_default(),
        "url" if legacy => one
            .strip_prefix("https://")
            .or_else(|| one.strip_prefix("http://"))
            .and_then(|url| url.split(['/', ':', '?', '#']).next())
            .filter(|host| !host.is_empty())
            .map_or_else(|| one.chars().take(60).collect(), String::from),
        "url" => one
            .trim_start_matches("https://")
            .trim_start_matches("http://")
            .split(['/', ':', '?', '#'])
            .next()
            .unwrap_or(one)
            .into(),
        "pair" => format!("{one}.{two}"),
        "g1q" => {
            let n = one.to_lowercase();
            if n.ends_with('q')
                || n.ends_with("queue")
                || ["inbox", "outbox", "jobs", "tasks"]
                    .iter()
                    .any(|v| n.contains(v))
            {
                one.into()
            } else {
                String::new()
            }
        }
        "storage.g1" => format!("storage.{one}"),
        s if s.contains(':') || s.contains('<') => {
            let (a, b) = s.split_once([':', '<']).unwrap();
            let group = |t: &str| cap(m, t.trim_start_matches('g').parse().unwrap_or(0));
            if s.contains('<') {
                format!("{} ← {}", group(a), group(b))
            } else if group(b).is_empty() {
                group(a).into()
            } else {
                format!("{}（{}）", group(a), group(b))
            }
        }
        s if s.starts_with('g') => cap(m, s[1..].parse().unwrap_or(0)).into(),
        s => s.into(),
    }
}
fn interrupt_macro(line: &str, legacy: bool) -> bool {
    let line = line.trim_start();
    ["ISR", "SIGNAL", "INTERRUPT_HANDLER", "ISR_DIRECT_DECLARE"]
        .iter()
        .filter_map(|prefix| line.strip_prefix(prefix))
        .any(|args| {
            if !legacy {
                return args.starts_with('(');
            }
            args.trim_start()
                .strip_prefix('(')
                .and_then(|args| args.trim_start().chars().next())
                .is_some_and(|c| c.is_ascii_alphabetic() || matches!(c, '_' | '$'))
        })
}
fn verb(call: &str) -> &'static str {
    let lower = call.to_lowercase();
    let has = |rs: &[&str]| rs.iter().any(|s| lower.contains(s));
    if has(&["create", "define"]) || lower.ends_with("_init") || lower.ends_with("new") {
        "建"
    } else if call.starts_with("HAL_") {
        "启动"
    } else if has(&[
        "receive",
        "take",
        "get",
        "wait",
        "read",
        "pend",
        "pop",
        "acquire",
        "obtain",
        "recv",
        "peek",
        "subscribe",
        "listen",
    ]) {
        "读"
    } else if has(&[
        "send", "give", "put", "post", "set", "notify", "write", "transmit", "signal", "release",
        "push", "clear", "publish", "emit",
    ]) {
        "写"
    } else {
        "用"
    }
}
type HandoffUse = (String, String, String, usize, String);
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CallbackForm {
    Bare,
    Member,
    Other,
}

pub(crate) enum Attribution {
    Line,
    Symbol {
        key: Option<String>,
        future: bool,
        form: CallbackForm,
        setup: Option<String>,
    },
    Startup(String),
}

pub(crate) struct MapHit {
    pub kind: String,
    pub file: String,
    pub line: usize,
    pub symbol: String,
    pub attribution: Attribution,
}

fn inline_callback(arg: &str) -> bool {
    static PREFIX: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"^(?:function\b|async\b|move\b|func\b|lambda\b|\||\[[^\]]*\]\s*(?:\(|\{|mutable\b))",
        )
        .unwrap()
    });
    PREFIX.is_match(arg)
        || arg
            .split('{')
            .next()
            .is_some_and(|head| head.contains("=>"))
        || arg
            .split_once('{')
            .is_some_and(|(head, _)| head.contains("->"))
}

fn callback_form(arg: &str) -> CallbackForm {
    static BARE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[A-Za-z_]\w*$").unwrap());
    if BARE.is_match(arg.trim()) {
        CallbackForm::Bare
    } else if arg.contains('.') || arg.contains("->") || arg.contains("::") {
        CallbackForm::Member
    } else {
        CallbackForm::Other
    }
}

/// Only the name of the setup API is used in the first map. Scan and draft keep the matched text.
fn setup_name(call: &str) -> String {
    static NAME: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^[A-Za-z_]\w*(?:::[A-Za-z_]\w*)*$").unwrap());
    let prefix = call.split('(').next().unwrap_or("").trim();
    if prefix.split_whitespace().next() == Some("go") {
        return "go".into();
    }
    let prefix = prefix.strip_prefix("new ").unwrap_or(prefix).trim();
    let prefix = match prefix.split_whitespace().next() {
        Some(thread @ ("std::thread" | "std::jthread")) => thread,
        _ => prefix,
    };
    let prefix = prefix
        .split('<')
        .next()
        .unwrap_or(prefix)
        .trim_end_matches("::");
    let name = prefix.rsplit('.').next().unwrap_or(prefix).trim();
    if NAME.is_match(name) {
        name.into()
    } else {
        String::new()
    }
}

/// Text after the matching close of an adapter call. Nested calls are common in Arc::clone(...).
fn after_arguments(args: &str) -> Option<&str> {
    let mut depth = 0;
    let mut quote = None;
    let mut escaped = false;
    for (i, c) in args.char_indices() {
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == q {
                quote = None;
            }
        } else {
            match c {
                '"' | '\'' => quote = Some(c),
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(args[i + 1..].trim_start());
                    }
                }
                _ => {}
            }
        }
    }
    None
}

/// Parser key for an argument. The legacy report displays ident(arg) independently.
fn callback_key(arg: &str, future: bool) -> Option<(String, CallbackForm)> {
    static FIELD_ADDRESS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^&\s*\w+\s*(?:\.|->)").unwrap());
    static CAST: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^\(\s*[A-Za-z_][\w\s*]*(?:\(\s*\*+\s*\)\s*\([^()]*\))?\s*\)\s*").unwrap()
    });
    static CALL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^([A-Za-z_]\w*(?:(?:\.|::|->)[A-Za-z_]\w*)*)\s*(?:::<[^>]*>)?\s*\(").unwrap()
    });
    let mut value = arg.trim();
    let mut chained = false;
    loop {
        if FIELD_ADDRESS.is_match(value) {
            return None;
        }
        if let Some(rest) = value.strip_prefix(['&', '*']) {
            value = rest.trim_start();
        } else if let Some(m) = CAST.find(value) {
            let rest = &value[m.end()..];
            if rest.is_empty() || rest.starts_with([',', ')']) {
                let value = m
                    .as_str()
                    .trim()
                    .trim_start_matches('(')
                    .trim_end_matches(')')
                    .trim();
                return Some((ident(value), callback_form(value)));
            }
            value = rest;
        } else {
            break;
        }
    }
    while let Some(call) = CALL.captures(value) {
        if let Some(bound) = call[1].strip_suffix(".bind") {
            return Some((ident(bound), callback_form(bound)));
        }
        if !future {
            return None;
        }
        let callee = ident(&call[1]);
        if matches!(
            callee.as_str(),
            "clone" | "cloned" | "to_owned" | "as_ref" | "borrow"
        ) {
            let open = call.get(0)?.end() - 1;
            if let Some(next) = after_arguments(&value[open..])
                .and_then(|s| s.strip_prefix('.'))
                .map(str::trim_start)
                .filter(|s| CALL.is_match(s))
            {
                chained = true;
                value = next;
                continue;
            }
        }
        return Some((
            callee,
            if chained {
                CallbackForm::Member
            } else {
                callback_form(&call[1])
            },
        ));
    }
    Some((ident(value), callback_form(value)))
}

type Hit = (String, usize, String, String);
type Use = (String, String, usize);
type Interface = (String, String);
#[derive(Default)]
pub struct ScanOrder {
    handoffs: Vec<String>,
    interfaces: Vec<Interface>,
    skipped: Vec<String>,
}
#[derive(Default)]
pub struct Scan {
    pub groups: BTreeMap<String, Vec<Hit>>,
    pub interfaces: BTreeMap<Interface, Vec<Use>>,
    pub handoffs: BTreeMap<String, Vec<HandoffUse>>,
    pub sizes: Vec<(usize, usize, String)>,
    pub files: usize,
    pub skipped: BTreeMap<String, usize>,
}

fn ordered<'a, K: Ord, V>(
    values: &'a BTreeMap<K, V>,
    keys: Option<&'a [K]>,
) -> Vec<(&'a K, &'a V)> {
    match keys {
        Some(keys) => keys
            .iter()
            .filter_map(|key| values.get_key_value(key))
            .collect(),
        None => values.iter().collect(),
    }
}

fn record<'a, K: Ord + Clone, V: Default>(
    values: &'a mut BTreeMap<K, V>,
    keys: Option<&mut Vec<K>>,
    key: K,
) -> &'a mut V {
    match values.entry(key) {
        Entry::Occupied(existing) => existing.into_mut(),
        Entry::Vacant(entry) => {
            if let Some(keys) = keys {
                keys.push(entry.key().clone());
            }
            entry.insert(V::default())
        }
    }
}
pub const GROUPS: [(&str, &str); 7] = [
    ("入口", "程序从哪里开始"),
    ("中断", "中断上下文，要快、不能阻塞"),
    ("中断回调", "名字像回调的函数"),
    ("任务/线程", "各自独立运行的执行线"),
    ("定时", "周期性触发"),
    ("帧循环", "引擎每帧调用"),
    ("宿主扩展点", "插件向宿主注册的命令、事件、钩子、接口"),
];
impl Scan {
    pub fn draft(&self, root: &Path) -> Value {
        let stages:Vec<_>=GROUPS.iter().filter_map(|(g,_)|self.groups.get(*g).map(|hits|json!({"context":g,"nodes":hits.iter().map(|(f,l,n,r)| json!({"file":f,"line":l,"symbol":n,"reason":r,"evidence":"adapter","certainty":"inferred"})).collect::<Vec<_>>()}))).collect();
        let interfaces=self.interfaces.iter().map(|((k,n),u)|json!({"kind":k,"name":n,"uses":u,"evidence":"adapter","certainty":"inferred"})).collect::<Vec<_>>();
        json!({"status":"needs_review","source":root.to_string_lossy(),"stages":stages,"interfaces":interfaces,"warnings":["按执行上下文起草，顺序和业务语义需要人工确认"]})
    }
    pub fn run(root: &Path, all: bool) -> Result<Self, String> {
        Self::read_tree(root, all, None, None)
    }
    pub(crate) fn for_map(root: &Path) -> Result<(Self, Vec<MapHit>), String> {
        let mut hits = Vec::new();
        let scan = Self::read_tree(root, false, None, Some(&mut hits))?;
        Ok((scan, hits))
    }
    pub fn run_legacy(root: &Path, all: bool) -> Result<(Self, ScanOrder), String> {
        let mut order = ScanOrder::default();
        let scan = Self::read_tree(root, all, Some(&mut order), None)?;
        Ok((scan, order))
    }
    pub fn ordered_handoffs<'a>(
        &'a self,
        order: Option<&'a ScanOrder>,
    ) -> Vec<(&'a String, &'a Vec<HandoffUse>)> {
        ordered(&self.handoffs, order.map(|o| o.handoffs.as_slice()))
    }
    pub fn ordered_interfaces<'a>(
        &'a self,
        order: Option<&'a ScanOrder>,
    ) -> Vec<(&'a Interface, &'a Vec<Use>)> {
        ordered(&self.interfaces, order.map(|o| o.interfaces.as_slice()))
    }
    pub fn ordered_skipped<'a>(
        &'a self,
        order: Option<&'a ScanOrder>,
    ) -> Vec<(&'a String, &'a usize)> {
        ordered(&self.skipped, order.map(|o| o.skipped.as_slice()))
    }
    fn read_tree(
        root: &Path,
        all: bool,
        mut order: Option<&mut ScanOrder>,
        mut map_hits: Option<&mut Vec<MapHit>>,
    ) -> Result<Self, String> {
        let legacy = order.is_some();
        let root = dunce::canonicalize(root).map_err(|e| e.to_string())?;
        let mut files = vec![];
        collect(&root, &root, legacy, &mut files)?;
        if legacy && cfg!(windows) {
            // Windows pathlib sorts case-insensitively, one path component at a time.
            files.sort_by_cached_key(|(path, _)| {
                path.iter()
                    .map(|part| part.to_string_lossy().to_lowercase())
                    .collect::<Vec<_>>()
            });
        } else {
            files.sort();
        }
        let mut scan = Self::default();
        for (file, oversized) in files {
            if let Some(v) = file
                .parent()
                .iter()
                .flat_map(|p| p.iter())
                .filter_map(|s| s.to_str())
                .find(|v| source_code::RULES.vendor.contains(*v))
                .filter(|_| !all)
            {
                *record(
                    &mut scan.skipped,
                    order.as_deref_mut().map(|o| &mut o.skipped),
                    v.into(),
                ) += 1;
                continue;
            }
            if oversized {
                continue;
            }
            let data = fs::read(root.join(&file)).map_err(|e| e.to_string())?;
            let mut src = source_code::normalize_standalone_cr(String::from_utf8_lossy(&data));
            if legacy && src.contains(PYTHON_LINE_BREAKS) {
                src = src.replace(PYTHON_LINE_BREAKS, "\n").into();
            }
            scan.read(&file, &src, order.as_deref_mut(), map_hits.as_deref_mut())?;
        }
        scan.sizes.sort_by(|a, b| b.cmp(a));
        Ok(scan)
    }
    fn read(
        &mut self,
        file: &Path,
        source: &str,
        mut order: Option<&mut ScanOrder>,
        mut map_hits: Option<&mut Vec<MapHit>>,
    ) -> Result<(), String> {
        let rel = file.to_string_lossy().replace('\\', "/");
        let lang = source_code::language(file).ok_or("未知语言")?;
        let legacy = order.is_some();
        let ext = format!(
            ".{}",
            file.extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_lowercase()
        );
        let lines: Vec<_> = source.lines().collect();
        let defs = source_code::definitions_for_scan(source, lang, legacy);
        self.sizes.push((
            defs.iter().filter(|v| v.block).count(),
            lines.len(),
            rel.clone(),
        ));
        self.files += 1;
        let mut hit =
            |category: &str, line: usize, what: String, why: String, attribution: Attribution| {
                if let Some(hits) = map_hits.as_deref_mut() {
                    hits.push(MapHit {
                        kind: category.into(),
                        file: rel.clone(),
                        line,
                        symbol: what.clone(),
                        attribution,
                    });
                }
                self.groups
                    .entry(category.into())
                    .or_default()
                    .push((rel.clone(), line, what, why))
            };
        static IRQ: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"_IRQHandler$|_Handler$|_(?:isr|ISR|irq|IRQ)$|^ISR$").unwrap()
        });
        static CALLBACK: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^(?:HAL_\w+Callback|\w+_(?:IRQHandler|Handler|ISR|isr|irq_handler|cb|callback)|\w+(?:Callback|Isr|ISR))$").unwrap()
        });
        static TYPE_NAME: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(concat!(
                r"^\s*(?:(?:static|extern|const|volatile|typedef|export|public|private|",
                r"protected|internal|final|abstract|sealed)\s+)*",
                r"(?:struct|union|enum|class|interface)\s+(\w+)\b",
            ))
            .unwrap()
        });
        for d in defs.iter().filter(|d| d.block) {
            let n = &d.name;
            if lang != "c_like"
                && (lang != "asm" || (legacy && !matches!(ext.as_str(), ".s" | ".asm")))
            {
                continue;
            }
            let result = if TIMER.is_match(n) {
                Some(("定时", "时基 / 定时中断"))
            } else if n == "Reset_Handler" || n.ends_with("Error_Handler") {
                None
            } else if IRQ.is_match(n) || interrupt_macro(lines[d.line - 1], legacy) {
                Some(("中断", "中断服务函数"))
            } else if CALLBACK.is_match(n) {
                Some(("中断回调", "回调（常在中断或驱动里被调用）"))
            } else {
                None
            };
            if let Some((g, why)) = result {
                if !legacy
                    && lang == "c_like"
                    && TYPE_NAME
                        .captures(lines[d.line - 1])
                        .is_some_and(|m| &m[1] == n)
                {
                    continue;
                }
                hit(g, d.line, n.clone(), why.into(), Attribution::Line);
            }
        }
        for (i, line) in lines.iter().enumerate() {
            let stripped = line.trim();
            if stripped.is_empty()
                || ((stripped.starts_with("//")
                    || stripped.starts_with("/*")
                    || stripped.starts_with("* ")
                    || ([".py", ".sh", ".rb", ".ps1"].contains(&ext.as_str())
                        && stripped.starts_with('#')))
                    && !stripped.starts_with("// @")
                    && !stripped.starts_with("// =="))
            {
                continue;
            }
            let line_owner = std::cell::OnceCell::new();
            let joined = std::cell::OnceCell::new();
            let joined_line = || {
                joined
                    .get_or_init(|| {
                        lines
                            .iter()
                            .skip(i)
                            .take(8)
                            .map(|l| l.trim())
                            .collect::<Vec<_>>()
                            .join(" ")
                    })
                    .as_str()
            };
            for r in RULES.iter() {
                let spec = &r.spec;
                if spec.kind == "hands_off" || spec.legacy.is_some_and(|mode| mode != legacy) {
                    continue;
                }
                if !spec.only.is_empty() && !spec.only.contains(&ext) {
                    continue;
                }
                // Most rules miss each line. Avoid allocating capture slots for misses.
                if !r.rx.is_match(line) {
                    continue;
                }
                for m in r.rx.captures_iter(line) {
                    let inside = *line_owner.get_or_init(|| {
                        defs.iter()
                            .rev()
                            .find(|d| d.block && d.line <= i + 1 && i < d.end)
                            .map_or(TOP, |d| d.name.as_str())
                    });
                    let call = cap(&m, 0).trim();
                    let why = |s: &str| {
                        if inside == TOP {
                            format!("{s}，{TOP}")
                        } else {
                            format!("{s}，在 {inside} 里")
                        }
                    };
                    let how = spec.target.as_str();
                    match spec.kind.as_str() {
                        "entry" if how == "g2" => {
                            hit(
                                &spec.category,
                                i + 1,
                                cap(&m, 2).into(),
                                spec.action.clone(),
                                Attribution::Startup(cap(&m, 1).into()),
                            );
                            break;
                        }
                        "entry" => {
                            if !stripped.ends_with(';')
                                || ["init", "SYS_INIT", "module_", "==", "listen", "run"]
                                    .iter()
                                    .any(|s| stripped.contains(s))
                            {
                                hit(
                                    "入口",
                                    i + 1,
                                    if inside == TOP {
                                        stripped.chars().take(48).collect()
                                    } else {
                                        inside.into()
                                    },
                                    spec.action.clone(),
                                    Attribution::Line,
                                )
                            }
                            break;
                        }
                        "context" => {
                            let mut key = None;
                            let mut form = CallbackForm::Other;
                            let mut inline = how == "g1"
                                && ((call.trim_start().starts_with("go") && cap(&m, 1).is_empty())
                                    || cap(&m, 1) == "lambda");
                            let target = if how == "irqprio" || how.parse::<usize>().is_ok() {
                                let l = joined_line();
                                let (a, partial) =
                                    r.rx.find(l)
                                        .filter(|v| v.as_str().ends_with('('))
                                        .map(|v| args(l, v.end() - 1))
                                        .unwrap_or_default();
                                if let Ok(index) = how.parse::<usize>() {
                                    if let Some((name, qualified)) =
                                        a.get(index).and_then(|arg| callback_key(arg, spec.future))
                                    {
                                        key = Some(name);
                                        form = qualified;
                                    }
                                    inline = a
                                        .get(index)
                                        .copied()
                                        .or_else(|| partial.filter(|_| index == a.len()))
                                        .is_some_and(inline_callback);
                                }
                                if how == "irqprio" {
                                    if a.len() > 1 {
                                        format!("{} 优先级 {}", ident(a[0]), a[1])
                                    } else {
                                        String::new()
                                    }
                                } else {
                                    a.get(how.parse::<usize>().unwrap())
                                        .map(|s| ident(s))
                                        .unwrap_or_default()
                                }
                            } else {
                                let symbol = name(&m, how, i, &defs, legacy);
                                form = callback_form(cap(&m, 1));
                                key = Some(ident(&symbol));
                                symbol
                            };
                            let title = call
                                .trim_end_matches('(')
                                .trim_end()
                                .chars()
                                .take(40)
                                .collect::<String>();
                            hit(
                                &spec.category,
                                i + 1,
                                if target.is_empty() {
                                    "？".into()
                                } else {
                                    target
                                },
                                why(&title),
                                if inline {
                                    Attribution::Line
                                } else {
                                    Attribution::Symbol {
                                        key,
                                        future: spec.future,
                                        form,
                                        // Frame methods detected at their declarations have no setup call.
                                        setup: (how != "g1" || spec.category != "帧循环")
                                            .then(|| setup_name(call)),
                                    }
                                },
                            );
                            break;
                        }
                        "extension" => {
                            let n = name(&m, how, i, &defs, legacy);
                            hit(
                                &spec.category,
                                i + 1,
                                if n.is_empty() { inside.into() } else { n },
                                why(&spec.action),
                                Attribution::Line,
                            );
                            break;
                        }
                        "handoff" => {
                            let mut operation = spec.action.as_str();
                            let mut label = call.chars().take(40).collect::<String>();
                            let obj = if how == "arg0" {
                                let symbol = cap(&m, 1);
                                let l = joined_line();
                                let first = l
                                    .find(symbol)
                                    .and_then(|p| {
                                        l[p + symbol.len()..]
                                            .find('(')
                                            .map(|j| p + symbol.len() + j)
                                    })
                                    .and_then(|j| args(l, j).0.first().map(|s| ident(s)))
                                    .unwrap_or_default();
                                label = symbol.into();
                                operation = verb(symbol);
                                if operation == "建" {
                                    line[..m.get(0).unwrap().start()]
                                        .trim_end()
                                        .strip_suffix('=')
                                        .map(ident)
                                        .filter(|v| !v.is_empty())
                                        .unwrap_or(first)
                                } else {
                                    first
                                }
                            } else {
                                name(&m, how, i, &defs, legacy)
                            };
                            if !obj.is_empty() {
                                record(
                                    &mut self.handoffs,
                                    order.as_deref_mut().map(|o| &mut o.handoffs),
                                    obj,
                                )
                                .push((
                                    operation.into(),
                                    inside.into(),
                                    rel.clone(),
                                    i + 1,
                                    label,
                                ));
                            }
                        }
                        "interface" => {
                            let n = name(&m, how, i, &defs, legacy);
                            let n = if n.is_empty() {
                                spec.category.clone()
                            } else {
                                n
                            };
                            if spec.category == "外部地址"
                                && [
                                    "localhost",
                                    "127.0.0.1",
                                    "example.com",
                                    "example.org",
                                    "schema.",
                                    "schemas.",
                                    "w3.org",
                                ]
                                .iter()
                                .any(|s| n.contains(s))
                            {
                                continue;
                            }
                            record(
                                &mut self.interfaces,
                                order.as_deref_mut().map(|o| &mut o.interfaces),
                                (spec.category.clone(), n),
                            )
                            .push((inside.into(), rel.clone(), i + 1));
                        }
                        _ => return Err("未知扫描规则".into()),
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod callback_tests {
    use super::*;

    #[test]
    fn setup_titles_name_the_api() {
        for (call, expected) in [
            (".submit(", "submit"),
            ("std::thread t(", "std::thread"),
            ("std::jthread thread(", "std::jthread"),
            ("g_pump_thread.Create(", "Create"),
            ("pool::spawn::<Slot>(", "pool::spawn"),
            ("go jobs.poll(", "go"),
            ("new Worker(", "Worker"),
            ("!?", ""),
        ] {
            assert_eq!(setup_name(call), expected, "{call}");
        }
    }

    #[test]
    fn resolution_uses_the_api_argument_contract_and_keeps_cast_targets() {
        for (arg, future, target) in [
            ("self.chat(**kw)", true, Some("chat")),
            ("work(x)", true, Some("work")),
            ("serve(rx)", true, Some("serve")),
            (
                "process::<Socket>(s).instrument(span)",
                true,
                Some("process"),
            ),
            ("this.tick.bind(this)", false, Some("tick")),
            ("self.clone().run()", true, Some("run")),
            ("self.clone().field", true, Some("clone")),
            (
                "Arc::clone(&state(slot)).as_ref().serve()",
                true,
                Some("serve"),
            ),
            ("self.read(rx).instrument(span)", true, Some("read")),
            ("(poll_expired)", false, Some("poll_expired")),
            ("(void *(*)(void *))worker", false, Some("worker")),
            ("(TaskFunction_t)vTask", false, Some("vTask")),
            ("make_job(x)", false, None),
            ("&h.shared.m", false, None),
            ("&slot->m", false, None),
        ] {
            assert_eq!(
                callback_key(arg, future).map(|(key, _)| key).as_deref(),
                target,
                "{arg}"
            );
        }
        for arg in [
            "lambda: work(it)",
            "[&]{work();}",
            "[v] mutable {work();}",
            "[](int x){f(x);}",
        ] {
            assert!(inline_callback(arg), "{arg}");
        }
        assert!(!inline_callback("[callback]"));
    }
}
