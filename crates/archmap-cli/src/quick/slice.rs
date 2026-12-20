use super::{clean, clip, map_code, Page, View};
use archmap_infra::{git, scope};
use std::io::Read;

const MAX_FILE: u64 = 4 * 1024 * 1024;

fn range(target: &str) -> Option<(String, usize, usize)> {
    let (file, span) = target.rsplit_once(':')?;
    let (start, end) = span.split_once('-').unwrap_or((span, span));
    let first = start.parse::<usize>().ok()?;
    let last = end.parse::<usize>().ok()?;
    (first > 0 && last >= first).then(|| (file.replace('\\', "/"), first, last))
}

impl View<'_> {
    fn readable(&self, file: &str) -> bool {
        if !scope::plain_relative(file)
            || !file.rsplit_once('.').is_some_and(|(_, ext)| {
                matches!(
                    ext.to_ascii_lowercase().as_str(),
                    "c" | "cc"
                        | "cpp"
                        | "cxx"
                        | "h"
                        | "hpp"
                        | "cs"
                        | "rs"
                        | "go"
                        | "java"
                        | "kt"
                        | "swift"
                        | "js"
                        | "jsx"
                        | "mjs"
                        | "cjs"
                        | "ts"
                        | "tsx"
                        | "mts"
                        | "cts"
                        | "py"
                        | "pyi"
                        | "php"
                        | "rb"
                        | "vue"
                        | "svelte"
                        | "html"
                        | "css"
                        | "scss"
                        | "sql"
                        | "lua"
                        | "xaml"
                        | "ftl"
                        | "sh"
                        | "ps1"
                )
            })
        {
            return false;
        }
        let prefix = map_code::root_of(self.ws);
        let Some(name) = self
            .ws
            .repo
            .join(file)
            .strip_prefix(&self.ws.source)
            .ok()
            .and_then(|s| s.to_str())
            .map(|s| s.replace('\\', "/"))
        else {
            return false;
        };
        if self.items().any(|i| i.files(&prefix).any(|f| f == file))
            || self
                .doc
                .extra
                .get("guideSources")
                .and_then(|g| g["files"].as_array())
                .into_iter()
                .flatten()
                .take(2000)
                .any(|e| e.as_str() == Some(&name))
        {
            return true;
        }
        // A draft may omit tracked source. Ask about the literal name only,
        // without expanding a pattern or enumerating the whole repository.
        self.ws.repo.join(".git").exists()
            && git::run(
                &self.ws.source,
                &[
                    "--literal-pathspecs",
                    "ls-files",
                    "-z",
                    "--cached",
                    "--",
                    &name,
                ],
            )
            .is_ok_and(|v| v.split(|&c| c == 0).any(|p| p == name.as_bytes()))
    }

    pub(super) fn slice(&self, target: &str, page: Page) -> Result<String, String> {
        let (file, first, last) = range(target).ok_or("用法 coevon slice src/file.ts:15-35")?;
        if !self.readable(&file) {
            return Err("只可读取源码目录内已入图或已跟踪的源码文件".into());
        }
        let handle = scope::open_plain(&self.ws.repo, &file)?;
        let mut text = String::new();
        handle
            .take(MAX_FILE + 1)
            .read_to_string(&mut text)
            .map_err(|_| "需要 UTF-8 源码")?;
        if text.len() > MAX_FILE as usize || text.contains('\0') {
            return Err("需要不超过 4 MiB 的文本源码".into());
        }

        // Offsets count the displayed source bytes, not lines. This makes
        // even a single minified line resumable without silently dropping code.
        let mut out = format!("# {}\n", clip(target, page.budget / 3));
        let mut pos = 0;
        let mut printed = false;
        let mut stop = false;
        for (idx, raw) in text.lines().enumerate().take(last).skip(first - 1) {
            let line = if raw.contains(|c: char| {
                c.is_control() && c != '\t'
                    || matches!(c, '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
            }) {
                clean(raw)
            } else {
                raw.to_owned()
            };
            let end = pos + line.len() + 1;
            if end <= page.offset {
                pos = end;
                continue;
            }
            let from = page.offset.saturating_sub(pos);
            let rest = line.get(from..).ok_or("--offset 需要位于字符边界")?;
            let label = format!("{}{} ", idx + 1, if from > 0 { "+" } else { "" });
            let room = page.budget.saturating_sub(out.len() + label.len() + 30);
            if printed && (room == 0 || rest.len() > room) {
                stop = true;
                break;
            }
            out.push_str(&label);
            let n = rest.floor_char_boundary(room.min(rest.len()));
            out.push_str(&rest[..n]);
            if n < rest.len() {
                pos += from + n;
                out.push_str("…\n");
                stop = true;
                break;
            }
            out.push('\n');
            printed = true;
            pos = end;
        }
        if stop {
            out.push_str(&format!("--offset {pos}"));
        } else if !printed {
            return Err("起始行或 --offset 超出源码范围".into());
        } else {
            out.pop();
        }
        debug_assert!(out.len() < page.budget);
        Ok(out)
    }
}
