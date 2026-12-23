//! The windows for Linux and macOS do all that the one for Windows does. What each window asks of the engine and what each one
//! says are read from their sources; whatever Windows has and another lacks is named here with its reason, or fails.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}
fn read(dir: &Path, kinds: &[&str], into: &mut String) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            if !["bin", "obj", "target"].contains(&name.as_str()) {
                read(&path, kinds, into);
            }
        } else if kinds.iter().any(|k| name.ends_with(k)) {
            into.push_str(&std::fs::read_to_string(&path).unwrap());
        }
    }
}
fn source(dirs: &[&str], kinds: &[&str]) -> String {
    let mut all = String::new();
    for d in dirs {
        read(&root().join(d), kinds, &mut all);
    }
    all
}
/// The words between quotes. A quote inside another string only adds words nobody looks for.
fn quoted(source: &str) -> BTreeSet<&str> {
    let mut all: BTreeSet<&str> = source.split('"').collect();
    all.extend(
        source
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
            .filter(|w| w.contains('-')),
    );
    all
}
fn windows() -> String {
    source(&["win"], &[".cs", ".xaml"])
}
fn others() -> [(&'static str, String); 2] {
    let linux = source(&["desktop/core/src", "desktop/gnome/src"], &[".rs"]);
    let mac = source(&["desktop/mac/Sources"], &[".swift"]);
    [("Linux", linux), ("macOS", mac)]
}

#[test]
fn each_window_asks_the_engine_for_the_same_things() {
    let win = windows();
    let asks: BTreeSet<&str> =
        regex_lite::Regex::new(r#"(?:Ask|Request|Send|Call)(?:Async)?(?:<[^>]*>)?\("([a-zA-Z]+)""#)
            .unwrap()
            .captures_iter(&win)
            .map(|c| c.get(1).unwrap().as_str())
            .collect();
    assert!(asks.len() > 80, "only {} requests found", asks.len());
    for (name, source) in others() {
        let own = quoted(&source);
        let missing: Vec<_> = asks.iter().filter(|a| !own.contains(*a)).collect();
        assert!(
            missing.is_empty(),
            "the {name} window never asks: {missing:?}"
        );
    }
}

/// Words that only the Windows sources name, and why that is no missing feature.
const ELSEWHERE: &str = include_str!("words-elsewhere.txt");

#[test]
fn each_window_says_the_same_things() {
    let english = std::fs::read_to_string(root().join("assets/i18n/en.ftl")).unwrap();
    let win = windows();
    let said = quoted(&win);
    let keys: BTreeSet<&str> = english
        .lines()
        .filter_map(|l| l.split_once(" ="))
        .map(|(k, _)| k)
        .filter(|k| said.contains(k))
        .collect();
    assert!(keys.len() > 1500, "only {} words found", keys.len());
    let known: BTreeSet<&str> = ELSEWHERE
        .lines()
        .filter(|l| !l.starts_with('#'))
        .flat_map(str::split_whitespace)
        .collect();
    let mut unused = known.clone();
    for (name, source) in others() {
        let own = quoted(&source);
        let missing: Vec<_> = keys.iter().filter(|k| !own.contains(*k)).collect();
        for k in &missing {
            unused.remove(**k);
        }
        let new: Vec<_> = missing.iter().filter(|k| !known.contains(**k)).collect();
        assert!(new.is_empty(), "the {name} window never says: {new:?}");
    }
    assert!(
        unused.is_empty(),
        "words-elsewhere.txt names what is said everywhere: {unused:?}"
    );
}
