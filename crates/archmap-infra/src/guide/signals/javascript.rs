//! Wrap only AST-selected JavaScript bodies. Lexical arrows keep this, super and arguments.
use super::scan;
use tree_sitter::Node;

fn body(n: Node, src: &str, id: usize, name: &str) -> Option<(usize, String, usize, String)> {
    let f = if n.kind() == "variable_declarator" {
        n.child_by_field_name("value")?
    } else {
        n
    };
    if name == "constructor" || f.children(&mut f.walk()).any(|c| c.kind() == "*") {
        return None;
    }
    let async_fn = f.children(&mut f.walk()).any(|c| c.kind() == "async");
    let params = if let Some(p) = f.child_by_field_name("parameters") {
        let mut args = Vec::new();
        for a in p.named_children(&mut p.walk()) {
            if a.kind() == "comment" {
                continue;
            }
            // Node can erase TypeScript annotations on simple parameters.
            let a = if matches!(a.kind(), "required_parameter" | "optional_parameter") {
                a.child_by_field_name("pattern")?
            } else if a.kind() == "assignment_pattern" {
                a.child_by_field_name("left")?
            } else {
                a
            };
            if a.kind() != "identifier" {
                return None;
            }
            args.push(&src[a.byte_range()]);
        }
        args.join(",")
    } else {
        src[f.child_by_field_name("parameter")?.byte_range()].into()
    };
    let body = f.child_by_field_name("body")?;
    let call = format!(
        "globalThis.__coevonProbe({id},{{{params}}},{}()=>",
        if async_fn { "async " } else { "" }
    );
    let suffix = format!(",{async_fn},\"{name}\")");
    if body.kind() != "statement_block" {
        return Some((
            body.start_byte(),
            format!("{call}("),
            body.end_byte(),
            format!("){suffix}"),
        ));
    }
    let mut start = body.start_byte() + 1;
    // Preserve the directive prologue, particularly "use strict".
    for statement in body.named_children(&mut body.walk()) {
        if statement.kind() == "comment" {
            continue;
        }
        if statement.kind() != "expression_statement"
            || statement.named_child(0)?.kind() != "string"
        {
            break;
        }
        start = statement.end_byte();
    }
    Some((
        start,
        format!(";return {call}{{"),
        body.end_byte() - 1,
        format!("}}{suffix};"),
    ))
}

pub(super) fn instrument(
    src: &str,
    ext: &str,
    targets: &[(usize, &str, usize)],
) -> Result<String, String> {
    if src.contains("__coevonProbe") {
        return Err("Reserved probe identifier in use".into());
    }
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&scan::language(ext).ok_or("Unsupported script")?)
        .map_err(|e| e.to_string())?;
    let tree = parser.parse(src, None).ok_or("Cannot parse JavaScript")?;
    let mut edits = Vec::new();
    let mut stack = vec![tree.root_node()];
    while let Some(n) = stack.pop() {
        if let Some(name) = scan::name(n, src) {
            for &(id, wanted, line) in targets {
                if n.start_position().row + 1 == line && name == wanted {
                    let (start, before, end, after) = body(n, src, id, name).ok_or(
                        "Expected a non-generator JavaScript function with simple parameters",
                    )?;
                    edits.push((start, before));
                    edits.push((end, after));
                }
            }
        }
        stack.extend(n.named_children(&mut n.walk()));
    }
    if edits.len() != targets.len() * 2 {
        return Err("Ambiguous JavaScript function selection".into());
    }
    edits.sort_by_key(|p| p.0);
    let mut out = src.to_owned();
    for (pos, text) in edits.into_iter().rev() {
        out.insert_str(pos, &text);
    }
    if parser
        .parse(&out, None)
        .is_none_or(|t| t.root_node().has_error())
    {
        return Err("Instrumented JavaScript did not parse".into());
    }
    Ok(out)
}
