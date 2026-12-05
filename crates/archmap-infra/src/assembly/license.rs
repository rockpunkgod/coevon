//! Which license a repository is under: its license file compared with the common licenses' texts (the `spdx` crate's
//! detection, the same cargo-about uses), or else what its package manifest declares. Only the common licenses are
//! recognised; anything else says it was not recognised, for the person to read. Coevon only points out licenses that
//! ask derived work to be shared alike; it makes no legal judgement.
use spdx::detection::{Store, TextData};
use std::{path::Path, sync::LazyLock};

/// The licenses recognised: the common ones, so the comparison is quick and its answers are ones people know.
const COMMON: [&str; 18] = [
    "MIT",
    "Apache-2.0",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "ISC",
    "MPL-2.0",
    "GPL-2.0-only",
    "GPL-3.0-only",
    "LGPL-2.1-only",
    "LGPL-3.0-only",
    "AGPL-3.0-only",
    "Unlicense",
    "CC0-1.0",
    "Zlib",
    "BSL-1.0",
    "EPL-2.0",
    "0BSD",
    "MIT-0",
];

/// How close a license file must be to a known text to count as it.
const ENOUGH: f32 = 0.85;

static STORE: LazyLock<Store> = LazyLock::new(|| {
    let mut store = Store::new();
    for (name, text) in spdx::text::LICENSE_TEXTS {
        if COMMON.contains(name) {
            store.add_license((*name).to_owned(), TextData::new(text));
        }
    }
    store
});

/// A repository's license, as far as it can be told.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct License {
    /// The SPDX name, or None when it was not recognised.
    pub id: Option<String>,
    /// Where it was read: a license file, or a package manifest.
    pub from: String,
    /// It asks that derived work be shared under the same terms (the GPL family).
    pub share_alike: bool,
}

/// Whether a license (an SPDX name or expression) asks derived work to be shared alike.
pub fn share_alike(id: &str) -> bool {
    id.contains("GPL")
}

/// The license a text is, if it is close enough to a common one.
pub fn recognise(text: &str) -> Option<String> {
    let found = STORE.analyze(&TextData::new(text));
    (found.score >= ENOUGH).then(|| found.name.to_owned())
}

/// A repository's license: its license file first, then its package manifests. None when it has neither.
pub fn of_repo(repo: &Path) -> Option<License> {
    let files = std::fs::read_dir(repo).ok()?;
    let mut names: Vec<String> = files
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| {
            let upper = n.to_ascii_uppercase();
            upper.starts_with("LICENSE")
                || upper.starts_with("LICENCE")
                || upper.starts_with("COPYING")
        })
        .collect();
    names.sort();
    for name in &names {
        if let Ok(text) = std::fs::read_to_string(repo.join(name)) {
            let id = recognise(&text);
            let share = id.as_deref().is_some_and(share_alike);
            return Some(License {
                id,
                from: name.clone(),
                share_alike: share,
            });
        }
    }
    declared(repo)
}

/// What a package manifest says (Cargo.toml, package.json, pyproject.toml), as written.
fn declared(repo: &Path) -> Option<License> {
    let read = |name: &str| std::fs::read_to_string(repo.join(name)).ok();
    let found = read("package.json")
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| {
            v["license"]
                .as_str()
                .map(|s| ("package.json", s.to_owned()))
        })
        .or_else(|| {
            ["Cargo.toml", "pyproject.toml"]
                .into_iter()
                .find_map(|name| {
                    let text = read(name)?;
                    let table: toml::Value = toml::from_str(&text).ok()?;
                    let license = table
                        .get("package")
                        .or_else(|| table.get("project"))
                        .and_then(|p| p.get("license"))?;
                    let id = license.as_str().map(str::to_owned).or_else(|| {
                        license
                            .get("text")
                            .and_then(|t| t.as_str())
                            .map(str::to_owned)
                    })?;
                    Some((name, id))
                })
        })?;
    let (from, id) = found;
    Some(License {
        share_alike: share_alike(&id),
        id: Some(id),
        from: from.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(name: &str) -> &'static str {
        spdx::text::LICENSE_TEXTS
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, t)| *t)
            .unwrap()
    }

    #[test]
    fn common_license_files_are_recognised_and_share_alike_ones_are_marked() {
        let temp = tempfile::tempdir().unwrap();
        let mit = text("MIT")
            .replace("<year>", "2026")
            .replace("<copyright holders>", "Someone");
        std::fs::write(temp.path().join("LICENSE"), mit).unwrap();
        let found = of_repo(temp.path()).unwrap();
        assert_eq!(found.id.as_deref(), Some("MIT"));
        assert!(!found.share_alike);

        let gpl = tempfile::tempdir().unwrap();
        std::fs::write(gpl.path().join("COPYING"), text("GPL-3.0-only")).unwrap();
        let found = of_repo(gpl.path()).unwrap();
        assert!(
            found
                .id
                .as_deref()
                .is_some_and(|id| id.starts_with("GPL-3.0")),
            "{found:?}"
        );
        assert!(found.share_alike);

        let odd = tempfile::tempdir().unwrap();
        std::fs::write(
            odd.path().join("LICENSE.txt"),
            "Do whatever you like, but send me a postcard.",
        )
        .unwrap();
        assert_eq!(of_repo(odd.path()).unwrap().id, None);

        let declared_only = tempfile::tempdir().unwrap();
        std::fs::write(
            declared_only.path().join("package.json"),
            r#"{"license": "Apache-2.0"}"#,
        )
        .unwrap();
        let found = of_repo(declared_only.path()).unwrap();
        assert_eq!(
            (found.id.as_deref(), found.from.as_str()),
            (Some("Apache-2.0"), "package.json")
        );
        assert!(of_repo(tempfile::tempdir().unwrap().path()).is_none());
    }
}
