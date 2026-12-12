//! Compare a Git baseline to the working tree using NUL-delimited paths and parsed symbol extents.
mod batch;
mod legacy;
mod touched;
use super::{
    activity::Journal,
    anchors,
    facts::{c_family, safe_file},
    Workspace,
};
use crate::i18n::say;
use archmap_core::MapDocument;
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fs,
    path::Path,
};
#[derive(Clone, Debug)]
pub(crate) struct Span {
    pub(crate) name: String,
    signature_hash: Option<Box<str>>,
    pub(crate) lo: u64,
    pub(crate) hi: u64,
}
fn walk_ast(node: tree_sitter::Node, src: &[u8], scope: &[String], out: &mut Vec<Span>) {
    let kind = node.kind();
    let mut names = scope.to_vec();
    let is_fn = matches!(
        kind,
        "function_definition"
            | "function_item"
            | "method_declaration"
            | "constructor_declaration"
            | "local_function_statement"
            | "function_declaration"
            | "generator_function_declaration"
            | "method_definition"
            | "method_signature"
    );
    let class = matches!(
        kind,
        "class_definition"
            | "class_declaration"
            | "struct_declaration"
            | "record_declaration"
            | "namespace_declaration"
            | "interface_declaration"
            | "trait_item"
            | "mod_item"
            | "impl_item"
    );
    let arrow = kind == "variable_declarator"
        && node
            .child_by_field_name("value")
            .is_some_and(|v| matches!(v.kind(), "arrow_function" | "function_expression"));
    if is_fn || class || arrow {
        if let Some(name) = node
            .child_by_field_name(if kind == "impl_item" { "type" } else { "name" })
            .and_then(|n| n.utf8_text(src).ok())
        {
            names.push(name.into());
            if is_fn || arrow {
                out.push(Span {
                    name: names.join("."),
                    signature_hash: None,
                    lo: node.start_position().row as u64 + 1,
                    hi: node.end_position().row as u64 + u64::from(node.end_position().column > 0),
                });
            }
        }
    }
    for child in node.named_children(&mut node.walk()) {
        walk_ast(child, src, &names, out);
    }
}
fn c_language(file: &str) -> Option<&'static str> {
    match Path::new(file)
        .extension()?
        .to_str()?
        .to_ascii_lowercase()
        .as_str()
    {
        "c" | "h" => Some("c"),
        "cc" | "cpp" | "cxx" | "hpp" | "hh" | "hxx" => Some("cpp"),
        _ => None,
    }
}
fn parsed_symbols(file: &str, bytes: &[u8]) -> Result<Option<FileSymbols>, String> {
    let mut result = FileSymbols::default();
    if let Some(lang) = c_language(file) {
        let (defs, ok) = c_family::definitions_for_diff(bytes, lang)?;
        if !ok {
            return Ok(None);
        }
        for s in defs {
            let spans = match s["kind"].as_str() {
                Some("function") => &mut result.spans,
                Some("type") => &mut result.types,
                _ => continue,
            };
            spans.push(Span {
                name: s["qualified_name"].as_str().unwrap_or("").into(),
                signature_hash: s["signature_hash"].as_str().map(Into::into),
                lo: s["range"]["start_line"].as_u64().unwrap_or(0),
                hi: s["range"]["end_line"].as_u64().unwrap_or(0),
            });
        }
        return Ok(Some(result));
    }
    let suffix = Path::new(file)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let lang = match suffix.as_str() {
        "py" | "pyw" => tree_sitter_python::LANGUAGE.into(),
        "cs" => tree_sitter_c_sharp::LANGUAGE.into(),
        "rs" => tree_sitter_rust::LANGUAGE.into(),
        "js" | "jsx" | "mjs" | "cjs" => tree_sitter_javascript::LANGUAGE.into(),
        "ts" | "mts" | "cts" => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        "tsx" => tree_sitter_typescript::LANGUAGE_TSX.into(),
        _ => return Ok(None),
    };
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&lang).map_err(|e| e.to_string())?;
    let tree = parser
        .parse(bytes, None)
        .ok_or(say("change-diff-parsing-was-cancelled", &[]))?;
    if tree.root_node().has_error() {
        return Ok(None);
    }
    walk_ast(tree.root_node(), bytes, &[], &mut result.spans);
    Ok(Some(result))
}
#[derive(Default)]
struct FileSymbols {
    spans: Vec<Span>,
    types: Vec<Span>,
    c_fallback: bool,
}

fn file_symbols(
    file: &str,
    bytes: &[u8],
    legacy: &legacy::Blocks<'_>,
) -> Result<Option<FileSymbols>, String> {
    if let Some(symbols) = parsed_symbols(file, bytes)? {
        return Ok(Some(symbols));
    }
    Ok(legacy.symbols().map(|spans| FileSymbols {
        spans,
        c_fallback: c_language(file).is_some(),
        ..Default::default()
    }))
}

fn covered(changes: &Option<Vec<(u64, u64)>>, s: &Span) -> bool {
    changes
        .as_ref()
        .is_none_or(|ranges| ranges.iter().any(|(lo, hi)| *lo <= s.hi && s.lo <= *hi))
}
struct Change {
    old_oid: Option<String>,
    renamed_from: Option<String>,
    old_lines: Option<Vec<(u64, u64)>>,
    lines: Option<Vec<(u64, u64)>>,
    deleted: bool,
}
/// Project the same baseline comparison used by the CLI onto the task map's step IDs.
pub fn touched_steps(work: &crate::worktree::Worktree) -> Result<BTreeSet<String>, String> {
    let doc = serde_json::from_slice(&fs::read(&work.map).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let ws = Workspace::bind(&work.map, &doc, Some(&work.repo))?;
    let changes = batch::changes(&ws.repo, Some(&work.base))?;
    let diagnostics = anchors::diagnostics(&doc, &ws)?;
    Ok(inspect(&ws, &doc, &changes, &diagnostics, None)?
        .names
        .into_keys()
        .collect())
}

struct FunctionReport {
    mapped: BTreeSet<String>,
    fresh: BTreeSet<String>,
    partial: Vec<String>,
}
impl FunctionReport {
    fn record(
        &mut self,
        file: &str,
        rel: &str,
        c: &Change,
        current: Option<FileSymbols>,
        previous: Option<FileSymbols>,
    ) {
        if c.deleted {
            return;
        }
        let Some(current) = current else {
            self.partial.push(file.into());
            return;
        };
        let mut old_counts = HashMap::new();
        if c.old_oid.is_some() {
            let Some(prev) = previous else {
                self.partial.push(file.into());
                return;
            };
            let old_language = c_language(c.renamed_from.as_deref().unwrap_or(file));
            if old_language.is_some() != c_language(file).is_some()
                || prev.c_fallback != current.c_fallback
            {
                self.partial.push(file.into());
                return;
            }
            for s in prev.spans {
                *old_counts.entry(s.name).or_insert(0usize) += 1;
            }
        }
        if current.c_fallback {
            self.partial.push(file.into());
        }
        for s in current.spans {
            let n = old_counts.entry(s.name.clone()).or_default();
            if *n > 0 {
                *n -= 1;
                continue;
            }
            let r = format!("{rel}:{}", s.name);
            let short = format!("{rel}:{}", s.name.rsplit('.').next().unwrap_or(""));
            if !self.mapped.contains(&r) && !self.mapped.contains(&short) && covered(&c.lines, &s) {
                self.fresh.insert(r);
            }
        }
    }
}
fn inspect(
    ws: &Workspace,
    doc: &MapDocument,
    changes: &BTreeMap<String, Change>,
    diagnostics: &[Value],
    mut report: Option<&mut FunctionReport>,
) -> Result<touched::Touched, String> {
    if !ws.source.starts_with(&ws.repo) {
        return Err("WORKSPACE_MISMATCH".into());
    }
    let (legacy_files, modern_files) = touched::scope(doc, diagnostics);
    let mapped = |file: &str, rel: &str| legacy_files.contains(rel) || modern_files.contains(file);
    let full = report.is_some();
    let has_old_lines = |c: &Change| c.old_lines.as_ref().is_none_or(|r| !r.is_empty());
    let mut inspect_files = |mut blobs: Option<&mut batch::Blobs>| {
        let mut touched = touched::Touched::default();
        for (file, c) in changes {
            let physical = safe_file(&ws.repo, file)?;
            let relative = |path: &Path| {
                path.strip_prefix(&ws.source)
                    .ok()
                    .map(|p| p.to_string_lossy().replace('\\', "/"))
            };
            let rel = relative(&physical);
            let mut current = None;
            if let Some(rel) = rel.as_deref().filter(|rel| full || mapped(file, rel)) {
                let bytes = if c.deleted || !physical.is_file() {
                    vec![]
                } else {
                    fs::read(&physical).map_err(|e| e.to_string())?
                };
                current = touched.record(
                    doc,
                    diagnostics,
                    &c.lines,
                    full,
                    touched::FileView {
                        file,
                        relative: rel,
                        bytes: &bytes,
                        need_symbols: full || modern_files.contains(file),
                        revision: touched::Revision::Current,
                    },
                )?;
            }
            let old_file = c.renamed_from.as_deref().unwrap_or(file);
            let old_rel = relative(&ws.repo.join(old_file));
            let surviving = current.as_ref();
            let old_unmapped =
                full && surviving.is_some_and(|s| !s.spans.is_empty()) && c.renamed_from.is_none();
            let old_touched = old_rel
                .as_deref()
                .filter(|r| has_old_lines(c) && (mapped(old_file, r) || old_unmapped));
            let compare = full && !c.deleted && current.is_some();
            let mut previous = None;
            if let Some(oid) = c
                .old_oid
                .as_deref()
                .filter(|_| old_touched.is_some() || compare)
            {
                let bytes = blobs
                    .as_deref_mut()
                    .ok_or("Missing git cat-file batch")?
                    .read(oid)?;
                let baseline_file = if c_language(file).is_some() != c_language(old_file).is_some()
                {
                    old_file
                } else {
                    file
                };
                let same_language =
                    Path::new(baseline_file).extension() == Path::new(old_file).extension();
                if let Some(old_rel) = old_touched {
                    let spans = touched.record(
                        doc,
                        diagnostics,
                        &c.old_lines,
                        old_unmapped,
                        touched::FileView {
                            file: old_file,
                            relative: old_rel,
                            bytes: &bytes,
                            need_symbols: modern_files.contains(old_file)
                                || old_unmapped
                                || (compare && same_language),
                            revision: touched::Revision::Baseline { surviving },
                        },
                    )?;
                    if same_language {
                        previous = spans;
                    }
                }
                if compare && (old_touched.is_none() || !same_language) {
                    previous = file_symbols(
                        baseline_file,
                        &bytes,
                        &legacy::Blocks::new(baseline_file, &String::from_utf8_lossy(&bytes)),
                    )?;
                }
            }
            if let (Some(report), Some(rel)) = (&mut report, rel.as_deref()) {
                report.record(file, rel, c, current, previous);
            }
        }
        Ok(touched)
    };
    if changes
        .values()
        .any(|c| c.old_oid.is_some() && (full || has_old_lines(c)))
    {
        batch::with_blobs(&ws.repo, |blobs| inspect_files(Some(blobs)))
    } else {
        inspect_files(None)
    }
}

pub fn difference(
    path: &Path,
    ws: &Workspace,
    doc: &MapDocument,
    since: Option<&str>,
) -> Result<Value, String> {
    let changes = batch::changes(&ws.repo, since)?;
    let owners: Vec<_> = doc
        .nodes()
        .map(|n| (&n.id, &n.code))
        .chain(doc.modules.iter().map(|m| (&m.id, &m.code)))
        .collect();
    let mapped = owners
        .iter()
        .flat_map(|(_, c)| c.iter().map(|r| r.replace("::", ".")))
        .chain(
            doc.extra
                .get("excluded_functions")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(|s| s.replace("::", ".")),
        )
        .collect::<BTreeSet<_>>();
    let diagnostics = anchors::diagnostics(doc, ws)?;
    let mut report = FunctionReport {
        mapped,
        fresh: BTreeSet::new(),
        partial: Vec::new(),
    };
    let touched = inspect(ws, doc, &changes, &diagnostics, Some(&mut report))?;
    let mut outside = BTreeSet::new();
    if let Some(parent) = ws.repo.parent() {
        let attempt = fs::read_to_string(parent.join("attempt.txt")).unwrap_or_default();
        let attempt = attempt.trim_start_matches('\u{feff}').trim();
        if parent.join("task.json").is_file() {
            for row in Journal::open(path, &ws.repo, None)?.events(0)? {
                if row["kind"] == "stage"
                    && row["self_report"] != true
                    && row["data"]["attempt"].as_str().unwrap_or("") == attempt
                {
                    outside.extend(
                        row["data"]["out_of_scope"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(Value::as_str)
                            .map(str::to_owned),
                    );
                }
            }
        }
    }
    let mut output = json!({"anchors":diagnostics.into_iter().filter(|r|r["status"]!="verified").collect::<Vec<_>>(),"touched":owners.iter().filter(|(id,_)|touched.names.contains_key(id.as_str())).map(|(id,_)|*id).collect::<Vec<_>>(),"files":changes.keys().collect::<Vec<_>>(),"new_functions":report.fresh,"out_of_scope":outside});
    output["touched_names"] = json!(touched.names);
    output["unmapped_functions"] = json!(touched.unmapped);
    if !report.partial.is_empty() {
        output["unverified_symbol_files"] = report.partial.into();
    }
    Ok(output)
}

#[cfg(test)]
mod reader_tests;
