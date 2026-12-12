use sha2::{Digest, Sha256};
use std::{
    io::{self, Read},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
/// Machine-facing Git operations never need an interactive console.
pub fn command() -> Command {
    let mut cmd = Command::new("git");
    cmd.stdin(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}
pub fn run(repo: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let out = command()
        .arg("-C")
        .arg(repo)
        .args(args)
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git {}: {}",
            args.first().unwrap_or(&""),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(out.stdout)
}
pub fn text(repo: &Path, args: &[&str]) -> Result<String, String> {
    Ok(String::from_utf8(run(repo, args)?)
        .map_err(|e| e.to_string())?
        .trim_end_matches(['\r', '\n'])
        .into())
}
/// The enclosing checkout of a canonical directory, or the directory itself outside Git.
pub fn checkout_root(dir: &Path) -> Result<PathBuf, String> {
    match text(dir, &["rev-parse", "--show-toplevel"]) {
        Ok(path) => dunce::canonicalize(path).map_err(|e| format!("WORKSPACE_MISMATCH: {e}")),
        Err(_) if dir.ancestors().any(|d| d.join(".git").exists()) => {
            Err("WORKSPACE_MISMATCH: Git checkout cannot be inspected".into())
        }
        Err(_) => Ok(dir.to_owned()),
    }
}
pub fn digest_file(path: &Path) -> Result<String, String> {
    let mut f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut h = Sha256::new();
    io::copy(&mut f, &mut h).map_err(|e| e.to_string())?;
    Ok(format!("sha256:{:x}", h.finalize()))
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Identity {
    pub repo: PathBuf,
    pub head: String,
    pub fingerprint: String,
}
impl Identity {
    /// Includes tracked deletions, nonignored untracked files, content, mode and staged entries.
    pub fn capture(repo: &Path) -> Result<Self, String> {
        let repo = dunce::canonicalize(repo).map_err(|e| e.to_string())?;
        let top = dunce::canonicalize(text(&repo, &["rev-parse", "--show-toplevel"])?)
            .map_err(|e| e.to_string())?;
        if top != repo {
            return Err("WORKSPACE_MISMATCH: expected Git checkout root".into());
        }
        let head = text(&repo, &["rev-parse", "--verify", "HEAD"])?;
        let mut hash = Sha256::new();
        let frame = |h: &mut Sha256, data: &[u8]| {
            h.update((data.len() as u64).to_be_bytes());
            h.update(data)
        };
        frame(&mut hash, &run(&repo, &["ls-files", "--stage", "-z"])?);
        let listing = run(
            &repo,
            &[
                "ls-files",
                "--cached",
                "--others",
                "--exclude-standard",
                "-z",
            ],
        )?;
        let mut names: Vec<_> = listing
            .split(|b| *b == 0)
            .filter(|n| !n.is_empty())
            .collect();
        names.sort_unstable();
        names.dedup();
        for name in names {
            let rel = std::str::from_utf8(name).map_err(|_| "non UTF-8 path")?;
            frame(&mut hash, name);
            let path = repo.join(rel);
            match std::fs::symlink_metadata(&path) {
                Err(e) if e.kind() == io::ErrorKind::NotFound => frame(&mut hash, b"deleted"),
                Err(e) => return Err(e.to_string()),
                Ok(md) if md.file_type().is_symlink() => {
                    frame(&mut hash, b"link");
                    frame(
                        &mut hash,
                        std::fs::read_link(path)
                            .map_err(|e| e.to_string())?
                            .as_os_str()
                            .as_encoded_bytes(),
                    )
                }
                Ok(md) if md.is_file() => {
                    if !dunce::canonicalize(&path)
                        .map_err(|e| e.to_string())?
                        .starts_with(&repo)
                    {
                        return Err("WORKSPACE_MISMATCH: path escaped checkout".into());
                    }
                    frame(&mut hash, b"file");
                    let mut f = std::fs::File::open(path).map_err(|e| e.to_string())?;
                    let mut contents = Sha256::new();
                    let mut buf = [0; 32768];
                    loop {
                        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
                        if n == 0 {
                            break;
                        }
                        contents.update(&buf[..n]);
                    }
                    frame(&mut hash, &contents.finalize());
                }
                Ok(_) => return Err(format!("UNSUPPORTED: non-file entry {rel}")),
            }
        }
        Ok(Self {
            repo,
            head,
            fingerprint: format!("sha256:{:x}", hash.finalize()),
        })
    }
}
