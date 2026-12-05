//! Compatibility definitions shared by function discovery and projected code anchors.
use super::Span;
use crate::source_code::{self, Definition};
use std::{path::Path, sync::LazyLock};

pub(super) struct Blocks<'a> {
    pub language: Option<&'static str>,
    pub lines: Vec<&'a str>,
    pub definitions: Vec<Definition>,
}

impl<'a> Blocks<'a> {
    pub fn new(file: &str, contents: &'a str) -> Self {
        let language = source_code::language(Path::new(file));
        let (lines, definitions) = match language {
            Some(lang) => (
                contents.lines().collect(),
                source_code::definitions(contents, lang)
                    .into_iter()
                    .filter(|d| d.block)
                    .collect(),
            ),
            None => (Vec::new(), Vec::new()),
        };
        Self {
            language,
            lines,
            definitions,
        }
    }

    pub fn symbols(&self) -> Option<Vec<Span>> {
        self.language?;
        static DECL: LazyLock<regex::Regex> = LazyLock::new(|| {
            regex::Regex::new(
                r"\b(?:class|namespace|enum|interface|struct|record|trait|mod|impl|type)\s+(\w+)\b",
            )
            .unwrap()
        });
        let mut active: Vec<&Definition> = Vec::new();
        let mut symbols = Vec::new();
        // The lexer emits at most one definition per line, in source order.
        for d in &self.definitions {
            active.retain(|outer| outer.end >= d.line);
            if !DECL
                .captures_iter(self.lines[d.line - 1])
                .any(|m| m[1] == d.name)
            {
                let name = active
                    .iter()
                    .map(|outer| outer.name.as_str())
                    .chain(std::iter::once(d.name.as_str()))
                    .collect::<Vec<_>>()
                    .join(".");
                symbols.push(Span {
                    name,
                    signature_hash: None,
                    lo: d.line as u64,
                    hi: d.end as u64,
                });
            }
            active.push(d);
        }
        Some(symbols)
    }
}
