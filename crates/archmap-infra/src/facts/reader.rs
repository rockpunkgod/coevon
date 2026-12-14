//! The pinned code reader (CBM 0.9.0) on macOS and Linux: which build each platform pins, where it is looked for, and
//! whether the file found there is that build. Windows keeps its own lookup and checks in `Index::installed` and
//! `Index::refresh_reporting`; only the parts without system calls are built there, for the tests.
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The reader's file name, and the folder it sits in beside the program or under the installer's `share/coevon`.
pub(super) const CBM_FILE: &str = if cfg!(windows) {
    "codebase-memory-mcp.exe"
} else {
    "codebase-memory-mcp"
};
const CBM_DIR: &str = "tools/cbm-0.9.0";

/// The installer's command, for messages that say how to get the reader again.
#[cfg(not(windows))]
pub const INSTALL: &str = "curl -fsSL https://rockpunkgod.github.io/coevon/install.sh | sh";

/// The reader build pinned for a platform: the platform's name in messages, and the SHA-256 of the binary itself
/// (computed from the verified v0.9.0 release archives; Linux pins the static `-portable` build).
#[cfg(not(windows))]
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pin {
    pub label: &'static str,
    pub sha: &'static str,
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
pub(crate) const PIN: Option<Pin> = Some(Pin {
    label: "macOS arm64",
    sha: "sha256:d9fbdd7d8570a77b2fb32453e00bd52a02627281309cd56003a4eccfcfe878d6",
});
#[cfg(all(target_os = "macos", target_arch = "x86_64"))]
pub(crate) const PIN: Option<Pin> = Some(Pin {
    label: "macOS x86_64",
    sha: "sha256:04ee3048810c19099502adc8bb83039423f02f2553d17677892a7f03b924e01f",
});
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
pub(crate) const PIN: Option<Pin> = Some(Pin {
    label: "Linux x86_64",
    sha: "sha256:8d019ca9372e5e0d60650648f3740673db7f84d1e38fd14fa4b0e823ee7220dc",
});
#[cfg(all(target_os = "linux", target_arch = "aarch64"))]
pub(crate) const PIN: Option<Pin> = Some(Pin {
    label: "Linux arm64",
    sha: "sha256:5636efebea2afdcb4783014f8c8eb7d319c48b63e9ecdccbbf12911837a7cacd",
});
/// No reader build for this platform: reading code is unavailable.
#[cfg(not(any(
    windows,
    all(
        target_os = "macos",
        any(target_arch = "aarch64", target_arch = "x86_64")
    ),
    all(
        target_os = "linux",
        any(target_arch = "x86_64", target_arch = "aarch64")
    )
)))]
pub(crate) const PIN: Option<Pin> = None;

/// Where the reader can be beside the program, in the order looked at: in `tools` beside it (an unpacked release), or
/// under `share/coevon` beside its folder (the installer's `~/.local/bin` and `~/.local/share/coevon`).
pub(super) fn candidates(exe_dir: &Path) -> Vec<PathBuf> {
    let mut places = vec![exe_dir.join(CBM_DIR).join(CBM_FILE)];
    if let Some(prefix) = exe_dir.parent() {
        places.push(prefix.join("share/coevon").join(CBM_DIR).join(CBM_FILE));
    }
    places
}

/// The first place that has the reader. When none has, the place it belongs, so the error can name it: under
/// `share/coevon` for a program in a `bin` folder (installed), beside the program otherwise (unpacked).
pub(super) fn choose(exe_dir: &Path, exists: impl Fn(&Path) -> bool) -> PathBuf {
    let mut places = candidates(exe_dir);
    if let Some(at) = places.iter().position(|p| exists(p)) {
        return places.swap_remove(at);
    }
    let installed = exe_dir.file_name().is_some_and(|name| name == "bin");
    let at = if installed { places.len() - 1 } else { 0 };
    places.swap_remove(at)
}

/// What identifies a file on disk without reading it. The digest of a reader checked once is kept with it and used
/// again only while every part is the same; any change to the file (a rewrite, a copy over it, `touch`, `chmod`)
/// changes the times, and another file has another device or inode.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct FileKey {
    path: String,
    size: u64,
    /// Seconds and nanoseconds.
    modified: (i64, i64),
    changed: (i64, i64),
    device: u64,
    inode: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Checked {
    #[serde(flatten)]
    file: FileKey,
    digest: String,
}

#[derive(Default, Serialize, Deserialize)]
struct Kept {
    readers: Vec<Checked>,
}

/// The digest kept for exactly this file, if any.
fn kept_digest<'a>(kept: &'a [Checked], file: &FileKey) -> Option<&'a str> {
    kept.iter()
        .find(|c| c.file == *file)
        .map(|c| c.digest.as_str())
}

/// The list with this file's digest first, replacing what was kept for the same path; a few readers at most.
fn keeping(mut kept: Vec<Checked>, file: FileKey, digest: String) -> Vec<Checked> {
    kept.retain(|c| c.file.path != file.path);
    kept.insert(0, Checked { file, digest });
    kept.truncate(4);
    kept
}

#[cfg(not(windows))]
mod here {
    use super::*;
    use crate::i18n::say;
    use std::{
        fs,
        os::unix::fs::{MetadataExt, PermissionsExt},
    };

    /// The reader beside this program (see `choose`).
    pub(in crate::facts) fn installed() -> PathBuf {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|exe| dunce::canonicalize(exe).ok())
            .and_then(|exe| exe.parent().map(Path::to_path_buf));
        match exe_dir {
            Some(dir) => choose(&dir, Path::is_file),
            None => PathBuf::from(CBM_DIR).join(CBM_FILE),
        }
    }

    /// Whether `binary` is the reader pinned for this platform, and can run. Errors say what is wrong and how to fix it.
    pub(in crate::facts) fn check(binary: &Path) -> Result<(), String> {
        checked(binary, || {
            crate::paths::cache_dir()
                .ok()
                .map(|dir| dir.join("cbm-digest.json"))
        })
    }

    /// `check`, keeping checked digests in `store` (asked for only when the file has to be hashed, since finding the
    /// cache folder creates it).
    pub(super) fn checked(
        binary: &Path,
        store: impl FnOnce() -> Option<PathBuf>,
    ) -> Result<(), String> {
        let Some(pin) = PIN else {
            let platform = format!("{} {}", std::env::consts::OS, std::env::consts::ARCH);
            return Err(format!(
                "ENGINE_UNAVAILABLE: {}",
                say("cbm-no-build", &[("platform", &platform)])
            ));
        };
        let said = |id| {
            say(
                id,
                &[
                    ("platform", &pin.label),
                    ("path", &binary.display()),
                    ("install", &INSTALL),
                ],
            )
        };
        if !binary.is_absolute() || !binary.is_file() {
            return Err(format!("ENGINE_UNAVAILABLE: {}", said("cbm-missing")));
        }
        let mode = fs::metadata(binary).map_or(0, |m| m.permissions().mode());
        if mode & 0o111 == 0 {
            return Err(format!(
                "ENGINE_UNAVAILABLE: {}",
                said("cbm-not-executable")
            ));
        }
        if !pinned(binary, pin.sha, store())? {
            return Err(format!("ENGINE_ERROR: {}", said("cbm-unverified")));
        }
        Ok(())
    }

    fn key(path: &Path) -> Result<FileKey, String> {
        let meta = fs::metadata(path).map_err(|e| format!("ENGINE_ERROR: {e}"))?;
        Ok(FileKey {
            path: path.to_string_lossy().into_owned(),
            size: meta.size(),
            modified: (meta.mtime(), meta.mtime_nsec()),
            changed: (meta.ctime(), meta.ctime_nsec()),
            device: meta.dev(),
            inode: meta.ino(),
        })
    }

    /// Whether the file is the pinned build. Hashing the 270 MB reader takes a good part of a second, so a digest that
    /// matched is kept in `store` (`cbm-digest.json` in the cache folder) with the file's key and reused while the key
    /// is the same.
    fn pinned(binary: &Path, pin: &str, store: Option<PathBuf>) -> Result<bool, String> {
        let path = dunce::canonicalize(binary).map_err(|e| format!("ENGINE_ERROR: {e}"))?;
        let file = key(&path)?;
        let kept = store
            .as_deref()
            .and_then(|store| fs::read(store).ok())
            .and_then(|bytes| serde_json::from_slice::<Kept>(&bytes).ok())
            .unwrap_or_default()
            .readers;
        if kept_digest(&kept, &file) == Some(pin) {
            return Ok(true);
        }
        let digest = crate::git::digest_file(&path)?;
        if digest != pin {
            return Ok(false);
        }
        // Kept only if the file did not change while it was read; a list that can't be written is only a slower start.
        if let Some(store) = store.filter(|_| key(&path).ok().as_ref() == Some(&file)) {
            let readers = keeping(kept, file, digest);
            let _ = save(&store, &Kept { readers });
        }
        Ok(true)
    }

    /// Writes by way of a file beside it, so a reader never sees half of it.
    fn save(store: &Path, kept: &Kept) -> Result<(), String> {
        let dir = store.parent().ok_or("no folder")?;
        let mut file = tempfile::NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
        serde_json::to_writer(&mut file, kept).map_err(|e| e.to_string())?;
        file.persist(store).map_err(|e| e.to_string())?;
        Ok(())
    }
}
#[cfg(not(windows))]
pub(super) use here::{check, installed};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reader_is_looked_for_beside_the_program_then_under_the_installers_share_folder() {
        let bin = Path::new("/home/ana/.local/bin");
        let beside = bin.join("tools/cbm-0.9.0").join(CBM_FILE);
        let shared = Path::new("/home/ana/.local/share/coevon/tools/cbm-0.9.0").join(CBM_FILE);
        assert_eq!(candidates(bin), [beside.clone(), shared.clone()]);
        assert_eq!(choose(bin, |p| p == beside || p == shared), beside);
        assert_eq!(choose(bin, |p| p == shared), shared);
        assert_eq!(
            choose(bin, |_| false),
            shared,
            "an installed program names the installer's place"
        );
        let unpacked = Path::new("/opt/coevon-1.2.0");
        assert_eq!(
            choose(unpacked, |_| false),
            unpacked.join("tools/cbm-0.9.0").join(CBM_FILE),
            "an unpacked program names the place beside it"
        );
        assert_eq!(
            choose(Path::new("/"), |_| false),
            Path::new("/tools/cbm-0.9.0").join(CBM_FILE)
        );
    }

    fn file() -> FileKey {
        FileKey {
            path: "/home/ana/.local/share/coevon/tools/cbm-0.9.0/codebase-memory-mcp".into(),
            size: 273_333_760,
            modified: (1_765_000_000, 5),
            changed: (1_765_000_000, 7),
            device: 2049,
            inode: 1234,
        }
    }

    #[test]
    fn a_kept_digest_is_used_only_for_exactly_the_same_file() {
        let kept = keeping(vec![], file(), "sha256:pinned".into());
        assert_eq!(kept_digest(&kept, &file()), Some("sha256:pinned"));
        let changes: [fn(&mut FileKey); 7] = [
            |f| f.path.push('2'),
            |f| f.size += 1,
            |f| f.modified.1 += 1,
            |f| f.modified.0 -= 1,
            |f| f.changed.1 += 1,
            |f| f.device += 1,
            |f| f.inode += 1,
        ];
        for change in changes {
            let mut other = file();
            change(&mut other);
            assert_eq!(kept_digest(&kept, &other), None, "{other:?}");
        }
        let mut replaced = file();
        replaced.inode = 99;
        let kept = keeping(kept, replaced.clone(), "sha256:new".into());
        assert_eq!(kept.len(), 1, "one entry per path");
        assert_eq!(kept_digest(&kept, &replaced), Some("sha256:new"));
        assert_eq!(kept_digest(&kept, &file()), None);
        let text = serde_json::to_string(&Kept { readers: kept }).unwrap();
        let back: Kept = serde_json::from_str(&text).unwrap();
        assert_eq!(kept_digest(&back.readers, &replaced), Some("sha256:new"));
        let many = (0..9).fold(vec![], |kept, i| {
            let mut f = file();
            f.path = format!("/r{i}");
            keeping(kept, f, "d".into())
        });
        assert_eq!(many.len(), 4);
        assert_eq!(many[0].file.path, "/r8");
    }

    #[cfg(not(windows))]
    #[test]
    fn a_missing_or_unrunnable_reader_says_how_to_get_it() {
        use std::os::unix::fs::PermissionsExt;
        let temp = tempfile::tempdir().unwrap();
        // The digests go to a store of the test's own, so the user's cache folder is never made.
        let store = temp.path().join("store/cbm-digest.json");
        let check = |binary: &Path| here::checked(binary, || Some(store.clone()));
        let missing = temp.path().join("codebase-memory-mcp");
        let error = check(&missing).unwrap_err();
        assert!(error.starts_with("ENGINE_UNAVAILABLE: "), "{error}");
        if let Some(pin) = PIN {
            assert!(
                error.contains(INSTALL) && error.contains("COEVON_CBM"),
                "{error}"
            );
            std::fs::write(&missing, "#!/bin/sh\n").unwrap();
            std::fs::set_permissions(&missing, std::fs::Permissions::from_mode(0o644)).unwrap();
            let error = check(&missing).unwrap_err();
            assert!(error.starts_with("ENGINE_UNAVAILABLE: ") && error.contains(INSTALL));
            assert!(error.contains(pin.label), "{error}");
            std::fs::set_permissions(&missing, std::fs::Permissions::from_mode(0o755)).unwrap();
            let error = check(&missing).unwrap_err();
            assert!(
                error.starts_with("ENGINE_ERROR: "),
                "not the pinned build: {error}"
            );
            assert!(
                error.contains("COEVON_CBM") && error.contains(INSTALL),
                "a reader named by COEVON_CBM is not fixed by the installer alone: {error}"
            );
            assert!(!store.exists(), "a digest that did not match is not kept");
            assert!(check(Path::new("relative/codebase-memory-mcp"))
                .unwrap_err()
                .starts_with("ENGINE_UNAVAILABLE: "));
        }
    }
}
