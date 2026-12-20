//! Reproducible, read-only boundary checks. Never run project code or
//! retain parameter values. A match says nothing about runtime behaviour.
mod client;
mod fluent;
mod server;
pub(super) use fluent::translations;

use super::{web, Link, Route};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
use tree_sitter::{Node, Parser};

#[derive(Default, Clone, Serialize)]
pub(super) struct Site {
    file: String,
    line: usize,
}

impl Site {
    pub(super) fn at(file: &str, line: usize) -> Self {
        Self {
            file: file.into(),
            line,
        }
    }
    fn node(file: &str, n: Node<'_>) -> Self {
        Self::at(file, n.start_position().row + 1)
    }
}

// Only JSON categories leave the parser. Never retain a literal's value.
#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Serialize)]
#[serde(rename_all = "camelCase")]
enum JsonKind {
    Text,
    Boolean,
    Number,
    List,
    Object,
    Null,
}

#[derive(Eq, PartialEq, Ord, PartialOrd, Serialize)]
struct TypeMismatch {
    field: String,
    expected: JsonKind,
    actual: JsonKind,
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct Check {
    code: &'static str,
    subject: String,
    at: Site,
    #[serde(skip_serializing_if = "String::is_empty")]
    caller: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    receiver: Option<Site>,
    #[serde(skip_serializing_if = "Option::is_none")]
    handler: Option<Site>,
    #[serde(skip_serializing_if = "Option::is_none")]
    schema: Option<Site>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    missing: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    extra: Vec<String>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    types: BTreeSet<TypeMismatch>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    candidates: Vec<Site>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    methods: Vec<String>,
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Report {
    passed: usize,
    errors: usize,
    review: usize,
    message_files: usize,
    translation_files: usize,
    translation_messages: usize,
    senders: usize,
    receivers: usize,
    receiver_methods: usize,
    observed_methods: usize,
    unobserved: Vec<Check>,
    draft_gap_count: usize,
    draft_gaps: Vec<Check>,
    pub(super) matched_http: usize,
    truncated: bool,
    entries: Vec<Check>,
}

impl Report {
    fn severity(code: &str) -> u8 {
        match code {
            "unknownMethod"
            | "missingFields"
            | "rejectedFields"
            | "typeMismatch"
            | "invalidTranslation"
            | "duplicateTranslation" => 0,
            "matched" => 2,
            _ => 1,
        }
    }

    fn push(&mut self, check: Check) {
        // Keep room for failures even with thousands of matching requests.
        let count = match Self::severity(check.code) {
            2 => &mut self.passed,
            0 => &mut self.errors,
            _ => &mut self.review,
        };
        *count += 1;
        if *count <= 512 {
            self.entries.push(check);
        } else {
            self.truncated = true;
        }
    }

    pub(super) fn gap(
        &mut self,
        code: &'static str,
        subject: String,
        at: Site,
        candidates: Vec<Site>,
    ) {
        self.push(Check {
            code,
            subject,
            at,
            candidates,
            ..Default::default()
        })
    }

    pub(super) fn other_methods(&mut self, call: &Route, matches: &[&Route]) {
        self.push(Check {
            code: "methodMismatch",
            subject: format!("{} {}", call.method, call.path),
            at: Site::at(&call.file, call.line),
            candidates: matches.iter().map(|r| Site::at(&r.file, r.line)).collect(),
            methods: matches.iter().map(|r| r.method.clone()).collect(),
            ..Default::default()
        });
    }

    pub(super) fn finish(&mut self, prefix: &str, doc: &archmap_core::MapDocument) {
        // The first map's reachability is a historical snapshot. Keep these
        // records separate from live checks and de-duplicate unreadable files.
        if let Some(draft) = doc.extra.get("draft").filter(|d| d["by"] == "code") {
            let mut seen = BTreeSet::new();
            for (key, code) in [
                ("unreadable", "notIndexed"),
                ("without_functions", "withoutFunctions"),
                ("unreached", "unreached"),
            ] {
                for path in draft["coverage"][key]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|v| v.as_str())
                {
                    if super::local_name(path).as_deref() != Some(path) || !seen.insert(path) {
                        continue;
                    }
                    self.draft_gap_count += 1;
                    if self.draft_gaps.len() < 512 {
                        self.draft_gaps.push(Check {
                            code,
                            at: Site::at(path, 0),
                            ..Default::default()
                        });
                    }
                }
            }
        }
        self.entries.sort_by_key(|e| Self::severity(e.code));
        if prefix.is_empty() {
            return;
        }
        for entry in self
            .entries
            .iter_mut()
            .chain(&mut self.unobserved)
            .chain(&mut self.draft_gaps)
        {
            for site in std::iter::once(&mut entry.at)
                .chain(&mut entry.receiver)
                .chain(&mut entry.handler)
                .chain(&mut entry.schema)
                .chain(&mut entry.candidates)
            {
                site.file = format!("{prefix}/{}", site.file);
            }
        }
    }
}

fn walk(root: Node<'_>, mut inspect: impl FnMut(Node<'_>)) {
    let mut cursor = root.walk();
    loop {
        let node = cursor.node();
        if node.is_named() && !node.is_extra() {
            inspect(node);
        }
        if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return;
            }
        }
    }
}

#[derive(Default)]
struct Source {
    client: client::Client,
    server: server::Server,
}

fn parse(file: &str, src: &str, ext: &str) -> Option<Source> {
    let mut evidence = Source::default();
    let language = match ext {
        "cs" => tree_sitter_c_sharp::LANGUAGE,
        "rs" if src.contains("serde") || src.contains("Deserialize") => tree_sitter_rust::LANGUAGE,
        _ => return Some(evidence),
    };
    let mut parser = Parser::new();
    parser.set_language(&language.into()).ok()?;
    let tree = parser.parse(src, None)?;
    if tree.root_node().has_error() {
        return None;
    }
    if ext == "cs" {
        evidence.client.read(file, src, tree.root_node());
    } else {
        evidence.server.read(file, src, tree.root_node());
    }
    Some(evidence)
}

type Owners = BTreeMap<String, Vec<usize>>;

pub(super) fn messages(
    source: &Path,
    owners: &Owners,
    extra: &super::sources::Sources,
    links: &mut BTreeSet<Link>,
    report: &mut Report,
) {
    let files: Vec<_> = owners
        .keys()
        .chain(&extra.messages)
        .filter_map(|file| {
            let ext = file.rsplit_once('.')?.1;
            matches!(ext, "cs" | "rs").then_some((file.as_str(), ext))
        })
        .collect();
    report.truncated |= extra.messages_limited;
    if !files.iter().any(|(_, e)| *e == "cs") || !files.iter().any(|(_, e)| *e == "rs") {
        return;
    }
    let sources = web::parse_files(source, &files, 32 * 1024 * 1024, parse);
    let incomplete = extra.messages_limited || sources.len() != files.len();
    report.truncated |= incomplete;
    report.message_files = sources.len();
    for (file, _) in &files {
        if !sources.contains_key(*file) {
            report.gap("skippedFile", String::new(), Site::at(file, 0), vec![]);
        }
    }
    let mut senders = sources.values().flat_map(|s| &s.client.senders);
    let mut endpoints = sources.values().flat_map(|s| &s.server.endpoints);
    report.senders = senders.clone().count();
    report.receivers = endpoints.clone().count();
    let Some(sender) = senders.next() else {
        // A renamed envelope would otherwise hide every call and turn a
        // regression into a successful, empty check. Report it at the source.
        if let Some(protocol) = endpoints.next().filter(|_| !incomplete) {
            let mut candidates = sources
                .values()
                .flat_map(|s| &s.client.incomplete)
                .peekable();
            if report.receivers == 1 && candidates.peek().is_some() {
                for (at, missing) in candidates {
                    report.push(Check {
                        code: "requestEnvelope",
                        at: at.clone(),
                        receiver: Some(protocol.at.clone()),
                        missing: missing.clone(),
                        ..Default::default()
                    });
                }
            } else {
                report.gap("noSender", String::new(), protocol.at.clone(), vec![]);
            }
        }
        return;
    };
    let Some(protocol) = endpoints.next() else {
        report.gap("noServer", String::new(), sender.at.clone(), vec![]);
        return;
    };
    if report.senders > 1 {
        report.gap(
            "ambiguousSender",
            String::new(),
            sender.at.clone(),
            senders.take(8).map(|s| s.at.clone()).collect(),
        );
        return;
    };
    if report.receivers > 1 {
        report.gap(
            "ambiguousServer",
            String::new(),
            protocol.at.clone(),
            endpoints.take(8).map(|e| e.at.clone()).collect(),
        );
        return;
    }
    if let Some(reply) = &sender.reply_id_check {
        report.push(Check {
            code: "replyId",
            subject: "id".into(),
            at: sender.at.clone(),
            receiver: Some(reply.clone()),
            ..Default::default()
        });
    }
    let Some((calls, camel)) = client::calls(sources.values().map(|s| &s.client)) else {
        return;
    };
    // A method may be used by a test, a dynamic call or another client.
    // Missing desktop evidence is informational and never fails strict mode.
    report.receiver_methods = protocol.methods.len();
    let observed: BTreeSet<_> = calls.iter().map(|c| c.method.as_str()).collect();
    for (name, method) in &protocol.methods {
        if observed.contains(name.as_str()) {
            report.observed_methods += 1;
        } else if report.unobserved.len() < 512 {
            report.unobserved.push(Check {
                code: "noDesktopCall",
                subject: name.clone(),
                at: method.at.clone(),
                handler: method.handler.clone(),
                ..Default::default()
            });
        }
    }
    let owner = |file: &str| match owners.get(file)?.as_slice() {
        [one] => Some(*one),
        _ => None,
    };
    for call in calls {
        let mut check = Check {
            code: "unverified",
            subject: call.method.clone(),
            at: call.at.clone(),
            caller: call.caller.clone(),
            ..Default::default()
        };
        if call.method.is_empty() {
            report.push(check);
            continue;
        }
        let Some(server) = protocol.methods.get(&call.method) else {
            check.receiver = Some(protocol.at.clone());
            if !protocol.partial && !incomplete {
                check.code = "unknownMethod";
            }
            report.push(check);
            continue;
        };
        check.receiver = Some(server.at.clone());
        check.handler = server.handler.clone();
        if let Some(shape) = server.shape(sources.values().map(|s| &s.server)) {
            check.schema = shape.at.clone();
            if let Some(sets) = &call.fields {
                check.compare(sets, shape, camel);
            }
        }
        // An IPC boundary is not a direct function call. If one file belongs
        // to several features the evidence stays in the report only.
        let target = check.schema.as_ref().unwrap_or(&server.at);
        if let (Some(from), Some(to)) = (owner(&call.at.file), owner(&target.file)) {
            if from != to && check.code == "matched" {
                links.insert(Link {
                    from,
                    to,
                    kind: "message",
                    label: call.method.clone(),
                    file: call.at.file.clone(),
                    line: call.at.line,
                    target_file: target.file.clone(),
                    target_line: target.line,
                });
            }
        }
        report.push(check);
    }
}

impl Check {
    fn compare(&mut self, sets: &[client::Keys], shape: &server::Shape, camel: bool) {
        let mut missing = BTreeSet::new();
        let mut extra = BTreeSet::new();
        let mut failures = 0;
        for fields in sets {
            let mut sent = BTreeSet::new();
            let mut incompatible = false;
            for (name, kind) in fields {
                let field = if camel {
                    client::camel_case(name)
                } else {
                    name.clone()
                };
                if !sent.insert(field.clone()) {
                    self.code = "unverified";
                    return;
                }
                if let (Some(&expected), Some(actual)) = (shape.types.get(&field), *kind) {
                    if actual != expected
                        && !(actual == JsonKind::Null && shape.nullable.contains(&field))
                    {
                        self.types.insert(TypeMismatch {
                            field,
                            expected,
                            actual,
                        });
                        incompatible = true;
                    }
                }
            }
            if incompatible
                || !shape.required.is_subset(&sent)
                || (shape.deny_unknown && !sent.is_subset(&shape.known))
            {
                failures += 1;
            }
            missing.extend(shape.required.difference(&sent).cloned());
            extra.extend(sent.difference(&shape.known).cloned());
        }
        self.missing = missing.into_iter().collect();
        self.extra = extra.into_iter().collect();
        self.code = if failures > 0 && failures < sets.len() {
            "conditionalFields"
        } else if !self.missing.is_empty() {
            "missingFields"
        } else if shape.deny_unknown && !self.extra.is_empty() {
            "rejectedFields"
        } else if !self.types.is_empty() {
            "typeMismatch"
        } else if !self.extra.is_empty() {
            "extraFields"
        } else {
            "matched"
        };
    }
}
