//! Interpret only literal compilerOptions.paths in the nearest tsconfig/jsconfig.
//! Targets are looked up in the already parsed files, never opened as paths.
use super::{literal, named, read};
use std::{collections::HashMap, path::Path};
use tree_sitter::{Node, Parser};

#[derive(Default)]
pub(super) struct Aliases {
    configs: HashMap<String, Option<Paths>>,
    bytes: usize,
}

#[derive(Default)]
struct Paths {
    config: String,
    mappings: Vec<(String, Option<String>)>,
}

fn pairs<'a>(object: Node<'a>, src: &str) -> Option<Vec<(String, Node<'a>)>> {
    if object.kind() != "object" {
        return None;
    }
    let mut cursor = object.walk();
    let mut result = vec![];
    for item in object
        .named_children(&mut cursor)
        .filter(|c| c.kind() != "comment")
    {
        let key = literal(item.child_by_field_name("key")?, src)?;
        result.push((key, item.child_by_field_name("value")?));
    }
    Some(result)
}

fn parse(config: String, json: &str) -> Option<Paths> {
    // The JS grammar handles the comments and trailing commas accepted by TypeScript.
    let src = format!("({json}\n)");
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_javascript::LANGUAGE.into())
        .ok()?;
    let tree = parser.parse(&src, None)?;
    let root = tree.root_node();
    if root.has_error() {
        return None;
    }
    let top = named(
        named(root, "expression_statement")?,
        "parenthesized_expression",
    )?;
    let doc: HashMap<_, _> = pairs(named(top, "object")?, &src)?.into_iter().collect();
    if doc.contains_key("extends") {
        return None;
    }
    let options: HashMap<_, _> = pairs(*doc.get("compilerOptions")?, &src)?
        .into_iter()
        .collect();
    let base = match options.get("baseUrl") {
        Some(n) => literal(*n, &src)?,
        None => ".".into(),
    };
    if base.starts_with('/') || base.contains(':') {
        return None;
    }
    let mut mappings = vec![];
    for (key, node) in pairs(*options.get("paths")?, &src)? {
        if node.kind() != "array" {
            return None;
        }
        let mut cursor = node.walk();
        let mut entries = node
            .named_children(&mut cursor)
            .filter(|c| c.kind() != "comment");
        let target = entries
            .next()
            .and_then(|n| literal(n, &src))
            .filter(|s| {
                entries.next().is_none()
                    && !s.starts_with('/')
                    && !s.contains(':')
                    && s.matches('*').count() <= 1
            })
            .map(|s| format!("{base}/{s}"));
        mappings.push((key, target));
    }
    // Exact aliases take precedence, followed by the longest literal prefix.
    mappings.sort_by_key(|(key, _)| std::cmp::Reverse(key.find('*').unwrap_or(usize::MAX)));
    Some(Paths { config, mappings })
}

impl Aliases {
    fn load(&mut self, source: &Path, dir: &str) -> Option<&Paths> {
        let bytes = &mut self.bytes;
        self.configs
            .entry(dir.to_string())
            .or_insert_with(|| {
                for name in ["tsconfig.json", "jsconfig.json"] {
                    let file = format!("{dir}{name}");
                    if matches!(source.join(&file).try_exists(), Ok(false)) {
                        continue;
                    }
                    // A nearer but unreadable or unsupported config shadows its parent.
                    let Some(text) =
                        read(source, &file, (4 * 1024 * 1024 - *bytes).min(128 * 1024))
                    else {
                        return Some(Paths::default());
                    };
                    *bytes += text.len();
                    return Some(parse(file, &text).unwrap_or_default());
                }
                None
            })
            .as_ref()
    }

    pub(super) fn mapped(
        &mut self,
        source: &Path,
        file: &str,
        import: &str,
    ) -> Option<(String, String)> {
        let mut dir = file;
        loop {
            dir = dir.rfind('/').map_or("", |i| &dir[..=i]);
            if let Some(config) = self.load(source, dir) {
                for (pattern, target) in &config.mappings {
                    let value = match pattern.split_once('*') {
                        None if pattern == import => "",
                        Some((prefix, suffix))
                            if import.starts_with(prefix)
                                && import[prefix.len()..].ends_with(suffix) =>
                        {
                            &import[prefix.len()..import.len() - suffix.len()]
                        }
                        _ => continue,
                    };
                    return Some((config.config.clone(), target.as_ref()?.replace('*', value)));
                }
                return None;
            }
            if dir.is_empty() {
                return None;
            }
            dir = &dir[..dir.len() - 1];
        }
    }
}
