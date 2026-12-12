//! Legacy projected anchors and schema-2 locations use different evidence to link a changed line.
use super::{c_language, covered, file_symbols, legacy::Blocks, FileSymbols, Span};
use archmap_core::{anchor_text::split_anchor, MapDocument};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
/// Legacy projections are source-relative. Schema-2 and relocated files are repo-relative.
pub(super) fn scope(
    doc: &MapDocument,
    diagnostics: &[Value],
) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut legacy = BTreeSet::new();
    let mut modern = BTreeSet::new();
    for (code, extra) in doc
        .nodes()
        .map(|n| (&n.code, &n.extra))
        .chain(doc.modules.iter().map(|m| (&m.code, &m.extra)))
    {
        if let Some(anchors) = extra.get("anchors") {
            modern.extend(
                anchors
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|a| a["file"].as_str())
                    .map(str::to_owned),
            );
        } else {
            legacy.extend(code.iter().map(|r| split_anchor(r).0.replace('\\', "/")));
        }
    }
    modern.extend(
        diagnostics
            .iter()
            .filter_map(|d| d["source"]["file"].as_str())
            .map(str::to_owned),
    );
    (legacy, modern)
}
#[derive(Default)]
pub(super) struct Touched {
    pub names: BTreeMap<String, BTreeSet<String>>,
    pub unmapped: BTreeSet<String>,
}
fn short(symbol: &str) -> String {
    symbol
        .replace("::", ".")
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_owned()
}
pub(super) enum Revision<'a> {
    Current,
    Baseline { surviving: Option<&'a FileSymbols> },
}
pub(super) struct FileView<'a> {
    pub file: &'a str,
    pub relative: &'a str,
    pub bytes: &'a [u8],
    pub need_symbols: bool,
    pub revision: Revision<'a>,
}
impl Touched {
    pub fn record(
        &mut self,
        doc: &MapDocument,
        diagnostics: &[Value],
        ranges: &Option<Vec<(u64, u64)>>,
        include_unmapped: bool,
        view: FileView<'_>,
    ) -> Result<Option<FileSymbols>, String> {
        let FileView {
            file,
            relative,
            bytes,
            need_symbols,
            revision,
        } = view;
        let contents = String::from_utf8_lossy(bytes);
        let mut legacy = Blocks::new(file, &contents);
        let is_c = c_language(file).is_some();
        let spans = if need_symbols || is_c {
            file_symbols(file, bytes, &legacy)?
        } else {
            None
        };
        let parsed = spans.as_ref().map(|s| s.spans.as_slice());
        trim_blocks(&mut legacy);
        let language = legacy.language;
        let mut bound_by_name = BTreeSet::new();
        let mut modern = Vec::new();
        for (oid, refs, fields) in doc
            .nodes()
            .map(|n| (&n.id, &n.code, &n.extra))
            .chain(doc.modules.iter().map(|m| (&m.id, &m.code, &m.extra)))
        {
            if let Some(anchors) = fields.get("anchors") {
                for anchor in anchors.as_array().into_iter().flatten() {
                    let row = diagnostics
                        .iter()
                        .find(|r| r["owner_id"] == *oid && r["anchor_id"] == anchor["id"]);
                    let source = row.map(|r| &r["source"]).unwrap_or(&Value::Null);
                    let stored_file = anchor["file"].as_str();
                    let filename = source["file"].as_str().or(stored_file);
                    let baseline = matches!(revision, Revision::Baseline { .. });
                    if filename != Some(file) && !(baseline && stored_file == Some(file)) {
                        continue;
                    }
                    let symbol = anchor["symbol"].as_str().unwrap_or("");
                    // Diagnostic ranges describe the working tree, even when the anchor moved.
                    let mut location = (!baseline)
                        .then_some(source)
                        .and_then(|s| {
                            s["range"]["start_line"]
                                .as_u64()
                                .zip(s["range"]["end_line"].as_u64())
                        })
                        .map(|(lo, hi)| Span {
                            name: short(symbol),
                            signature_hash: None,
                            lo,
                            hi,
                        });
                    let mut possible_old_match = false;
                    if location.is_none() && anchor["kind"] == "symbol" {
                        let qualified = symbol.replace("::", ".");
                        let matching = parsed
                            .into_iter()
                            .flatten()
                            .filter(|v| v.name.replace("::", ".") == qualified);
                        let signature = anchor["signature_hash"].as_str();
                        let has_signature = signature.is_some()
                            && matching
                                .clone()
                                .any(|s| s.signature_hash.as_deref() == signature);
                        let mut found = matching
                            .filter(|s| !has_signature || s.signature_hash.as_deref() == signature);
                        if let Some(one) = found.next() {
                            if let Some(two) = found.next() {
                                // With no distinguishing fingerprint, any of these overloads
                                // in a removed range can be the mapped definition.
                                possible_old_match = baseline
                                    && (covered(ranges, one)
                                        || covered(ranges, two)
                                        || found.any(|s| covered(ranges, s)));
                            } else {
                                location = Some(one.clone());
                            }
                        }
                    }
                    if possible_old_match
                        || location
                            .as_ref()
                            .map_or(!baseline || ranges.is_none(), |s| covered(ranges, s))
                    {
                        self.names
                            .entry(oid.clone())
                            .or_default()
                            .insert(if symbol.is_empty() {
                                file.into()
                            } else {
                                symbol.into()
                            });
                        if include_unmapped && anchor["kind"] == "symbol" {
                            if let Some(mut span) = location {
                                span.name = short(
                                    row.and_then(|r| r["candidate"]["symbol"].as_str())
                                        .unwrap_or(symbol),
                                );
                                modern.push(span);
                            }
                        }
                    }
                }
                continue;
            }
            for item in refs {
                let (f, symbol) = split_anchor(item);
                if f.replace('\\', "/") != relative {
                    continue;
                }
                let normalized = symbol.replace("::", ".");
                let parts: Vec<_> = normalized.split('.').filter(|p| !p.is_empty()).collect();
                if include_unmapped {
                    bound_by_name.extend(parts.iter().map(|s| s.to_string()));
                }
                let target = parts.last().copied().unwrap_or("");
                // Match names as check does. A trusted C type can share its name
                // with a function, but uses of that type do not extend its range.
                let trusted = spans.as_ref().filter(|s| is_c && !s.c_fallback);
                let mut named_blocks = legacy.definitions.iter().filter(|d| d.name == target);
                let mut type_ranges = trusted
                    .into_iter()
                    .flat_map(|s| &s.types)
                    .filter(|s| s.name == target)
                    .peekable();
                let has_type = type_ranges.peek().is_some();
                let in_reader = trusted.is_some_and(|symbols| {
                    symbols
                        .spans
                        .iter()
                        .any(|s| short(&s.name) == target && covered(ranges, s))
                }) || type_ranges.any(|s| covered(ranges, s));
                let in_range = named_blocks.any(|d| {
                    if in_reader || has_type {
                        return in_reader;
                    }
                    // A block that starts inside a reader function is that function or a
                    // mention inside another one, so the reader decides it. A C++ class head
                    // still counts there (local classes, a head sharing a line with a member).
                    if trusted.is_some_and(|symbols| {
                        symbols
                            .spans
                            .iter()
                            .any(|s| s.lo <= d.line as u64 && d.line as u64 <= s.hi)
                    }) && !(c_language(file) == Some("cpp")
                        && cpp_class_header(legacy.lines[d.line - 1], target))
                    {
                        return false;
                    }
                    ranges.as_ref().is_none_or(|r| {
                        r.iter()
                            .any(|(lo, hi)| *lo <= d.end as u64 && d.line as u64 <= *hi)
                    })
                });
                if target.is_empty() || language.is_none() || in_range {
                    self.names
                        .entry(oid.clone())
                        .or_default()
                        .insert(if target.is_empty() {
                            file.into()
                        } else {
                            target.into()
                        });
                }
            }
        }
        let mixed_readers = matches!(revision, Revision::Baseline { surviving: Some(current) }
            if spans.as_ref().is_some_and(|old| old.c_fallback != current.c_fallback));
        if !include_unmapped || language.is_none() || mixed_readers {
            return Ok(spans);
        }
        let blocks = ownership_blocks(legacy, spans.as_ref(), c_language(file));
        let excluded = doc
            .extra
            .get("excluded_functions")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .filter_map(|a| {
                let (f, symbol) = split_anchor(a);
                (f == relative).then(|| symbol.replace("::", "."))
            })
            .collect::<BTreeSet<_>>();
        let ignored = parsed
            .into_iter()
            .flatten()
            .filter(|s| {
                excluded.contains(&s.name.replace("::", ".")) || excluded.contains(&short(&s.name))
            })
            .chain(&modern)
            .collect::<Vec<_>>();
        let mut innermost = BTreeSet::new();
        if let Some(ranges) = ranges {
            // The innermost block can change only at a block boundary or the start of a hunk.
            let mut points = ranges.iter().map(|(lo, _)| *lo).collect::<BTreeSet<_>>();
            for d in &blocks {
                for p in [d.line as u64, d.end as u64 + 1] {
                    if ranges.iter().any(|(a, b)| *a <= p && p <= *b) {
                        points.insert(p);
                    }
                }
            }
            for p in points {
                if let Some(d) = blocks
                    .iter()
                    .filter(|d| (d.line as u64) <= p && p <= d.end as u64)
                    .max_by_key(|d| (d.line, &d.name))
                {
                    innermost.insert((d.line, &d.name));
                }
            }
        } else {
            innermost.extend(blocks.iter().map(|d| (d.line, &d.name)));
        }
        let surviving = match revision {
            Revision::Current => None,
            Revision::Baseline { surviving } => {
                let live: BTreeSet<_> = surviving
                    .into_iter()
                    .flat_map(|current| &current.spans)
                    .map(|s| s.name.as_str())
                    .collect();
                Some(
                    parsed
                        .into_iter()
                        .flatten()
                        .filter(|s| live.contains(s.name.as_str()))
                        .map(|s| (s.lo, s.name.rsplit(['.', ':']).next().unwrap_or("")))
                        .collect::<BTreeSet<_>>(),
                )
            }
        };
        let missing = innermost
            .into_iter()
            .filter(|(line, name)| {
                surviving
                    .as_ref()
                    .is_none_or(|lines| lines.contains(&(*line as u64, name.as_str())))
                    && !bound_by_name.contains(*name)
                    && !ignored.iter().any(|s| {
                        s.lo <= *line as u64
                            && *line as u64 <= s.hi
                            && short(&s.name) == name.as_str()
                    })
            })
            .map(|(_, s)| s)
            .collect::<BTreeSet<_>>();
        self.unmapped
            .extend(missing.into_iter().map(|name| format!("{file}: {name}")));
        Ok(spans)
    }
}

pub(super) fn ownership_blocks(
    legacy: Blocks<'_>,
    symbols: Option<&FileSymbols>,
    language: Option<&str>,
) -> Vec<crate::source_code::Definition> {
    if let Some(funcs) = symbols.filter(|s| language.is_some() && !s.c_fallback) {
        return funcs
            .spans
            .iter()
            .map(|s| crate::source_code::Definition {
                line: s.lo as usize,
                end: s.hi as usize,
                name: short(&s.name),
                block: true,
            })
            .collect();
    }
    let Blocks {
        lines,
        mut definitions,
        ..
    } = legacy;
    if symbols.is_some_and(|s| s.c_fallback) {
        filter_c_blocks(&lines, &mut definitions);
    }
    definitions
}

pub(super) fn trim_blocks(legacy: &mut Blocks<'_>) {
    for d in &mut legacy.definitions {
        while d.end > d.line
            && legacy
                .lines
                .get(d.end - 1)
                .is_some_and(|s| s.trim().is_empty())
        {
            d.end -= 1;
        }
    }
}

// A step can point to a C++ class as a whole, including all its members.
fn cpp_class_header(line: &str, target: &str) -> bool {
    static CLASS: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"\b(?:class|struct)\s+(\w+)\b\s*(?:final\s*)?(?:\{|:|$)").unwrap()
    });
    CLASS.captures_iter(line).any(|m| &m[1] == target)
}

// Only retained blocks can hide later blocks. A removed tag declaration cannot hide a function.
fn filter_c_blocks(lines: &[&str], blocks: &mut Vec<crate::source_code::Definition>) {
    static TAG: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"\b(?:struct|union|enum)\s+(\w+)\b").unwrap()
    });
    let mut end = 0;
    blocks.retain(|d| {
        if d.line <= end
            || TAG
                .captures_iter(lines[d.line - 1])
                .any(|tag| tag[1] == d.name)
        {
            return false;
        }
        // A .h file can contain C++ classes even when it uses the C grammar.
        let header = lines[d.line - 1].split('{').next().unwrap_or("");
        if header.match_indices(&d.name).any(|(i, name)| {
            !header[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_')
                && header[i + name.len()..].trim_start().starts_with('(')
        }) {
            end = d.end;
        }
        true
    });
}
