//! Where Coevon keeps its own files on macOS and Linux. Windows keeps its long-standing folders under LOCALAPPDATA, so
//! the functions that find and create these folders exist only there; the layout itself is a pure function of the
//! environment, tested on every platform.
//!
//! - state: settings, repo groups, locks, activity records and tasks. Linux `${XDG_STATE_HOME:-~/.local/state}/coevon`,
//!   macOS `~/Library/Application Support/Coevon`.
//! - cache: what can be made again: the code reader's private indexes, the files it cannot read, its checked digest.
//!   Linux `${XDG_CACHE_HOME:-~/.cache}/coevon`, macOS `~/Library/Caches/Coevon`.
//! - maps: the maps Coevon keeps for repositories without one of their own, opened in a browser. Linux `~/Coevon/maps`,
//!   visible on purpose: Ubuntu's default (snap) browsers cannot read hidden folders in the home folder. macOS
//!   `~/Library/Application Support/Coevon/maps`.
//!
//! `COEVON_HOME` (absolute) puts all three in one folder (`state`, `cache`, `maps`); `COEVON_MAPS` (absolute) moves the
//! maps alone. State and cache are created readable by their owner only.
use crate::i18n::say;
use std::{ffi::OsString, path::PathBuf};

/// The systems with different conventions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum System {
    MacOs,
    /// Linux and the other Unix systems: the XDG Base Directory conventions.
    Xdg,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Layout {
    pub state: PathBuf,
    pub cache: PathBuf,
    pub maps: PathBuf,
}

/// The three folders for an environment, where `var` reads a variable (an empty value counts as unset).
pub(crate) fn layout(
    var: &dyn Fn(&str) -> Option<OsString>,
    system: System,
) -> Result<Layout, String> {
    let set = |name: &str| var(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    // `has_root` is `is_absolute` on Unix, and lets the tests run on Windows too.
    let own = |name: &str| match set(name) {
        // Coevon's own variables must be absolute: a relative one would follow the current folder.
        Some(path) if !path.has_root() => Err(say("paths-not-absolute", &[("name", &name)])),
        found => Ok(found),
    };
    let maps = own("COEVON_MAPS")?;
    if let Some(home) = own("COEVON_HOME")? {
        return Ok(Layout {
            state: home.join("state"),
            cache: home.join("cache"),
            maps: maps.unwrap_or_else(|| home.join("maps")),
        });
    }
    let home = set("HOME")
        .filter(|home| home.has_root())
        .ok_or_else(|| say("paths-no-home", &[]))?;
    Ok(match system {
        System::MacOs => {
            let support = home.join("Library/Application Support/Coevon");
            Layout {
                maps: maps.unwrap_or_else(|| support.join("maps")),
                state: support,
                cache: home.join("Library/Caches/Coevon"),
            }
        }
        System::Xdg => {
            // The XDG Base Directory specification says a relative value is invalid and is to be ignored.
            let base = |name: &str, default: &str| {
                set(name)
                    .filter(|dir| dir.has_root())
                    .unwrap_or_else(|| home.join(default))
            };
            Layout {
                state: base("XDG_STATE_HOME", ".local/state").join("coevon"),
                cache: base("XDG_CACHE_HOME", ".cache").join("coevon"),
                maps: maps.unwrap_or_else(|| home.join("Coevon/maps")),
            }
        }
    })
}

#[cfg(not(windows))]
mod here {
    use super::*;
    use std::{fs, os::unix::fs::DirBuilderExt, path::Path};

    const SYSTEM: System = if cfg!(target_os = "macos") {
        System::MacOs
    } else {
        System::Xdg
    };

    /// The layout for this process. A missing HOME falls back to the account's home folder, as `std::env::home_dir`
    /// does.
    fn current() -> Result<Layout, String> {
        layout(
            &|name| {
                if name == "HOME" {
                    std::env::home_dir().map(OsString::from)
                } else {
                    std::env::var_os(name)
                }
            },
            SYSTEM,
        )
    }

    pub(super) fn created(dir: PathBuf, private: bool) -> Result<PathBuf, String> {
        let mut builder = fs::DirBuilder::new();
        builder.recursive(true);
        if private {
            builder.mode(0o700);
        }
        builder.create(&dir).map_err(|e| {
            say(
                "paths-cannot-create",
                &[("path", &dir.display()), ("error", &e)],
            )
        })?;
        Ok(dir)
    }

    /// Settings, records, locks and tasks; created (owner only) when missing.
    pub fn state_dir() -> Result<PathBuf, String> {
        created(current()?.state, true)
    }

    /// Indexes and other things that can be made again; created (owner only) when missing.
    pub fn cache_dir() -> Result<PathBuf, String> {
        created(current()?.cache, true)
    }

    /// The maps kept for repositories without their own, opened in a browser; created when missing.
    pub fn maps_dir() -> Result<PathBuf, String> {
        created(maps_location()?, false)
    }

    /// Where `maps_dir` is, without creating it: for looking a map up without leaving a folder behind.
    pub fn maps_location() -> Result<PathBuf, String> {
        Ok(current()?.maps)
    }

    /// A folder for the code reader's private copies and indexes inside the cache, owner only.
    pub(crate) fn private_under(dir: &Path) -> Result<PathBuf, String> {
        created(dir.to_path_buf(), true)
    }
}
#[cfg(not(windows))]
pub(crate) use here::private_under;
#[cfg(not(windows))]
pub use here::{cache_dir, maps_dir, maps_location, state_dir};

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn with(vars: &[(&str, &str)], system: System) -> Result<Layout, String> {
        let vars: HashMap<String, OsString> = vars
            .iter()
            .map(|(k, v)| (k.to_string(), OsString::from(v)))
            .collect();
        layout(&|name| vars.get(name).cloned(), system)
    }

    fn paths(state: &str, cache: &str, maps: &str) -> Layout {
        Layout {
            state: state.into(),
            cache: cache.into(),
            maps: maps.into(),
        }
    }

    #[test]
    fn linux_follows_xdg_and_keeps_maps_visible() {
        assert_eq!(
            with(&[("HOME", "/home/ana")], System::Xdg).unwrap(),
            paths(
                "/home/ana/.local/state/coevon",
                "/home/ana/.cache/coevon",
                "/home/ana/Coevon/maps"
            )
        );
        assert_eq!(
            with(
                &[
                    ("HOME", "/home/ana"),
                    ("XDG_STATE_HOME", "/data/state"),
                    ("XDG_CACHE_HOME", "/fast/cache"),
                ],
                System::Xdg
            )
            .unwrap(),
            paths(
                "/data/state/coevon",
                "/fast/cache/coevon",
                "/home/ana/Coevon/maps"
            )
        );
    }

    #[test]
    fn relative_or_empty_xdg_values_are_ignored() {
        let layout = with(
            &[
                ("HOME", "/home/ana"),
                ("XDG_STATE_HOME", "state"),
                ("XDG_CACHE_HOME", ""),
            ],
            System::Xdg,
        )
        .unwrap();
        assert_eq!(layout.state, PathBuf::from("/home/ana/.local/state/coevon"));
        assert_eq!(layout.cache, PathBuf::from("/home/ana/.cache/coevon"));
    }

    #[test]
    fn macos_uses_the_library_folders_and_ignores_xdg() {
        assert_eq!(
            with(
                &[("HOME", "/Users/ana"), ("XDG_STATE_HOME", "/elsewhere")],
                System::MacOs
            )
            .unwrap(),
            paths(
                "/Users/ana/Library/Application Support/Coevon",
                "/Users/ana/Library/Caches/Coevon",
                "/Users/ana/Library/Application Support/Coevon/maps"
            )
        );
    }

    #[test]
    fn coevon_home_holds_everything_and_coevon_maps_moves_the_maps() {
        for system in [System::Xdg, System::MacOs] {
            assert_eq!(
                with(
                    &[
                        ("HOME", "/home/ana"),
                        ("COEVON_HOME", "/srv/coevon"),
                        ("XDG_STATE_HOME", "/data/state")
                    ],
                    system
                )
                .unwrap(),
                paths("/srv/coevon/state", "/srv/coevon/cache", "/srv/coevon/maps")
            );
            assert_eq!(
                with(
                    &[
                        ("COEVON_HOME", "/srv/coevon"),
                        ("COEVON_MAPS", "/shared/maps")
                    ],
                    system
                )
                .unwrap()
                .maps,
                PathBuf::from("/shared/maps"),
                "no HOME needed with COEVON_HOME"
            );
            assert_eq!(
                with(
                    &[("HOME", "/home/ana"), ("COEVON_MAPS", "/shared/maps")],
                    system
                )
                .unwrap()
                .maps,
                PathBuf::from("/shared/maps")
            );
        }
    }

    #[test]
    fn relative_coevon_values_and_a_missing_home_are_errors() {
        for vars in [
            &[("HOME", "/home/ana"), ("COEVON_HOME", "coevon")][..],
            &[("HOME", "/home/ana"), ("COEVON_MAPS", "maps")][..],
            &[][..],
            &[("HOME", "")][..],
            &[("HOME", "relative/home")][..],
        ] {
            assert!(with(vars, System::Xdg).is_err(), "{vars:?}");
            assert!(with(vars, System::MacOs).is_err(), "{vars:?}");
        }
        assert!(
            with(&[("HOME", "/home/ana"), ("COEVON_HOME", "")], System::Xdg).is_ok(),
            "an empty value is unset"
        );
    }

    #[cfg(not(windows))]
    #[test]
    fn private_folders_are_created_for_their_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let temp = tempfile::tempdir().unwrap();
        let dir = here::created(temp.path().join("a/b"), true).unwrap();
        assert!(dir.is_dir());
        for dir in [temp.path().join("a"), dir] {
            let mode = std::fs::metadata(&dir).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o700, "{}", dir.display());
        }
        assert!(
            here::created(temp.path().join("a/b"), true).is_ok(),
            "again"
        );
        std::fs::write(temp.path().join("file"), "").unwrap();
        assert!(here::created(temp.path().join("file/c"), true).is_err());
    }
}
