use super::{c_family, Index};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs,
    path::{Component, Path},
};

pub(super) fn local_definitions(index: &Index) -> Result<BTreeMap<String, Vec<Value>>, String> {
    let mut defs = BTreeMap::new();
    for file in &index.manifest {
        let p = index.repo.join(file);
        let ext = p
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();
        let lang = match ext.as_str() {
            "py" | "pyi" | "pyw" => "python",
            "c" | "h" => "c",
            "cc" | "cpp" | "hpp" | "cxx" | "hxx" => "cpp",
            _ => continue,
        };
        if !p.is_file() || dunce::canonicalize(&p).map_err(|e| e.to_string())? != p {
            continue;
        }
        let bytes = fs::read(&p).map_err(|e| e.to_string())?;
        let (mut found, _complete) = if lang == "python" {
            super::python::definitions(&bytes)?
        } else {
            c_family::definitions(&bytes, lang)?
        };
        for s in &mut found {
            s["file"] = file.clone().into()
        }
        defs.insert(file.clone(), found);
    }
    Ok(defs)
}
pub fn safe_file(repo: &Path, relative: &str) -> Result<std::path::PathBuf, String> {
    let path = Path::new(relative);
    if relative.is_empty()
        || relative.contains(['\\', ':'])
        || path
            .components()
            .any(|p| !matches!(p, Component::Normal(_)))
    {
        return Err("INVALID_ARGUMENT: expected repository-relative file".into());
    }
    let result = repo.join(path);
    let ancestor = result
        .ancestors()
        .find(|p| p.exists())
        .ok_or("WORKSPACE_MISMATCH")?;
    if !dunce::canonicalize(ancestor)
        .map_err(|e| e.to_string())?
        .starts_with(repo)
    {
        return Err("WORKSPACE_MISMATCH: link points outside repository".into());
    }
    Ok(result)
}
