//! Files the code reader can't read. The pinned reader (CBM 0.9.0) crashes on some C++ (for example a structured binding
//! over a struct that declares two fields on one line), and one such file used to leave a whole project without a map.
//! Now the rest of the code is still read: the file the reader stops on is found by halving the files, each half read
//! from a private copy outside the project, and the project is read from a private copy without it. The map names what
//! was left out. The person's own folder is never written. What a file holds decides whether the reader crashes on it, so
//! a file found once is known by its contents from then on, in any folder and after the program restarts.
use super::{private_cache, spawn_engine, wait_for_engine};
use serde_json::json;
use std::{
    collections::BTreeSet,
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
        use nix::sys::signal::Signal::*;
        use std::os::unix::process::ExitStatusExt;
        // Only a signal the reader brings on itself. A kill from outside (the out-of-memory killer, macOS refusing to
        // run it, Ctrl-C, a request to stop) says nothing about the file being read, and must not mark it unreadable.
        status.signal().is_some_and(|signal| {
            [SIGSEGV, SIGBUS, SIGILL, SIGFPE, SIGABRT]
                .map(|s| s as i32)
                .contains(&signal)
        })
    }
}

/// How an error from the reader says it crashed (see `Index::call`).
pub(super) fn is_crash(error: &str) -> bool {
    error.starts_with("ENGINE_ERROR: index_repository: crashed")
}

/// The contents (by hash) the reader crashed on, kept beside its caches so the next read leaves such a file out straight
/// away, even after a restart, instead of spending most of a minute finding it again. Tests keep it in memory only.
static KNOWN: LazyLock<Mutex<BTreeSet<String>>> =
    LazyLock::new(|| Mutex::new(store().map(|path| load(&path)).unwrap_or_default()));

/// Where the contents the pinned reader crashes on are kept: named after the reader, since another one may read them.
fn store() -> Option<PathBuf> {
    if cfg!(test) {
        return None;
    }
    #[cfg(windows)]
    {
        let base = std::env::var_os("LOCALAPPDATA")?;
        Some(PathBuf::from(base).join("ArchMap/fact-cache/unreadable-cbm-0.9.0.json"))
    }
    #[cfg(not(windows))]
    {
        Some(
            crate::paths::cache_dir()
                .ok()?
                .join("fact-cache/unreadable-cbm-0.9.0.json"),
        )
    }
}

fn load(path: &Path) -> BTreeSet<String> {
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
        .and_then(|v| serde_json::from_value(v["contents"].clone()).ok())
        .unwrap_or_default()
}

/// Writes the whole list, by way of a file beside it, so a reader never sees half of it. A list that can't be written
/// is only a slower next read.
fn save(path: &Path, known: &BTreeSet<String>) {
    let Some(dir) = path.parent() else { return };
    let text = json!({"contents": known}).to_string();
    let temp = dir.join(format!(".unreadable-{}.tmp", std::process::id()));
    let _ = fs::create_dir_all(dir)
        .and_then(|()| fs::write(&temp, text))
        .and_then(|()| fs::rename(&temp, path));
    let _ = fs::remove_file(&temp);
}

/// The files whose contents are known to crash the reader.
pub(super) fn known(files: &[File]) -> Vec<String> {
    let Ok(known) = KNOWN.lock() else {
        return vec![];
    };
    files
        .iter()
        .filter(|f| parsed(&f.relative) && known.contains(&f.hash))
        .map(|f| f.relative.clone())
        .collect()
}

fn remember(file: &File) {
    let Ok(mut known) = KNOWN.lock() else { return };
    if !known.insert(file.hash.clone()) {
        return;
    }
    let Some(path) = store() else { return };
    // Serialize the merge as well as the rename so two readers can discover different files at once.
    if let Ok(lock) = fs::create_dir_all(path.parent().unwrap()).and_then(|()| {
        fs::File::options()
            .create(true)
            .read(true)
            .append(true)
            .open(path.with_extension("lock"))
    }) {
        if lock.lock().is_ok() {
            known.extend(load(&path));
            save(&path, &known);
        }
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
    remember(set[0]);
    Ok(Some(set[0].relative.clone()))
}

/// Files the reader reads as code (the languages it parses), the only ones that can make it crash.
pub(crate) fn parsed(relative: &str) -> bool {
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
            | "pyw"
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
    if let [file] = files {
        // Freeze the single-file probe. A live file may have changed since listing, even through a hard link.
        let copy = source.join(&file.relative);
        fs::create_dir_all(copy.parent().unwrap()).map_err(|e| e.to_string())?;
        fs::copy(&file.path, &copy).map_err(|e| e.to_string())?;
        if crate::git::digest_file(&copy)? != file.hash {
            return Err("SOURCE_CHANGED: file changed before crash confirmation".into());
        }
    } else {
        for file in files {
            place(&source, file)?;
        }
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
    let mut child = spawn_engine(command).map_err(|e| format!("ENGINE_ERROR: {e}"))?;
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
        let file = |relative: &str, hash: &str| File {
            relative: relative.into(),
            path: PathBuf::from("/nowhere/unreadable-test").join(relative),
            hash: hash.into(),
        };
        remember(&file("Modules/DJIMotor.cpp", "sha256:known-crash"));
        assert_eq!(
            known(&[file("Modules/DJIMotor.cpp", "sha256:known-crash")]),
            ["Modules/DJIMotor.cpp"]
        );
        assert!(
            known(&[file("Modules/DJIMotor.cpp", "sha256:changed")]).is_empty(),
            "changed since"
        );
        assert_eq!(
            known(&[file("copy/DJIMotor.cpp", "sha256:known-crash")]),
            ["copy/DJIMotor.cpp"],
            "the same contents anywhere"
        );
    }

    #[test]
    fn what_was_found_is_kept_for_the_next_start_and_a_broken_list_is_no_list() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("fact-cache/unreadable.json");
        assert!(load(&path).is_empty(), "nothing kept yet");
        let kept: BTreeSet<String> = ["sha256:a".to_owned(), "sha256:b".to_owned()].into();
        save(&path, &kept);
        assert_eq!(load(&path), kept);
        assert_eq!(
            fs::read_dir(path.parent().unwrap()).unwrap().count(),
            1,
            "no file left beside it"
        );
        fs::write(&path, "{not json").unwrap();
        assert!(load(&path).is_empty());
    }

    /// On macOS and Linux only the signals a program brings on itself are a crash: a kill from outside is not.
    #[cfg(unix)]
    #[test]
    fn only_a_signal_of_its_own_is_a_crash() {
        use nix::sys::signal::Signal::*;
        use std::os::unix::process::ExitStatusExt;
        // A raw wait status: the signal in the low seven bits (0x80 marks a core dump), an exit code in the next byte.
        let status = |raw: i32| ExitStatus::from_raw(raw);
        for own in [SIGSEGV, SIGBUS, SIGILL, SIGFPE, SIGABRT] {
            assert!(crashed(&status(own as i32)), "{own}");
            assert!(
                crashed(&status(own as i32 | 0x80)),
                "{own} with a core dump"
            );
        }
        for outside in [SIGKILL, SIGTERM, SIGINT, SIGHUP, SIGPIPE] {
            assert!(!crashed(&status(outside as i32)), "{outside}");
        }
        assert!(!crashed(&status(1 << 8)), "exit code 1");
        assert!(!crashed(&status(0)), "success");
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
                hash: crate::git::digest_file(&repo.join(format!("src/part{i}.cpp"))).unwrap(),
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
            hash: crate::git::digest_file(&repo.join(bad)).unwrap(),
        });
        let cancel = AtomicBool::new(false);
        let found = find(&binary, &repo, &files, &[], &cancel).unwrap();
        assert_eq!(found.as_deref(), Some(bad));
        assert_eq!(known(&files), [bad]);
    }
}
