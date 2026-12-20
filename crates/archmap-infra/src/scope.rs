//! What a task may change: files inside the repository, never its Git folder, checked on disk so a link cannot lead
//! outside it. A file a plan adds must have a real folder to go in.
use crate::i18n::say;
use std::{fs, path::Path};

/// Agent queries and edit hooks must use the same spelling as the selected
/// file. Do not treat a link (even one pointing back inside the checkout), a
/// Windows stream, or a second hard link as an ordinary source file.
pub fn plain_relative(name: &str) -> bool {
    !name.contains([':', '\\'])
        && !name.chars().any(char::is_control)
        && name.split('/').all(|part| {
            !part.is_empty()
                && !part.starts_with('.')
                && !part.ends_with(['.', ' '])
                && !part.contains(['<', '>', '"', '|', '?', '*'])
                && !matches!(
                    part.split('.')
                        .next()
                        .unwrap_or("")
                        .trim_end()
                        .to_ascii_uppercase()
                        .as_str(),
                    "CON"
                        | "PRN"
                        | "AUX"
                        | "NUL"
                        | "CONIN$"
                        | "CONOUT$"
                        | "COM1"
                        | "COM2"
                        | "COM3"
                        | "COM4"
                        | "COM5"
                        | "COM6"
                        | "COM7"
                        | "COM8"
                        | "COM9"
                        | "LPT1"
                        | "LPT2"
                        | "LPT3"
                        | "LPT4"
                        | "LPT5"
                        | "LPT6"
                        | "LPT7"
                        | "LPT8"
                        | "LPT9"
                )
        })
}

pub fn is_link(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        metadata.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    metadata.is_symlink()
}

pub fn single_link(file: &fs::File) -> std::io::Result<bool> {
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::Storage::FileSystem::{
            GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION,
        };
        let mut info = std::mem::MaybeUninit::<BY_HANDLE_FILE_INFORMATION>::uninit();
        // The file owns the handle for the duration of this call. The API
        // initializes the entire structure only when it returns nonzero.
        if unsafe { GetFileInformationByHandle(file.as_raw_handle(), info.as_mut_ptr()) } == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(unsafe { info.assume_init() }.nNumberOfLinks == 1)
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Ok(file.metadata()?.nlink() == 1)
    }
}

pub fn open_plain(root: &Path, name: &str) -> Result<fs::File, String> {
    let invalid = "需要项目内没有链接的普通文件";
    if !plain_relative(name) {
        return Err(invalid.into());
    }
    let mut file = root.to_path_buf();
    for part in name.split('/') {
        file.push(part);
        let meta = fs::symlink_metadata(&file).map_err(|_| invalid)?;
        if is_link(&meta) || !(meta.is_file() || meta.is_dir()) {
            return Err(invalid.into());
        }
    }
    if dunce::canonicalize(&file).map_err(|_| invalid)? != file {
        return Err(invalid.into());
    }
    let handle = fs::File::open(file).map_err(|_| invalid)?;
    if !handle.metadata().is_ok_and(|m| m.is_file()) || !single_link(&handle).unwrap_or(false) {
        return Err(invalid.into());
    }
    Ok(handle)
}

pub fn explicit_file(repo: &Path, name: &str) -> Result<String, String> {
    let rel = Path::new(name);
    if rel.as_os_str().is_empty()
        || rel.components().any(|c| {
            !matches!(c, std::path::Component::Normal(_))
                || c.as_os_str().eq_ignore_ascii_case(".git")
        })
    {
        return Err(say("dispatch-scope-file-scope-must-be", &[]));
    }
    match fs::symlink_metadata(repo.join(rel)) {
        Ok(_) => return scope_file(repo, repo, name),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.to_string()),
    }
    let parent = repo.join(
        rel.parent()
            .ok_or(say("dispatch-scope-parent-folder-missing", &[]))?,
    );
    let verified =
        fs::canonicalize(parent).map_err(|_| say("dispatch-scope-new-file-s-parent", &[]))?;
    let root = fs::canonicalize(repo).map_err(|e| e.to_string())?;
    let dir = verified
        .strip_prefix(root)
        .map_err(|_| say("dispatch-scope-new-file-s-parent-2", &[]))?;
    if !verified.is_dir()
        || dir
            .components()
            .any(|p| p.as_os_str().eq_ignore_ascii_case(".git"))
    {
        return Err(say("dispatch-scope-work-can-t-be", &[]));
    }
    Ok(dir
        .join(
            rel.file_name()
                .ok_or(say("dispatch-scope-file-name-missing", &[]))?,
        )
        .to_string_lossy()
        .replace('\\', "/"))
}
pub fn scope_file(source: &Path, repo: &Path, name: &str) -> Result<String, String> {
    let anchor = Path::new(name);
    if !anchor.components().all(|c| {
        matches!(
            c,
            std::path::Component::Normal(_) | std::path::Component::CurDir
        )
    }) {
        return Err(say("dispatch-scope-code-scope-has-absolute", &[]));
    }
    let path = fs::canonicalize(source.join(anchor)).map_err(|e| format!("{name}: {e}"))?;
    let root = fs::canonicalize(repo).map_err(|e| e.to_string())?;
    let relative = path
        .strip_prefix(root)
        .map_err(|_| say("dispatch-scope-code-location-outside-repository", &[]))?;
    if !path.is_file()
        || relative
            .components()
            .any(|c| c.as_os_str().eq_ignore_ascii_case(".git"))
    {
        return Err(say(
            "dispatch-scope-code-location-can-t",
            &[("name", &name)],
        ));
    }
    Ok(relative.to_string_lossy().replace('\\', "/"))
}
