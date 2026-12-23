pub mod activity;
pub mod guide;
pub mod host_types;
pub mod map;
pub mod signals;
pub mod state;
pub mod team;

use std::path::{Component, Path, PathBuf};

/// The path without `.` and `..`, made absolute, whether or not anything is there.
pub fn full(path: &str) -> PathBuf {
    let path = Path::new(path);
    let path = if path.is_absolute() {
        path.to_owned()
    } else {
        std::env::current_dir().unwrap_or_default().join(path)
    };
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

pub fn same_path(a: &str, b: &str) -> bool {
    if a.is_empty() || b.is_empty() {
        return false;
    }
    let (a, b) = (full(a), full(b));
    // The engine resolves links before it says where a project is; the person may have picked it through one.
    a == b || matches!((a.canonicalize(), b.canonicalize()), (Ok(x), Ok(y)) if x == y)
}

pub fn file_name(path: &str) -> String {
    let path = path.trim_end_matches('/');
    Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_owned())
}
