//! The repo group file and where its repositories are on this computer. The file can go into a team's repository: it
//! names each repository, gives it a short name and a colour the window uses everywhere, and says where to clone it from.
//! Where a repository is on this computer is kept apart, in the program's data folder, so a shared file carries no paths.
use crate::i18n::say;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

/// Where the program keeps its settings. Preview preferences are deliberately separate from the stable installation's
/// data; tests and other tools name another place with `ARCHMAP_DESKTOP_STATE`.
#[cfg(windows)]
pub fn settings_path() -> PathBuf {
    std::env::var_os("ARCHMAP_DESKTOP_STATE")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::var_os("LOCALAPPDATA")
                .or_else(|| std::env::var_os("XDG_STATE_HOME"))
                .map(PathBuf::from)
                .unwrap_or_else(std::env::temp_dir)
                .join("ArchMap-v31")
                .join("workspace.json")
        })
}

/// Where the program keeps its settings: the state folder (see `paths`), unless `ARCHMAP_DESKTOP_STATE` names another
/// place for tests and other tools. The error says why there is no such place (no home folder, or the folder can't be
/// made); commands that save settings use this and show it.
#[cfg(not(windows))]
pub fn try_settings_path() -> Result<PathBuf, String> {
    match std::env::var_os("ARCHMAP_DESKTOP_STATE") {
        Some(path) => Ok(PathBuf::from(path)),
        None => Ok(crate::paths::state_dir()?.join("workspace.json")),
    }
}

/// Where the program keeps its settings (see `try_settings_path`). Without a state folder the reason is said once on
/// stderr, and the path is one nothing can be written to: saving fails instead of landing in the shared /tmp, and
/// commands that only read settings go on without them.
#[cfg(not(windows))]
pub fn settings_path() -> PathBuf {
    try_settings_path().unwrap_or_else(|error| {
        static SAID: std::sync::Once = std::sync::Once::new();
        SAID.call_once(|| eprintln!("{error}"));
        PathBuf::from("/dev/null/coevon/workspace.json")
    })
}

/// The repo group file and where its repositories are on this computer, beside the settings.
pub fn group_files(settings: &Path) -> (PathBuf, PathBuf) {
    (
        settings.with_file_name("repo-group.json"),
        settings.with_file_name("repo-group-places.json"),
    )
}

/// The program's data folder: where the settings are.
pub fn data_dir(settings: &Path) -> Option<PathBuf> {
    let state = std::path::absolute(settings).ok()?;
    crate::activity::resolved(state.parent()?).ok()
}

/// Where Coevon keeps the map of a repository that has none of its own: in the maps folder, under the repository's
/// name and a hash of where it is, so two checkouts of the same name do not share one.
pub fn kept_map(repo: &Path, settings: &Path) -> Option<PathBuf> {
    kept_in(&kept_folder(settings)?, repo)
}

/// The folder `kept_map` puts its maps in. On macOS and Linux it is usually not in the settings folder.
pub fn kept_folder(settings: &Path) -> Option<PathBuf> {
    let separate = std::env::var_os("ARCHMAP_DESKTOP_STATE").is_some();
    kept_maps(settings, separate)
}

fn kept_in(maps: &Path, repo: &Path) -> Option<PathBuf> {
    let repo = crate::activity::resolved(repo).ok()?;
    let name = repo.file_name()?.to_str()?;
    let hash = format!("{:x}", Sha256::digest(repo.to_str()?.as_bytes()));
    Some(
        maps.join(format!("{name}-{}", &hash[..8]))
            .join("arch-map.json"),
    )
}

/// The folder kept maps go in: `maps` in the data folder. On macOS and Linux it is the maps folder people open in a
/// browser (see `paths`), unless `separate` (`ARCHMAP_DESKTOP_STATE` is set): tests and tools then keep everything
/// beside their own settings.
#[cfg_attr(windows, allow(unused_variables))]
fn kept_maps(settings: &Path, separate: bool) -> Option<PathBuf> {
    #[cfg(not(windows))]
    if !separate {
        return crate::activity::resolved(&crate::paths::maps_location().ok()?).ok();
    }
    Some(data_dir(settings)?.join("maps"))
}

/// The map a repository has: its own `docs/arch-map.json`, or the one Coevon keeps for it.
pub fn map_of(repo: &Path, settings: &Path) -> Option<PathBuf> {
    let own = repo.join("docs/arch-map.json");
    if own.is_file() {
        return Some(own);
    }
    kept_map(repo, settings).filter(|p| p.is_file())
}

/// Colours a repository gets in turn, as the window names them.
pub const COLORS: [&str; 8] = [
    "blue", "green", "orange", "purple", "teal", "pink", "brown", "gray",
];

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Group {
    pub name: String,
    pub repos: Vec<Repo>,
    /// Ask the remotes what is new once an hour, in the background. The person's own choice: left out of a shared file.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub check_hourly: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Repo {
    /// Unique in the group; the folder's name unless the person renamed it.
    pub name: String,
    /// Two to six characters, shown in front of step numbers on the system map.
    pub short: String,
    pub color: String,
    /// Where to clone it from, when known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// A very large repository: its map is shown, its code is not read (no changes, no going below the map, no
    /// connections inferred), so it costs little memory.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub map_only: bool,
}

impl Group {
    pub fn read(path: &Path) -> io::Result<Self> {
        match fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(io::Error::other),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }

    pub fn write(&self, path: &Path) -> io::Result<()> {
        write_json(path, self)
    }

    /// Adds a repository under a name not yet used, with a short name and colour of its own. Returns its name.
    pub fn add(&mut self, folder_name: &str, url: Option<String>) -> String {
        let base = if folder_name.trim().is_empty() {
            say("repo-group-file-repository", &[])
        } else {
            folder_name.trim().to_owned()
        };
        let mut name = base.to_owned();
        let mut k = 2;
        while self.repos.iter().any(|r| r.name == name) {
            name = format!("{base}-{k}");
            k += 1;
        }
        let short = self.short_for(&name);
        let color = COLORS[self.repos.len() % COLORS.len()].to_owned();
        self.repos.push(Repo {
            name: name.clone(),
            short,
            color,
            url,
            map_only: false,
        });
        name
    }

    /// Takes a repository out of the group; its folder stays where it is.
    pub fn remove(&mut self, name: &str) -> bool {
        let before = self.repos.len();
        self.repos.retain(|r| r.name != name);
        self.repos.len() != before
    }

    /// The first letters of the name, upper case, made unique in the group.
    fn short_for(&self, name: &str) -> String {
        let letters: String = name
            .chars()
            .filter(|c| c.is_alphanumeric())
            .take(4)
            .collect::<String>()
            .to_uppercase();
        let base = if letters.is_empty() {
            "R".to_owned()
        } else {
            letters
        };
        let mut short = base.clone();
        let mut k = 2;
        while self.repos.iter().any(|r| r.short == short) {
            short = format!("{base}{k}");
            k += 1;
        }
        short
    }
}

/// Where each repository of a group is on this computer, by name.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Places(pub BTreeMap<String, PathBuf>);

impl Places {
    pub fn read(path: &Path) -> io::Result<Self> {
        match fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(io::Error::other),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }

    pub fn write(&self, path: &Path) -> io::Result<()> {
        write_json(path, self)
    }
}

fn write_json(path: &Path, value: &impl Serialize) -> io::Result<()> {
    let dir = path
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(dir)?;
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    serde_json::to_writer_pretty(&mut file, value)?;
    file.persist(path).map_err(|e| e.error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repositories_get_unique_names_short_names_and_colours_and_the_file_has_no_paths() {
        let mut group = Group {
            name: "小车".into(),
            ..Group::default()
        };
        assert_eq!(
            group.add("firmware", Some("https://example.invalid/fw.git".into())),
            "firmware"
        );
        assert_eq!(group.add("firmware", None), "firmware-2");
        assert_eq!(group.add("上位机", None), "上位机");
        let shorts: Vec<&str> = group.repos.iter().map(|r| r.short.as_str()).collect();
        assert_eq!(shorts, ["FIRM", "FIRM2", "上位机"]);
        assert_ne!(group.repos[0].color, group.repos[1].color);
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("group.json");
        group.write(&path).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(!text.contains(":\\\\") && !text.contains("tmp"), "{text}");
        assert_eq!(Group::read(&path).unwrap(), group);
        assert!(group.remove("firmware-2"));
        assert!(!group.remove("firmware-2"));
        let mut places = Places::default();
        places.0.insert("firmware".into(), temp.path().join("fw"));
        places.write(&temp.path().join("places.json")).unwrap();
        assert_eq!(
            Places::read(&temp.path().join("places.json")).unwrap(),
            places
        );
    }

    #[test]
    fn a_kept_map_is_named_after_the_repository_and_where_it_is() {
        let temp = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(temp.path()).unwrap();
        let (one, two) = (root.join("a/robot"), root.join("b/robot"));
        std::fs::create_dir_all(&one).unwrap();
        std::fs::create_dir_all(&two).unwrap();
        let maps = root.join("maps");
        let kept = kept_in(&maps, &one).unwrap();
        assert_eq!(kept.parent().unwrap().parent().unwrap(), maps);
        let folder = kept
            .parent()
            .unwrap()
            .file_name()
            .unwrap()
            .to_str()
            .unwrap();
        let (name, hash) = folder.split_at(folder.len() - 8);
        assert_eq!(name, "robot-");
        assert!(hash.chars().all(|c| c.is_ascii_hexdigit()), "{folder}");
        assert_eq!(kept.file_name().unwrap(), "arch-map.json");
        assert_ne!(kept_in(&maps, &two).unwrap(), kept, "same name elsewhere");
        assert_eq!(kept_in(&maps, &one.join("../robot")).unwrap(), kept);
        let settings = root.join("state/workspace.json");
        assert_eq!(kept_maps(&settings, true).unwrap(), root.join("state/maps"));
    }

    /// On macOS and Linux the maps people open in a browser are kept in the maps folder (`paths`), not beside the
    /// settings, unless a separate state was named for tests and tools.
    #[cfg(not(windows))]
    #[test]
    fn on_unix_kept_maps_go_to_the_maps_folder() {
        let temp = tempfile::tempdir().unwrap();
        let settings = dunce::canonicalize(temp.path())
            .unwrap()
            .join("workspace.json");
        match crate::paths::maps_location() {
            Ok(maps) => assert_eq!(
                kept_maps(&settings, false).unwrap(),
                crate::activity::resolved(&maps).unwrap()
            ),
            Err(_) => assert_eq!(kept_maps(&settings, false), None),
        }
        assert_eq!(
            kept_maps(&settings, true).unwrap(),
            settings.parent().unwrap().join("maps")
        );
    }
}
