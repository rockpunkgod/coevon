//! Legacy projected anchors and schema-2 locations use different evidence to link a changed line.
use super::{covered, legacy::Blocks, parsed_symbols, Span};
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
    Baseline { surviving: &'a [Span] },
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
    ) -> Result<Option<Vec<Span>>, String> {
        let FileView {
            file,
            relative,
            bytes,
            need_symbols,
            revision,
        } = view;
        let contents = String::from_utf8_lossy(bytes);
        let legacy = Blocks::new(file, &contents);
        let spans = if need_symbols {
            parsed_symbols(file, bytes)?.or_else(|| legacy.symbols())
        } else {
            None
        };
        let parsed = spans.as_deref();
        let Blocks {
            language,
            lines,
            definitions: mut blocks,
        } = legacy;
        for d in &mut blocks {
            while d.end > d.line && lines.get(d.end - 1).is_some_and(|s| s.trim().is_empty()) {
                d.end -= 1;
            }
        }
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
                if target.is_empty()
                    || language.is_none()
                    || blocks.iter().any(|d| {
                        d.name == target
                            && covered(
                                ranges,
                                &Span {
                                    name: String::new(),
                                    signature_hash: None,
                                    lo: d.line as u64,
                                    hi: d.end as u64,
                                },
                            )
                    })
                {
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
        if !include_unmapped || language.is_none() || blocks.is_empty() {
            return Ok(spans);
        }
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
                let live: BTreeSet<_> = surviving.iter().map(|s| s.name.as_str()).collect();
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
