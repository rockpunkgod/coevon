//! Compatibility lexer for legacy text anchors. Never used as verified symbol or call-graph evidence.
use regex::Regex;
use serde::Deserialize;
use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
    path::Path,
    sync::LazyLock,
};

pub(crate) fn normalize_standalone_cr(text: Cow<'_, str>) -> Cow<'_, str> {
    // Rust's lines() handles CRLF, but the legacy reader also recognizes a
    // standalone CR. Keep the input allocation when lines() can handle it.
    if text
        .match_indices('\r')
        .any(|(index, _)| text.as_bytes().get(index + 1) != Some(&b'\n'))
    {
        return Cow::Owned(text.replace("\r\n", "\n").replace('\r', "\n"));
    }
    text
}

#[derive(Deserialize)]
struct Grammar {
    suffixes: BTreeSet<String>,
    patterns: Vec<String>,
    comments: Vec<String>,
}
struct Language {
    suffixes: BTreeSet<String>,
    patterns: Vec<Regex>,
    comments: Vec<String>,
}
pub struct Rules {
    langs: BTreeMap<String, Language>,
    keywords: BTreeSet<String>,
    mac: Regex,
    alias: Regex,
    noise: Regex,
    value: Regex,
    pub skip: BTreeSet<String>,
    pub vendor: BTreeSet<String>,
}
fn rules() -> Rules {
    let mut raw: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(include_str!("../../../assets/legacy-code-rules.json")).unwrap();
    let mut take =
        |key: &str| serde_json::from_value::<BTreeSet<String>>(raw.remove(key).unwrap()).unwrap();
    let keywords = take("keywords");
    let skip = take("skip");
    let vendor = take("vendor");
    let mut rx = |key: &str| Regex::new(raw.remove(key).unwrap().as_str().unwrap()).unwrap();
    let mac = rx("MACRO_DEF");
    let alias = rx("ASM_ALIAS");
    let noise = rx("C_NOISE");
    let value = rx("VALUE_DEF");
    let langs = raw
        .into_iter()
        .map(|(k, v)| {
            let g: Grammar = serde_json::from_value(v).unwrap();
            (
                k,
                Language {
                    suffixes: g.suffixes,
                    comments: g.comments,
                    patterns: g.patterns.iter().map(|p| Regex::new(p).unwrap()).collect(),
                },
            )
        })
        .collect();
    Rules {
        langs,
        keywords,
        mac,
        alias,
        noise,
        value,
        skip,
        vendor,
    }
}
pub static RULES: LazyLock<Rules> = LazyLock::new(rules);
pub fn language(file: &Path) -> Option<&'static str> {
    let suffix = format!(".{}", file.extension()?.to_str()?.to_lowercase());
    RULES
        .langs
        .iter()
        .find(|(_, v)| v.suffixes.contains(&suffix))
        .map(|(k, _)| k.as_str())
}
pub struct Definition {
    pub name: String,
    pub line: usize,
    pub end: usize,
    pub block: bool,
}
fn indent(s: &str) -> usize {
    s.chars().take_while(|c| c.is_whitespace()).fold(0, |n, c| {
        if c == '\t' {
            n + 4 - n % 4
        } else {
            n + 1
        }
    })
}
fn balance(s: &str) -> isize {
    s.matches('(').count() as isize - s.matches(')').count() as isize
}
pub fn definitions(text: &str, lang: &str) -> Vec<Definition> {
    definitions_for_scan(text, lang, false)
}

pub fn definitions_for_scan(text: &str, lang: &str, legacy: bool) -> Vec<Definition> {
    static TAG: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"\b(?:struct|union|enum)\s+(?:<[^>]*>\s*)?(?:\([^)]*\)\s*)?(?:alignas\([^)]*\)\s*)?$",
        )
        .unwrap()
    });
    static FUNCTION_AFTER_TAG: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^[\s*]+(?:const\s+)?[A-Za-z_]\w*\s*\(").unwrap());
    static LABEL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\w+\s*:\s*(?://.*)?$").unwrap());
    let grammar = &RULES.langs[lang];
    let c_like = lang == "c_like";
    let mut found = vec![];
    let mut comment = false;
    let lines: Vec<_> = text.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        let s = line.trim();
        if comment {
            if s.contains("*/") {
                comment = false
            }
            continue;
        }
        if (c_like || lang == "script") && s.starts_with("/*") && !s.contains("*/") {
            comment = true;
            continue;
        }
        let simple = if c_like {
            RULES.mac.captures(line)
        } else if lang == "asm" {
            RULES.alias.captures(line)
        } else {
            None
        };
        let mut name = simple.and_then(|c| c.get(1).map(|m| m.as_str().to_owned()));
        let mut block = false;
        if name.is_none() {
            if s.is_empty()
                || grammar.comments.iter().any(|p| s.starts_with(p)) && !s.starts_with("#[")
            {
                continue;
            }
            let mut candidate = line.to_string();
            if c_like || lang == "script" {
                for extra in lines.iter().skip(i + 1).take(8) {
                    if balance(&candidate) <= 0 || candidate.contains(';') {
                        break;
                    }
                    candidate.push(' ');
                    candidate.push_str(extra.trim());
                }
            }
            if c_like {
                candidate = if legacy {
                    RULES
                        .noise
                        .replace_all(&candidate, |c: &regex::Captures<'_>| {
                            c.name("kernel_annotation")
                                .map_or(" ", |v| v.as_str())
                                .to_owned()
                        })
                        .into_owned()
                } else {
                    RULES.noise.replace_all(&candidate, " ").into_owned()
                };
            }
            for (index, re) in grammar.patterns.iter().enumerate() {
                let Some(c) = re.captures(&candidate) else {
                    continue;
                };
                if c.len() == 4
                    && c.get(2).is_some_and(|v| {
                        v.as_str().split_whitespace().any(|s| {
                            RULES.keywords.contains(s)
                                && !(c_like && !legacy && matches!(s, "struct" | "union" | "enum"))
                        })
                    })
                {
                    continue;
                }
                if let Some(v) = c
                    .get(c.len() - 1)
                    .filter(|v| !RULES.keywords.contains(v.as_str()))
                {
                    if c_like
                        && !legacy
                        && index == 1
                        && FUNCTION_AFTER_TAG.is_match(&candidate[v.end()..])
                        && TAG.is_match(&candidate[..v.start()])
                    {
                        continue;
                    }
                    name = Some(v.as_str().to_owned());
                    block = true;
                    break;
                }
            }
            if name.is_none() && lang != "asm" {
                if let Some(c) = RULES.value.captures(line) {
                    let end = c.get(0).unwrap().end();
                    if !line[end..].starts_with('=') && !RULES.keywords.contains(&c[2]) {
                        name = Some(c[2].to_string())
                    }
                }
            }
        }
        let Some(name) = name else { continue };
        let mut last = i + 1;
        if block {
            last = lines.len();
            let mut start = i + 1;
            let mut depth = balance(line);
            while depth > 0 && start < lines.len() {
                depth += balance(lines[start]);
                start += 1;
            }
            let level = indent(line);
            for (k, body) in lines.iter().enumerate().skip(start) {
                let t = body.trim();
                if t.is_empty()
                    || ["//", "#", "/*", "* ", "*/", "--", "<!--", ";"]
                        .iter()
                        .any(|p| t.starts_with(p))
                {
                    continue;
                }
                if c_like
                    && ((LABEL.is_match(t) && !t.starts_with("default:"))
                        || (t.starts_with([':', ',']) && k < start + 6))
                {
                    continue;
                }
                if indent(body) <= level && !t.starts_with([')', ']', '{']) {
                    last = k + usize::from(t.starts_with('}'));
                    break;
                }
            }
        }
        found.push(Definition {
            name,
            line: i + 1,
            end: last,
            block,
        });
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c_tag_return_types_and_address_space_annotations() {
        let src = "struct job {\n};\nstatic struct job __rcu *reserve(void)\nunion cell read_cell(void)\nenum state __net_init starting(void)\n";
        let names = |legacy| {
            definitions_for_scan(src, "c_like", legacy)
                .into_iter()
                .map(|d| d.name)
                .collect::<Vec<_>>()
        };
        assert_eq!(names(false), ["job", "reserve", "read_cell", "starting"]);
        assert_eq!(names(true), ["job", "job", "cell", "state"]);
    }
}
