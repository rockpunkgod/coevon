//! `git diff` as rows a person reads: files and places as captions, without the lines meant for `git apply`.

use crate::tr;

pub const PAGE: usize = 300;

#[derive(Clone, Debug, PartialEq)]
pub enum Row {
    /// A file's path, what happened to it, and the name it had before.
    File {
        path: String,
        note: String,
        was: Option<String>,
    },
    /// Something said about what follows, and the function the place is in.
    Caption(String, String),
    Added(String),
    Removed(String),
    Plain(String),
}

/// The line in the new file where a part starts, and what stands after it.
fn part(line: &str) -> Option<(&str, &str)> {
    let rest = line.strip_prefix("@@ -")?;
    let (places, note) = rest.split_once(" @@")?;
    let new = places.split_once(" +")?.1;
    let start = new.split(',').next()?;
    start
        .bytes()
        .all(|b| b.is_ascii_digit())
        .then_some((start, note.trim()))
}

pub fn rows(diff: &str) -> Vec<Row> {
    let heads = [
        tr!("tv-every-change-since-dispatch", from_utf8_lossy = ""),
        tr!("tv-changes-when-phase-delivered", body = ""),
    ];
    let external = tr!("tv-candidate-changes-external-map");
    let mut rows: Vec<Row> = Vec::new();
    let mut header = false;
    let diff = diff.replace("\r\n", "\n");
    for line in diff.trim_end_matches('\n').split('\n') {
        if rows.is_empty() && heads.iter().any(|h| h.trim_end() == line) || line == external.trim()
        {
            rows.push(Row::Caption(line.into(), String::new()));
        } else if let Some(names) = line.strip_prefix("diff --git ") {
            if !rows.is_empty() {
                rows.push(Row::Plain(String::new()));
            }
            let path = names.rfind(" b/").map_or(names, |at| &names[at + 3..]);
            rows.push(Row::File {
                path: path.into(),
                note: String::new(),
                was: None,
            });
            header = true;
        } else if line.starts_with("@@") {
            header = false;
            rows.push(match part(line) {
                Some((start, note)) => {
                    Row::Caption(tr!("diff-from-line", value = start), note.into())
                }
                None => Row::Plain(line.into()),
            });
        } else if header {
            if line.starts_with("Binary files") {
                rows.push(Row::Caption(
                    tr!("diff-binary-file-content-not"),
                    String::new(),
                ));
            } else if let Some(Row::File { note, was, .. }) = rows.last_mut() {
                if line.starts_with("new file mode") {
                    *note += &tr!("diff-new-file");
                } else if line.starts_with("deleted file mode") {
                    *note += &tr!("diff-deleted");
                } else if let Some(old) = line.strip_prefix("rename from ") {
                    *was = Some(old.into());
                }
            }
        } else {
            rows.push(match line.as_bytes().first() {
                Some(b'+') => Row::Added(line.into()),
                Some(b'-') => Row::Removed(line.into()),
                _ => Row::Plain(line.into()),
            });
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_diff_reads_as_files_places_and_lines() {
        crate::tr::set("en");
        let diff = "diff --git a/old.py b/new.py\nsimilarity index 90%\nrename from old.py\nrename to new.py\n--- a/old.py\n+++ b/new.py\n\
            @@ -1,2 +7,3 @@ def total():\n same\n-gone\n+came\n--- not a header\n";
        let rows = rows(diff);
        assert_eq!(
            rows[0],
            Row::File {
                path: "new.py".into(),
                note: String::new(),
                was: Some("old.py".into())
            }
        );
        assert!(matches!(&rows[1], Row::Caption(at, f) if at.contains('7') && f == "def total():"));
        assert_eq!(
            rows[2..],
            [
                Row::Plain(" same".into()),
                Row::Removed("-gone".into()),
                Row::Added("+came".into()),
                Row::Removed("--- not a header".into())
            ]
        );
    }
}
