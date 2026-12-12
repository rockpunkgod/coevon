use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
};

pub type R<T> = Result<T, Box<dyn std::error::Error>>;
pub fn hash(path: &Path) -> R<String> {
    let mut h = Sha256::new();
    io::copy(&mut fs::File::open(path)?, &mut h)?;
    Ok(format!("{:x}", h.finalize()))
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub format: u32,
    pub release: String,
    pub files: BTreeMap<String, String>,
}

pub fn valid_digest(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|c| c.is_ascii_digit() || matches!(c, b'a'..=b'f'))
}

pub fn relative(name: &str) -> bool {
    !name.is_empty()
        && name.split('/').all(|s| {
            let stem = s.split('.').next().unwrap_or_default().to_ascii_uppercase();
            !s.is_empty()
                && s != "."
                && s != ".."
                && !s.ends_with([' ', '.'])
                && !s.contains(['\\', ':', '*', '?', '"', '<', '>', '|'])
                && !s.chars().any(char::is_control)
                && !matches!(
                    stem.as_str(),
                    "CON" | "PRN" | "AUX" | "NUL" | "CLOCK$" | "CONIN$" | "CONOUT$"
                )
                && !stem
                    .strip_prefix("COM")
                    .or_else(|| stem.strip_prefix("LPT"))
                    .is_some_and(|n| n.len() == 1 && n.as_bytes()[0].is_ascii_digit())
        })
}

pub fn load(folder: &Path) -> R<(String, Manifest)> {
    let file = folder.join("manifest.json");
    let mut bytes = vec![];
    fs::File::open(file)?
        .take(8 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > 8 * 1024 * 1024 {
        return Err("Release manifest exceeds 8 MiB".into());
    }
    let m: Manifest = serde_json::from_slice(&bytes)?;
    if m.format != 1
        || m.release.is_empty()
        || m.release.len() > 120
        || m.release.chars().any(char::is_control)
        || m.files.is_empty()
    {
        return Err("Unsupported release manifest".into());
    }
    let mut names = BTreeSet::new();
    for (name, digest) in &m.files {
        if !relative(name) || !valid_digest(digest) || !names.insert(name.to_lowercase()) {
            return Err(format!("Invalid release entry {name:?}").into());
        }
    }
    let programs: &[&str] = if m
        .files
        .keys()
        .any(|key| key.starts_with("coevon-") || key == "coevon.exe")
    {
        &[
            "coevon.exe",
            "coevon-desktop.exe",
            "coevon-desktop.dll",
            "coevon-host.exe",
        ]
    } else {
        &["archmap.exe", "archmap-desktop.exe"]
    };
    for required in programs
        .iter()
        .copied()
        .chain(["third-party/dependencies.json"])
    {
        if !m.files.contains_key(required) {
            return Err(format!("Missing required release asset {required}").into());
        }
    }
    Ok((format!("{:x}", Sha256::digest(&bytes)), m))
}

pub fn checked_file(folder: &Path, relative: &str) -> R<PathBuf> {
    if !self::relative(relative) {
        return Err("Invalid package path".into());
    }
    let mut current = folder.to_owned();
    for part in Path::new(relative).components() {
        current.push(part);
        let info = fs::symlink_metadata(&current)?;
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if info.file_attributes() & 0x400 != 0 {
                return Err(format!("Unexpected reparse point: {relative}").into());
            }
        }
        if info.file_type().is_symlink() {
            return Err(format!("Unexpected package link: {relative}").into());
        }
    }
    if !current.is_file() {
        return Err(format!("Expected regular package file: {relative}").into());
    }
    Ok(current)
}

pub fn verify(folder: &Path, copy: Option<&Path>, manifest: &Manifest) -> R<()> {
    for (key, digest) in &manifest.files {
        let p = checked_file(folder, key)?;
        let actual = if let Some(to) = copy {
            let target = to.join(key);
            fs::create_dir_all(target.parent().unwrap())?;
            fs::copy(&p, &target)?;
            hash(&target)?
        } else {
            hash(&p)?
        };
        if &actual != digest {
            return Err(format!("Checksum mismatch: {key}").into());
        }
    }
    Ok(())
}
