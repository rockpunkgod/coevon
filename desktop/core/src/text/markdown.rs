//! The Markdown agents write, as blocks. Nothing in it is ever loaded or run: images and local links are only named.

use crate::tr;

const MAX_LINES: usize = 4000;

#[derive(Clone, Debug, PartialEq)]
pub enum Style {
    Plain,
    Code,
    Bold,
    Italic,
    Gone,
    /// A web address the person may open.
    Link(String),
}
pub type Spans = Vec<(String, Style)>;

#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    Heading(usize, Spans),
    Text(Spans),
    Quote(Spans),
    Item {
        depth: usize,
        mark: String,
        text: Spans,
    },
    Code {
        language: String,
        text: String,
    },
    Table(Vec<Vec<Spans>>),
    Rule,
    /// Said by this window, not by the text.
    Note(String),
}

fn heading(line: &str) -> Option<(usize, &str)> {
    let rest = line.trim_start_matches('#');
    let level = line.len() - rest.len();
    ((1..=6).contains(&level) && rest.starts_with([' ', '\t']))
        .then(|| (level, rest.trim().trim_end_matches('#').trim_end()))
}
/// How far in, the mark, and the words of a list's item.
fn item(line: &str) -> Option<(usize, &str, &str)> {
    let body = line.trim_start();
    let indent = line[..line.len() - body.len()].replace('\t', "    ").len();
    let digits = body.bytes().take_while(u8::is_ascii_digit).count();
    let mark = match body.as_bytes().get(digits)? {
        b'-' | b'*' | b'+' if digits == 0 => 1,
        b'.' | b')' if (1..=9).contains(&digits) => digits + 1,
        _ => return None,
    };
    let rest = &body[mark..];
    rest.starts_with([' ', '\t'])
        .then(|| (indent, &body[..mark], rest.trim_start()))
}
fn rule(line: &str) -> bool {
    let marks: String = line.split_whitespace().collect();
    marks.len() >= 3
        && ["-", "*", "_"]
            .iter()
            .any(|m| marks.replace(m, "").is_empty())
}
fn table_rule(line: &str) -> bool {
    line.contains('-')
        && line.contains('|')
        && line.trim().trim_matches('|').split('|').all(|cell| {
            let dashes = cell.trim().trim_start_matches(':').trim_end_matches(':');
            !dashes.is_empty() && dashes.bytes().all(|b| b == b'-')
        })
}
fn fence(line: &str) -> Option<&str> {
    ["```", "~~~"].into_iter().find(|f| line.starts_with(f))
}
fn starts(line: &str) -> bool {
    let t = line.trim_start();
    fence(t).is_some() || t.starts_with('>') || heading(t).is_some() || item(line).is_some()
}
fn cells(line: &str) -> Vec<Spans> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .take(12)
        .map(|c| spans(c.trim()))
        .collect()
}

pub fn spans(source: &str) -> Spans {
    let mut out: Spans = Vec::new();
    let mut plain = String::new();
    let mut at = 0;
    while at < source.len() {
        let rest = &source[at..];
        match special(rest, source[..at].chars().next_back()) {
            Some((len, text, style)) => {
                if !plain.is_empty() {
                    out.push((std::mem::take(&mut plain), Style::Plain));
                }
                out.push((text, style));
                at += len;
            }
            None => {
                let c = rest.chars().next().unwrap_or_default();
                plain.push(c);
                at += c.len_utf8();
            }
        }
    }
    if !plain.is_empty() {
        out.push((plain, Style::Plain));
    }
    out
}

/// What stands between two marks on one line, and how long it is with them.
fn between<'a>(rest: &'a str, open: &str, close: &str) -> Option<(usize, &'a str)> {
    let body = rest.strip_prefix(open)?;
    let end = body.find(close)?;
    let inside = &body[..end];
    (!inside.is_empty() && !inside.contains('\n'))
        .then_some((open.len() + end + close.len(), inside))
}
fn special(rest: &str, before: Option<char>) -> Option<(usize, String, Style)> {
    match rest.as_bytes()[0] {
        b'`' => between(rest, "`", "`").map(|(n, t)| (n, t.into(), Style::Code)),
        b'~' => between(rest, "~~", "~~")
            .filter(|(_, t)| !t.contains('~'))
            .map(|(n, t)| (n, t.into(), Style::Gone)),
        b'*' => {
            if let Some((n, t)) = between(rest, "**", "**").filter(|(_, t)| !t.contains('*')) {
                return Some((n, t.into(), Style::Bold));
            }
            let word =
                |c: Option<char>| c.is_some_and(|c| c == '*' || c == '_' || c.is_alphanumeric());
            let (n, t) = between(rest, "*", "*")?;
            (!t.starts_with(char::is_whitespace)
                && !word(before)
                && !word(rest[n..].chars().next()))
            .then(|| (n, t.into(), Style::Italic))
        }
        b'!' | b'[' => {
            let image = rest.starts_with("![");
            let open = if image { "![" } else { "[" };
            let body = rest.strip_prefix(open)?;
            let end = body.find([']', '\n'])?;
            let (text, after) = (&body[..end], &body[end..]);
            let (n, target) = after.strip_prefix("](").and_then(|t| {
                let close = t.find([')', '\n'])?;
                t[close..]
                    .starts_with(')')
                    .then_some((close + 3, &t[..close]))
            })?;
            let len = open.len() + end + n;
            if image {
                let alt = if text.is_empty() {
                    tr!("markdown-no-description")
                } else {
                    text.into()
                };
                return Some((
                    len,
                    tr!("markdown-image-not-loaded", alt = alt),
                    Style::Plain,
                ));
            }
            // A title after the address is not part of it.
            let url = target.split_whitespace().next()?;
            if text.is_empty() {
                return None;
            }
            let web = ["https://", "http://"]
                .iter()
                .any(|s| url.to_ascii_lowercase().starts_with(s) && url.len() > s.len());
            Some(if web {
                (len, text.into(), Style::Link(url.into()))
            } else if text == url {
                (len, text.into(), Style::Plain)
            } else {
                (
                    len,
                    tr!("markdown-text", text = text, target = url),
                    Style::Plain,
                )
            })
        }
        _ => None,
    }
}

pub fn blocks(source: &str) -> Vec<Block> {
    let source = source.replace("\r\n", "\n").replace('\r', "\n");
    let mut lines: Vec<&str> = source.split('\n').collect();
    let cut = lines.len() > MAX_LINES;
    lines.truncate(MAX_LINES);
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim_start();
        if trimmed.is_empty() {
            i += 1;
        } else if let Some(mark) = fence(trimmed) {
            let end = (i + 1..lines.len())
                .find(|&k| lines[k].trim_start().starts_with(mark))
                .unwrap_or(lines.len());
            out.push(Block::Code {
                language: trimmed[3..].trim().into(),
                text: lines[i + 1..end].join("\n"),
            });
            i = end + 1;
        } else if let Some((level, text)) = heading(trimmed) {
            out.push(Block::Heading(level, spans(text)));
            i += 1;
        } else if rule(line) {
            out.push(Block::Rule);
            i += 1;
        } else if line.contains('|') && lines.get(i + 1).is_some_and(|l| table_rule(l)) {
            let end = (i + 2..lines.len())
                .find(|&k| !lines[k].contains('|'))
                .unwrap_or(lines.len());
            out.push(Block::Table(
                [line]
                    .iter()
                    .chain(&lines[i + 2..end])
                    .map(|l| cells(l))
                    .collect(),
            ));
            i = end;
        } else if trimmed.starts_with('>') {
            let end = (i..lines.len())
                .find(|&k| !lines[k].trim_start().starts_with('>'))
                .unwrap_or(lines.len());
            let quote: Vec<&str> = lines[i..end]
                .iter()
                .map(|l| l.trim_start()[1..].trim_start())
                .collect();
            out.push(Block::Quote(spans(&quote.join("\n"))));
            i = end;
        } else if let Some((indent, mark, text)) = item(line) {
            let more = |l: &str| {
                l.starts_with("  ")
                    && !l.trim().is_empty()
                    && item(l).is_none()
                    && fence(l.trim_start()).is_none()
            };
            let end = (i + 1..lines.len())
                .find(|&k| !more(lines[k]))
                .unwrap_or(lines.len());
            let body: Vec<&str> = std::iter::once(text)
                .chain(lines[i + 1..end].iter().map(|l| l.trim()))
                .collect();
            let mark = if mark.len() > 1 { mark } else { "•" };
            out.push(Block::Item {
                depth: (indent / 2).min(6),
                mark: mark.into(),
                text: spans(&body.join(" ")),
            });
            i = end;
        } else {
            let end = (i + 1..lines.len())
                .find(|&k| lines[k].trim().is_empty() || starts(lines[k]))
                .unwrap_or(lines.len());
            let body: Vec<&str> = lines[i..end].iter().map(|l| l.trim()).collect();
            out.push(Block::Text(spans(&body.join("\n"))));
            i = end;
        }
    }
    if cut {
        out.push(Block::Note(tr!(
            "markdown-long-so-only-first",
            maxLines = MAX_LINES
        )));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_are_told_apart() {
        let found = blocks(
            "# Title #\n\ntext *so*\nmore\n- a\n  goes on\n  2) b\n\n```py\n# x\n```\n> said\n\n| a | b |\n|---|:-:|\n| 1 | `2` |\n---\n",
        );
        let plain = |t: &str| vec![(t.to_owned(), Style::Plain)];
        assert_eq!(
            found,
            [
                Block::Heading(1, plain("Title")),
                Block::Text(vec![
                    ("text ".into(), Style::Plain),
                    ("so".into(), Style::Italic),
                    ("\nmore".into(), Style::Plain)
                ]),
                Block::Item {
                    depth: 0,
                    mark: "•".into(),
                    text: plain("a goes on")
                },
                Block::Item {
                    depth: 1,
                    mark: "2)".into(),
                    text: plain("b")
                },
                Block::Code {
                    language: "py".into(),
                    text: "# x".into()
                },
                Block::Quote(plain("said")),
                Block::Table(vec![
                    vec![plain("a"), plain("b")],
                    vec![plain("1"), vec![("2".into(), Style::Code)]]
                ]),
                Block::Rule,
            ]
        );
    }
    #[test]
    fn only_web_addresses_become_links() {
        crate::tr::set("en");
        assert_eq!(
            spans("[a](https://b.c \"t\")"),
            [("a".into(), Style::Link("https://b.c".into()))]
        );
        assert!(
            spans("[a](javascript:x) [b](file:///etc) ![p](https://x/y.png)")
                .iter()
                .all(|s| s.1 == Style::Plain)
        );
        assert_eq!(
            spans("2*3*4 and **b**"),
            [
                ("2*3*4 and ".into(), Style::Plain),
                ("b".into(), Style::Bold)
            ]
        );
    }
}
