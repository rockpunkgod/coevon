//! Resolve durable anchor identities without editing the map. Diagnostics are bound to one live index.
mod bind;
mod confirm;
use crate::i18n::say;
use crate::{
    facts::{safe_file, Index},
    git, Workspace,
};
use archmap_core::{facts::SymbolQuery, MapDocument, Snapshot};
pub use bind::bind_code;
pub(crate) use bind::bind_code_in_snapshot;
pub use confirm::confirm;
use serde_json::{json, Value};
use std::{collections::BTreeSet, path::Path};
fn row(
    owner: &str,
    id: &Value,
    status: &str,
    reason: &str,
    candidate: Value,
    flags: &[&str],
    snap: Option<&Snapshot>,
) -> Value {
    json!({"owner_id":owner,"anchor_id":id,"status":status,"reason":reason,"candidate":candidate,"flags":flags,"evidence":"adapter","snapshot":snap})
}
fn renamed(repo: &Path, file: &str, a: &Value) -> Option<String> {
    let rev = a["last_verified_commit"].as_str()?;
    if ![40, 64].contains(&rev.len()) || !rev.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    for cached in [false, true] {
        let mut args = vec!["diff", "--name-status", "-z", "-M"];
        if cached {
            args.push("--cached")
        }
        args.extend([rev, "--"]);
        let bytes = git::run(repo, &args).ok()?;
        let mut parts = bytes.split(|b| *b == 0);
        while let Some(code) = parts.next().filter(|v| !v.is_empty()) {
            let old = parts.next()?;
            if matches!(code.first(), Some(b'R' | b'C')) {
                let new = parts.next()?;
                if code[0] == b'R' && old == file.as_bytes() {
                    return std::str::from_utf8(new).ok().map(String::from);
                }
            }
        }
    }
    None
}
fn projection(ws: &Workspace, a: &Value) -> Result<String, String> {
    let id = a["id"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or("Invalid anchor id or kind")?;
    let kind = a["kind"].as_str().ok_or("Invalid anchor id or kind")?;
    if id.is_empty() || !["file", "config", "symbol"].contains(&kind) {
        return Err("Invalid anchor id or kind".into());
    }
    let path = safe_file(&ws.repo, a["file"].as_str().ok_or("Invalid anchor file")?)?;
    let name = a["symbol"].as_str().unwrap_or("");
    if (kind == "symbol" && name.is_empty()) || (kind == "file" && a.get("symbol").is_some()) {
        return Err("Invalid symbol for anchor kind".into());
    }
    for k in [
        "signature_hash",
        "body_hash",
        "relations_hash",
        "shape_hash",
    ] {
        if let Some(v) = a.get(k).filter(|v| !v.is_null()) {
            let hash = v
                .as_str()
                .and_then(|s| s.strip_prefix("sha256:"))
                .ok_or("Invalid anchor digest")?;
            if hash.len() != 64
                || !hash
                    .bytes()
                    .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
                || a["hash_version"].as_str().is_none_or(str::is_empty)
            {
                return Err("Invalid anchor digest or version".into());
            }
        }
    }
    if let Some(v) = a.get("last_verified_commit").filter(|v| !v.is_null()) {
        if !v.as_str().is_some_and(|s| {
            [40, 64].contains(&s.len()) && s.bytes().all(|c| c.is_ascii_hexdigit())
        }) {
            return Err("Invalid last_verified_commit".into());
        }
    }
    let mut rel = path
        .strip_prefix(&ws.source)
        .map_err(|_| "Anchor is outside the legacy code root")?
        .to_string_lossy()
        .replace('\\', "/");
    if !name.is_empty() {
        rel.push(':');
        rel.push_str(name)
    }
    Ok(rel)
}
fn diagnose(
    owner: &str,
    a: &Value,
    index: &Index,
    ws: &Workspace,
    symbols: &[Value],
) -> Result<Value, String> {
    let at = Some(index.snapshot());
    let file = a["file"].as_str().unwrap();
    let key = a["symbol"].as_str().unwrap_or("");
    let r =
        |status: &str, why: &str, c: Value, f: &[&str]| row(owner, &a["id"], status, why, c, f, at);
    let source = safe_file(&ws.repo, file)?;
    let new = if source.exists() {
        None
    } else {
        renamed(&ws.repo, file, a)
    };
    if a["kind"] == "file" || a["kind"] == "config" {
        let file = new.as_deref().unwrap_or(file);
        let src = safe_file(&ws.repo, file)?;
        if !index.includes(file) || !src.is_file() {
            return Ok(r(
                if index.includes(file) && !src.exists() {
                    "missing"
                } else {
                    "unverified"
                },
                &say("anchors-source-check-didn-t", &[]),
                Value::Null,
                &[],
            ));
        }
        if a["kind"] == "config" && !key.is_empty() {
            let ending = match src
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_lowercase()
                .as_str()
            {
                "ioc" => "=",
                "asm" | "dts" | "dtsi" | "overlay" | "s" | "ld" => "[:=]",
                _ => {
                    return Ok(r(
                        "unverified",
                        &say("anchors-settings-format-has-no", &[]),
                        Value::Null,
                        &[],
                    ))
                }
            };
            let re = regex::Regex::new(&format!(r"(?m)^\s*{}\s*{}", regex::escape(key), ending))
                .map_err(|e| e.to_string())?;
            let contents = std::fs::read(src).map_err(|e| e.to_string())?;
            let text = String::from_utf8_lossy(&contents);
            let count = re.find_iter(text.trim_start_matches('\u{feff}')).count();
            if count != 1 {
                return Ok(r(
                    if count == 0 { "missing" } else { "ambiguous" },
                    &say("anchors-setting-repeated-or-doesn", &[]),
                    Value::Null,
                    &[],
                ));
            }
        }
        let mut candidate = a.clone();
        candidate["file"] = file.into();
        return Ok(r(
            if new.is_some() {
                "relocated"
            } else {
                "verified"
            },
            &say("anchors-checked-file-location-or", &[]),
            candidate,
            if new.is_some() {
                &["moved"]
            } else {
                &["fingerprint_unavailable"]
            },
        ));
    }
    let key = key.replace("::", ".");
    let mut candidates: Vec<_> = symbols
        .iter()
        .filter(|s| s["qualified_name"] == key && s["file"] == file)
        .collect();
    let moved = candidates.is_empty();
    if moved {
        candidates = symbols
            .iter()
            .filter(|s| {
                s["qualified_name"] == key
                    || (!a["body_hash"].is_null()
                        && s["body_hash"] == a["body_hash"]
                        && s["language"] == a["language"])
            })
            .collect();
        if let Some(dest) = &new {
            let same: Vec<_> = candidates
                .iter()
                .copied()
                .filter(|s| s["file"] == *dest)
                .collect();
            if !same.is_empty() {
                candidates = same
            }
        }
    }
    if candidates.len() > 1 && !a["signature_hash"].is_null() {
        let same: Vec<_> = candidates
            .iter()
            .copied()
            .filter(|s| s["signature_hash"] == a["signature_hash"])
            .collect();
        if !same.is_empty() {
            candidates = same
        }
    }
    let s = match candidates.as_slice() {
        [s] => *s,
        [] => {
            return Ok(r(
                "unverified",
                &say("anchors-not-enough-coverage-confirm", &[]),
                Value::Null,
                &[],
            ))
        }
        _ => {
            return Ok(r(
                "ambiguous",
                &say("anchors-several-definitions-match", &[]),
                json!(candidates),
                &[],
            ))
        }
    };
    let proof = ["signature_hash", "body_hash"]
        .iter()
        .any(|k| !a[*k].is_null() && a[*k] == s[*k]);
    if moved
        && !(s["qualified_name"] == key
            && (proof || new.as_ref().is_some_and(|dest| s["file"] == *dest))
            || proof && new.as_ref().is_some_and(|dest| s["file"] == *dest))
    {
        return Ok(r(
            "ambiguous",
            &say("anchors-candidate-has-no-separate", &[]),
            json!(candidates),
            &[],
        ));
    }
    if a["language"] == "cpp"
        && !a["signature_hash"].is_null()
        && a["signature_hash"] != s["signature_hash"]
        && a["overload_count"] != 1
    {
        return Ok(r(
            "ambiguous",
            &say("anchors-original-signature-gone-overload", &[]),
            json!(candidates),
            &[],
        ));
    }
    let mut candidate = a.clone();
    for (dest, key) in [
        ("symbol", "qualified_name"),
        ("file", "file"),
        ("language", "language"),
        ("signature_hash", "signature_hash"),
        ("body_hash", "body_hash"),
        ("hash_version", "hash_version"),
        ("shape_hash", "shape_hash"),
    ] {
        if let Some(v) = s.get(key) {
            candidate[dest] = v.clone()
        } else {
            candidate.as_object_mut().unwrap().remove(dest);
        }
    }
    if !a["relations_hash"].is_null() || owner.is_empty() {
        bind::attach_relations(&mut candidate, index, s);
    }
    let mut flags = Vec::new();
    if moved {
        flags.push("moved")
    }
    if (!a["language"].is_null() && s["language"] != a["language"])
        || (!a["hash_version"].is_null() && s["hash_version"] != a["hash_version"])
    {
        flags.push("fingerprint_unavailable");
        return Ok(r(
            "unverified",
            &say("anchors-language-or-fingerprint-version", &[]),
            candidate,
            &flags,
        ));
    }
    for (k, flag) in [
        ("body_hash", "body_changed"),
        ("signature_hash", "signature_changed"),
        ("relations_hash", "relations_changed"),
    ] {
        if !a[k].is_null() {
            if candidate[k].is_null() {
                flags.push("fingerprint_unavailable");
                return Ok(r(
                    "unverified",
                    &say("anchors-fingerprint-baseline-used-missing", &[]),
                    candidate,
                    &flags,
                ));
            }
            if a[k] != candidate[k] {
                flags.push(flag)
            }
        }
    }
    if a["body_hash"].is_null() {
        flags.push("fingerprint_unavailable")
    }
    let mut out = r(
        if flags.iter().any(|f| f.ends_with("_changed")) {
            "changed"
        } else if moved {
            "relocated"
        } else {
            "verified"
        },
        &if a["body_hash"].is_null() {
            say("anchors-only-definition-was-found", &[])
        } else {
            say("anchors-checked-against-definition-available", &[])
        },
        candidate,
        &flags,
    );
    out["evidence"] = s["evidence"].clone();
    out["source"] = json!({"file":s["file"],"range":s["range"],"engine":index.snapshot().engine,"version":index.snapshot().engine_version});
    Ok(out)
}
pub fn diagnostics(doc: &MapDocument, ws: &Workspace) -> Result<Vec<Value>, String> {
    with_diagnostics(doc, ws, Ok)
}
/// Prepare a derived view, then verify that its anchor evidence still describes this checkout.
pub fn with_diagnostics<T>(
    doc: &MapDocument,
    ws: &Workspace,
    prepare: impl FnOnce(Vec<Value>) -> Result<T, String>,
) -> Result<T, String> {
    with_diagnostics_using(doc, ws, Code::Read, prepare)
}
/// The code a map's anchors are checked against.
#[derive(Clone, Copy)]
pub enum Code<'a> {
    /// Read now, for the check.
    Read,
    /// Read already: an index of the workspace, used instead of reading the code again (another workspace's index is
    /// not, and the code is read now). A map in a package folder of a checkout, whose own repository is that folder,
    /// uses the index of the checkout read for the same folder: the code reader reads only whole checkouts. An index
    /// read for a command that checks at its end that the code did not change (`Index::read_once`) leaves that check
    /// to the command.
    Index(&'a Index),
    /// Not read, on purpose (too much code, or no code reader): the anchors are not checked and give no rows, and the
    /// caller says why.
    Unread,
}
/// How a map bound to `ws` names the files of `index`, which names them from its checkout's root: as they are (`""`),
/// or, for a map in a package folder of that checkout whose own repository is the folder, with the folder's path in
/// front (`"pkg/"`). `None`: the index is of other code.
fn named_in(index: &Index, ws: &Workspace) -> Option<String> {
    if index.matches_workspace(ws) {
        return Some(String::new());
    }
    let read = index.workspace();
    if read.source != ws.source {
        return None;
    }
    let package = ws.repo.strip_prefix(&read.repo).ok()?;
    if package.as_os_str().is_empty() {
        return None;
    }
    let mut prefix = package.to_string_lossy().replace('\\', "/");
    prefix.push('/');
    Some(prefix)
}
/// Names the files a row found (as `"file"` anywhere in it) from the package again: `prefix` taken off.
fn strip_files(value: &mut Value, prefix: &str) {
    match value {
        Value::Object(fields) => {
            for (key, field) in fields.iter_mut() {
                match field {
                    Value::String(file) if key == "file" => {
                        if let Some(rest) = file.strip_prefix(prefix) {
                            *file = rest.to_owned();
                        }
                    }
                    _ => strip_files(field, prefix),
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|item| strip_files(item, prefix)),
        _ => {}
    }
}
/// `with_diagnostics` against the code as `code` says.
pub fn with_diagnostics_using<T>(
    doc: &MapDocument,
    ws: &Workspace,
    code: Code,
    prepare: impl FnOnce(Vec<Value>) -> Result<T, String>,
) -> Result<T, String> {
    let owners = doc
        .nodes()
        .map(|n| (&n.id, &n.code, &n.extra))
        .chain(doc.modules.iter().map(|m| (&m.id, &m.code, &m.extra)));
    let mut pending = vec![];
    let mut out = vec![];
    for (id, code, extra) in owners {
        let Some(aa) = extra.get("anchors") else {
            for c in code {
                out.push(row(
                    id,
                    &Value::Null,
                    "unverified",
                    &say("anchors-older-code-location-not", &[("c", &c)]),
                    Value::Null,
                    &["legacy"],
                    None,
                ))
            }
            continue;
        };
        let checked = (|| -> Result<&Vec<Value>, String> {
            let list = aa
                .as_array()
                .ok_or(say("anchors-anchors-must-be-array", &[]))?;
            let projection = list
                .iter()
                .map(|a| projection(ws, a))
                .collect::<Result<Vec<_>, _>>()?;
            let ids: BTreeSet<_> = list.iter().map(|a| a["id"].as_str()).collect();
            if ids.len() != list.len() || &projection != code {
                return Err(say("anchors-repeated-anchor-or-code", &[]));
            }
            Ok(list)
        })();
        match checked {
            Ok(aa) => pending.extend(aa.iter().map(|a| (id, a))),
            Err(e) => out.push(row(
                id,
                &Value::Null,
                "unverified",
                &e,
                Value::Null,
                &["conflict"],
                None,
            )),
        }
    }
    if pending.is_empty() {
        return prepare(out);
    }
    let shared = match code {
        Code::Unread => return prepare(out),
        Code::Index(index) => named_in(index, ws).map(|prefix| (index, prefix)),
        Code::Read => None,
    };
    let fresh;
    let (index, prefix) = match shared {
        Some((index, prefix)) => (Ok(index), prefix),
        None => {
            fresh = Index::refresh(&Index::installed(), ws);
            (fresh.as_ref().map_err(Clone::clone), String::new())
        }
    };
    match index {
        Err(e) => {
            for (owner, a) in pending {
                out.push(row(
                    owner,
                    &a["id"],
                    "unverified",
                    &e,
                    Value::Null,
                    &["index_unavailable"],
                    None,
                ))
            }
            prepare(out)
        }
        Ok(index) => {
            let symbols = if pending.iter().any(|(_, a)| a["kind"] == "symbol") {
                // Refresh validated the new index; the completed view is checked below.
                index.matching_symbols(&SymbolQuery::default())?
            } else {
                vec![]
            };
            // A package's files are looked up in the checkout the index read, and named from the package again.
            let read = (!prefix.is_empty()).then(|| index.workspace());
            for (owner, a) in pending {
                let row = match &read {
                    None => diagnose(owner, a, index, ws, &symbols)?,
                    Some(read) => {
                        let mut named = a.clone();
                        named["file"] =
                            format!("{prefix}{}", a["file"].as_str().unwrap_or_default()).into();
                        let mut row = diagnose(owner, &named, index, read, &symbols)?;
                        strip_files(&mut row, &prefix);
                        row
                    }
                };
                out.push(row)
            }
            let view = prepare(out)?;
            index.checkpoint()?;
            Ok(view)
        }
    }
}

#[cfg(test)]
mod package_tests {
    use super::strip_files;
    use serde_json::json;

    #[test]
    fn a_row_about_a_package_names_its_files_from_the_package() {
        let mut row = json!({
            "anchor_id": "a1",
            "candidate": {"file": "pkg/util.c", "symbol": "next"},
            "source": {"file": "pkg/util.c", "range": {"start_line": 2}},
            "others": [{"file": "pkg/sub/x.c"}, {"file": "elsewhere/y.c"}, {"name": "pkg/z.c"}],
            "reason": "pkg/util.c",
        });
        strip_files(&mut row, "pkg/");
        assert_eq!(
            row,
            json!({
                "anchor_id": "a1",
                "candidate": {"file": "util.c", "symbol": "next"},
                "source": {"file": "util.c", "range": {"start_line": 2}},
                "others": [{"file": "sub/x.c"}, {"file": "elsewhere/y.c"}, {"name": "pkg/z.c"}],
                "reason": "pkg/util.c",
            })
        );
    }
}
