//! The feature map: groups of pages, requests and files the engine found, and which of them may change together. The
//! projection is disposable: the background service works out the selection again before it shows a review.

use crate::{records, tr};
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet};

records! {
    GuideRoute { kind: String, path: String, method: String, file: String, line: i32 }
    GuideLink {
        from: usize, to: usize, kind: String, label: String, file: String, line: i32, target_file: String, target_line: i32,
    }
    GuideCoverage { parsed: i32, skipped: i32, unmatched: i32, limited: bool }
    GuideSite { file: String, line: i32 }
    GuideTypeMismatch { field: String, expected: String, actual: String }
    GuideCheck {
        code: String, subject: String, at: GuideSite, caller: Option<String>, receiver: Option<GuideSite>,
        handler: Option<GuideSite>, schema: Option<GuideSite>, missing: Vec<String>, extra: Vec<String>,
        candidates: Vec<GuideSite>, methods: Vec<String>, types: Vec<GuideTypeMismatch>,
    }
    GuideDiagnostics {
        passed: i32, errors: i32, review: i32, matched_http: i32, truncated: bool, entries: Vec<GuideCheck>,
        receiver_methods: i32, observed_methods: i32, unobserved: Vec<GuideCheck>, draft_gap_count: i32,
        draft_gaps: Vec<GuideCheck>, translation_files: i32, translation_messages: i32,
    }
    GuideGroup {
        id: String, name: String, ids: Vec<String>, files: Vec<String>, tests: Vec<String>, shared: Vec<usize>,
        routes: Vec<GuideRoute>, topic: String, affected: Vec<usize>, read_only_file: Option<String>, affected_limited: bool,
        evidence_only: bool,
    }
    GuideDoc {
        revision: String, groups: Vec<GuideGroup>, links: Vec<GuideLink>, coverage: GuideCoverage,
        diagnostics: Option<GuideDiagnostics>,
    }
}

impl GuideRoute {
    pub fn label(&self) -> String {
        if self.method.is_empty() {
            self.path.clone()
        } else {
            format!("{} {}", self.method, self.path)
        }
    }
}
impl GuideCheck {
    pub fn is_translation(&self) -> bool {
        self.at.file.to_lowercase().ends_with(".ftl")
    }
    pub fn matches(&self, query: &str) -> bool {
        let q = query.to_lowercase();
        let hit = |t: &str| t.to_lowercase().contains(&q);
        q.is_empty()
            || hit(&self.subject)
            || self.caller.as_deref().is_some_and(hit)
            || hit(&self.at.file)
            || [&self.receiver, &self.schema, &self.handler]
                .into_iter()
                .flatten()
                .chain(&self.candidates)
                .any(|s| hit(&s.file))
            || self
                .missing
                .iter()
                .chain(&self.extra)
                .chain(&self.methods)
                .any(|s| hit(s))
            || self.types.iter().any(|t| hit(&t.field))
    }
}
impl GuideGroup {
    pub fn automatic(&self) -> bool {
        self.id.starts_with("file:")
    }
    pub fn page(&self) -> &str {
        self.routes
            .iter()
            .find(|r| r.kind == "page")
            .map_or("", |r| &r.path)
    }
    pub fn is_api(&self) -> bool {
        self.routes.iter().any(|r| r.kind == "api")
    }
    pub fn title(&self) -> String {
        if self.id.starts_with("module:") {
            return self.name.clone();
        }
        let topic = if self.topic.is_empty() {
            self.name.clone()
        } else {
            tr!(format!("guide-topic-{}", self.topic))
        };
        if self.automatic() && !self.page().is_empty() {
            return tr!("guide-page-name", name = topic);
        }
        if self.automatic() && self.is_api() {
            return tr!("guide-api-name", name = topic);
        }
        if self.name.to_lowercase().contains(&topic.to_lowercase()) {
            self.name.clone()
        } else {
            topic
        }
    }
    /// Where looking inside starts.
    pub fn drill(&self) -> &str {
        if self.id.starts_with("stage:") {
            &self.id
        } else {
            self.ids.first().map_or("", |s| s)
        }
    }
}

#[derive(Default, Clone)]
pub struct Scope {
    pub files: Vec<String>,
    pub shared: Vec<String>,
    pub locked_by: Vec<usize>,
    pub blocked: HashSet<usize>,
}

pub struct Guide {
    pub doc: GuideDoc,
    outgoing: HashMap<usize, Vec<usize>>,
    incoming: HashMap<usize, Vec<usize>>,
    names: RefCell<(String, Vec<String>)>,
}

impl Guide {
    pub fn new(mut doc: GuideDoc) -> Self {
        let n = doc.groups.len();
        doc.links.retain(|l| l.from < n && l.to < n);
        for g in &mut doc.groups {
            g.shared.retain(|i| *i < n);
            g.affected.retain(|i| *i < n);
        }
        // Keep page → action → request together, ahead of leaf elements. No ranking ever adds a link or changes which files
        // can be selected.
        let asks: HashSet<usize> = doc
            .links
            .iter()
            .filter(|e| matches!(e.kind.as_str(), "http" | "message" | "call"))
            .map(|e| e.from)
            .collect();
        let first = |e: &GuideLink| {
            matches!(e.kind.as_str(), "http" | "message")
                || matches!(e.kind.as_str(), "component" | "call") && asks.contains(&e.to)
        };
        let (mut outgoing, mut incoming): (HashMap<usize, Vec<usize>>, HashMap<usize, Vec<usize>>) =
            Default::default();
        let kept: Vec<usize> = (0..doc.links.len())
            .filter(|&i| doc.links[i].from != doc.links[i].to && doc.links[i].kind != "reexport")
            .collect();
        for &i in &kept {
            incoming.entry(doc.links[i].to).or_default().push(i);
        }
        for want in [true, false] {
            for &i in kept.iter().filter(|&&i| first(&doc.links[i]) == want) {
                outgoing.entry(doc.links[i].from).or_default().push(i);
            }
        }
        Guide {
            doc,
            outgoing,
            incoming,
            names: Default::default(),
        }
    }

    fn links<'a>(
        &'a self,
        side: &'a HashMap<usize, Vec<usize>>,
        i: usize,
    ) -> impl Iterator<Item = &'a GuideLink> {
        side.get(&i)
            .into_iter()
            .flatten()
            .map(|&k| &self.doc.links[k])
    }
    pub fn next(&self, i: usize) -> Vec<usize> {
        let mut out = Vec::new();
        for e in self.links(&self.outgoing, i) {
            if !out.contains(&e.to) {
                out.push(e.to);
            }
        }
        out
    }

    /// Follows actual dependencies, keeping branches, cycles and unconnected groups visible once each. A gap between
    /// neighbours always means no arrow.
    pub fn diagram(&self, visible: &HashSet<usize>) -> Vec<usize> {
        let mut starts: Vec<usize> = visible.iter().copied().collect();
        starts.sort_by_key(|&i| {
            (
                self.links(&self.incoming, i)
                    .any(|e| visible.contains(&e.from)),
                self.doc.groups[i].page().is_empty(),
                i,
            )
        });
        let mut left = visible.clone();
        let mut out = Vec::with_capacity(left.len());
        for start in starts {
            let mut at = Some(start);
            while let Some(i) = at.filter(|i| left.remove(i)) {
                out.push(i);
                at = self.next(i).into_iter().find(|n| left.contains(n));
            }
        }
        out
    }

    pub fn description(&self, i: usize, context: Option<&HashSet<usize>>) -> String {
        let seen = |j: &usize| context.is_none_or(|c| c.contains(j));
        let act = self
            .links(&self.outgoing, i)
            .find(|e| matches!(e.kind.as_str(), "component" | "http" | "message") && seen(&e.to));
        if let Some(e) = act {
            return tr!(
                if e.kind == "component" {
                    "guide-shows"
                } else {
                    "guide-requests"
                },
                names = self.name(e.to)
            );
        }
        if let Some(e) = self
            .links(&self.incoming, i)
            .find(|e| matches!(e.kind.as_str(), "http" | "message") && seen(&e.from))
        {
            return tr!("guide-handles", names = self.name(e.from));
        }
        let others: Vec<String> = self.doc.groups[i]
            .affected
            .iter()
            .filter(|j| seen(j))
            .take(2)
            .map(|&j| self.name(j))
            .collect();
        if !others.is_empty() {
            return tr!("guide-affects", names = crate::tr::joined(others));
        }
        self.doc.groups[i].page().into()
    }

    /// A shared file stays locked until every group using it is selected.
    pub fn scope(&self, chosen: &BTreeSet<usize>) -> Scope {
        let groups = &self.doc.groups;
        let mut locked_by = Vec::new();
        for &j in chosen.iter().flat_map(|&i| &groups[i].shared) {
            if !chosen.contains(&j) && !locked_by.contains(&j) {
                locked_by.push(j);
            }
        }
        let exclude: HashSet<&String> = locked_by.iter().flat_map(|&i| &groups[i].files).collect();
        let files: BTreeSet<&String> = chosen.iter().flat_map(|&i| &groups[i].files).collect();
        let (shared, free): (Vec<&String>, Vec<&String>) =
            files.into_iter().partition(|f| exclude.contains(f));
        Scope {
            files: free.into_iter().cloned().collect(),
            shared: shared.into_iter().cloned().collect(),
            blocked: chosen
                .iter()
                .copied()
                .filter(|&i| groups[i].files.iter().all(|f| exclude.contains(f)))
                .collect(),
            locked_by,
        }
    }

    /// Two different permissions must never appear to have the same name: the page or request tells them apart, then the file.
    pub fn name(&self, i: usize) -> String {
        if self.names.borrow().0 != crate::tr::current() {
            let groups = &self.doc.groups;
            let mut names: Vec<String> = groups.iter().map(GuideGroup::title).collect();
            let twice = |names: &[String]| -> Vec<usize> {
                let mut count: HashMap<String, usize> = HashMap::new();
                names
                    .iter()
                    .for_each(|n| *count.entry(n.to_lowercase()).or_default() += 1);
                (0..names.len())
                    .filter(|&i| count[&names[i].to_lowercase()] > 1)
                    .collect()
            };
            for i in twice(&names) {
                let g = &groups[i];
                let label = g
                    .routes
                    .iter()
                    .find(|r| matches!(r.kind.as_str(), "page" | "api"))
                    .map(GuideRoute::label)
                    .unwrap_or_else(|| {
                        if g.automatic() && g.name == names[i] {
                            g.read_only_file
                                .clone()
                                .or_else(|| g.files.first().cloned())
                                .unwrap_or_default()
                        } else {
                            g.name.clone()
                        }
                    });
                if !label.is_empty() && label != names[i] {
                    names[i] += &format!(" · {label}");
                }
            }
            for i in twice(&names) {
                names[i] += &format!(" · {}", groups[i].id);
            }
            *self.names.borrow_mut() = (crate::tr::current().into(), names);
        }
        self.names.borrow().1[i].clone()
    }

    pub fn affected(&self, chosen: &BTreeSet<usize>) -> Vec<usize> {
        let all: BTreeSet<usize> = chosen
            .iter()
            .flat_map(|&i| &self.doc.groups[i].affected)
            .copied()
            .filter(|i| !chosen.contains(i))
            .collect();
        let mut out: Vec<usize> = all.into_iter().collect();
        out.sort_by_key(|&i| self.doc.groups[i].page().is_empty());
        out
    }
}
