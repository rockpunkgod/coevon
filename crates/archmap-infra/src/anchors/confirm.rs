use super::*;
use crate::i18n::say;
use crate::map_edit;

use std::{fs, io::Write};
pub fn confirm(
    path: &Path,
    ws: &Workspace,
    owner: &str,
    mode: &str,
    choices: &Value,
    expected: &[u8],
) -> Result<(), String> {
    map_edit::check_scope(path, Some(&ws.repo))?;
    let _lock = map_edit::guard(path)?;
    if fs::read(path).map_err(|e| e.to_string())? != expected {
        return Err("SOURCE_CHANGED: map changed during confirmation".into());
    }
    let mut doc: Value = serde_json::from_slice(expected).map_err(|e| e.to_string())?;
    let mut choices = choices
        .as_object()
        .ok_or("choices must be an object")?
        .clone();
    let index = Index::refresh(&Index::installed(), ws)?;
    let clean = git::run(
        &ws.repo,
        &["status", "--porcelain=v1", "-z", "--untracked-files=all"],
    )?
    .is_empty();
    let mut owner_ptr = None;
    for (i, s) in doc["stages"].as_array().into_iter().flatten().enumerate() {
        for (j, n) in s["nodes"].as_array().into_iter().flatten().enumerate() {
            if n["id"] == owner {
                owner_ptr = Some(format!("/stages/{i}/nodes/{j}"));
                break;
            }
        }
    }
    if owner_ptr.is_none() {
        owner_ptr = doc["modules"]
            .as_array()
            .and_then(|ms| ms.iter().position(|m| m["id"] == owner))
            .map(|i| format!("/modules/{i}"))
    }
    let object = doc
        .pointer_mut(&owner_ptr.ok_or("Unknown owner")?)
        .ok_or("Unknown owner")?;
    let bind_selected = |id: &str, choice: Value| -> Result<Value, String> {
        let file = choice["file"]
            .as_str()
            .ok_or("Invalid explicit symbol choice")?;
        let symbol = choice["symbol"]
            .as_str()
            .ok_or("Invalid explicit symbol choice")?;
        let absolute = safe_file(&ws.repo, file)?;
        let rel = absolute
            .strip_prefix(&ws.source)
            .map_err(|_| "WORKSPACE_MISMATCH")?
            .to_string_lossy()
            .replace('\\', "/");
        let selected = index.matching_symbols(&SymbolQuery {
            file: Some(file.into()),
            symbol: Some(symbol.into()),
            signature_hash: choice["signature_hash"].as_str().map(String::from),
            kind: choice["kind"].as_str().map(String::from),
            language: choice["language"].as_str().map(String::from),
        })?;
        if selected.len() != 1 {
            index.ensure_fresh()?;
            return Err("AMBIGUOUS: explicit choice must resolve to one symbol".into());
        }
        let mut anchor =
            json!({"id":id,"kind":"symbol","file":file,"symbol":selected[0]["qualified_name"]});
        if let Some(sig) = selected[0].get("signature_hash") {
            anchor["signature_hash"] = sig.clone();
            anchor["hash_version"] = selected[0]["hash_version"].clone()
        }
        if rel.is_empty() {
            return Err("Invalid symbol location".into());
        }
        let result = diagnose("", &anchor, &index, ws, &selected)?;
        if result["status"] != "verified" {
            index.ensure_fresh()?;
            return Err(say("anchors-confirm-chosen-anchor-couldn-t", &[]));
        }
        Ok(result["candidate"].clone())
    };
    let mut anchors = vec![];
    match mode {
        "migrate" => {
            let code = object["code"]
                .as_array()
                .ok_or("Expected an unmigrated owner with code")?;
            if object.get("anchors").is_some() || code.is_empty() {
                return Err("Expected an unmigrated owner with code".into());
            }
            for (i, c) in code.iter().enumerate() {
                let id = format!("a{}", i + 1);
                let code = c.as_str().ok_or("Invalid code projection")?;
                anchors.push(if let Some(choice) = choices.remove(&id) {
                    if !code.contains(':') {
                        return Err("Invalid explicit symbol choice".into());
                    }
                    bind_selected(&id, choice)?
                } else {
                    bind_code_in_snapshot(ws, &index, &id, code)?
                })
            }
        }
        "accept" => {
            let original = object["anchors"]
                .as_array()
                .filter(|l| !l.is_empty())
                .ok_or("Owner has no migrated anchors")?;
            let ids: BTreeSet<_> = original.iter().map(|a| a["id"].as_str()).collect();
            let projected = original
                .iter()
                .map(|a| projection(ws, a))
                .collect::<Result<Vec<_>, _>>()?;
            if ids.len() != original.len() || object["code"] != json!(projected) {
                return Err(say("anchors-repeated-anchor-or-code", &[]));
            }
            let symbols = index.matching_symbols(&SymbolQuery::default())?;
            for a in original {
                let id = a["id"].as_str().ok_or("Invalid id")?;
                if let Some(choice) = choices.remove(id) {
                    if a["kind"] != "symbol" {
                        return Err("Invalid explicit symbol choice".into());
                    }
                    anchors.push(bind_selected(id, choice)?);
                    continue;
                }
                let r = diagnose("", a, &index, ws, &symbols)?;
                if !matches!(
                    r["status"].as_str(),
                    Some("verified" | "changed" | "relocated")
                ) {
                    index.ensure_fresh()?;
                    return Err(
                        "AMBIGUOUS: resolve conflicting or uncertain candidates before accepting"
                            .into(),
                    );
                }
                anchors.push(r["candidate"].clone())
            }
        }
        _ => return Err("Unknown anchor action".into()),
    }
    if !choices.is_empty() {
        return Err("Unknown anchor selection".into());
    }
    let rev = if clean {
        json!(index.snapshot().commit)
    } else {
        Value::Null
    };
    for a in &mut anchors {
        a["last_verified_commit"] = rev.clone()
    }
    object["code"] = json!(anchors
        .iter()
        .map(|a| projection(ws, a))
        .collect::<Result<Vec<_>, _>>()?);
    object["anchors"] = anchors.into();
    if doc.get("history").is_none() {
        doc["history"] = json!([])
    }
    doc["history"].as_array_mut().ok_or("history must be an array")?.push(json!({"ids":[owner],"at":chrono::Utc::now().to_rfc3339(),"note":format!("anchors {mode}"),"rev":rev,"worktree_fingerprint":index.snapshot().worktree_fingerprint}));
    index.ensure_fresh()?;
    if fs::read(path).map_err(|e| e.to_string())? != expected {
        return Err("SOURCE_CHANGED: map changed during confirmation".into());
    }
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().ok_or("Invalid map path")?)
        .map_err(|e| e.to_string())?;
    serde_json::to_writer_pretty(&mut tmp, &doc).map_err(|e| e.to_string())?;
    tmp.write_all(b"\n")
        .and_then(|_| tmp.as_file().sync_all())
        .map_err(|e| e.to_string())?;
    tmp.persist(path).map_err(|e| e.to_string())?;
    Ok(())
}
