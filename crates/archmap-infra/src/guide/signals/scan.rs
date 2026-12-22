use super::*;
use regex::Regex;
use std::sync::LazyLock;
use tree_sitter::{Node, Parser};

#[derive(Default)]
pub(super) struct File {
    pub blocks: Vec<Block>,
    pub incomplete: bool,
    /// Constants whose text holds the query, by name. The code that uses one is where the message comes from.
    pub carriers: BTreeSet<String>,
}
#[derive(Default)]
pub(super) struct Block {
    pub name: String,
    pub scope: String,
    pub start: usize,
    pub end: usize,
    pub events: BTreeSet<Event>,
    // A qualified self/this call must stay within the declaring type.
    pub calls: BTreeSet<(String, usize, bool)>,
    pub hits: BTreeSet<usize>,
    /// Messages that would read like the query once their placeholders are filled in: how much of the text is fixed,
    /// and the line. Only used when nothing holds the query as it is written.
    pub near: BTreeSet<(usize, usize)>,
    pub test: bool,
    resources: BTreeMap<String, Resource>,
}

#[derive(Default)]
struct Resource {
    acquired: usize,
    released: usize,
    at: usize,
    binding: Option<String>,
    early_exit: Option<usize>,
}

pub(in crate::guide) fn language(ext: &str) -> Option<tree_sitter::Language> {
    Some(
        match ext {
            "py" => tree_sitter_python::LANGUAGE,
            "cs" => tree_sitter_c_sharp::LANGUAGE,
            "rs" => tree_sitter_rust::LANGUAGE,
            "c" | "h" => tree_sitter_c::LANGUAGE,
            "cpp" | "hpp" | "cc" | "cxx" | "hh" | "hxx" => tree_sitter_cpp::LANGUAGE,
            "ts" | "mts" | "cts" => tree_sitter_typescript::LANGUAGE_TYPESCRIPT,
            "tsx" => tree_sitter_typescript::LANGUAGE_TSX,
            "js" | "jsx" | "mjs" | "cjs" => tree_sitter_javascript::LANGUAGE,
            _ => return None,
        }
        .into(),
    )
}

pub(in crate::guide) fn name<'a>(n: Node, src: &'a str) -> Option<&'a str> {
    let id = match n.kind() {
        "function_definition"
        | "function_item"
        | "function_declaration"
        | "method_definition"
        | "method_declaration"
        | "local_function_statement"
        | "constructor_declaration"
        | "generator_function_declaration" => {
            let mut item = n;
            while let Some(decl) = item.child_by_field_name("declarator") {
                item = decl
            }
            item.child_by_field_name("name").unwrap_or(item)
        }
        "variable_declarator"
            if matches!(
                n.child_by_field_name("value")?.kind(),
                "arrow_function" | "function_expression"
            ) =>
        {
            n.child_by_field_name("name")?
        }
        _ => return None,
    };
    let text = src.get(id.byte_range())?;
    (text.len() <= 128 && identifier(text)).then_some(text)
}
fn identifier(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | '$'))
}
fn scope(n: Node, src: &str) -> String {
    std::iter::successors(n.parent(), |n| n.parent())
        .take(24)
        .find_map(|p| {
            let field = match p.kind() {
                "class_definition" | "class_declaration" | "struct_declaration"
                | "record_declaration" | "struct_specifier" | "class_specifier" | "trait_item" => {
                    "name"
                }
                "impl_item" => "type",
                _ => return None,
            };
            let text = src.get(p.child_by_field_name(field)?.byte_range())?;
            (text.len() <= 128 && identifier(text)).then(|| text.to_owned())
        })
        .unwrap_or_default()
}
fn literal<'a>(n: Node, src: &'a str) -> Option<&'a str> {
    let raw = src.get(n.byte_range())?;
    let ch = raw.chars().next()?;
    if !matches!(ch, '\'' | '"' | '\x60') {
        return None;
    }
    raw.strip_prefix(ch)?.strip_suffix(ch)
}

static SQL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?i)\b(insert\s+into|delete\s+from|update|from|join)\s+["\x60\[]?([a-z_][\w.]{0,95})"#,
    )
    .unwrap()
});
static STATEMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?is)\b(select\s+.+?\s+from|insert\s+into|delete\s+from|update\s+\S+\s+set)\b")
        .unwrap()
});
static FIELD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"^(\w+)(?:\.|->|\[['"])(\w+)(?:['"]\])?$"#).unwrap());
static PARAM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\b(\w+)\s*:\s*(?:&(?:mut\s+)?)?([A-Z]\w*)\b|\b(struct\s+\w+|[A-Z]\w*)\s+[*&]?\s*(\w+)\b",
    )
    .unwrap()
});

// `{name}`, `{}`, `${name}`, `#{name}`, `%s` and `%-5.2f`: what a message leaves open.
static PLACEHOLDER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"[$#]?\{[^{}]*\}|%\(\w+\)[a-z]|%[-+ #0]*\d*(?:\.\d+)?(?:l{0,2}|h|z)[a-zA-Z]")
        .unwrap()
});

/// How many characters of a message's fixed text are in `query`, all of them and in order; `None` when it does not
/// read like the message. A short message, or a single word, says too little to be recognised by.
fn reads_like(raw: &str, query: &str) -> Option<usize> {
    if raw.len() > 1024 {
        return None;
    }
    let quote = raw.find(['"', '\'', '`'])?;
    let text = raw[quote..]
        .trim_matches(['"', '\'', '`', '#'])
        .to_lowercase();
    let mut rest = query;
    let mut fixed = 0;
    let mut words = 0;
    for part in PLACEHOLDER.split(&text) {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let at = rest.find(part)?;
        rest = &rest[at + part.len()..];
        fixed += part.chars().filter(|c| c.is_alphanumeric()).count();
        words += part
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| w.chars().count() > 1)
            .count();
    }
    // Two CJK characters say about as much as a word.
    let dense = text
        .chars()
        .any(|c| matches!(c, '\u{3040}'..='\u{9fff}' | '\u{ac00}'..='\u{d7af}'));
    let enough = if dense {
        fixed >= 4
    } else {
        fixed >= 9 && words >= 2
    };
    enough.then_some(fixed)
}

/// The constant a text is the value of: `const X: &str = "…"`, `X = "…"` at the top of a file or class, `#define X "…"`.
fn carrier<'a>(n: Node, src: &'a str) -> Option<&'a str> {
    for p in std::iter::successors(n.parent(), |p| p.parent()).take(8) {
        let field = match p.kind() {
            "const_item" | "static_item" | "variable_declarator" => "name",
            "assignment" => "left",
            "init_declarator" => "declarator",
            // Text handed to a call is used where it stands, and a table of texts is used for any of them.
            "call"
            | "call_expression"
            | "invocation_expression"
            | "macro_invocation"
            | "arrow_function"
            | "function_expression"
            | "block"
            | "statement_block" => return None,
            _ => continue,
        };
        let declared = p
            .child_by_field_name(field)
            .or_else(|| (p.kind() == "variable_declarator").then(|| p.named_child(0))?)?;
        let name = src
            .get(declared.byte_range())?
            .trim_start_matches('*')
            .split('[')
            .next()?
            .trim();
        return (name.len() >= 3 && name.len() <= 128 && identifier(name)).then_some(name);
    }
    None
}

/// The lines of a file that use one of `names`, apart from where they are declared or imported.
pub(super) fn uses(src: &str, ext: &str, names: &BTreeSet<String>) -> Option<Vec<usize>> {
    if !names.iter().any(|name| src.contains(name.as_str())) {
        return None;
    }
    let mut parser = Parser::new();
    parser.set_language(&language(ext)?).ok()?;
    let tree = parser.parse(src, None)?;
    let mut lines = Vec::new();
    let mut todo = vec![tree.root_node()];
    let mut visited = 0;
    while let Some(n) = todo.pop() {
        visited += 1;
        if visited > 150000 || lines.len() >= 64 {
            break;
        }
        if n.kind().ends_with("identifier") && names.contains(&src[n.byte_range()]) {
            lines.push(n.start_position().row + 1);
        }
        todo.extend(n.named_children(&mut n.walk()));
    }
    Some(lines)
}

impl Block {
    pub fn add(&mut self, kind: &'static str, key: &str, line: usize) {
        if key.len() <= 128 && !key.is_empty() && !key.chars().any(char::is_control) {
            self.events.insert(Event {
                kind,
                key: key.into(),
                line,
            });
        }
    }
    fn call(&mut self, n: Node, src: &str, line: usize) -> Option<()> {
        let f = n
            .child_by_field_name("function")
            .or_else(|| n.child_by_field_name("macro"))?;
        let full = src.get(f.byte_range())?;
        if full.len() > 160 {
            return None;
        }
        let short = full.rsplit(['.', ':', '>']).next()?;
        if identifier(full) {
            self.calls.insert((full.into(), line, false));
        } else if !self.scope.is_empty()
            && ["self.", "this.", "this->", "Self::"]
                .iter()
                .any(|prefix| full.strip_prefix(prefix) == Some(short))
            && identifier(short)
        {
            self.calls.insert((short.into(), line, true));
        }
        let args = n
            .child_by_field_name("arguments")
            .or_else(|| n.named_child(1))?;
        if full == "store.setState" {
            if let Some(obj) = args.named_child(0).filter(|a| a.kind() == "object") {
                for property in obj.named_children(&mut obj.walk()) {
                    let Some(name) = property.child_by_field_name("key").or_else(|| {
                        (property.kind() == "shorthand_property_identifier").then_some(property)
                    }) else {
                        continue;
                    };
                    let key = literal(name, src).unwrap_or(&src[name.byte_range()]);
                    if identifier(key) {
                        self.add(
                            "write",
                            &format!("store.{key}"),
                            name.start_position().row + 1,
                        );
                    }
                }
            }
        }
        let text = args.named_child(0).and_then(|a| {
            let value = if a.kind() == "argument" {
                a.named_child(0)?
            } else {
                a
            };
            literal(value, src)
        });
        if let Some(key) = text.filter(|s| {
            s.len() <= 96
                && s.chars()
                    .all(|c| c.is_alphanumeric() || "._:/-".contains(c))
        }) {
            match short {
                "emit" | "dispatchEvent" => self.add("emit", key, line),
                "on" | "once" | "addEventListener" => self.add("on", key, line),
                "publish" | "produce" | "sendToQueue" => self.add("publish", key, line),
                "subscribe" | "consume" => self.add("subscribe", key, line),
                "getenv"
                | "env"
                | "var"
                | "var_os"
                | "get_env"
                | "GetEnvironmentVariable"
                | "option_env" => self.add("read", &format!("ENV.{key}"), line),
                "setenv" | "set_var" | "SetEnvironmentVariable" => {
                    self.add("write", &format!("ENV.{key}"), line)
                }
                "get" if full == "os.environ.get" => self.add("read", &format!("ENV.{key}"), line),
                "get" | "set" if full.starts_with("store.") || full.starts_with("config.") => {
                    self.add(
                        if short == "set" { "write" } else { "read" },
                        &format!("{}.{key}", full.split('.').next()?),
                        line,
                    );
                }
                _ => {}
            }
        }
        if matches!(
            short,
            "on" | "subscribe"
                | "once"
                | "consume"
                | "get"
                | "post"
                | "put"
                | "delete"
                | "patch"
                | "addEventListener"
        ) {
            if let Some(cb) = args.named_child(1).filter(|n| n.kind() == "identifier") {
                self.calls
                    .insert((src[cb.byte_range()].into(), line, false));
            }
        }
        let parts: Vec<_> = full.split('.').collect();
        if let [db, table, method] = parts.as_slice() {
            if matches!(*db, "db" | "prisma" | "database") && identifier(table) {
                match *method {
                    "create" | "update" | "delete" | "upsert" | "insert" | "save"
                    | "deleteMany" | "updateMany" => {
                        self.add("write", &format!("SQL.{}", table.to_lowercase()), line)
                    }
                    "find" | "findMany" | "findUnique" | "findFirst" | "select" | "count" => {
                        self.add("read", &format!("SQL.{}", table.to_lowercase()), line)
                    }
                    _ => {}
                }
            }
        }
        let (family, acquire) = match short {
            "malloc" | "calloc" => ("malloc/free", true),
            "free" => ("malloc/free", false),
            "fopen" => ("fopen/fclose", true),
            "fclose" => ("fopen/fclose", false),
            "pthread_mutex_lock" | "mutex_lock" | "acquire" => ("lock", true),
            "pthread_mutex_unlock" | "mutex_unlock" | "release" => ("lock", false),
            "open"
                if full == "open"
                    && !std::iter::successors(n.parent(), |p| p.parent())
                        .take(3)
                        .any(|p| p.kind() == "with_item") =>
            {
                ("open/close", true)
            }
            "close" => ("open/close", false),
            _ => return None,
        };
        let item = self.resources.entry(family.into()).or_default();
        if acquire {
            item.acquired += 1;
            item.at = line;
            item.binding = std::iter::successors(n.parent(), |p| p.parent())
                .take(4)
                .find_map(|p| {
                    let field = match p.kind() {
                        "init_declarator" => "declarator",
                        "assignment" | "assignment_expression" => "left",
                        "variable_declarator" => "name",
                        _ => return None,
                    };
                    let name = src[p.child_by_field_name(field)?.byte_range()]
                        .trim_start_matches('*')
                        .trim();
                    identifier(name).then(|| name.to_owned())
                });
        } else {
            item.released += 1;
        }
        None
    }

    // Only a simple, still-open pair is considered. Ignore failed acquisition
    // guards, explicit ownership returns, and paths protected by finally.
    fn exit(&mut self, n: Node, src: &str, line: usize) {
        if self.resources.is_empty() {
            return;
        }
        let mut branch = None;
        for p in std::iter::successors(n.parent(), |p| p.parent()).take(12) {
            match p.kind() {
                "function_definition"
                | "function_declaration"
                | "function_item"
                | "arrow_function"
                | "method_declaration"
                | "method_definition" => break,
                "try_statement"
                    if p.named_children(&mut p.walk())
                        .any(|child| child.kind() == "finally_clause") =>
                {
                    return
                }
                "if_statement" if branch.is_none() => branch = p.child_by_field_name("condition"),
                _ => {}
            }
        }
        let Some(condition) = branch else { return };
        let test: String = src[condition.byte_range()]
            .chars()
            .filter(|c| !c.is_whitespace() && !matches!(c, '(' | ')'))
            .collect();
        for resource in self.resources.values_mut() {
            if resource.acquired != 1 || resource.released != 0 {
                continue;
            }
            if let Some(name) = &resource.binding {
                if test == format!("!{name}")
                    || test == format!("not{name}")
                    || ["NULL", "nullptr", "0", "None", "null"].iter().any(|nil| {
                        test == format!("{name}=={nil}")
                            || test == format!("{nil}=={name}")
                            || test == format!("{name}is{nil}")
                    })
                    || n.named_child(0)
                        .is_some_and(|value| &src[value.byte_range()] == name)
                {
                    continue;
                }
            }
            resource.early_exit.get_or_insert(line);
        }
    }

    fn inspect(&mut self, n: Node, src: &str, query: &str, types: &BTreeMap<String, String>) {
        let line = n.start_position().row + 1;
        let raw = &src[n.byte_range()];
        match n.kind() {
            "return_statement" | "throw_statement" | "raise_statement" => self.exit(n, src, line),
            "call" | "call_expression" | "invocation_expression" | "macro_invocation" => {
                self.call(n, src, line);
            }
            "string"
            | "string_literal"
            | "template_string"
            | "jsx_text"
            | "raw_string_literal"
            | "verbatim_string_literal" => {
                if !query.is_empty()
                    && (if query.starts_with('/') {
                        literal(n, src).is_some_and(|s| s.split(['?', '#']).next() == Some(query))
                    } else {
                        raw.to_lowercase().contains(query)
                    })
                {
                    self.hits.insert(line);
                } else if !query.is_empty() && !query.starts_with('/') {
                    if let Some(fixed) = reads_like(raw, query) {
                        self.near.insert((fixed, line));
                    }
                }
                if raw.len() <= 16384 && STATEMENT.is_match(raw) {
                    for c in SQL.captures_iter(raw).take(32) {
                        let kind = if matches!(c[1].to_ascii_lowercase().as_str(), "from" | "join")
                        {
                            "read"
                        } else {
                            "write"
                        };
                        self.add(kind, &format!("SQL.{}", c[2].to_lowercase()), line);
                    }
                }
            }
            "jsx_expression" if n.named_child(0).is_some_and(|v| v.kind() == "identifier") => {
                self.calls.insert((
                    src[n.named_child(0).unwrap().byte_range()].into(),
                    line,
                    false,
                ));
            }
            "catch_clause" | "except_clause" => {
                if let Some(body) = n
                    .child_by_field_name("body")
                    .or_else(|| n.named_child(n.named_child_count().saturating_sub(1)))
                {
                    if matches!(body.kind(), "block" | "statement_block")
                        && body.named_children(&mut body.walk()).all(|c| {
                            matches!(
                                c.kind(),
                                "comment"
                                    | "line_comment"
                                    | "block_comment"
                                    | "pass_statement"
                                    | "empty_statement"
                            )
                        })
                    {
                        self.add("emptyCatch", "catch", line);
                    }
                }
            }
            "member_expression"
            | "attribute"
            | "field_expression"
            | "member_access_expression"
            | "subscript"
            | "subscript_expression"
            | "element_access_expression"
                if raw.len() <= 160 =>
            {
                let env = raw.strip_prefix("process.env.").or_else(|| {
                    let key = ["process.env[", "os.environ[", "ENV["]
                        .iter()
                        .find_map(|s| raw.strip_prefix(s))?
                        .strip_suffix(']')?;
                    let quote = key.chars().next()?;
                    if !matches!(quote, '\'' | '"') {
                        return None;
                    }
                    key.strip_prefix(quote)?.strip_suffix(quote)
                });
                let store = raw
                    .strip_prefix("store.getState().")
                    .or_else(|| raw.strip_prefix("store.state."));
                let key = if let Some(key) = store.filter(|s| identifier(s)) {
                    format!("store.{key}")
                } else if let Some(key) = env.filter(|s| identifier(s)) {
                    format!("ENV.{key}")
                } else if let Some(c) = FIELD.captures(raw) {
                    if let Some(t) = types.get(&c[1]) {
                        format!("{}.{}", t, &c[2])
                    } else if matches!(
                        &c[1],
                        "store"
                            | "state"
                            | "config"
                            | "settings"
                            | "CONFIG"
                            | "Store"
                            | "Config"
                            | "appState"
                    ) {
                        format!("{}.{}", &c[1], &c[2])
                    } else {
                        return;
                    }
                } else {
                    return;
                };
                let Some(p) = n.parent() else { return };
                if raw == "store.state" && p.kind() == "member_expression" {
                    return;
                }
                if matches!(
                    p.kind(),
                    "call" | "call_expression" | "invocation_expression"
                ) && p.child_by_field_name("function") == Some(n)
                {
                    return;
                }
                let update = matches!(
                    p.kind(),
                    "update_expression" | "postfix_unary_expression" | "prefix_unary_expression"
                ) && ["++", "--"]
                    .iter()
                    .any(|op| src[p.byte_range()].contains(*op));
                let write = update
                    || (matches!(
                        p.kind(),
                        "assignment"
                            | "assignment_expression"
                            | "augmented_assignment"
                            | "augmented_assignment_expression"
                            | "compound_assignment_expr"
                    ) && p.child_by_field_name("left") == Some(n));
                if write {
                    self.add("write", &key, line);
                }
                if !write
                    || update
                    || p.child_by_field_name("operator")
                        .is_some_and(|op| &src[op.byte_range()] != "=")
                    || matches!(
                        p.kind(),
                        "augmented_assignment"
                            | "augmented_assignment_expression"
                            | "compound_assignment_expr"
                    )
                {
                    self.add("read", &key, line);
                }
            }
            _ => {}
        }
    }
}

pub(super) fn parse(file: &str, src: &str, ext: &str, query: &str) -> Option<File> {
    let mut parser = Parser::new();
    parser.set_language(&language(ext)?).ok()?;
    let tree = parser.parse(src, None)?;
    let root = tree.root_node();
    let test = file.split('/').any(|s| {
        matches!(s, "test" | "tests" | "__tests__")
            || s.starts_with("test_")
            || s.contains(".test.")
            || s.contains(".spec.")
            || s.ends_with("_test.py")
            || s.ends_with("Tests.cs")
    });
    let mut result = File {
        blocks: vec![Block {
            start: 1,
            end: root.end_position().row + 1,
            test,
            ..Default::default()
        }],
        incomplete: root.has_error(),
        ..Default::default()
    };
    let mut types = vec![BTreeMap::new()];
    let mut todo = vec![(root, 0)];
    let mut visited = 0;
    while let Some((n, mut owner)) = todo.pop() {
        visited += 1;
        if visited > 150000 || result.blocks.len() >= 4096 {
            result.incomplete = true;
            break;
        }
        if owner == 0
            && n.kind() == "expression_statement"
            && n.parent() == Some(root)
            && n.named_child(0)
                .is_some_and(|c| matches!(c.kind(), "call" | "call_expression"))
        {
            owner = result.blocks.len();
            result.blocks.push(Block {
                start: n.start_position().row + 1,
                end: n.end_position().row + 1,
                test,
                ..Default::default()
            });
            types.push(BTreeMap::new());
        }
        if let Some(id) = name(n, src) {
            owner = result.blocks.len();
            let decorated = n
                .parent()
                .filter(|p| p.kind() == "decorated_definition")
                .unwrap_or(n);
            result.blocks.push(Block {
                name: id.into(),
                scope: scope(n, src),
                start: decorated.start_position().row + 1,
                end: n.end_position().row + 1,
                test: test
                    || id.starts_with("test_")
                    || n.prev_named_sibling().is_some_and(|p| {
                        p.kind() == "attribute_item" && src[p.byte_range()].contains("test")
                    }),
                ..Default::default()
            });
            let mut map = BTreeMap::new();
            if let Some(params) = n.child_by_field_name("parameters").or_else(|| {
                n.child_by_field_name("declarator")
                    .and_then(|d| d.child_by_field_name("parameters"))
            }) {
                for c in PARAM.captures_iter(&src[params.byte_range()]).take(64) {
                    let (k, t) = if c.get(1).is_some() {
                        (&c[1], &c[2])
                    } else {
                        (&c[4], &c[3])
                    };
                    map.insert(
                        k.to_owned(),
                        t.strip_prefix("struct ").unwrap_or(t).to_owned(),
                    );
                }
            }
            types.push(map);
        }
        // Python decorators precede their function. Their literals belong to
        // the decorated definition, not an additional file-level hit.
        if n.kind() == "decorator"
            && n.parent()
                .and_then(|p| p.child_by_field_name("definition"))
                .is_some_and(|d| d.kind() == "function_definition")
        {
            continue;
        }
        let found = result.blocks[owner].hits.len();
        result.blocks[owner].inspect(n, src, query, &types[owner]);
        // A macro's text is not parsed further.
        if n.kind() == "preproc_def" && !query.is_empty() && !query.starts_with('/') {
            let value = n
                .child_by_field_name("value")
                .map_or(0..0, |v| v.byte_range());
            let name = n
                .child_by_field_name("name")
                .map_or(0..0, |v| v.byte_range());
            if src[value].to_lowercase().contains(query) {
                result.blocks[owner].hits.insert(n.start_position().row + 1);
                result.carriers.insert(src[name].to_owned());
            }
        }
        if owner == 0 && result.blocks[owner].hits.len() > found && !query.starts_with('/') {
            if let Some(name) = carrier(n, src) {
                result.carriers.insert(name.to_owned());
            }
        }
        let start = todo.len();
        todo.extend(n.named_children(&mut n.walk()).map(|c| (c, owner)));
        todo[start..].reverse();
    }
    for b in &mut result.blocks {
        for (family, r) in std::mem::take(&mut b.resources) {
            if r.acquired > r.released {
                b.add("resource", &family, r.at)
            } else if r.acquired == 1 && r.released == 1 {
                if let Some(line) = r.early_exit {
                    b.add("earlyExit", &family, line);
                }
            }
        }
    }
    Some(result)
}
