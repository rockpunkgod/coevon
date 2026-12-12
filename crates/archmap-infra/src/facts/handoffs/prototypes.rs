//! Positive evidence for C function values that share a name with an enumerator.
use super::{registrations, text, HashSet, Node, Parser, Path};

fn record(root: Node<'_>, source: &[u8], names: &mut HashSet<String>) {
    let mut cursor = root.walk();
    for decl in root
        .named_children(&mut cursor)
        .filter(|n| n.kind() == "declaration")
    {
        let mut fields = decl.walk();
        for d in decl.children_by_field_name("declarator", &mut fields) {
            let Some(id) = registrations::declared_name(d) else {
                continue;
            };
            // Follow the declarator outward. A pointer to a function is an object.
            let outer = std::iter::successors(id.parent(), |n| n.parent())
                .find(|n| n.kind() != "parenthesized_declarator");
            if outer.is_some_and(|p| p.kind() == "function_declarator") {
                names.insert(text(id, source).to_owned());
            }
        }
    }
}

pub(super) fn visible(repo: &Path, file: &str) -> HashSet<String> {
    let mut names = HashSet::new();
    let file = repo.join(file);
    let Ok(source) = std::fs::read(&file) else {
        return names;
    };
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_c::LANGUAGE.into())
        .unwrap();
    let Some(tree) = parser.parse(registrations::without_conditions(&source).as_ref(), None) else {
        return names;
    };
    let root = tree.root_node();
    record(root, &source, &mut names);
    let mut cursor = root.walk();
    for include in root
        .named_children(&mut cursor)
        .filter(|n| n.kind() == "preproc_include")
    {
        let Some(path) = include.child_by_field_name("path") else {
            continue;
        };
        let raw = text(path, &source);
        let (quoted, name) = match path.kind() {
            "string_literal" => (
                true,
                raw.strip_prefix('"').and_then(|s| s.strip_suffix('"')),
            ),
            "system_lib_string" => (
                false,
                raw.strip_prefix('<').and_then(|s| s.strip_suffix('>')),
            ),
            _ => continue,
        };
        let Some(name) = name.filter(|n| !n.contains(['\\', ':']) && !Path::new(n).is_absolute())
        else {
            continue;
        };
        let local = file.with_file_name(name);
        let candidate = if quoted && local.is_file() {
            local
        } else {
            repo.join(name)
        };
        let Ok(path) = dunce::canonicalize(candidate) else {
            continue;
        };
        if !path.starts_with(repo) || !path.is_file() {
            continue;
        }
        // Only the named header is evidence. Its own includes may be shared by
        // multiple targets with different preprocessor settings.
        if let Ok(header) = std::fs::read(path) {
            if let Some(tree) =
                parser.parse(registrations::without_conditions(&header).as_ref(), None)
            {
                record(tree.root_node(), &header, &mut names);
            }
        }
    }
    names
}
