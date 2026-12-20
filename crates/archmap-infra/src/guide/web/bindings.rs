//! Local JS/TS names hide imports (and browser globals) in their lexical scope,
//! even at a use which precedes the declaration. Keep the AST ids for one file only.
use std::collections::{HashMap, HashSet};
use tree_sitter::Node;

#[derive(Default)]
pub(super) struct Bindings<'s>(HashMap<&'s str, HashSet<usize>>);

fn scope(mut node: Node<'_>, function_only: bool) -> Option<Node<'_>> {
    loop {
        node = node.parent()?;
        match node.kind() {
            "program"
            | "function_declaration"
            | "function_expression"
            | "arrow_function"
            | "method_definition"
            | "generator_function"
            | "generator_function_declaration" => return Some(node),
            "statement_block" | "for_statement" | "for_in_statement" | "switch_body"
            | "catch_clause"
                if !function_only =>
            {
                return Some(node)
            }
            _ => {}
        }
    }
}

impl<'s> Bindings<'s> {
    pub(super) fn declare(&mut self, node: Node<'_>, src: &'s str) {
        let (binding, owner) = match node.kind() {
            "formal_parameters" => (Some(node), node.parent()),
            "arrow_function" | "catch_clause" => {
                (node.child_by_field_name("parameter"), Some(node))
            }
            "variable_declarator" => {
                let hoisted = node
                    .parent()
                    .is_some_and(|n| n.kind() == "variable_declaration");
                (node.child_by_field_name("name"), scope(node, hoisted))
            }
            "function_declaration" | "generator_function_declaration" | "class_declaration" => {
                (node.child_by_field_name("name"), scope(node, false))
            }
            "function_expression" | "generator_function" | "class" => {
                (node.child_by_field_name("name"), Some(node))
            }
            "for_in_statement" if node.child_by_field_name("kind").is_some() => {
                (node.child_by_field_name("left"), Some(node))
            }
            _ => return,
        };
        let (Some(binding), Some(owner)) = (binding, owner) else {
            return;
        };
        // Only walk the binding side of patterns. Keys, types and initializers are not names.
        let mut stack = vec![binding];
        while let Some(part) = stack.pop() {
            match part.kind() {
                "identifier" | "type_identifier" | "shorthand_property_identifier_pattern" => {
                    self.0
                        .entry(&src[part.byte_range()])
                        .or_default()
                        .insert(owner.id());
                }
                "formal_parameters" | "object_pattern" | "array_pattern" | "rest_pattern" => {
                    stack.extend(part.named_children(&mut part.walk()));
                }
                "required_parameter" | "optional_parameter" => {
                    stack.extend(part.child_by_field_name("pattern"))
                }
                "pair_pattern" => stack.extend(part.child_by_field_name("value")),
                "assignment_pattern" | "object_assignment_pattern" => {
                    stack.extend(part.child_by_field_name("left"))
                }
                _ => {}
            }
        }
    }

    pub(super) fn hides(&self, node: Node<'_>, src: &str) -> bool {
        let Some(name) = node
            .child_by_field_name("function")
            .or_else(|| node.child_by_field_name("name"))
        else {
            return false;
        };
        let ident = match &src[name.byte_range()] {
            "window.fetch" => "window",
            name if name.starts_with("axios.") => "axios",
            name => name,
        };
        let Some(scopes) = self.0.get(ident) else {
            return false;
        };
        std::iter::successors(node.parent(), |n| n.parent()).any(|n| scopes.contains(&n.id()))
    }
}
