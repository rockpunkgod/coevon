//! The host owns the mandatory matrix. An agent can add concrete inputs or
//! expectations, never replace a case, change a target or supply executable code.
use super::{native, scan, Target};
use serde::Serialize;
use serde_json::{json, Value};
use tree_sitter::{Node, Parser};

#[derive(Debug, Clone, Serialize, PartialEq)]
pub(super) struct Signature {
    pub names: Vec<String>,
    pub defaults: Vec<Value>,
    pub returns: Option<&'static str>,
    pub line: usize,
    #[serde(skip)]
    pub source: std::ops::Range<usize>,
    #[serde(skip)]
    pub javascript: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub native: Option<native::Definition>,
}

#[derive(Debug, Clone, Serialize)]
pub(super) struct Case {
    pub target: usize,
    pub category: &'static str,
    pub args: Vec<Value>,
    #[serde(skip)]
    pub expected: Option<Expectation>,
}

#[derive(Debug, Clone, Serialize)]
pub(super) struct Expectation {
    pub basis: &'static str,
    pub expected: Value,
    pub evidence: Option<String>,
}

pub(super) fn scalar(v: &Value) -> bool {
    v.is_null()
        || v.is_number()
        || v.is_boolean()
        || v.as_str()
            .is_some_and(|s| s.chars().count() <= 80 && !s.chars().any(char::is_control))
}

pub(super) fn sensitive(name: &str) -> bool {
    let name = name.to_ascii_lowercase().replace(['-', '_'], "");
    [
        "password",
        "passwd",
        "secret",
        "credential",
        "token",
        "authorization",
        "cookie",
        "apikey",
        "privatekey",
    ]
    .iter()
    .any(|word| name.contains(word))
}

fn simple_name(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 80
        && text
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '$' | '_'))
}

fn kind(name: &str) -> Option<&'static str> {
    match name.trim().trim_start_matches(':').trim() {
        "int" => Some("integer"),
        "float" | "number" => Some("number"),
        "bool" | "boolean" => Some("boolean"),
        "str" | "string" => Some("string"),
        "dict" | "object" => Some("object"),
        "list" | "tuple" => Some("array"),
        _ => None,
    }
}

fn yields(func: Node) -> bool {
    let mut nodes = vec![func];
    while let Some(node) = nodes.pop() {
        if node.kind() == "yield" {
            return true;
        }
        if node != func
            && matches!(
                node.kind(),
                "function_definition" | "class_definition" | "lambda"
            )
        {
            continue;
        }
        nodes.extend(node.named_children(&mut node.walk()));
    }
    false
}

fn extract(n: Node, src: &str, definition: Node) -> Option<Signature> {
    // Only module bindings are callable without guessing a receiver or fixture.
    let mut parent = n;
    while let Some(p) = parent.parent() {
        if !matches!(
            p.kind(),
            "module"
                | "program"
                | "lexical_declaration"
                | "variable_declaration"
                | "export_statement"
                | "decorated_definition"
        ) {
            return None;
        }
        parent = p;
    }
    let func = if n.kind() == "variable_declarator" {
        n.child_by_field_name("value")?
    } else {
        n
    };
    if !matches!(
        func.kind(),
        "function_definition" | "function_declaration" | "function_expression" | "arrow_function"
    ) {
        return None;
    }
    if func.kind() == "function_definition" && yields(func) {
        return None;
    }
    let mut params = Vec::new();
    if let Some(list) = func.child_by_field_name("parameters") {
        for p in list.named_children(&mut list.walk()) {
            if p.kind() != "comment" && p.kind() != "positional_separator" {
                params.push(p);
            }
        }
    } else {
        params.push(func.child_by_field_name("parameter")?);
    }
    if !(1..=4).contains(&params.len()) {
        return None;
    }
    let mut names = vec![];
    let mut defaults = vec![];
    for p in params {
        if matches!(
            p.kind(),
            "keyword_separator"
                | "list_splat_pattern"
                | "dictionary_splat_pattern"
                | "rest_pattern"
        ) {
            return None;
        }
        let text = src[p.byte_range()].trim();
        let name = text.split([':', '=', '?']).next()?.trim();
        if !simple_name(name) || sensitive(name) || matches!(name, "self" | "cls" | "this") {
            return None;
        }
        let ty = p
            .child_by_field_name("type")
            .and_then(|v| kind(&src[v.byte_range()]));
        defaults.push(match ty {
            Some("boolean") => json!(true),
            Some("string") => json!("sample"),
            Some("array") => json!([]),
            Some("object") => json!({}),
            _ => json!(1),
        });
        names.push(name.to_owned());
    }
    let returns = func
        .child_by_field_name("return_type")
        .and_then(|t| kind(&src[t.byte_range()]));
    Some(Signature {
        names,
        defaults,
        returns,
        line: definition.start_position().row + 1,
        source: definition.byte_range(),
        javascript: func.kind() != "function_definition",
        native: None,
    })
}

pub(super) fn signature(
    t: &Target,
    src: &str,
    previous: bool,
) -> Result<Option<Signature>, String> {
    if !simple_name(&t.symbol) || t.line == 0 {
        return Err("Invalid function target".into());
    }
    let ext = t.file.rsplit_once('.').ok_or("Missing file extension")?.1;
    let mut parser = Parser::new();
    parser
        .set_language(&scan::language(ext).ok_or("Unsupported target language")?)
        .map_err(|e| e.to_string())?;
    let tree = parser
        .parse(src, None)
        .ok_or("Cannot parse selected file")?;
    if let Some(language) = native::Language::of(&t.file) {
        return native::signature(t, src, tree.root_node(), previous, language);
    }
    if tree.root_node().has_error() {
        return Ok(None);
    }
    let mut stack = vec![tree.root_node()];
    let mut found = None;
    let mut count = 0;
    while let Some(n) = stack.pop() {
        if scan::name(n, src) == Some(&t.symbol) {
            let definition = n
                .parent()
                .filter(|p| p.kind() == "decorated_definition")
                .unwrap_or(n);
            if let Some(sig) = extract(n, src, definition) {
                if found.is_some() {
                    return Ok(None);
                }
                found = Some(sig);
            }
            if definition.start_position().row + 1 == t.line {
                count += 1;
            }
        }
        stack.extend(n.named_children(&mut n.walk()));
    }
    if !previous && count != 1 {
        return Err("Selected function changed. Analyze the chain again.".into());
    }
    if sensitive(&t.symbol) {
        return Ok(None);
    }
    Ok(found.filter(|s| previous || s.line == t.line))
}

pub(super) fn generate(target: usize, sig: &Signature) -> Vec<Case> {
    if let Some(def) = &sig.native {
        return native::generate(target, def);
    }
    // JSON numbers must survive the round-trip through the selected runtime.
    let (low, high) = if sig.javascript {
        (-9_007_199_254_740_991i64, 9_007_199_254_740_991i64)
    } else {
        (i64::MIN, i64::MAX)
    };
    let inputs = [
        ("negative", json!(-1)),
        ("zero", json!(0)),
        ("null", Value::Null),
        ("minimum", json!(i32::MIN)),
        ("maximum", json!(i32::MAX)),
        ("minimum", json!(low)),
        ("maximum", json!(high)),
    ];
    let mut cases = Vec::new();
    for index in 0..sig.names.len() {
        for (category, v) in &inputs {
            let mut args = sig.defaults.clone();
            args[index] = v.clone();
            cases.push(Case {
                target,
                category,
                args,
                expected: None,
            });
        }
    }
    cases
}
