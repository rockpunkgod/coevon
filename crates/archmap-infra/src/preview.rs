//! Project the dispatch perimeter from semantic edges and optional evidence from an isolated index.
use super::{activity::Journal, board, facts::Index, proposal, Workspace};
use crate::i18n::say;
use archmap_core::{
    facts::SymbolQuery, graph::BusinessGraph, team::Ownership, Direction, MapDocument,
};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    fs,
    path::Path,
};
fn list(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}
fn project_approved(subject: &mut Value, items: &Value) -> Result<(), String> {
    for i in list(items) {
        let mut obj = i.clone();
        for k in ["op", "key", "stage", "depends_on"] {
            if let Some(o) = obj.as_object_mut() {
                o.remove(k);
            }
        }
        match i["op"].as_str() {
            Some("add_step") => {
                let stage = subject["stages"]
                    .as_array_mut()
                    .and_then(|a| a.iter_mut().find(|s| s["id"] == i["stage"]))
                    .ok_or(say("preview-proposal-s-target-stage", &[]))?;
                stage["nodes"]
                    .as_array_mut()
                    .ok_or(say("preview-nodes-needs-list", &[]))?
                    .push(obj);
            }
            Some("add_module") => {
                if subject["modules"].is_null() {
                    subject["modules"] = json!([])
                }
                subject["modules"]
                    .as_array_mut()
                    .ok_or(say("module-edit-modules-needs-list", &[]))?
                    .push(obj);
            }
            Some("flow") if i["group"] == "handoff" => {
                if let Some(s) = subject["stages"]
                    .as_array_mut()
                    .and_then(|a| a.iter_mut().find(|s| s["id"] == i["from"]))
                {
                    s["handoff"] = i["label"].clone();
                }
            }
            Some("flow") => {
                let g = i["group"]
                    .as_str()
                    .ok_or(say("proposal-unknown-kind-flow", &[]))?;
                if subject[g].is_null() {
                    subject[g] = json!([])
                }
                let edges = subject[g]
                    .as_array_mut()
                    .ok_or(say("preview-flow-needs-list", &[]))?;
                edges.retain(|e| e["from"] != i["from"] || e["to"] != i["to"]);
                if i["remove"] != true {
                    let mut edge = json!({"from":i["from"],"to":i["to"]});
                    if let Some(l) = i.get("label") {
                        edge["label"] = l.clone()
                    }
                    edges.push(edge);
                }
            }
            Some("retire") => {} // legacy previews retirement without removing the selectable old node
            _ => return Err(say("preview-unknown-proposal-operation", &[])),
        }
    }
    Ok(())
}
fn approved(
    path: &Path,
    repo: &Path,
    tasks: &[Value],
    ids: &[String],
) -> Result<Vec<Value>, String> {
    let mut found = BTreeMap::new();
    collect_rows(&mut found, Journal::open(path, repo, None)?.events(0)?);
    if ids.iter().any(|id| !found.contains_key(id)) {
        for t in tasks {
            let path = Path::new(
                t["map"]
                    .as_str()
                    .ok_or(say("preview-task-map-path-missing", &[]))?,
            );
            let repo = Path::new(
                t["repo"]
                    .as_str()
                    .ok_or(say("aw-task-folder-missing", &[]))?,
            );
            collect_rows(&mut found, Journal::open(path, repo, None)?.events(0)?);
        }
    }
    let mut items = vec![];
    for id in ids {
        let approved = found
            .get(id)
            .ok_or(say("preview-approved-proposal-version-can", &[]))?;
        items.extend(list(approved).iter().cloned());
    }
    Ok(items)
}
fn collect_rows(found: &mut BTreeMap<String, Value>, rows: Vec<Value>) {
    for row in rows {
        if row["kind"] == "approve" && row["self_report"] != true {
            if let Some(id) = row["id"].as_str() {
                found.insert(id.to_owned(), row["data"]["items"].clone());
            }
        }
    }
}
const IMPACT_DEPTH: usize = 3;
const IMPACT_LIMIT: usize = 200;

fn facts(
    ws: &Workspace,
    owners: &BTreeMap<String, Vec<String>>,
    ids: &[String],
    prefix: &Path,
) -> Vec<Value> {
    let index = match Index::refresh(&Index::installed(), ws) {
        Ok(i) => i,
        Err(e) => {
            let Ok(commit) = super::git::text(&ws.repo, &["rev-parse", "HEAD"]) else {
                return vec![json!({"status":"partial","reason":e})];
            };
            let (code, detail) = e.split_once(": ").unwrap_or(("INDEX_ERROR", &e));
            #[cfg(not(windows))]
            let expected = match crate::facts::PIN {
                Some(pin) => format!("Expected the pinned CBM {} 0.9.0 binary", pin.label),
                None => "No pinned CBM 0.9.0 binary exists for this platform".to_owned(),
            };
            let detail = if code == "ENGINE_UNAVAILABLE" {
                #[cfg(windows)]
                {
                    "Expected the pinned CBM Windows amd64 0.9.0 binary"
                }
                #[cfg(not(windows))]
                {
                    expected.as_str()
                }
            } else {
                detail
            };
            let scope = prefix.to_string_lossy().replace('\\', "/");
            return vec![
                json!({"api_version":1,"status":"error","snapshot":null,"data":null,"warnings":[],"error":{"code":code,"message":detail,"retryable":false},"request":{"repo_path":ws.repo,"commit":commit,"root":if scope.is_empty(){"."}else{&scope}}}),
            ];
        }
    };
    // This index is local to the preview. Reuse its immutable symbol and call
    // tables across anchors. The final freshness check below rejects the entire
    // batch if the checkout changed, including a change during the last lookup.
    let mut result = vec![];
    for id in ids {
        for anchor in &owners[id] {
            let (file, symbol) = archmap_core::anchor_text::split_anchor(anchor);
            let file = prefix.join(file).to_string_lossy().replace('\\', "/");
            let filter = SymbolQuery {
                file: Some(file.clone()),
                symbol: (!symbol.is_empty()).then(|| symbol.to_owned()),
                ..Default::default()
            };
            let seeds = if symbol.is_empty() {
                match index.matching_symbols(&filter) {
                    Ok(ss) => ss
                        .into_iter()
                        .filter(|s| {
                            s["kind"].as_str().is_some_and(|k| {
                                matches!(k.to_lowercase().as_str(), "function" | "method")
                            })
                        })
                        .collect(),
                    Err(e) => {
                        result.push(json!({"owner":id,"file":file,"status":"partial","reason":e}));
                        continue;
                    }
                }
            } else {
                vec![json!({"qualified_name":symbol})]
            };
            if seeds.is_empty() {
                result.push(json!({"owner":id,"file":file,"status":"partial","reason":say("preview-file-has-no-function", &[])}))
            }
            for seed in seeds {
                let name = seed["qualified_name"].as_str().unwrap_or_default();
                let q = SymbolQuery {
                    symbol: Some(name.into()),
                    file: Some(file.clone()),
                    signature_hash: seed["signature_hash"].as_str().map(str::to_owned),
                    ..Default::default()
                };
                result.push(match index.impact_in_snapshot(&q, Direction::Both, IMPACT_DEPTH, IMPACT_LIMIT) {
                    Ok(graph) => json!({"owner":id,"file":file,"symbol":name,"status":"ok","data":graph}),
                    Err(e) => json!({"owner":id,"file":file,"symbol":name,"status":"partial","reason":e}),
                });
            }
        }
    }
    if let Err(e) = index.ensure_fresh() {
        return vec![json!({"status":"partial","reason":e})];
    }
    result.push(json!({"status":"partial","reason":say("preview-static-call-graph-covers", &[])}));
    result
}

// Count affected queries, not distinct code defects. Several queries may
// encounter the same unresolved symbol or the same possible language bridge.
fn fact_coverage(rows: &[Value]) -> Value {
    let graphs = rows
        .iter()
        .filter_map(|row| row.get("data").filter(|v| v.is_object()));
    let n = graphs.clone().count();
    let partial = rows
        .iter()
        .filter(|row| row["status"] != "ok" && row.get("owner").is_some())
        .count();
    json!({
        "queries": n + partial,
        "partial": partial,
        "unavailable": n == 0,
        "truncated": graphs.clone().filter(|d| d["truncated"] == true).count(),
        "with_unresolved": graphs.clone().filter(|d| list(&d["symbols"]).iter().any(|s| s.get("unresolved").is_some())).count(),
        "with_unverified": graphs.filter(|d| list(&d["relations"]).iter().any(|r| r["certainty"] == "unverified")).count(),
        "depth": IMPACT_DEPTH,
        "symbol_limit": IMPACT_LIMIT,
    })
}

/// Keep the full perimeter, conflicts, warnings and query identifiers. Only
/// the repeated graph bodies are shortened, after collecting their evidence.
pub fn compact(mut preview: Value) -> Value {
    for row in preview["facts"].as_array_mut().into_iter().flatten() {
        if !row.get("data").is_some_and(Value::is_object) {
            continue;
        }
        let graph = row["data"].take();
        let symbols = list(&graph["symbols"]);
        let relations = list(&graph["relations"]);
        let unverified = relations.iter().filter(|r| r["certainty"] == "unverified");
        let location = |s: &Value| json!({"file":s["file"],"line":s["range"]["start_line"],"name":s["qualified_name"]});
        row["data"] = json!({
            "truncated": graph["truncated"],
            "symbol_count": symbols.len(),
            "relation_count": relations.len(),
            "unresolved_count": symbols.iter().filter(|s| s.get("unresolved").is_some()).count(),
            "unverified_count": unverified.clone().count(),
            "unverified_examples": unverified.take(3).map(|r| json!({
                "from":location(&r["from"]), "to":location(&r["to"]), "reason":r["reason"]
            })).collect::<Vec<_>>()
        });
    }
    preview
}
pub fn preview(
    path: &Path,
    ws: &Workspace,
    ids: &[String],
    approvals: &[String],
) -> Result<Value, String> {
    preview_in(path, ws, ids, approvals, &board::task_root()?)
}
pub fn preview_in(
    path: &Path,
    ws: &Workspace,
    ids: &[String],
    approvals: &[String],
    task_root: &Path,
) -> Result<Value, String> {
    preview_scope(path, ws, ids, approvals, task_root, None)
}
pub fn preview_scope(
    path: &Path,
    ws: &Workspace,
    ids: &[String],
    approvals: &[String],
    task_root: &Path,
    selected_files: Option<&BTreeSet<String>>,
) -> Result<Value, String> {
    preview_material(
        path,
        ws,
        ids,
        Material::Receipts(approvals),
        task_root,
        selected_files,
    )
}
pub fn preview_items_scope(
    path: &Path,
    ws: &Workspace,
    ids: &[String],
    items: &[Value],
    task_root: &Path,
    files: &BTreeSet<String>,
) -> Result<Value, String> {
    preview_material(
        path,
        ws,
        ids,
        Material::Selected(items),
        task_root,
        Some(files),
    )
}
enum Material<'a> {
    Receipts(&'a [String]),
    Selected(&'a [Value]),
}
fn selected_map(path: &Path, ids: &[String], items: &[Value]) -> Result<MapDocument, String> {
    let mut raw: Value = serde_json::from_slice(&fs::read(path).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    if !items.is_empty() {
        let a = Value::Array(items.to_vec());
        let old: MapDocument = serde_json::from_value(raw.clone()).map_err(|e| e.to_string())?;
        proposal::validate(&old, &a)?;
        project_approved(&mut raw, &a)?;
    }
    let doc: MapDocument = serde_json::from_value(raw).map_err(|e| e.to_string())?;
    let available = doc
        .nodes()
        .map(|n| n.id.as_str())
        .chain(doc.modules.iter().map(|m| m.id.as_str()))
        .collect::<BTreeSet<_>>();
    if ids.iter().any(|id| !available.contains(id.as_str())) {
        return Err(say("preview-preview-includes-unknown-id", &[]));
    }
    Ok(doc)
}

pub struct ConflictCheck {
    pub conflicts: Vec<Value>,
    pub warnings: Vec<String>,
}

/// The dispatch review already has the selected files and steps. Validate the projected map and
/// compare task reservations without indexing every function in whole-file map references.
pub fn check_dispatch_scope(
    path: &Path,
    ws: &Workspace,
    ids: &[String],
    items: &[Value],
    storage: &Path,
    files: &BTreeSet<String>,
) -> Result<ConflictCheck, String> {
    selected_map(path, ids, items)?;
    let scan = board::scan_project(path, &ws.repo, None, storage)?;
    let requested = files.iter().map(String::as_str).collect();
    let selected = ids.iter().cloned().collect();
    Ok(ConflictCheck {
        conflicts: task_conflicts(&scan.tasks, &selected, &requested),
        warnings: scan.warnings,
    })
}

fn preview_material(
    path: &Path,
    ws: &Workspace,
    ids: &[String],
    material: Material<'_>,
    task_root: &Path,
    selected_files: Option<&BTreeSet<String>>,
) -> Result<Value, String> {
    let scan = board::scan_project(path, &ws.repo, None, task_root)?;
    let tasks = scan.tasks;
    let items = match material {
        Material::Receipts([]) => Vec::new(),
        Material::Receipts(receipts) => approved(path, &ws.repo, &tasks, receipts)?,
        Material::Selected(items) => items.to_vec(),
    };
    let doc = selected_map(path, ids, &items)?;
    let objects: BTreeMap<_, _> = doc
        .nodes()
        .map(|n| (n.id.clone(), n.code.clone()))
        .chain(doc.modules.iter().map(|m| (m.id.clone(), m.code.clone())))
        .collect();
    let selected: BTreeSet<_> = ids.iter().cloned().collect();
    let links = super::module_links::project(&doc, ws)?;
    let edges = super::module_links::edges(&doc, &links);
    let graph = BusinessGraph::new(&edges);
    let direction = |dir| {
        ids.iter()
            .flat_map(|id| graph.trace(id, dir))
            .map(|(id, _)| id)
            .filter(|id| !selected.contains(id))
            .collect::<BTreeSet<_>>()
    };
    let up = direction(Direction::Up);
    let down = direction(Direction::Down);
    let related = selected
        .iter()
        .chain(&up)
        .chain(&down)
        .cloned()
        .collect::<BTreeSet<_>>();
    let prefix = ws
        .source
        .strip_prefix(&ws.repo)
        .map_err(|_| "WORKSPACE_MISMATCH")?;
    let map_files = related
        .iter()
        .filter_map(|id| objects.get(id))
        .flatten()
        .map(|a| {
            prefix
                .join(archmap_core::anchor_text::split_anchor(a).0)
                .to_string_lossy()
                .replace('\\', "/")
        })
        .collect::<BTreeSet<_>>();
    let facts = facts(ws, &objects, ids, prefix);
    let fact_files = facts
        .iter()
        .flat_map(|r| list(&r["data"]["symbols"]))
        .filter(|s| s["certainty"] != "unverified")
        .filter_map(|s| s["file"].as_str())
        .collect::<BTreeSet<_>>();
    let files = map_files
        .iter()
        .map(String::as_str)
        .chain(fact_files.iter().copied())
        .collect::<BTreeSet<_>>();
    let ownership = Ownership::from_map(&doc)?;
    let owners = ownership.owners(
        &doc,
        &ws.repo,
        &ws.source,
        &related.iter().cloned().collect::<Vec<_>>(),
    );
    let file_owners = files
        .iter()
        .map(|f| (*f, ownership.owner(f)))
        .collect::<BTreeMap<_, _>>();
    let roles = file_owners
        .values()
        .copied()
        .chain(
            related
                .iter()
                .flat_map(|i| list(&owners[i]))
                .filter_map(Value::as_str),
        )
        .collect::<BTreeSet<_>>();
    let modules = doc
        .modules
        .iter()
        .filter(|m| related.contains(&m.id))
        .map(|m| &m.id)
        .collect::<BTreeSet<_>>();
    let conflict_files =
        selected_files.map(|items| items.iter().map(String::as_str).collect::<BTreeSet<_>>());
    let requested = conflict_files.as_ref().unwrap_or(&files);
    let conflicts = task_conflicts(&tasks, &selected, requested);
    let mut result = json!({"selected":ids,"up":up,"down":down,"files":files,"map_files":map_files,"fact_files":fact_files,"file_owners":file_owners,"roles":roles,"owners":owners,"modules":modules,"fact_coverage":fact_coverage(&facts),"conflicts":conflicts});
    result["facts"] = Value::Array(facts);
    if !scan.warnings.is_empty() {
        result["task_warnings"] = scan.warnings.into();
        result["conflicts_verified"] = false.into();
    }
    Ok(result)
}

pub fn task_conflicts(
    tasks: &[Value],
    selected: &BTreeSet<String>,
    requested: &BTreeSet<&str>,
) -> Vec<Value> {
    let mut conflicts = vec![];
    for t in tasks.iter().filter(|t| {
        t["scope_reserved"] == true || t["status"] == "running" || t["recorded_status"] == "running"
    }) {
        let steps = list(&t["plan"]["steps"])
            .iter()
            .chain(list(&t["plan"]["allowed_steps"]))
            .chain(list(&t["claims"]))
            .filter_map(Value::as_str)
            .filter(|s| selected.contains(*s))
            .collect::<BTreeSet<_>>();
        let occupied = list(&t["plan"]["files"])
            .iter()
            .chain(list(&t["changed"]))
            .filter_map(Value::as_str)
            .map(|s| s.replace('\\', "/").to_lowercase())
            .collect::<HashSet<_>>();
        let overlap = requested
            .iter()
            .filter(|s| occupied.contains(&s.replace('\\', "/").to_lowercase()))
            .collect::<Vec<_>>();
        if !steps.is_empty() || !overlap.is_empty() {
            conflicts.push(json!({"task":t["id"],"steps":steps,"files":overlap}));
        }
    }
    conflicts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_previews_keep_conflicts_and_surface_incomplete_queries() {
        let rows = vec![
            json!({"owner":"A1","file":"a.cs","symbol":"Run","status":"ok","data":{
                "symbols":[{"file":"a.cs"},{"unresolved":"Unknown"}],"truncated":true,
                "relations":[{"certainty":"unverified","reason":"cross_language",
                    "from":{"file":"a.cs","qualified_name":"Run","range":{"start_line":3}},
                    "to":{"file":"b.rs","qualified_name":"Run","range":{"start_line":7}}}]
            }}),
            json!({"owner":"A1","status":"partial","reason":"missing symbol"}),
            json!({"status":"partial","reason":"static analysis only"}),
        ];
        let full = json!({"selected":["A1"],"files":["a.cs"],"conflicts":[{"task":"other"}],
            "facts":rows,"fact_coverage":fact_coverage(&rows)});
        let summary = compact(full.clone());
        for key in ["selected", "files", "conflicts", "fact_coverage"] {
            assert_eq!(summary[key], full[key]);
        }
        let coverage = &summary["fact_coverage"];
        assert_eq!(coverage["queries"], 2);
        for key in ["truncated", "partial", "with_unresolved", "with_unverified"] {
            assert_eq!(coverage[key], 1);
        }
        let data = &summary["facts"][0]["data"];
        assert!(data.get("relations").is_none());
        assert_eq!(data["truncated"], true);
        assert_eq!(data["unresolved_count"], 1);
        assert_eq!(data["unverified_examples"][0]["to"]["line"], 7);
        assert_eq!(summary["facts"][1], rows[1]);
        assert_eq!(summary["facts"][2], rows[2]);
        assert_eq!(
            fact_coverage(&[json!({"status":"error","data":null})])["unavailable"],
            true
        );
    }

    #[test]
    #[ignore = "uses the separately installed, pinned CBM 0.9.0"]
    fn batch_queries_match_the_provider_and_reject_a_stale_snapshot() {
        use archmap_core::facts::FactProvider;
        let d = tempfile::tempdir().unwrap();
        let repo = dunce::canonicalize(d.path()).unwrap();
        let file = repo.join("shop.py");
        fs::write(
            &file,
            "def pay():\n    return 1\n\ndef checkout():\n    return pay()\n",
        )
        .unwrap();
        let index = Index::refresh(
            &Index::installed(),
            &Workspace {
                source: repo.clone(),
                repo,
            },
        )
        .unwrap();
        for name in ["pay", "checkout"] {
            let q = SymbolQuery {
                file: Some("shop.py".into()),
                symbol: Some(name.into()),
                ..Default::default()
            };
            let public = index.locate(index.snapshot(), &q).unwrap();
            assert_eq!(public.len(), 1);
            assert_eq!(public, index.matching_symbols(&q).unwrap());
            for dir in [Direction::Up, Direction::Down, Direction::Both] {
                let graph = index.impact(index.snapshot(), &q, dir, 3, 200).unwrap();
                assert_eq!(graph, index.impact_in_snapshot(&q, dir, 3, 200).unwrap());
            }
        }
        index.ensure_fresh().unwrap();
        fs::write(file, "def checkout():\n    return 0\n").unwrap();
        assert!(index.ensure_fresh().is_err());
    }
}
