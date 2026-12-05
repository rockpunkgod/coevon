//! What a task may change: files inside the repository, never its Git folder, checked on disk so a link cannot lead
//! outside it. A file a plan adds must have a real folder to go in.
use archmap_infra::i18n::say;
use std::{fs, path::Path};

pub(super) fn explicit_file(repo: &Path, name: &str) -> Result<String, String> {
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
pub(crate) fn scope_file(source: &Path, repo: &Path, name: &str) -> Result<String, String> {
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
