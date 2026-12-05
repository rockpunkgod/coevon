//! What a task may change: files inside the repository, never its Git folder, checked on disk so a link cannot lead
//! outside it. A file a plan adds must have a real folder to go in.
use std::{fs, path::Path};

pub(super) fn explicit_file(repo: &Path, name: &str) -> Result<String, String> {
    let rel = Path::new(name);
    if rel.as_os_str().is_empty()
        || rel.components().any(|c| {
            !matches!(c, std::path::Component::Normal(_))
                || c.as_os_str().eq_ignore_ascii_case(".git")
        })
    {
        return Err("文件范围须为不含父路径的仓库相对文件。".into());
    }
    match fs::symlink_metadata(repo.join(rel)) {
        Ok(_) => return scope_file(repo, repo, name),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.to_string()),
    }
    let parent = repo.join(rel.parent().ok_or("缺少父目录")?);
    let verified = fs::canonicalize(parent).map_err(|_| "新增文件的父目录必须存在且可核实")?;
    let root = fs::canonicalize(repo).map_err(|e| e.to_string())?;
    let dir = verified
        .strip_prefix(root)
        .map_err(|_| "新增文件的父目录在仓库外。")?;
    if !verified.is_dir()
        || dir
            .components()
            .any(|p| p.as_os_str().eq_ignore_ascii_case(".git"))
    {
        return Err("不可派发至此目录。".into());
    }
    Ok(dir
        .join(rel.file_name().ok_or("缺少文件名")?)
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
        return Err("代码范围含绝对路径或父路径。".into());
    }
    let path = fs::canonicalize(source.join(anchor)).map_err(|e| format!("{name}: {e}"))?;
    let root = fs::canonicalize(repo).map_err(|e| e.to_string())?;
    let relative = path.strip_prefix(root).map_err(|_| "代码位置在仓库外")?;
    if !path.is_file()
        || relative
            .components()
            .any(|c| c.as_os_str().eq_ignore_ascii_case(".git"))
    {
        return Err(format!("不可派发的代码位置 {name}"));
    }
    Ok(relative.to_string_lossy().replace('\\', "/"))
}
