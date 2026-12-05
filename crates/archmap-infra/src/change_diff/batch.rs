//! Machine-readable change identities and streamed patches/blob contents.
use super::Change;
use crate::git;
use crate::i18n::say;
use std::{
    collections::{BTreeMap, HashMap},
    io::{BufRead, BufReader, Read, Write},
    path::Path,
    process::{ChildStdin, ChildStdout, Stdio},
};

type Output = BufReader<ChildStdout>;

// Read stderr concurrently so a warning-heavy Git invocation cannot block stdout.
fn stream<T>(
    repo: &Path,
    args: &[&str],
    read: impl FnOnce(&mut ChildStdin, &mut Output) -> Result<T, String>,
) -> Result<T, String> {
    let mut child = git::command()
        .arg("-C")
        .arg(repo)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("git: {e}"))?;
    let mut stderr = child.stderr.take().unwrap();
    std::thread::scope(|scope| {
        let errors = scope.spawn(move || {
            let mut bytes = Vec::new();
            stderr.read_to_end(&mut bytes).map(|_| bytes)
        });
        // Closing both pipes before wait also releases Git if the consumer fails early.
        let result = read(
            &mut child.stdin.take().unwrap(),
            &mut BufReader::new(child.stdout.take().unwrap()),
        );
        let status = child.wait().map_err(|e| e.to_string())?;
        let errors = errors
            .join()
            .map_err(|_| "Git stderr reader stopped")?
            .map_err(|e| e.to_string())?;
        if !status.success() && (!errors.is_empty() || result.is_ok()) {
            return Err(format!(
                "git {} ({status}): {}",
                args.join(" "),
                String::from_utf8_lossy(&errors).trim()
            ));
        }
        result
    })
}

// Git quotes control characters even with core.quotePath=false. Both patch prefixes
// are deliberately identical, since --no-renames emits a path against itself.
fn patch_header(file: &str) -> Vec<u8> {
    let mut name = String::from("p/");
    let quoted = file
        .bytes()
        .any(|b| b < 32 || matches!(b, 127 | b'\\' | b'"'));
    if quoted {
        name.insert(0, '"');
        for c in file.chars() {
            match c {
                '\x07' => name.push_str("\\a"),
                '\x08' => name.push_str("\\b"),
                '\t' => name.push_str("\\t"),
                '\n' => name.push_str("\\n"),
                '\x0b' => name.push_str("\\v"),
                '\x0c' => name.push_str("\\f"),
                '\r' => name.push_str("\\r"),
                '"' => name.push_str("\\\""),
                '\\' => name.push_str("\\\\"),
                c if c < ' ' || c == '\x7f' => name.push_str(&format!("\\{:03o}", c as u32)),
                c => name.push(c),
            }
        }
        name.push('"');
    } else {
        name.push_str(file);
    }
    format!("diff --git {name} {name}").into_bytes()
}

fn hunk_range(field: Option<&[u8]>, sign: u8) -> Result<Option<(u64, u64)>, String> {
    let field = field
        .and_then(|s| s.strip_prefix(&[sign]))
        .ok_or("Invalid Git hunk header")?;
    let field = std::str::from_utf8(field).map_err(|e| e.to_string())?;
    let (lo, count) = field.split_once(',').unwrap_or((field, "1"));
    let lo = lo.parse::<u64>().map_err(|e| e.to_string())?.max(1);
    let count = count.parse::<u64>().map_err(|e| e.to_string())?;
    Ok((count > 0).then(|| (lo, lo.saturating_add(count - 1))))
}

fn read_hunks(
    repo: &Path,
    rev: &str,
    changes: &mut BTreeMap<String, Change>,
) -> Result<(), String> {
    let names: HashMap<_, _> = changes
        .iter()
        .filter(|(_, c)| !c.deleted)
        .map(|(file, _)| (patch_header(file), file.clone()))
        .collect();
    if names.is_empty() {
        return Ok(());
    }
    // A historical path-limited diff sees a rename/copy destination as a whole-file
    // addition. The separate raw listing still supplies its source blob for comparison.
    stream(
        repo,
        &[
            "-c",
            "core.quotePath=false",
            "diff",
            "--no-ext-diff",
            "--no-textconv",
            "--no-renames",
            "--diff-filter=d",
            "--no-color",
            "--no-relative",
            "--submodule=short",
            "--src-prefix=p/",
            "--dst-prefix=p/",
            "--unified=0",
            rev,
            "--",
        ],
        |_, patch| {
            let mut current = None;
            let mut line = Vec::new();
            while let Some(&lead) = patch.fill_buf().map_err(|e| e.to_string())?.first() {
                // A minified or generated source line can be arbitrarily large.
                // Only file and hunk headers need to enter the application buffer.
                if !matches!(lead, b'd' | b'@') {
                    patch.skip_until(b'\n').map_err(|e| e.to_string())?;
                    continue;
                }
                line.clear();
                patch
                    .read_until(b'\n', &mut line)
                    .map_err(|e| e.to_string())?;
                let line = line.strip_suffix(b"\n").unwrap_or(&line);
                if line.starts_with(b"diff --git ") {
                    current = names.get(line).and_then(|f| changes.get_mut(f));
                } else if line.starts_with(b"@@ ") {
                    if let Some(change) = &mut current {
                        // Only range fields are ASCII. Git's optional heading is source text.
                        let mut fields = line.split(|b| *b == b' ').skip(1);
                        if let (Some(ranges), Some(old)) =
                            (&mut change.old_lines, hunk_range(fields.next(), b'-')?)
                        {
                            ranges.push(old);
                        }
                        if let (Some(ranges), Some(new)) =
                            (&mut change.lines, hunk_range(fields.next(), b'+')?)
                        {
                            ranges.push(new);
                        }
                    }
                }
            }
            Ok(())
        },
    )
}

pub(super) fn changes(
    repo: &Path,
    since: Option<&str>,
) -> Result<BTreeMap<String, Change>, String> {
    let rev = git::text(
        repo,
        &[
            "rev-parse",
            "--verify",
            "--end-of-options",
            &format!("{}^{{commit}}", since.unwrap_or("HEAD")),
        ],
    )?;
    let raw = git::run(
        repo,
        &[
            "diff",
            "--no-ext-diff",
            "--no-textconv",
            "--no-relative",
            "-M",
            "--raw",
            "--no-abbrev",
            "-z",
            &rev,
            "--",
        ],
    )?;
    let mut parts = raw.split(|b| *b == 0).filter(|p| !p.is_empty());
    let mut changes = BTreeMap::new();
    while let Some(header) = parts.next() {
        let header = std::str::from_utf8(header).map_err(|e| e.to_string())?;
        let fields: Vec<_> = header.split(' ').collect();
        let [old_mode, _, old_oid, _, status] = fields.as_slice() else {
            return Err(format!("Invalid git diff --raw header: {header}"));
        };
        let old = parts
            .next()
            .ok_or(say("change-diff-batch-git-path-incomplete", &[]))?;
        let file = if status.starts_with(['R', 'C']) {
            parts
                .next()
                .ok_or(say("change-diff-batch-new-path-rename-missing", &[]))?
        } else {
            old
        };
        let file = std::str::from_utf8(file).map_err(|e| e.to_string())?;
        let old = std::str::from_utf8(old).map_err(|e| e.to_string())?;
        let deleted = *status == "D";
        let renamed = status.starts_with('R');
        changes.insert(
            file.to_owned(),
            Change {
                // A gitlink names a commit in another repository, with no source blob here.
                old_oid: (!matches!(*old_mode, ":000000" | ":160000"))
                    .then(|| (*old_oid).to_owned()),
                renamed_from: renamed.then(|| old.to_owned()),
                old_lines: (!deleted && !renamed).then(Vec::new),
                lines: (!deleted).then(Vec::new),
                deleted,
            },
        );
    }
    read_hunks(repo, &rev, &mut changes)?;
    let untracked = git::run(repo, &["ls-files", "--others", "--exclude-standard", "-z"])?;
    for p in untracked.split(|b| *b == 0).filter(|p| !p.is_empty()) {
        let file = std::str::from_utf8(p).map_err(|e| e.to_string())?;
        changes.insert(
            file.into(),
            Change {
                old_oid: None,
                renamed_from: None,
                old_lines: Some(Vec::new()),
                lines: None,
                deleted: false,
            },
        );
    }
    Ok(changes)
}

pub(super) struct Blobs<'a> {
    input: &'a mut ChildStdin,
    output: &'a mut Output,
}
impl Blobs<'_> {
    pub(super) fn read(&mut self, oid: &str) -> Result<Vec<u8>, String> {
        writeln!(self.input, "{oid}").map_err(|e| e.to_string())?;
        let mut header = String::new();
        self.output
            .read_line(&mut header)
            .map_err(|e| e.to_string())?;
        let mut words = header.split_whitespace();
        if words.next() != Some(oid) || words.next() != Some("blob") {
            return Err(format!(
                "git cat-file: expected blob {oid}, got {}",
                header.trim_end()
            ));
        }
        let size: usize = words
            .next()
            .ok_or("Missing git blob size")?
            .parse::<usize>()
            .map_err(|e| e.to_string())?;
        let mut blob = vec![0; size];
        let mut delimiter = [0];
        self.output
            .read_exact(&mut blob)
            .and_then(|_| self.output.read_exact(&mut delimiter))
            .map_err(|e| e.to_string())?;
        if delimiter != *b"\n" {
            return Err("Invalid git blob delimiter".into());
        }
        Ok(blob)
    }
}
pub(super) fn with_blobs<T>(
    repo: &Path,
    read: impl FnOnce(&mut Blobs) -> Result<T, String>,
) -> Result<T, String> {
    stream(repo, &["cat-file", "--batch"], |input, output| {
        read(&mut Blobs { input, output })
    })
}
