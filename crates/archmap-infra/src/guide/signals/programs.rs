//! The interpreters and compilers that trial runs use. A program must be a file outside the repository with the usual name.
use std::{
    env,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tool {
    Python,
    Node,
    Clang,
    Rustc,
}

impl Tool {
    /// In the order they are looked for.
    fn names(self) -> &'static [&'static str] {
        match self {
            Self::Python => &["python3", "python"],
            Self::Node => &["node"],
            Self::Clang => &["clang", "clang++"],
            Self::Rustc => &["rustc"],
        }
    }
    /// `python3.12` and `clang-18` are the same tools under the names that macOS and Linux packages give them.
    pub(super) fn is(self, file: &Path) -> bool {
        let Some(name) = file.file_name().and_then(|n| n.to_str()) else {
            return false;
        };
        if cfg!(windows) {
            return self.names().iter().any(|n| {
                *n != "python3"
                    && name.eq_ignore_ascii_case(&format!("{n}{}", env::consts::EXE_SUFFIX))
            });
        }
        let plain = name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
        self.names().contains(&name)
            || match self {
                Self::Python => plain == "python",
                Self::Clang => matches!(plain, "clang-" | "clang++-") && plain != name,
                Self::Node | Self::Rustc => false,
            }
    }

    fn check(self, repo: &Path, path: &Path) -> Option<PathBuf> {
        if !path.is_absolute() || !path.is_file() || !self.is(path) {
            return None;
        }
        let file = dunce::canonicalize(path).ok()?;
        if file.starts_with(repo) || path.starts_with(repo) {
            return None;
        }
        // rustup starts the right compiler by the name it was called, so a link to another name stays as it is.
        Some(if self.is(&file) { file } else { path.into() })
    }

    /// The person's own choice, or the first one that is installed. A choice that does not fit is never replaced.
    pub(super) fn find(self, repo: &Path, chosen: Option<&Path>) -> Option<PathBuf> {
        if let Some(path) = chosen {
            return self.check(repo, path);
        }
        let set = match self {
            Self::Rustc => env::var_os("COEVON_RUSTC"),
            Self::Clang => env::var_os("COEVON_CLANG"),
            Self::Python | Self::Node => None,
        };
        if let Some(path) = set {
            return self.check(repo, Path::new(&path));
        }
        let var = |name: &str, below: &str| env::var_os(name).map(|v| PathBuf::from(v).join(below));
        let mut dirs: Vec<_> = env::split_paths(&env::var_os("PATH").unwrap_or_default()).collect();
        dirs.extend(match self {
            Self::Rustc => var("CARGO_HOME", "bin"),
            Self::Clang => var("ProgramFiles", "LLVM/bin"),
            Self::Python | Self::Node => None,
        });
        if self == Self::Rustc {
            let home = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
            dirs.extend(var(home, ".cargo/bin"));
        }
        if !cfg!(windows) {
            // An app opened from the Dock or a launcher does not get the terminal's PATH.
            dirs.extend(["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"].map(PathBuf::from));
        }
        dirs.iter().find_map(|dir| {
            self.names().iter().find_map(|n| {
                self.check(repo, &dir.join(format!("{n}{}", env::consts::EXE_SUFFIX)))
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_usual_names_count() {
        let is = |tool: Tool, name: &str| tool.is(Path::new(name));
        if cfg!(windows) {
            assert!(is(Tool::Python, "Python.EXE") && is(Tool::Clang, "clang++.exe"));
            assert!(!is(Tool::Python, "python") && !is(Tool::Node, "node.cmd"));
            return;
        }
        for name in ["python", "python3", "python3.12"] {
            assert!(is(Tool::Python, name), "{name}");
        }
        for name in ["clang", "clang++", "clang-18", "clang++-18"] {
            assert!(is(Tool::Clang, name), "{name}");
        }
        for (tool, name) in [
            (Tool::Python, "python3-config"),
            (Tool::Python, "ipython3"),
            (Tool::Clang, "clang-"),
            (Tool::Clang, "clang-format"),
            (Tool::Node, "node18"),
            (Tool::Rustc, "rustup"),
        ] {
            assert!(!is(tool, name), "{name}");
        }
    }

    #[test]
    fn a_program_inside_the_repository_is_refused() {
        let temp = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(temp.path()).unwrap();
        let file = root.join(format!("node{}", env::consts::EXE_SUFFIX));
        std::fs::write(&file, "").unwrap();
        assert_eq!(Tool::Node.find(&root, Some(&file)), None);
        assert_eq!(
            Tool::Node.find(&root.join("repo"), Some(&file)),
            Some(file.clone())
        );
        assert_eq!(Tool::Python.find(&root.join("repo"), Some(&file)), None);
        assert_eq!(Tool::Node.find(&root, Some(Path::new("node"))), None);
    }
}
