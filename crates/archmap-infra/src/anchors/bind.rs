use super::*;
use crate::i18n::say;
use archmap_core::Direction;
use sha2::{Digest, Sha256};
fn relationship_digest(index: &Index, s: &Value) -> Option<String> {
    let q = SymbolQuery {
        symbol: Some(s["qualified_name"].as_str()?.into()),
        file: Some(s["file"].as_str()?.into()),
        kind: Some(s["kind"].as_str()?.into()),
        signature_hash: s["signature_hash"].as_str().map(str::to_owned),
        ..Default::default()
    };
    let result = index
        .impact_in_snapshot(&q, Direction::Both, 1, 100001)
        .ok()?;
    let ident = |v: &Value| {
        if s["file"] == v["file"] && s["qualified_name"] == v["qualified_name"] {
            json!(["self"])
        } else if !v["unresolved"].is_null() {
            v["unresolved"].clone()
        } else {
            json!([v["file"], v["qualified_name"], v["kind"]])
        }
    };
    let mut rows = result["relations"]
        .as_array()?
        .iter()
        // Adding inferred Rust calls must not invalidate existing relation fingerprints.
        .filter(|r| r["via"] != "rust_module")
        .map(|r| json!([ident(&r["from"]), ident(&r["to"])]))
        .collect::<Vec<_>>();
    rows.sort_by_cached_key(crate::evidence::packed);
    Some(format!(
        "sha256:{:x}",
        Sha256::digest(crate::evidence::packed(&json!(rows)))
    ))
}
pub(super) fn attach_relations(candidate: &mut Value, index: &Index, symbol: &Value) {
    candidate.as_object_mut().unwrap().remove("relations_hash");
    if let Some(hash) = relationship_digest(index, symbol) {
        candidate["relations_hash"] = hash.into();
        if candidate["hash_version"].is_null() {
            candidate["hash_version"] = "token-v1".into();
        }
    }
}
pub fn bind_code(ws: &Workspace, index: &Index, id: &str, code: &str) -> Result<Value, String> {
    index.ensure_fresh()?;
    let result = bind_code_in_snapshot(ws, index, id, code)?;
    index.ensure_fresh()?;
    Ok(result)
}
/// The surrounding map transaction must check the index before returning the bound anchors.
pub(crate) fn bind_code_in_snapshot(
    ws: &Workspace,
    index: &Index,
    id: &str,
    code: &str,
) -> Result<Value, String> {
    let code = code.trim().replace('\\', "/");
    let (file, name) = archmap_core::anchor_text::split_anchor(&code);
    let path = safe_file(&ws.source, file)?;
    if !path.is_file() {
        return Err(say("module-edit-file-not-found", &[("file", &file)]));
    }
    let file = path
        .strip_prefix(&ws.repo)
        .map_err(|_| "WORKSPACE_MISMATCH")?
        .to_string_lossy()
        .replace('\\', "/");
    let mut a = json!({"id":id,"kind":"file","file":file});
    if code.contains(':') {
        if name.replace("::", ".").split('.').any(str::is_empty) {
            return Err(say("anchors-bind-enter-full-symbol-name", &[]));
        }
        a["kind"] = match path
            .extension()
            .and_then(|v| v.to_str())
            .unwrap_or("")
            .to_lowercase()
            .as_str()
        {
            "ioc" | "s" | "asm" | "ld" | "dts" | "dtsi" | "overlay" => "config",
            _ => "symbol",
        }
        .into();
        a["symbol"] = name.into();
    }
    let symbols = if a["kind"] == "symbol" {
        index.matching_symbols(&SymbolQuery {
            symbol: Some(name.into()),
            file: Some(file),
            ..Default::default()
        })?
    } else {
        vec![]
    };
    if a["kind"] == "symbol" && symbols.len() == 1 {
        a["symbol"] = symbols[0]["qualified_name"].clone()
    }
    let r = diagnose("", &a, index, ws, &symbols)?;
    if r["status"] != "verified" {
        index.ensure_fresh()?;
        return Err(format!(
            "{} · {}",
            r["status"].as_str().unwrap_or("unverified"),
            r["reason"].as_str().unwrap_or("")
        ));
    }
    Ok(r["candidate"].clone())
}
