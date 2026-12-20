//! File history is directional. A large mechanical commit must not create a clique.
use crate::git;
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    io::Read,
    path::Path,
    process::Stdio,
};

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct History {
    pub available: bool,
    pub limited: bool,
    pub sampled: usize,
    pub skipped_bulk: usize,
    pub recent: BTreeMap<String, usize>,
    pub changed: BTreeSet<String>,
    pub warnings: Vec<Warning>,
    #[serde(skip)]
    ranges: crate::changes::Ranges,
    #[serde(skip)]
    baseline: Option<String>,
}
impl History {
    pub fn hot(&self, file: &str, b: &super::scan::Block) -> bool {
        if !self.recent.contains_key(file) && !self.changed.contains(file) {
            return false;
        }
        let Some(ranges) = self.ranges.get(file) else {
            return true;
        };
        let i = ranges.partition_point(|&(_, end)| end < b.start as u64);
        ranges
            .get(i)
            .is_some_and(|&(start, _)| start <= b.end as u64)
    }
}
#[derive(Serialize)]
pub(super) struct Warning {
    pub changed: String,
    pub missing: String,
    pub together: usize,
    pub total: usize,
}

fn mine(h: &mut History, data: &str, commits: Option<usize>, since: i64, source: &Path) {
    let mut counts = BTreeMap::new();
    let mut pairs = BTreeMap::new();
    // --format starts with NUL. -z also terminates the previous filename.
    for entry in data.trim_start_matches('\0').split("\0\0") {
        let Some((stamp, paths)) = entry.split_once('\0') else {
            continue;
        };
        let Some((stamp, parent)) = stamp.split_once(' ') else {
            h.limited = true;
            continue;
        };
        let Ok(time) = stamp.parse::<i64>() else {
            h.limited = true;
            continue;
        };
        if h.sampled == 500 {
            h.limited = true;
            break;
        }
        let hot = commits.map_or(time >= since, |n| h.sampled < n);
        h.sampled += 1;
        let files: BTreeSet<_> = paths
            .trim_start_matches('\n')
            .split('\0')
            .filter(|s| !s.is_empty())
            .collect();
        if hot {
            h.baseline = Some(parent.into());
            for file in &files {
                if h.recent.len() >= 10000 {
                    h.limited = true;
                    break;
                }
                *h.recent.entry((*file).to_owned()).or_default() += 1;
            }
        }
        if files.len() > 50 {
            h.skipped_bulk += 1;
            continue;
        }
        for &a in files.iter().filter(|&&a| h.changed.contains(a)) {
            *counts.entry(a).or_insert(0usize) += 1;
            for &b in &files {
                if !h.changed.contains(b) {
                    *pairs.entry((a, b)).or_insert(0usize) += 1;
                }
            }
        }
    }
    for ((a, b), together) in pairs {
        let total = counts[a];
        if together >= 3 && together * 5 >= total * 4 && source.join(b).is_file() {
            h.warnings.push(Warning {
                changed: a.into(),
                missing: b.into(),
                total,
                together,
            });
        }
    }
    h.warnings
        .sort_by_key(|w| std::cmp::Reverse((w.together * 100 / w.total, w.together)));
    h.limited |= h.warnings.len() > 128;
    h.warnings.truncate(128);
}

fn bounded(source: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let mut child = git::command()
        .arg("-C")
        .arg(source)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    let result = child
        .stdout
        .take()
        .unwrap()
        .take(16 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes);
    let overflow = bytes.len() > 16 * 1024 * 1024;
    if overflow || result.is_err() {
        let _ = child.kill();
    }
    let success = child.wait().map_err(|e| e.to_string())?.success();
    if !success || overflow || result.is_err() {
        return Err("Git evidence unavailable or too large".into());
    }
    Ok(bytes)
}

pub(super) fn read(source: &Path, commits: Option<usize>) -> Result<History, String> {
    let mut h = History::default();
    let status = bounded(
        source,
        &[
            "--no-optional-locks",
            "status",
            "--porcelain=v1",
            "--no-renames",
            "-z",
            "--untracked-files=all",
            "--",
            ".",
        ],
    )?;
    let prefix = git::text(source, &["rev-parse", "--show-prefix"])?;
    for row in status.split(|&b| b == 0).filter(|p| !p.is_empty()) {
        if let Some(name) = std::str::from_utf8(row)
            .ok()
            .and_then(|r| r.get(3..))
            .and_then(|p| p.strip_prefix(&prefix))
        {
            if h.changed.len() >= 10000 {
                h.limited = true;
                break;
            }
            h.changed.insert(name.into());
        } else {
            h.limited = true
        }
    }
    let Ok(bytes) = bounded(
        source,
        &[
            "log",
            "-501",
            "--no-merges",
            "--no-renames",
            "--relative",
            "--format=%x00%ct %P",
            "--name-only",
            "-z",
            "--",
            ".",
        ],
    ) else {
        h.limited = true;
        return Ok(h);
    };
    let data = std::str::from_utf8(&bytes).map_err(|e| e.to_string())?;
    h.available = true;
    mine(
        &mut h,
        data,
        commits,
        chrono::Utc::now().timestamp() - 7 * 86400,
        source,
    );
    // Compare directly to the current files so uncommitted line shifts are included.
    // A root commit has no parent. In that case the file-level evidence is sufficient.
    let base = h.baseline.as_deref().unwrap_or("HEAD");
    if !base.is_empty() && !(h.changed.is_empty() && h.recent.is_empty()) {
        match bounded(
            source,
            &[
                "-c",
                "core.quotePath=false",
                "--no-optional-locks",
                "diff",
                "-U0",
                "--no-color",
                "--no-ext-diff",
                "--no-textconv",
                "--relative",
                "--no-renames",
                "--src-prefix=a/",
                "--dst-prefix=b/",
                base,
                "--",
                ".",
            ],
        ) {
            Ok(diff) => h.ranges = crate::changes::diff_ranges(&String::from_utf8_lossy(&diff)),
            Err(_) => h.limited = true,
        }
    }
    Ok(h)
}
