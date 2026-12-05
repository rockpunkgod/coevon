//! Native recent maps include their explicit checkout. A shared external map can have several bindings.
use super::{Project, settings_path};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
pub struct Entry {
    pub map: PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo: Option<PathBuf>,
}

fn location(state: &Path) -> PathBuf {
    state.with_file_name(format!(
        "{}.recent.json",
        state.file_name().unwrap_or_default().to_string_lossy()
    ))
}
fn read(file: &Path) -> io::Result<Vec<Entry>> {
    match fs::read(file) {
        Ok(raw) => serde_json::from_slice(&raw).map_err(io::Error::other),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(vec![]),
        Err(e) => Err(e),
    }
}
fn available(entry: &Entry) -> bool {
    entry.map.is_file() && entry.repo.as_ref().is_none_or(|p| p.is_dir())
}
pub fn list() -> io::Result<Vec<Entry>> {
    let mut all = read(&location(&settings_path()))?;
    all.retain(available);
    if let Ok(old) = archmap_infra::app_state::data_dir()
        .and_then(|root| archmap_infra::app_state::recent(&root))
    {
        for map in old {
            let entry = Entry {
                map: fs::canonicalize(&map).unwrap_or(map),
                repo: None,
            };
            if !all.contains(&entry) {
                all.push(entry);
            }
        }
    }
    all.truncate(12);
    Ok(all)
}
pub fn remember(p: &Project) -> io::Result<()> {
    store(
        &location(&settings_path()),
        Entry {
            map: p.path.clone(),
            repo: p.requested_repo.clone(),
        },
    )
}
fn store(file: &Path, entry: Entry) -> io::Result<()> {
    let parent = file
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(file.with_extension("lock"))?;
    lock.lock()?;
    let mut entries = read(file)?;
    if entries.first() == Some(&entry) {
        return Ok(());
    }
    entries.retain(|p| p != &entry && available(p));
    entries.insert(0, entry);
    entries.truncate(12);
    let mut out = tempfile::NamedTempFile::new_in(parent)?;
    serde_json::to_writer(&mut out, &entries)?;
    out.flush()?;
    out.as_file().sync_all()?;
    out.persist(file)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keeps_two_workspaces_for_the_same_external_map_and_reorders() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("map.json");
        fs::write(&p, "{}").unwrap();
        let a = Entry {
            map: p.clone(),
            repo: None,
        };
        let b = Entry {
            map: p,
            repo: Some(d.path().into()),
        };
        let f = location(&d.path().join("state.json"));
        store(&f, a.clone()).unwrap();
        store(&f, b.clone()).unwrap();
        store(&f, a.clone()).unwrap();
        assert_eq!(read(&f).unwrap(), vec![a, b]);
    }
}
