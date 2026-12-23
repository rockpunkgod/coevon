//! Finds the installed clients on macOS and Linux. Only a native program in one of the person's own install folders
//! counts: never a script, and never a copy that a project brought along.
use super::Provider;
use std::{
    env,
    io::Read,
    path::{Path, PathBuf},
};

pub(super) fn find(provider: Provider) -> Option<PathBuf> {
    let home = env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute());
    let path = env::var_os("PATH").unwrap_or_default();
    find_in(
        provider,
        &folders(home.as_deref(), env::split_paths(&path)),
        home.as_deref(),
    )
}

/// An app opened from the Dock or a launcher does not get the PATH that the person's terminal has, so the usual
/// install folders are searched too.
fn folders(home: Option<&Path>, path: impl Iterator<Item = PathBuf>) -> Vec<PathBuf> {
    let mut dirs: Vec<_> = path
        .filter(|p| p.is_absolute() && !p.components().any(|c| c.as_os_str() == "node_modules"))
        .collect();
    if let Some(home) = home {
        dirs.extend([".local/bin", ".npm-global/bin", ".volta/bin"].map(|p| home.join(p)));
        let mut versions: Vec<_> = std::fs::read_dir(home.join(".nvm/versions/node"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| {
                (
                    entry.metadata().and_then(|m| m.modified()).ok(),
                    entry.path(),
                )
            })
            .collect();
        versions.sort();
        dirs.extend(versions.into_iter().rev().map(|(_, p)| p.join("bin")));
    }
    dirs.extend(["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"].map(PathBuf::from));
    dirs
}

fn find_in(provider: Provider, dirs: &[PathBuf], home: Option<&Path>) -> Option<PathBuf> {
    let name = match provider {
        Provider::Codex => "codex",
        Provider::Claude => "claude",
        Provider::Gemini => "agy",
    };
    let mut found = dirs.iter().find_map(|dir| {
        let file = dunce::canonicalize(dir.join(name)).ok()?;
        if native(&file) {
            return Some(file);
        }
        // npm links the command to a script that starts the native program beside it.
        (provider == Provider::Codex)
            .then(|| codex_from_npm(&file))
            .flatten()
    });
    if found.is_none() && provider == Provider::Codex && cfg!(target_os = "macos") {
        found = [Some(Path::new("/")), home]
            .into_iter()
            .flatten()
            .map(|p| p.join("Applications/Codex.app/Contents/Resources/codex"))
            .find(|p| native(p));
    }
    found
}

fn codex_from_npm(script: &Path) -> Option<PathBuf> {
    let package = script.parent()?.parent()?;
    if !package.ends_with("@openai/codex") {
        return None;
    }
    let (platform, triple) = codex_build()?;
    let vendor = Path::new("vendor").join(triple);
    [
        package.join("node_modules/@openai").join(platform),
        package.parent()?.join(platform),
        package.to_path_buf(),
    ]
    .iter()
    .map(|dir| dir.join(&vendor))
    .flat_map(|dir| [dir.join("bin/codex"), dir.join("codex/codex")])
    .find(|p| native(p))
}

fn codex_build() -> Option<(&'static str, &'static str)> {
    Some(match (env::consts::OS, env::consts::ARCH) {
        ("linux", "x86_64") => ("codex-linux-x64", "x86_64-unknown-linux-musl"),
        ("linux", "aarch64") => ("codex-linux-arm64", "aarch64-unknown-linux-musl"),
        ("macos", "x86_64") => ("codex-darwin-x64", "x86_64-apple-darwin"),
        ("macos", "aarch64") => ("codex-darwin-arm64", "aarch64-apple-darwin"),
        _ => return None,
    })
}

fn native(file: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let mut magic = [0; 4];
    std::fs::metadata(file).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        && std::fs::File::open(file)
            .and_then(|mut f| f.read_exact(&mut magic))
            .is_ok()
        && if cfg!(target_os = "macos") {
            matches!(
                magic,
                [0xcf, 0xfa, 0xed, 0xfe] | [0xca, 0xfe, 0xba, 0xbe | 0xbf]
            )
        } else {
            magic == *b"\x7fELF"
        }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, os::unix::fs::PermissionsExt};

    fn put(file: &Path, data: &[u8]) {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, data).unwrap();
        fs::set_permissions(file, fs::Permissions::from_mode(0o755)).unwrap();
    }
    fn program() -> &'static [u8] {
        if cfg!(target_os = "macos") {
            b"\xcf\xfa\xed\xfe rest"
        } else {
            b"\x7fELF rest"
        }
    }

    #[test]
    fn only_native_programs_from_the_persons_own_folders_are_used() {
        let temp = tempfile::tempdir().unwrap();
        let home = dunce::canonicalize(temp.path()).unwrap();
        let project = home.join("project/node_modules/.bin");
        put(&project.join("codex"), program());
        put(&home.join("project/bin/codex"), program());
        let path = [project, "project/bin".into(), "".into()];
        let dirs = folders(Some(&home), path.into_iter());
        assert!(dirs.iter().all(|d| d.is_absolute()));
        assert!(!dirs.iter().any(|d| d.starts_with(home.join("project"))));

        let bin = home.join(".local/bin");
        let one = [bin.clone()];
        for provider in [Provider::Codex, Provider::Claude, Provider::Gemini] {
            assert_eq!(find_in(provider, &one, None), None, "{provider:?}");
        }
        put(&bin.join("claude"), b"#!/bin/sh\n");
        assert_eq!(find_in(Provider::Claude, &one, None), None);
        put(&bin.join("claude"), program());
        assert_eq!(
            find_in(Provider::Claude, &one, None),
            Some(bin.join("claude"))
        );

        let nvm = home.join(".nvm/versions/node/v24.0.0/bin/codex");
        put(&nvm, program());
        assert!(folders(Some(&home), std::iter::empty()).contains(&nvm.parent().unwrap().into()));
    }

    #[test]
    fn the_npm_command_leads_to_the_native_codex() {
        let temp = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(temp.path()).unwrap();
        let package = root.join("lib/node_modules/@openai/codex");
        let script = package.join("bin/codex.js");
        put(&script, b"#!/usr/bin/env node\n");
        let bin = root.join("bin");
        fs::create_dir(&bin).unwrap();
        std::os::unix::fs::symlink(&script, bin.join("codex")).unwrap();
        let dirs = [bin];
        assert_eq!(find_in(Provider::Codex, &dirs, None), None);
        let (platform, triple) = codex_build().unwrap();
        for at in [
            package.parent().unwrap().join(platform),
            package.join("node_modules/@openai").join(platform),
        ] {
            let exe = at.join("vendor").join(triple).join("bin/codex");
            put(&exe, program());
            assert_eq!(find_in(Provider::Codex, &dirs, None), Some(exe));
        }
    }
}
