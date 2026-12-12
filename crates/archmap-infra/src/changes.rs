//! What is being changed in a checkout, and where that falls on the map. Lines come from Git (what is not yet committed,
//! new files in full); the code index says which function each changed line is in; the map says which step owns that
//! function. A change inside a method counts for the method, not also for the class around it. Changes no step owns are
//! "outside the map". Shared by the window (through the host) and by agents (through MCP), so both see the same thing.
use crate::{
    facts::Function,
    map_code::{Graph, Owners},
};
use archmap_core::MapDocument;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    path::Path,
};

/// Changed lines by repository-relative file, as inclusive ranges.
pub type Ranges = HashMap<String, Vec<(u64, u64)>>;

/// The new-side line ranges `git diff -U0` reports, by file. A deletion marks the line it happened at.
pub fn diff_ranges(diff: &str) -> Ranges {
    let mut out: Ranges = HashMap::new();
    let mut file: Option<String> = None;
    let mut in_hunk = false;
    for line in diff.lines() {
        if line.starts_with("diff --git ") {
            file = None;
            in_hunk = false;
        } else if !in_hunk && line.starts_with("+++ ") {
            // Git appends a tab after a path containing spaces. Tabs inside
            // names are escaped in a quoted header, never literal separators.
            let path = line[4..].trim_end_matches('\t');
            let decoded;
            let path = if path.starts_with('"') {
                decoded = serde_json::from_str::<String>(path).unwrap_or_default();
                &decoded
            } else {
                path
            };
            file = path.strip_prefix("b/").map(str::to_owned);
        } else if let (Some(f), Some(hunk)) = (&file, line.strip_prefix("@@ ")) {
            in_hunk = true;
            let Some(new) = hunk.split(' ').find_map(|part| part.strip_prefix('+')) else {
                continue;
            };
            let (start, count) = new.split_once(',').unwrap_or((new, "1"));
            let (Ok(start), Ok(count)) = (start.parse::<u64>(), count.parse::<u64>()) else {
                continue;
            };
            let start = start.max(1);
            out.entry(f.clone())
                .or_default()
                .push((start, start + count.saturating_sub(1)));
        }
    }
    out
}

fn read_diff(dir: &Path, revisions: &[&str]) -> Ranges {
    let mut args = vec![
        "-c",
        "core.quotePath=false",
        "--no-optional-locks",
        "diff",
        "-U0",
        "--no-color",
        "--no-ext-diff",
        "--no-textconv",
        "--src-prefix=a/",
        "--dst-prefix=b/",
    ];
    args.extend_from_slice(revisions);
    args.push("--");
    // Non-UTF-8 source lines must not discard the other files' hunks.
    crate::git::run(dir, &args)
        .map(|d| diff_ranges(&String::from_utf8_lossy(&d)))
        .unwrap_or_default()
}

/// Lines changed in a checkout since a commit.
pub fn diff(dir: &Path, base: &str) -> Ranges {
    read_diff(dir, &[base])
}

/// Lines a range of commits changed (what a pull brought in), as they are in the later commit.
pub fn between(dir: &Path, from: &str, to: &str) -> Ranges {
    read_diff(dir, &[from, to])
}

/// Everything not yet committed in a checkout: changed lines, and new files in full.
pub fn uncommitted(repo: &Path) -> Ranges {
    let mut out = diff(repo, "HEAD");
    if let Ok(new) = crate::git::run(
        repo,
        &[
            "--no-optional-locks",
            "ls-files",
            "--others",
            "--exclude-standard",
            "-z",
        ],
    ) {
        for path in new.split(|b| *b == 0).filter(|p| !p.is_empty()) {
            if let Ok(file) = std::str::from_utf8(path) {
                out.entry(file.to_owned()).or_default().push((1, u64::MAX));
            }
        }
    }
    out
}

/// A function a change falls in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Touched {
    pub name: String,
    pub file: String,
    pub line: u64,
    pub end_line: u64,
}

/// Changes by the steps that own them, and the files with changes no step owns.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ByStep {
    pub steps: BTreeMap<String, Vec<Touched>>,
    pub outside: Vec<String>,
}

/// Where the changes fall on the map. `root` is the map's code root relative to the repository ("" for the repository).
pub fn by_step(
    doc: &MapDocument,
    root: &str,
    index: &dyn Graph,
    changed: &Ranges,
) -> Result<ByStep, String> {
    let owners = Owners::of_map(doc, root, index)?;
    let mut steps: BTreeMap<String, Vec<Touched>> = BTreeMap::new();
    let mut outside = BTreeSet::new();
    let mut files: Vec<&String> = changed.keys().collect();
    files.sort();
    for file in files {
        let ranges = &changed[file];
        let functions = index.functions_in(file)?;
        let hit = |a: u64, b: u64, f: &Function| f.line <= b && a <= f.end_line.max(f.line);
        // The innermost functions each change falls in.
        let mut touched: Vec<&Function> = Vec::new();
        let mut loose = false;
        for &(a, b) in ranges {
            let around: Vec<_> = functions.iter().filter(|f| hit(a, b, f)).collect();
            if around.is_empty() {
                loose = true;
            }
            for f in &around {
                let inner = around.iter().any(|g| {
                    !std::ptr::eq(*g, *f)
                        && f.line <= g.line
                        && g.end_line <= f.end_line
                        && (g.line, g.end_line) != (f.line, f.end_line)
                });
                if !inner && !touched.iter().any(|t| std::ptr::eq(*t, *f)) {
                    touched.push(f);
                }
            }
        }
        let file_owners = owners.of_file(file);
        for f in touched {
            let by = owners.of(f);
            if by.is_empty() {
                outside.insert(file.clone());
            }
            for step in by {
                steps.entry(step).or_default().push(Touched {
                    name: f.name.clone(),
                    file: f.file.clone(),
                    line: f.line,
                    end_line: f.end_line,
                });
            }
        }
        // Changes outside any function (top-level code, a new file the index has not read) belong to steps that own the
        // file whole, or are outside the map.
        if loose {
            if file_owners.is_empty() {
                outside.insert(file.clone());
            }
            for step in file_owners {
                let list = steps.entry(step.clone()).or_default();
                if !list.iter().any(|t| t.file == *file && t.name.is_empty()) {
                    list.push(Touched {
                        name: String::new(),
                        file: file.clone(),
                        line: 0,
                        end_line: 0,
                    });
                }
            }
        }
    }
    Ok(ByStep {
        steps,
        outside: outside.into_iter().collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::facts::End;

    #[test]
    fn paths_and_source_lines_in_a_hunk_cannot_replace_the_current_file() {
        let patch = "+++ b/space name.py\t\n@@ -1 +1 @@\n+++ b/other.py\n@@ -5 +5 @@\n\
                     diff --git a/x b/x\n+++ \"b/quoted\\tfile.c\"\n@@ -9 +9 @@\n";
        let ranges = diff_ranges(patch);
        assert_eq!(ranges["space name.py"], [(1, 1), (5, 5)]);
        assert_eq!(ranges["quoted\tfile.c"], [(9, 9)]);
        assert_eq!(ranges.len(), 2);
    }

    #[test]
    fn a_diff_gives_the_new_lines_of_each_file() {
        let diff = "diff --git a/src/orders.py b/src/orders.py
--- a/src/orders.py
+++ b/src/orders.py
@@ -5,2 +5,3 @@ def create
+x
@@ -30,0 +31 @@
+y
diff --git a/src/gone.py b/src/gone.py
--- a/src/gone.py
+++ /dev/null
@@ -1,3 +0,0 @@
";
        let ranges = diff_ranges(diff);
        assert_eq!(ranges["src/orders.py"], [(5, 7), (31, 31)]);
        assert!(!ranges.contains_key("src/gone.py"));
    }

    struct Fake(Vec<Function>);
    impl Graph for Fake {
        fn find(&self, file: &str, name: &str) -> Result<Vec<Function>, String> {
            Ok(self
                .0
                .iter()
                .filter(|f| f.file == file && f.name == name)
                .cloned()
                .collect())
        }
        fn functions_in(&self, file: &str) -> Result<Vec<Function>, String> {
            Ok(self.0.iter().filter(|f| f.file == file).cloned().collect())
        }
        fn calls_of(&self, _: &str) -> Result<(Vec<End>, Vec<End>), String> {
            Ok((Vec::new(), Vec::new()))
        }
        fn callers_count(&self, _: &str) -> Result<usize, String> {
            Ok(0)
        }
    }

    fn f(name: &str, file: &str, line: u64, end: u64) -> Function {
        Function {
            key: format!("{file}:{name}"),
            name: name.into(),
            file: file.into(),
            kind: "function".into(),
            line,
            end_line: end,
            linked: true,
        }
    }

    #[test]
    fn changes_fall_on_the_steps_that_own_them_and_the_rest_is_outside() {
        let fake = Fake(vec![
            f("create", "src/orders.py", 1, 5),
            f("total", "src/orders.py", 7, 10),
            f("Order", "src/orders.py", 12, 30),
            f("Order.pay", "src/orders.py", 14, 20),
            f("save", "src/store.py", 1, 4),
        ]);
        let doc: MapDocument = serde_json::from_value(serde_json::json!({
            "project": "shop",
            "stages": [{"id": "A", "nodes": [
                {"id": "A1", "title": "创建", "code": ["src/orders.py:create"]},
                {"id": "A2", "title": "付款", "code": ["src/orders.py:Order.pay"]},
            ]}, {"id": "B", "nodes": [
                {"id": "B1", "title": "入口", "code": ["src/app.py"]},
            ]}],
        }))
        .unwrap();
        let mut changed = Ranges::new();
        changed.insert("src/orders.py".into(), vec![(3, 3), (15, 15)]);
        changed.insert("src/store.py".into(), vec![(2, 2)]);
        changed.insert("src/app.py".into(), vec![(1, 1)]);
        let found = by_step(&doc, "", &fake, &changed).unwrap();
        let names = |id: &str| {
            found.steps[id]
                .iter()
                .map(|t| t.name.as_str())
                .collect::<Vec<_>>()
        };
        assert_eq!(names("A1"), ["create"]);
        // Inside the method, not also the class around it.
        assert_eq!(names("A2"), ["Order.pay"]);
        // A file a step names whole: a change outside any function still belongs to it.
        assert_eq!(names("B1"), [""]);
        assert_eq!(found.outside, ["src/store.py"]);
        assert!(!found.steps.contains_key("B2"));
    }

    #[test]
    fn files_named_in_any_language_are_found() {
        let temp = tempfile::tempdir().unwrap();
        let repo = temp.path();
        let git = |args: &[&str]| {
            assert!(std::process::Command::new("git")
                .arg("-C")
                .arg(repo)
                .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
                .args(args)
                .output()
                .unwrap()
                .status
                .success());
        };
        std::fs::create_dir_all(repo.join("src")).unwrap();
        std::fs::write(repo.join("src/订单.py"), "def a():\n    return 1\n").unwrap();
        git(&["init", "-q"]);
        git(&["add", "-A"]);
        git(&["commit", "-qm", "base"]);
        std::fs::write(repo.join("src/订单.py"), "def a():\n    return 2\n").unwrap();
        std::fs::write(repo.join("src/新的 文件.py"), "x = 1\n").unwrap();
        let found = uncommitted(repo);
        assert_eq!(found["src/订单.py"], [(2, 2)]);
        assert_eq!(found["src/新的 文件.py"], [(1, u64::MAX)]);
    }
}
