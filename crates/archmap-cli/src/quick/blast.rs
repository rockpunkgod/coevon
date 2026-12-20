use super::{command, map_code, split_anchor, Item, Page, View};
use crate::guard::Selection;
use archmap_infra::{
    guide::index::{self, Hints},
    scope,
};
use std::{
    cmp::Reverse,
    collections::{BTreeSet, HashMap},
};

// Sort by the saved selection, then evidence and degree. A row earns
// its permission badge only after this page's file checks have finished.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Row {
    risk: u8,
    rank: u8,
    degree: Reverse<usize>,
    text: String,
    file: String,
    indexed: bool,
}

impl View<'_> {
    pub(super) fn blast(&self, target: &str, page: Page) -> Result<String, String> {
        if target.is_empty() {
            return Err("用法 coevon blast <步骤、文件或符号>".into());
        }
        let root = map_code::root_of(self.ws);
        let key = target.replace('\\', "/");
        let (path, name) = split_anchor(&key);
        let id = self.items().any(|i| i.id == key);
        let stage = !id && self.doc.stages.iter().any(|s| s.id == key);
        // A draft often uses a page's function as the title of a step that
        // also owns its children. Prefer the exact anchor for a symbol query.
        let specific = !id
            && !stage
            && self.items().any(|i| {
                i.code.iter().any(|a| {
                    let (file, symbol) = split_anchor(a);
                    symbol == key
                        || (map_code::in_repo(&root, file) == path
                            && (name.is_empty() || name == symbol))
                })
            });
        let mut paths = BTreeSet::new();
        let mut selected = BTreeSet::new();
        let mut named = BTreeSet::new();
        let mut items = HashMap::new();
        for i in self.items() {
            items.insert(i.id, i);
            let whole = if id {
                i.id == key
            } else if stage {
                i.stage == key
            } else {
                !specific && i.title == key
            };
            if whole {
                selected.insert(i.id);
            }
            for anchor in i.code {
                let (file, symbol) = split_anchor(anchor);
                let file = map_code::in_repo(&root, file);
                if whole
                    || !id
                        && !stage
                        && ((file == path && (name.is_empty() || name == symbol))
                            || (!symbol.is_empty() && key == symbol))
                {
                    selected.insert(i.id);
                    paths.insert(file.clone());
                    if !symbol.is_empty() {
                        named.insert((file, symbol));
                    }
                }
            }
        }
        let lookup = if !name.is_empty() && !id && !stage {
            Some((name, Some(path)))
        } else if !id && !stage && !paths.contains(&key) {
            Some((key.as_str(), None))
        } else if named.len() == 1 {
            named.first().map(|(f, s)| (*s, Some(f.as_str())))
        } else {
            // A step in a generated map can contain the entry and many
            // helpers. Only choose the title when it identifies one anchor.
            items.get(key.as_str()).and_then(|item| {
                let title = item.title.split(['(', '（']).next()?.trim();
                let mut matches = named.iter().filter(|(_, s)| *s == title);
                let (file, symbol) = matches.next()?;
                matches
                    .next()
                    .is_none()
                    .then_some((*symbol, Some(file.as_str())))
            })
        };
        let query = index::lookup(
            self.ws,
            self.path,
            self.bytes,
            self.activity_root,
            &paths,
            lookup,
            page.offset,
        );
        let fallback = Hints {
            stale: query.is_err(),
            ..Default::default()
        };
        let mut reader = query.ok().flatten();
        let hints = reader.as_ref().map_or(&fallback, index::Reader::hints);
        if let Some(def) = hints.defs.first().filter(|_| hints.defs.len() == 1) {
            paths.insert(def.file.clone());
            for i in self.items() {
                if i.code.iter().any(|a| {
                    let (f, s) = split_anchor(a);
                    map_code::in_repo(&root, f) == def.file && (s.is_empty() || s == def.label)
                }) {
                    selected.insert(i.id);
                }
            }
        }
        if let Some(file) = &hints.file {
            paths.insert(file.clone());
        }
        if selected.is_empty()
            && hints.defs.is_empty()
            && hints.file.is_none()
            && hints.choices.is_none()
        {
            let message = if hints.stale {
                "索引已变化，请运行 coevon index 后重查"
            } else {
                "未找到该步骤、文件或定义。用 coevon entry 搜索地图，或运行 coevon index 更新本地索引"
            };
            return Err(message.into());
        }
        let scope = Selection::load(self);
        let allowed = |file: &str| matches!(&scope, Ok(Some(s)) if s.files.contains(file));
        let badge = |file: &str, verified: bool| {
            if file.is_empty() || matches!(scope, Ok(None)) {
                ""
            } else if allowed(file) && (verified || scope::open_plain(&self.ws.repo, file).is_ok())
            {
                "[ALLOW] "
            } else {
                "[LOCK] "
            }
        };
        if let Some(choices) = &hints.choices {
            let note = if hints.stale {
                " stale"
            } else if hints.partial {
                " partial"
            } else {
                ""
            };
            return page.window(
                &format!(
                    "# multiple defs | {} indexed{note} | {target}",
                    hints.total_defs
                ),
                hints.total_defs,
                choices.iter().map(|entry| match entry {
                    Some(h) => format!(
                        "{}def {}:{}-{} {}",
                        badge(&h.file, true),
                        h.file,
                        h.line,
                        h.last,
                        h.label
                    ),
                    None => "? stale | coevon index".into(),
                }),
                "next: coevon blast <file>:<symbol>",
            );
        }
        let mut rows = BTreeSet::new();
        let mut focus = None;
        let mut add = |rank, degree, file: &str, text, indexed| {
            rows.insert(Row {
                risk: if rank == 0 {
                    0
                } else {
                    1 + u8::from(allowed(file))
                },
                rank,
                degree: Reverse(degree),
                text,
                file: file.to_owned(),
                indexed,
            });
        };
        for h in &hints.defs {
            let location = format!("{}:{}-{}", h.file, h.line, h.last);
            focus.get_or_insert(location.clone());
            add(0, 0, &h.file, format!("def {location} {}", h.label), true);
        }
        if hints.defs.len() > 1 {
            let note = if hints.stale {
                " stale"
            } else if hints.partial {
                " partial"
            } else {
                ""
            };
            return page.format(
                &format!(
                    "# multiple defs | {}/{}{} | {target}",
                    hints.defs.len(),
                    hints.total_defs,
                    note
                ),
                rows.into_iter()
                    .map(|row| format!("{}{}", badge(&row.file, true), row.text))
                    .collect(),
                "next: coevon slice <file>:<line>",
            );
        }
        let resolved: BTreeSet<_> = hints
            .related
            .iter()
            .filter(|h| h.kind != "ref?")
            .map(|h| (&h.file, h.line, &h.label))
            .collect();
        for h in &hints.related {
            if h.kind == "ref?" && resolved.contains(&(&h.file, h.line, &h.label)) {
                continue;
            }
            add(
                if h.kind == "ref?" { 3 } else { 1 },
                0,
                &h.file,
                format!("{} {}:{} {}", h.kind, h.file, h.line, h.label),
                true,
            );
        }
        let edges = self.doc.edges();
        let mut degree = HashMap::new();
        for edge in edges.iter().filter(|e| !e.trace_only) {
            *degree.entry(edge.source.as_str()).or_insert(0usize) += 1;
            *degree.entry(edge.target.as_str()).or_insert(0usize) += 1;
        }
        let collapse = matches!(scope, Ok(None));
        let remaining = paths.len() - hints.defs.len();
        for (shown, file) in paths
            .iter()
            .filter(|f| !hints.defs.iter().any(|d| &d.file == *f))
            .enumerate()
        {
            if collapse && shown == 2 && remaining > 3 && (id || stage) {
                add(
                    3,
                    0,
                    "",
                    format!(
                        "+{} files | {}",
                        remaining - shown,
                        command("entry", target)
                    ),
                    false,
                );
                break;
            }
            add(2, 0, file, format!("at {file}"), false);
            focus.get_or_insert_with(|| format!("{file}:1-20"));
        }
        let mut neighbor = |item: Item, kind: &str| {
            let degree = degree.get(item.id).copied().unwrap_or(0);
            let desc = format!("{kind} {} {}", item.id, item.title);
            if item.code.is_empty() {
                add(5, degree, "", desc, false);
                return;
            }
            let files: BTreeSet<_> = item
                .files(&root)
                .filter(|file| kind != "shared" || paths.contains(file))
                .collect();
            if collapse && files.len() > 1 {
                add(
                    if kind == "shared" { 1 } else { 4 },
                    degree,
                    "",
                    format!("{desc} ({} files)", files.len()),
                    false,
                );
                return;
            }
            for file in files {
                add(
                    if kind == "shared" { 1 } else { 4 },
                    degree,
                    &file,
                    format!("{desc} {file}"),
                    false,
                );
            }
        };
        for i in self
            .items()
            .filter(|i| !selected.contains(i.id) && i.files(&root).any(|f| paths.contains(&f)))
        {
            neighbor(i, "shared");
        }
        for edge in edges.iter().filter(|e| !e.trace_only) {
            let (other, dir) = match (
                selected.contains(edge.source.as_str()),
                selected.contains(edge.target.as_str()),
            ) {
                (true, false) => (&edge.target, "->"),
                (false, true) => (&edge.source, "<-"),
                _ => continue,
            };
            if let Some(&item) = items.get(other.as_str()) {
                neighbor(item, &format!("map {dir} {}", edge.kind));
            }
        }
        // Keep every candidate's position in the sorted snapshot. Previously
        // the first 64 files consumed the checks on *every* page, making the
        // rest unreachable even when the caller supplied a later offset.
        let total = rows.len();
        let mut remaining = page.budget;
        let visible: Vec<_> = rows
            .into_iter()
            .skip(page.offset)
            .take(index::PAGE_ROWS)
            .take_while(|row| {
                let room = remaining;
                remaining = remaining.saturating_sub(row.text.len() + 1);
                room > 0
            })
            .collect();
        if let Some(r) = reader.as_mut() {
            r.verify(
                visible
                    .iter()
                    .filter(|row| row.indexed)
                    .map(|row| row.file.as_str()),
            )?;
        }
        let hints = reader.as_ref().map_or(&fallback, index::Reader::hints);
        let state = match &scope {
            Ok(Some(_)) => "scope set",
            Ok(None) => "scope off",
            Err(_) => "scope invalid",
        };
        let status = if hints.stale {
            "stale, coevon index"
        } else if !hints.active {
            "map only"
        } else if hints.partial {
            "snapshot partial"
        } else {
            "snapshot"
        };
        let label = items
            .get(target)
            .map_or_else(|| target.to_owned(), |i| format!("{target} {}", i.title));
        let names = if hints.total_defs > 1 && !hints.defs.is_empty() {
            " | names ambiguous, ref? skipped"
        } else {
            ""
        };
        let header = format!("# {state} | {status} | {label} ({total}){names}");
        let hint = focus
            .as_deref()
            .map(|p| command("slice", p))
            .unwrap_or_else(|| "next: coevon entry".into());
        page.window(
            &header,
            total,
            visible.into_iter().map(|row| {
                if row.indexed && !reader.as_ref().is_some_and(|r| r.current(&row.file)) {
                    return "? stale | coevon index".into();
                }
                format!("{}{}", badge(&row.file, row.indexed), row.text)
            }),
            &hint,
        )
    }
}
