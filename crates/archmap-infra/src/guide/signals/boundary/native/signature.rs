use super::super::{plan, scan};
use super::{iio, Definition, Integer, Language, Profile, Signature, Target};
use serde_json::json;
use tree_sitter::Node;

fn id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 80
        && !value.as_bytes()[0].is_ascii_digit()
        && value
            .bytes()
            .all(|c| c == b'_' || c.is_ascii_alphanumeric())
}

fn c_integer(raw: &str) -> Option<Integer> {
    let name = raw
        .split_whitespace()
        .filter(|s| *s != "const")
        .collect::<Vec<_>>()
        .join(" ");
    // The functions run on this computer. C long has 32 bits on Windows and the size of a pointer elsewhere.
    let long = if cfg!(windows) { 32 } else { usize::BITS as u8 };
    let short = name.strip_prefix("std::").unwrap_or(&name);
    if short != name && !short.ends_with("_t") {
        return None;
    }
    let (bits, signed) = match short {
        "signed char" | "int8_t" | "s8" | "__s8" => (8, true),
        "unsigned char" | "uint8_t" | "u8" | "__u8" => (8, false),
        "short" | "short int" | "signed short" | "signed short int" | "int16_t" | "s16"
        | "__s16" => (16, true),
        "unsigned short" | "unsigned short int" | "uint16_t" | "u16" | "__u16" => (16, false),
        "int" | "signed" | "signed int" | "s32" | "__s32" | "int32_t" => (32, true),
        "unsigned" | "unsigned int" | "uint32_t" | "u32" | "__u32" => (32, false),
        "long" | "long int" | "signed long" | "signed long int" => (long, true),
        "unsigned long" | "unsigned long int" => (long, false),
        "long long"
        | "long long int"
        | "signed long long"
        | "signed long long int"
        | "int64_t"
        | "s64"
        | "__s64" => (64, true),
        "unsigned long long" | "unsigned long long int" | "uint64_t" | "u64" | "__u64" => {
            (64, false)
        }
        "intptr_t" | "ptrdiff_t" | "ssize_t" => (usize::BITS as u8, true),
        "uintptr_t" | "size_t" => (usize::BITS as u8, false),
        _ => return None,
    };
    Some(Integer {
        bits,
        signed,
        name,
        nullable: false,
    })
}

fn rust_integer(raw: &str) -> Option<Integer> {
    let ty = raw.split_whitespace().collect::<String>();
    let inner = ty.strip_prefix("Option<").and_then(|s| s.strip_suffix('>'));
    let name = inner.unwrap_or(&ty);
    let signed = match name.as_bytes().first()? {
        b'i' => true,
        b'u' => false,
        _ => return None,
    };
    let bits = match &name[1..] {
        "8" => 8,
        "16" => 16,
        "32" => 32,
        "64" => 64,
        "size" => usize::BITS as u8,
        _ => return None,
    };
    Some(Integer {
        bits,
        signed,
        name: name.to_owned(),
        nullable: inner.is_some(),
    })
}

fn rust_result(raw: &str) -> Option<(Integer, bool)> {
    let ty = raw.split_whitespace().collect::<String>();
    let result = ty.strip_prefix("Result<").and_then(|s| s.strip_suffix('>'));
    let value = if let Some(args) = result {
        args.split_once(',')?.0
    } else {
        &ty
    };
    Some((rust_integer(value)?, result.is_some()))
}

// Each pointer receives one scalar or null. Do not manufacture a buffer,
// compute pointer offsets or pass the address to an unknown callee.
fn scalar_pointer(body: Node, src: &str, name: &str) -> bool {
    let mut todo = vec![body];
    while let Some(n) = todo.pop() {
        if n.kind() == "identifier" && &src[n.byte_range()] == name {
            let mut node = n;
            let Some(mut parent) = n.parent() else {
                return false;
            };
            while parent.kind() == "parenthesized_expression" {
                node = parent;
                let Some(p) = parent.parent() else {
                    return false;
                };
                parent = p;
            }
            let op = parent
                .child_by_field_name("operator")
                .map(|p| &src[p.byte_range()]);
            let ok = match parent.kind() {
                "pointer_expression" => op == Some("*"),
                "binary_expression" => matches!(op, Some("==" | "!=" | "&&" | "||")),
                "unary_expression" => op == Some("!"),
                "conditional_expression" | "if_statement" => {
                    parent.child_by_field_name("condition") == Some(node)
                }
                "condition_clause" => true,
                _ => false,
            };
            if !ok {
                return false;
            }
        }
        todo.extend(n.named_children(&mut n.walk()));
    }
    true
}

fn enclosing(n: Node, src: &str, lang: Language) -> Option<Vec<String>> {
    let mut ns = vec![];
    let mut parent = n.parent();
    while let Some(node) = parent {
        match node.kind() {
            "translation_unit" | "source_file" => break,
            "preproc_if"
            | "preproc_ifdef"
            | "preproc_else"
            | "preproc_elif"
            | "linkage_specification"
            | "declaration_list"
                if lang != Language::Rust => {}
            "namespace_definition" if lang == Language::Cpp => {
                let name = &src[node.child_by_field_name("name")?.byte_range()];
                if !id(name) {
                    return None;
                }
                ns.push(name.to_owned());
            }
            _ => return None,
        }
        parent = node.parent();
    }
    ns.reverse();
    Some(ns)
}

fn extract(n: Node, src: &str, lang: Language, symbol: &str) -> Option<Signature> {
    if n.has_error() || plan::sensitive(symbol) || !id(symbol) || symbol == "main" {
        return None;
    }
    let namespace = enclosing(n, src, lang)?;
    let rust = lang == Language::Rust;
    let (args, (result, fallible)) = if rust {
        if n.kind() != "function_item"
            || n.child_by_field_name("type_parameters").is_some()
            || n.named_children(&mut n.walk()).any(|p| {
                p.kind() == "function_modifiers"
                    && src[p.byte_range()]
                        .split_whitespace()
                        .any(|m| matches!(m, "async" | "unsafe" | "extern"))
            })
        {
            return None;
        }
        (
            n.child_by_field_name("parameters")?,
            rust_result(&src[n.child_by_field_name("return_type")?.byte_range()])?,
        )
    } else {
        if n.kind() != "function_definition" {
            return None;
        }
        let d = n.child_by_field_name("declarator")?;
        if d.kind() != "function_declarator"
            || d.child_by_field_name("declarator")?.kind() != "identifier"
        {
            return None;
        }
        (
            d.child_by_field_name("parameters")?,
            (
                c_integer(&src[n.child_by_field_name("type")?.byte_range()])?,
                false,
            ),
        )
    };
    let mut names = Vec::new();
    let mut parameters = Vec::new();
    let mut profile = Profile::Integer;
    if let Some((kind, fields)) =
        iio::adapter(lang, symbol, &src[args.byte_range()], &src[n.byte_range()])
    {
        profile = kind;
        names = fields.iter().map(|s| s.to_string()).collect();
        parameters = vec![c_integer("int")?; names.len()];
    } else {
        for p in args.named_children(&mut args.walk()) {
            if matches!(p.kind(), "comment" | "block_comment" | "line_comment") {
                continue;
            }
            let raw = &src[p.child_by_field_name("type")?.byte_range()];
            let (name, ty) = if rust {
                let field = p.child_by_field_name("pattern")?;
                if field.kind() != "identifier" {
                    return None;
                }
                (field, rust_integer(raw)?)
            } else {
                if !matches!(
                    p.kind(),
                    "parameter_declaration" | "optional_parameter_declaration"
                ) {
                    return None;
                }
                let mut ty = c_integer(raw)?;
                let mut field = p.child_by_field_name("declarator")?;
                if field.kind() == "pointer_declarator" {
                    ty.nullable = true;
                    field = field.child_by_field_name("declarator")?;
                }
                if field.kind() != "identifier" {
                    return None;
                }
                (field, ty)
            };
            let name = &src[name.byte_range()];
            if !id(name) || plan::sensitive(name) || names.iter().any(|x| x == name) {
                return None;
            }
            if !rust && ty.nullable && !scalar_pointer(n.child_by_field_name("body")?, src, name) {
                return None;
            }
            names.push(name.to_owned());
            parameters.push(ty);
        }
        if !(1..=4).contains(&names.len()) {
            return None;
        }
    }
    let source = n.byte_range();
    let defaults = vec![json!(1); names.len()];
    Some(Signature {
        names,
        defaults,
        returns: None,
        line: n.start_position().row + 1,
        source,
        javascript: false,
        native: Some(Definition {
            language: lang,
            profile,
            parameters,
            result,
            fallible,
            namespace,
        }),
    })
}

pub(in crate::guide::signals::boundary) fn signature(
    t: &Target,
    src: &str,
    root: Node,
    previous: bool,
    lang: Language,
) -> Result<Option<Signature>, String> {
    let mut todo = vec![root];
    let mut matching = vec![];
    // Kernel sources frequently contain macros outside the selected function.
    // Require a valid definition locally, without rejecting the entire file.
    while let Some(node) = todo.pop() {
        if matches!(node.kind(), "function_definition" | "function_item")
            && scan::name(node, src) == Some(t.symbol.as_str())
        {
            matching.push(node);
        }
        todo.extend(node.named_children(&mut node.walk()));
    }
    if !previous
        && !matching
            .iter()
            .any(|n| n.start_position().row + 1 == t.line)
    {
        return Err("Selected function changed. Analyze the chain again.".into());
    }
    // Overloads and duplicate preprocessor definitions aren't unambiguous.
    Ok(match matching.as_slice() {
        [n] => extract(*n, src, lang, &t.symbol),
        _ => None,
    })
}
