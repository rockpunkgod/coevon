use super::c_family;
use serde_json::Value;
use std::{
    collections::{BTreeMap, HashMap},
    fs,
    path::{Component, Path},
    sync::atomic::{AtomicBool, Ordering},
};

/// The definitions in the project's Python, C and C++ files, parsed here, by file. A large C++ project has thousands of
/// files, often a library copied once for each board, so files holding the same are parsed once, and the rest on several
/// threads. The first problem in the order of the files is the one reported.
pub(super) fn local_definitions(
    repo: &Path,
    manifest: &BTreeMap<String, String>,
    cancel: &AtomicBool,
) -> Result<BTreeMap<String, Vec<Value>>, String> {
    let candidates: Vec<_> = manifest
        .iter()
        .filter_map(|(f, hash)| Some((f, hash, language(f)?)))
        .collect();
    // Only a regular file inside the project is parsed, never one a link leads out of it to.
    let real = crate::parallel::map(&candidates, |(file, _, _)| {
        if cancel.load(Ordering::Acquire) {
            return Err("CANCELLED".to_owned());
        }
        let p = repo.join(file);
        Ok::<_, String>(p.is_file() && dunce::canonicalize(&p).map_err(|e| e.to_string())? == p)
    });
    let mut first = HashMap::new();
    let mut unique = Vec::new();
    let mut files = Vec::new();
    for ((file, hash, lang), real) in candidates.into_iter().zip(real) {
        if !real? {
            continue;
        }
        let at = *first.entry((lang, hash)).or_insert_with(|| {
            unique.push((file, lang));
            unique.len() - 1
        });
        files.push((file, at));
    }
    let parsed = crate::parallel::map(&unique, |(file, lang)| {
        if cancel.load(Ordering::Acquire) {
            return Err("CANCELLED".to_owned());
        }
        parse(repo, file, lang)
    });
    let mut defs = BTreeMap::new();
    for (file, at) in files {
        let mut found = parsed[at].clone()?;
        for s in &mut found {
            s["file"] = file.clone().into()
        }
        defs.insert(file.clone(), found);
    }
    Ok(defs)
}

/// The language a file is parsed here as, if it is.
fn language(file: &str) -> Option<&'static str> {
    let ext = Path::new(file)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    match ext.as_str() {
        "py" | "pyi" | "pyw" => Some("python"),
        "c" | "h" => Some("c"),
        "cc" | "cpp" | "hpp" | "cxx" | "hxx" => Some("cpp"),
        _ => None,
    }
}

/// One file's definitions, before they are given the file's name.
fn parse(repo: &Path, file: &str, lang: &str) -> Result<Vec<Value>, String> {
    let bytes = fs::read(repo.join(file)).map_err(|e| e.to_string())?;
    let (found, _complete) = if lang == "python" {
        super::python::definitions(&bytes)?
    } else {
        c_family::definitions_for_index(&bytes, lang)?
    };
    Ok(found)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_cpp_parses_match_parsing_every_file_with_its_own_name() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = dunce::canonicalize(tmp.path()).unwrap();
        let mut manifest = BTreeMap::new();
        let mut expected = BTreeMap::new();
        for (file, source) in [
            ("left/motor.cpp", "int speed() { return 2; }\n"),
            ("right/motor.cpp", "int speed() { return 2; }\n"),
            ("right/drive.cpp", "int drive() { return 5; }\n"),
        ] {
            let path = repo.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, source).unwrap();
            manifest.insert(file.to_owned(), crate::git::digest_file(&path).unwrap());
            let mut defs = c_family::definitions_for_index(source.as_bytes(), "cpp")
                .unwrap()
                .0;
            assert!(!defs.is_empty());
            for def in &mut defs {
                def["file"] = file.into();
            }
            expected.insert(file.to_owned(), defs);
        }
        assert_eq!(
            local_definitions(&repo, &manifest, &AtomicBool::new(false)).unwrap(),
            expected
        );
    }
}
