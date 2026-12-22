//! Read-only compatibility with AppState.FileFor and app.model.state_file.
use crate::i18n::say;
use serde_json::Value;
use sha1::{Digest, Sha1};
use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

fn json_file(path: &Path) -> io::Result<Option<Value>> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    serde_json::from_slice(bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes))
        .map(Some)
        .map_err(io::Error::other)
}

pub fn data_dir() -> io::Result<PathBuf> {
    if let Some(dir) = env::var_os("ARCHMAP_LEGACY_DATA_DIR") {
        let p = PathBuf::from(dir);
        if !p.is_absolute() {
            return Err(io::Error::other(say("app-state-older-version-s-data", &[])));
        }
        return Ok(p);
    }
    if !cfg!(windows) {
        // The older version ran only on Windows.
        return Err(io::ErrorKind::NotFound.into());
    }
    let local = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::other(say("app-state-older-version-s-local", &[])))?;
    let config = local.join("Programs/ArchMap/engine.json");
    if let Some(dir) = json_file(&config)?
        .and_then(|json| json["data_dir"].as_str().map(PathBuf::from))
        .filter(|p| p.is_absolute())
    {
        return Ok(dir);
    }
    Ok(local.join("arch-map"))
}
fn key(path: &Path) -> String {
    let text = path.to_string_lossy();
    let plain = if let Some(unc) = text.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{unc}")
    } else {
        text.trim_start_matches(r"\\?\").to_owned()
    };
    format!("{:x}", Sha1::digest(plain.to_lowercase().as_bytes()))[..16].to_owned()
}
pub fn read(map: &Path, directory: &Path) -> io::Result<Option<Value>> {
    let resolved = dunce::canonicalize(map)?;
    let lexical = std::path::absolute(map)?;
    for id in std::iter::once(key(&lexical)).chain((lexical != resolved).then(|| key(&resolved))) {
        let path = directory.join("state").join(format!("{id}.json"));
        if let Some(value) = json_file(&path)? {
            if !value.is_object() {
                return Err(io::Error::other(say(
                    "app-state-older-project-preferences-need",
                    &[],
                )));
            }
            return Ok(Some(value));
        }
    }
    Ok(None)
}

pub fn recent(directory: &Path) -> io::Result<Vec<PathBuf>> {
    let Some(v) = json_file(&directory.join("recent.json"))? else {
        return Ok(vec![]);
    };
    let rows = v
        .as_array()
        .ok_or_else(|| io::Error::other(say("app-state-older-recent-projects-list", &[])))?;
    Ok(rows
        .iter()
        .filter_map(Value::as_str)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute() && p.is_file())
        .take(12)
        .collect())
}
