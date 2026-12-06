//! Files the code reader can't read. The pinned reader (CBM 0.9.0) crashes on some C++ (for example a structured binding
//! over a struct that declares two fields on one line), and one such file used to leave a whole project without a map.
//! Now the rest of the code is still read: the file the reader stops on is found by halving the files, each half read
//! from a private copy outside the project, and the project is read from a private copy without it. The map names what
//! was left out. The person's own folder is never written.
use super::{private_cache, spawn_engine, wait_for_engine};
use serde_json::json;
use std::{
    collections::{BTreeMap, HashMap},
    fs,
    path::{Path, PathBuf},
    process::{Command, ExitStatus, Stdio},
    sync::{atomic::AtomicBool, LazyLock, Mutex},
    time::Duration,
};
use tempfile::TempDir;

/// At most this many files are left out; a project the reader stops on more often is reported as it was.
pub(super) const MOST_LEFT_OUT: usize = 8;

/// A file of the folder being read: where it is under the folder, where it is on disk, and what it holds.
pub(super) struct File {
    pub relative: String,
    pub path: PathBuf,
    pub hash: String,
}

/// Whether the reader stopped by crashing (an access violation, a stack overflow, a signal), not by failing.
pub(super) fn crashed(status: &ExitStatus) -> bool {
    #[cfg(windows)]
    {
        status.code().is_some_and(|code| code as u32 >= 0xC000_0000)
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        status.signal().is_some()
    }
}

/// How an error from the reader says it crashed (see `Index::call`).
pub(super) fn is_crash(error: &str) -> bool {
    error.starts_with("ENGINE_ERROR: index_repository: crashed")
}

/// Files that crashed the reader in this program, by folder, with what they held: the next read of the same folder
/// leaves them out straight away instead of finding them again.
static KNOWN: LazyLock<Mutex<HashMap<PathBuf, BTreeMap<String, String>>>> =
    LazyLock::new(Default::default);

/// The files known to crash the reader in this folder that still hold what they held then.
pub(super) fn known(source: &Path, files: &[File]) -> Vec<String> {
    let Ok(known) = KNOWN.lock() else {
        return vec![];
    };
    let Some(bad) = known.get(source) else {
        return vec![];
    };
    files
        .iter()
        .filter(|f| bad.get(&f.relative) == Some(&f.hash))
        .map(|f| f.relative.clone())
        .collect()
}

fn remember(source: &Path, file: &File) {
    if let Ok(mut known) = KNOWN.lock() {
        known
            .entry(source.to_owned())
            .or_default()
            .insert(file.relative.clone(), file.hash.clone());
    }
}

/// A private copy of the folder without some files, laid out as the folder is, so the reader's paths stay the same.
/// Files are linked where the disk allows it, otherwise copied.
pub(super) fn copy_without(
    repo: &Path,
    files: &[File],
    left_out: &[String],
) -> Result<TempDir, String> {
    let dir = private_cache(repo)?;
    let target = dir.path().join("source");
    for file in files.iter().filter(|f| !left_out.contains(&f.relative)) {
        place(&target, file)?;
    }
    fs::create_dir_all(&target).map_err(|e| format!("ENGINE_ERROR: {e}"))?;
    Ok(dir)
}

fn place(target: &Path, file: &File) -> Result<(), String> {
    let to = target.join(&file.relative);
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("ENGINE_ERROR: {e}"))?;
    }
    if fs::hard_link(&file.path, &to).is_err() {
        fs::copy(&file.path, &to).map_err(|e| format!("ENGINE_ERROR: {e}"))?;
    }
    Ok(())
}

/// The one file the reader crashes on among these, found by halving; none when it only crashes on files together.
/// `files` are known to crash it. Only files the reader parses as code take part.
pub(super) fn find(
    binary: &Path,
    repo: &Path,
    source: &Path,
    files: &[File],
    left_out: &[String],
    cancel: &AtomicBool,
) -> Result<Option<String>, String> {
    let mut set: Vec<&File> = files
        .iter()
        .filter(|f| !left_out.contains(&f.relative) && parsed(&f.relative))
        .collect();
    if set.is_empty() {
        return Ok(None);
    }
    while set.len() > 1 {
        let (a, b) = set.split_at(set.len() / 2);
        if crashes(binary, repo, a, cancel)? {
            set = a.to_vec();
        } else if crashes(binary, repo, b, cancel)? {
            set = b.to_vec();
        } else {
            return Ok(None);
        }
    }
    if !crashes(binary, repo, &set, cancel)? {
        return Ok(None);
    }
    remember(source, set[0]);
    Ok(Some(set[0].relative.clone()))
}

/// Files the reader reads as code (the languages it parses), the only ones that can make it crash.
fn parsed(relative: &str) -> bool {
    let ext = Path::new(relative)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    matches!(
        ext.as_str(),
        "c" | "h"
            | "cc"
            | "cpp"
            | "cxx"
            | "hpp"
            | "hxx"
            | "hh"
            | "inl"
            | "ipp"
            | "tpp"
            | "py"
            | "pyi"
            | "rs"
            | "go"
            | "java"
            | "kt"
            | "cs"
            | "js"
            | "jsx"
            | "mjs"
            | "cjs"
            | "ts"
            | "tsx"
            | "vue"
            | "svelte"
            | "php"
            | "rb"
            | "swift"
            | "scala"
            | "lua"
            | "m"
            | "mm"
            | "zig"
            | "dart"
    )
}

/// Whether the reader crashes on just these files, read from a private copy with a cache of its own.
fn crashes(
    binary: &Path,
    repo: &Path,
    files: &[&File],
    cancel: &AtomicBool,
) -> Result<bool, String> {
    let dir = private_cache(repo)?;
    let source = dir.path().join("source");
    for file in files {
        place(&source, file)?;
    }
    let cache = dir.path().join("cache");
    fs::create_dir_all(&cache).map_err(|e| format!("ENGINE_ERROR: {e}"))?;
    let request = dir.path().join("request.json");
    fs::write(
        &request,
        json!({"repo_path": source, "name": "probe", "persistence": false}).to_string(),
    )
    .map_err(|e| format!("ENGINE_ERROR: {e}"))?;
    let mut command = Command::new(binary);
    command
        .current_dir(dir.path())
        .args(["cli", "index_repository", "--args-file", "request.json"])
        .args(["--format", "json"])
        .env("CBM_CACHE_DIR", &cache)
        .env("CBM_INDEX_SUPERVISOR", "0")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child = spawn_engine(command).map_err(|e| format!("ENGINE_UNAVAILABLE: {e}"))?;
    let status = wait_for_engine(child.as_mut(), cancel, Duration::from_secs(120))?;
    Ok(crashed(&status))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_code_files_take_part_and_a_known_file_is_left_out_while_it_is_unchanged() {
        assert!(parsed("src/Motor.cpp") && parsed("a/b.H") && parsed("x.py"));
        assert!(!parsed("README.md") && !parsed("CMakeLists.txt") && !parsed("build.yml"));
        assert!(is_crash(
            "ENGINE_ERROR: index_repository: crashed (exit code: 0xc0000005)"
        ));
        assert!(!is_crash(
            "ENGINE_ERROR: index_repository: locked (exit code: 1)"
        ));
        let source = Path::new("/nowhere/unreadable-test");
        let file = |hash: &str| File {
            relative: "Modules/DJIMotor.cpp".into(),
            path: PathBuf::from("/nowhere/unreadable-test/Modules/DJIMotor.cpp"),
            hash: hash.into(),
        };
        remember(source, &file("sha256:a"));
        assert_eq!(known(source, &[file("sha256:a")]), ["Modules/DJIMotor.cpp"]);
        assert!(
            known(source, &[file("sha256:b")]).is_empty(),
            "changed since"
        );
        assert!(known(Path::new("/elsewhere"), &[file("sha256:a")]).is_empty());
    }

    /// The real reader on a file that crashes it: found among others, and the rest read without it. Needs the pinned
    /// reader (ARCHMAP_CBM), so it only runs when asked.
    #[test]
    #[ignore]
    fn the_file_the_reader_crashes_on_is_found_among_others() {
        let binary = super::super::Index::installed();
        let dir = tempfile::tempdir().unwrap();
        let repo = dunce::canonicalize(dir.path()).unwrap();
        let mut files = vec![];
        for i in 0..9 {
            let relative = format!("src/part{i}.cpp");
            let text = format!("int part{i}(int x) {{ return x + {i}; }}\n");
            fs::create_dir_all(repo.join("src")).unwrap();
            fs::write(repo.join(&relative), text).unwrap();
            files.push(File {
                path: repo.join(&relative),
                relative,
                hash: format!("h{i}"),
            });
        }
        let bad = "src/bad.cpp";
        fs::write(
            repo.join(bad),
            // The smallest file found to crash CBM 0.9.0 (cut down from a real motor driver).
            "namespace DJIWire\n{\nstruct Feedback\n{\n  std::uint8_t temperature, reserved;\n};\n  DJIWire::Feedback raw{};\n  const auto [position, rpm, current, temperature, reserved] = raw;\n  UNUSED(reserved);\n",
        )
        .unwrap();
        files.push(File {
            path: repo.join(bad),
            relative: bad.into(),
            hash: "hb".into(),
        });
        let cancel = AtomicBool::new(false);
        let found = find(&binary, &repo, &repo, &files, &[], &cancel).unwrap();
        assert_eq!(found.as_deref(), Some(bad));
        assert_eq!(known(&repo, &files), [bad]);
    }
}
