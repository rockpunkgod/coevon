//! Reading and replacing a client's settings file. A file that changes is first copied beside itself
//! (`<file>.coevon-backup-<UTC time>`), then replaced whole by renaming a finished copy over it, so the client never
//! reads half a file. A link is followed: its target changes and the link stays. The file keeps its permissions.
use archmap_infra::i18n::say;
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

/// An error from the file system, without the system's error number.
pub(crate) fn plain_io(e: &io::Error) -> String {
    let text = e.to_string();
    match text.rfind(" (os error ") {
        Some(at) if text.ends_with(')') => text[..at].to_owned(),
        _ => text,
    }
}

/// The text of a settings file; `None` when there is none. A byte order mark some editors put first is dropped.
pub(crate) fn read(path: &Path) -> Result<Option<String>, String> {
    let cannot = |problem: String| {
        say(
            "mcp-config-cannot-read",
            &[("path", &path.display()), ("problem", &problem)],
        )
    };
    match fs::read(path) {
        Ok(bytes) => String::from_utf8(bytes)
            .map(|text| Some(text.trim_start_matches('\u{feff}').to_owned()))
            .map_err(|_| cannot(say("mcp-config-not-text", &[]))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            if fs::symlink_metadata(path).is_ok() {
                // A link to nothing: writing through it would make a file somewhere the person may not expect.
                return Err(say("mcp-config-broken-link", &[("path", &path.display())]));
            }
            Ok(None)
        }
        Err(e) => Err(cannot(plain_io(&e))),
    }
}

/// Replaces `path` with `text` (`existed` when there is a file to back up first). Returns the backup.
pub(crate) fn write(
    path: &Path,
    existed: bool,
    text: &str,
    stamp: &str,
) -> Result<Option<PathBuf>, String> {
    let cannot = |e: &io::Error| {
        say(
            "mcp-config-cannot-write",
            &[("path", &path.display()), ("problem", &plain_io(e))],
        )
    };
    let link = fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink());
    let target = if link {
        dunce::canonicalize(path)
            .map_err(|_| say("mcp-config-broken-link", &[("path", &path.display())]))?
    } else {
        path.to_owned()
    };
    let dir = target
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(dir).map_err(|e| cannot(&e))?;
    let backup = if existed {
        Some(back_up(path, &target, stamp).map_err(|e| cannot(&e))?)
    } else {
        None
    };
    let mut temp = tempfile::NamedTempFile::new_in(dir).map_err(|e| cannot(&e))?;
    temp.write_all(text.as_bytes()).map_err(|e| cannot(&e))?;
    if existed {
        let permissions = fs::metadata(&target).map_err(|e| cannot(&e))?.permissions();
        temp.as_file()
            .set_permissions(permissions)
            .map_err(|e| cannot(&e))?;
    }
    temp.as_file().sync_all().map_err(|e| cannot(&e))?;
    temp.persist(&target).map_err(|e| cannot(&e.error))?;
    Ok(backup)
}

/// Copies the file the client reads to `<file>.coevon-backup-<stamp>` beside the name it reads it by (beside the link,
/// for a linked file), under a name not taken yet.
fn back_up(path: &Path, target: &Path, stamp: &str) -> io::Result<PathBuf> {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut backup = path.with_file_name(format!("{name}.coevon-backup-{stamp}"));
    let mut n = 2;
    while fs::symlink_metadata(&backup).is_ok() {
        backup = path.with_file_name(format!("{name}.coevon-backup-{stamp}-{n}"));
        n += 1;
    }
    fs::copy(target, &backup)?;
    Ok(backup)
}
