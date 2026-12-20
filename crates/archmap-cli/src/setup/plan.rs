//! Validate the whole edit set before writing. Recheck each original just
//! before replacement, and do not roll back over a concurrent user edit.
use archmap_infra::{activity, i18n::say, scope};
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

const LIMIT: u64 = 4 * 1024 * 1024;
fn invalid() -> String {
    say("guide-editor-invalid", &[])
}
pub(super) fn conflict() -> String {
    say("guide-editor-conflict", &[])
}

pub(crate) fn read(path: &Path) -> Result<Option<String>, String> {
    if activity::resolved(path)? != path {
        return Err(invalid());
    }
    for part in path.ancestors() {
        if fs::symlink_metadata(part).is_ok_and(|m| scope::is_link(&m)) {
            return Err(invalid());
        }
    }
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Ok(m) if m.is_file() && m.len() <= LIMIT => {
            let f = fs::File::open(path).map_err(|_| invalid())?;
            if !scope::single_link(&f).map_err(|_| invalid())? {
                return Err(invalid());
            }
            let mut text = String::new();
            f.take(LIMIT + 1)
                .read_to_string(&mut text)
                .map_err(|_| invalid())?;
            if text.len() as u64 > LIMIT || text.contains('\0') {
                return Err(invalid());
            }
            Ok(Some(text))
        }
        _ => Err(invalid()),
    }
}

#[derive(Default)]
pub(super) struct Plan(Vec<Edit>);
struct Edit {
    path: PathBuf,
    old: Option<String>,
    new: Option<String>,
}

impl Plan {
    pub fn change(
        &mut self,
        path: PathBuf,
        op: impl FnOnce(Option<&str>) -> Result<Option<String>, String>,
    ) -> Result<(), String> {
        let old = read(&path)?;
        let new = op(old.as_deref())?;
        if old != new {
            if new.as_ref().is_some_and(|s| s.len() as u64 > LIMIT)
                || self.0.iter().any(|e| e.path == path)
            {
                return Err(invalid());
            }
            self.0.push(Edit { path, old, new });
        }
        Ok(())
    }

    pub fn paths(&self) -> Vec<&Path> {
        self.0.iter().map(|e| e.path.as_path()).collect()
    }

    pub fn apply(&self, verify: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
        let mut done = 0;
        let result = (|| {
            for e in &self.0 {
                replace(&e.path, &e.old, &e.new)?;
                done += 1;
            }
            verify()
        })();
        if let Err(reason) = result {
            let mut failed = vec![];
            for e in self.0[..done].iter().rev() {
                if replace(&e.path, &e.new, &e.old).is_err() {
                    failed.push(e.path.display().to_string());
                }
            }
            if !failed.is_empty() {
                return Err(format!("{reason}\n{} {}", conflict(), failed.join(", ")));
            }
            return Err(reason);
        }
        Ok(())
    }
}

fn replace(path: &Path, before: &Option<String>, after: &Option<String>) -> Result<(), String> {
    let io = |e: io::Error| e.to_string();
    if &read(path)? != before {
        return Err(conflict());
    }
    let Some(text) = after else {
        return fs::remove_file(path).map_err(io);
    };
    let dir = path.parent().ok_or_else(invalid)?;
    fs::create_dir_all(dir).map_err(io)?;
    if activity::resolved(dir)? != dir {
        return Err(invalid());
    }
    let mut temp = tempfile::NamedTempFile::new_in(dir).map_err(io)?;
    temp.write_all(text.as_bytes()).map_err(io)?;
    if before.is_some() {
        temp.as_file()
            .set_permissions(fs::metadata(path).map_err(io)?.permissions())
            .map_err(io)?;
    }
    temp.as_file().sync_all().map_err(io)?;
    if before.is_some() {
        return archmap_infra::map_edit::replace_checked(temp, path, || {
            if &read(path)? == before {
                Ok(())
            } else {
                Err(conflict())
            }
        });
    }
    if read(path)?.is_some() {
        return Err(conflict());
    }
    temp.persist_noclobber(path).map_err(|e| io(e.error))?;
    Ok(())
}
