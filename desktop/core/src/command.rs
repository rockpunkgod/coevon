//! The command of a required test as the person sees it: one program and its arguments, run without a shell.

use crate::tr;
use regex_lite::Regex;
use serde_json::Value;
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Command {
    pub program: String,
    pub args: Vec<String>,
    pub timeout: i64,
}

impl Command {
    pub fn new(program: &str, args: &[&str], timeout: i64) -> Self {
        Command {
            program: program.into(),
            args: args.iter().map(|a| (*a).to_owned()).collect(),
            timeout,
        }
    }
    /// As the service keeps it.
    pub fn read(json: &str) -> Option<Self> {
        let v: Value = serde_json::from_str(json).ok()?;
        Some(Command {
            program: v.get("program")?.as_str()?.into(),
            args: v
                .get("args")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .map(|a| a.as_str().unwrap_or("").to_owned())
                .collect(),
            timeout: v
                .get("timeout_seconds")
                .and_then(Value::as_i64)
                .unwrap_or(120),
        })
    }
    pub fn json(&self) -> Value {
        serde_json::json!({ "program": self.program, "args": self.args, "timeout_seconds": self.timeout })
    }
    /// What this project's tests are most likely run with.
    pub fn suggested(name: &str, repo: &str) -> Self {
        let root = Path::new(repo);
        if repo.is_empty() || !root.is_dir() {
            return Command::new("", &[], 120);
        }
        if root.join("Cargo.toml").is_file() {
            return Command::new("cargo", &["test", "-q"], 1800);
        }
        let key = name.replace('-', "_").to_lowercase();
        let scripts = scripts(&root.join("tests"));
        for file in &scripts {
            if !file
                .file_stem()
                .is_some_and(|s| s.to_string_lossy().to_lowercase().contains(&key))
            {
                continue;
            }
            let own = file
                .strip_prefix(root)
                .unwrap_or(file)
                .to_string_lossy()
                .replace('\\', "/");
            let runs = std::fs::read_to_string(file).is_ok_and(|t| t.contains("__main__"));
            return if runs {
                Command::new("python3", &["-B", &own], 120)
            } else {
                Command::new("python3", &["-m", "pytest", "-q", &own], 600)
            };
        }
        if root.join("pyproject.toml").is_file()
            || root.join("pytest.ini").is_file()
            || !scripts.is_empty()
        {
            return Command::new("python3", &["-m", "pytest", "-q"], 600);
        }
        Command::new("", &[], 120)
    }
    /// Whether it carries something that must not be written down.
    pub fn secret(&self) -> bool {
        static LOOKS: OnceLock<Regex> = OnceLock::new();
        let looks = LOOKS.get_or_init(|| {
            Regex::new(concat!(
                r#"(?i)(?:authorization|proxy[-_]authorization|set-cookie|cookie|(?:[\w.-]+[-_])?(?:api[-_]?key|access[-_]?token|refresh[-_]?token|auth[-_]?token|password|passwd|secret|client[-_]?secret)|token)(?:[\s"'\\]*[:=]|\s+(?:bearer|basic)\s+)"#,
                r#"|(?:^|[\s"'])--?(?:[\w.-]+[-_])?(?:api[-_]?key|access[-_]?token|refresh[-_]?token|token|password|passwd|secret)\b"#,
                r"|\b(?:bearer|basic)\s+[a-z0-9+/=_-]{12,}",
                r"|\b(?:sk-(?:ant-)?|gh[pousr]_|github_pat_|xox[baprs]-)[a-z0-9_-]{15,}",
                r"|\beyJ[a-z0-9_-]{8,}\.[a-z0-9_-]+\.[a-z0-9_-]+",
                r"|://[^/\s]+:[^/@\s]+@",
            )).expect("a fixed pattern")
        });
        let stored = self.json().to_string();
        looks.is_match(&stored) || stored.contains("PRIVATE KEY-----")
    }
    pub fn args_line(&self) -> String {
        self.args
            .iter()
            .map(|a| quote(a))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// Python files in the tests folder and one folder down.
fn scripts(tests: &Path) -> Vec<PathBuf> {
    let read = |dir: &Path| -> Vec<PathBuf> {
        let mut all: Vec<PathBuf> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .collect();
        all.sort();
        all
    };
    let own = read(tests);
    let below: Vec<PathBuf> = own
        .iter()
        .filter(|p| p.is_dir())
        .flat_map(|d| read(d))
        .collect();
    own.into_iter()
        .chain(below)
        .filter(|p| p.is_file() && p.extension().is_some_and(|e| e == "py"))
        .collect()
}

/// A program by the name the person knows it by.
pub fn program_name(program: &str) -> String {
    let p = Path::new(program);
    if p.is_absolute() {
        p.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    } else {
        program.into()
    }
}

#[cfg(unix)]
fn runs(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}
#[cfg(not(unix))]
fn runs(path: &Path) -> bool {
    path.is_file()
}

/// The full path of what the person typed: a program of the system, a path, or one inside the project.
pub fn find(name: &str, repo: &str) -> Result<String, String> {
    let missing = || tr!("tasks-can-t-find-program", name = name);
    let given = Path::new(name);
    let full = |p: PathBuf| p.to_string_lossy().into_owned();
    if given.is_absolute() {
        return if runs(given) {
            Ok(name.into())
        } else {
            Err(missing())
        };
    }
    if name.contains('/') {
        if repo.is_empty() {
            return Err(missing());
        }
        if given
            .components()
            .any(|c| matches!(c, Component::ParentDir))
        {
            return Err(tr!("tasks-program-must-be-inside"));
        }
        let own = crate::model::full(&Path::new(repo).join(given).to_string_lossy());
        return if runs(&own) {
            Ok(full(own))
        } else {
            Err(missing())
        };
    }
    std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .filter(|d| d.is_absolute())
        .map(|d| d.join(name))
        .find(|p| runs(p))
        .map(full)
        .ok_or_else(missing)
}

fn quote(arg: &str) -> String {
    if !arg.is_empty() && !arg.contains(|c: char| c.is_whitespace() || c == '"') {
        return arg.into();
    }
    let mut out = String::from("\"");
    let mut slashes = 0;
    for c in arg.chars() {
        if c == '\\' {
            slashes += 1;
            continue;
        }
        out.extend(std::iter::repeat_n(
            '\\',
            if c == '"' { slashes * 2 + 1 } else { slashes },
        ));
        slashes = 0;
        out.push(c);
    }
    out.extend(std::iter::repeat_n('\\', slashes * 2));
    out.push('"');
    out
}
/// The words of a line; nothing when a quote is left open. A backslash is itself unless a quote follows.
pub fn split(line: &str) -> Option<Vec<String>> {
    let c: Vec<char> = line.chars().collect();
    let (mut out, mut word, mut quoted, mut any) = (Vec::new(), String::new(), false, false);
    let mut i = 0;
    while i < c.len() {
        match c[i] {
            '\\' => {
                let from = i;
                while c.get(i) == Some(&'\\') {
                    i += 1;
                }
                let n = i - from;
                if c.get(i) == Some(&'"') {
                    word.extend(std::iter::repeat_n('\\', n / 2));
                    if n % 2 == 1 {
                        word.push('"');
                    } else {
                        quoted = !quoted;
                    }
                    i += 1;
                } else {
                    word.extend(std::iter::repeat_n('\\', n));
                }
                any = true;
                continue;
            }
            '"' => (quoted, any) = (!quoted, true),
            s if s.is_whitespace() && !quoted => {
                if any {
                    out.push(std::mem::take(&mut word));
                    any = false;
                }
            }
            s => {
                word.push(s);
                any = true;
            }
        }
        i += 1;
    }
    if any {
        out.push(word);
    }
    (!quoted).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_and_its_words_go_both_ways() {
        for args in [
            vec!["-m", "pytest"],
            vec!["a b", ""],
            vec![r#"say "hi""#, r"C:\x\ y\"],
            vec![r"end\\"],
        ] {
            let c = Command::new("p", &args, 1);
            assert_eq!(split(&c.args_line()).unwrap(), args, "{}", c.args_line());
        }
        assert_eq!(split("\"open"), None);
    }

    #[test]
    fn credentials_are_seen() {
        let secret = |args: &[&str]| Command::new("x", args, 1).secret();
        for s in [
            "--token",
            "API_KEY=abc",
            "Bearer abcdefghijklmnop",
            "ghp_abcdefghijklmnopqrst",
            "https://a:b@host/",
        ] {
            assert!(secret(&[s]), "{s}");
        }
        for s in [
            "-q",
            "tests/test_tokens.py",
            "--maxfail=1",
            "https://host/a",
        ] {
            assert!(!secret(&[s]), "{s}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn programs_are_found_where_they_may_be() {
        crate::tr::set("en");
        assert!(find("sh", "").is_ok_and(|p| p.ends_with("/sh")));
        assert!(find("/no/such", "").is_err());
        assert_eq!(
            find("../x", "/tmp"),
            Err(tr!("tasks-program-must-be-inside"))
        );
    }
}
