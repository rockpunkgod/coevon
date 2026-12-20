//! Prefer a matching kernel test row over a computed offset. Read only
//! designated initializers in the known offset_cases array, never C expressions.
use super::super::{scan, source, Expectation};
use super::{iio, Case, Profile, Signature, Target};
use serde_json::json;
use std::{collections::BTreeMap, path::Path};
use tree_sitter::{Node, Parser};

fn row(n: Node, src: &str) -> Option<([i32; 5], i32)> {
    let mut fields = BTreeMap::new();
    for p in n
        .named_children(&mut n.walk())
        .filter(|x| x.kind() != "comment")
    {
        if p.kind() != "initializer_pair" {
            return None;
        }
        let field = src[p.child_by_field_name("designator")?.byte_range()].strip_prefix('.')?;
        let value = &src[p.child_by_field_name("value")?.byte_range()];
        if fields.insert(field, value).is_some() {
            return None;
        }
    }
    let mut args = [0; 5];
    for (i, key) in [
        "offset",
        "schan_scale_type",
        "schan_val",
        "schan_val2",
        "schan_off",
    ]
    .iter()
    .enumerate()
    {
        let Some(text) = fields.get(key) else {
            continue;
        };
        args[i] = if i == 1 {
            match *text {
                "IIO_VAL_INT" => 1,
                "IIO_VAL_INT_PLUS_MICRO" => 2,
                "IIO_VAL_INT_PLUS_NANO" => 3,
                "IIO_VAL_FRACTIONAL" => 10,
                "IIO_VAL_FRACTIONAL_LOG2" => 11,
                _ => return None,
            }
        } else {
            let v = text.parse::<i32>().ok()?;
            if v.to_string() != *text {
                return None;
            }
            v
        };
    }
    let value = fields
        .get("expected_off")?
        .strip_prefix('"')?
        .strip_suffix('"')?
        .parse()
        .ok()?;
    Some((args, value))
}

fn offsets(text: &str) -> BTreeMap<[i32; 5], Option<(i32, usize)>> {
    let mut table = BTreeMap::new();
    let mut parser = Parser::new();
    if parser.set_language(&scan::language("c").unwrap()).is_err() {
        return table;
    }
    let Some(tree) = parser.parse(text, None) else {
        return table;
    };
    let root = tree.root_node();
    for decl in root
        .named_children(&mut root.walk())
        .filter(|n| n.kind() == "declaration")
    {
        if decl.has_error() {
            continue;
        }
        let Some(d) = decl.child_by_field_name("declarator") else {
            continue;
        };
        let Some(array) = d.child_by_field_name("declarator") else {
            continue;
        };
        if array.kind() != "array_declarator"
            || array
                .child_by_field_name("declarator")
                .map(|n| &text[n.byte_range()])
                != Some("offset_cases")
        {
            continue;
        }
        let Some(values) = d.child_by_field_name("value") else {
            continue;
        };
        for n in values
            .named_children(&mut values.walk())
            .filter(|n| n.kind() == "initializer_list")
        {
            if let Some((key, value)) = row(n, text) {
                table
                    .entry(key)
                    .and_modify(|old: &mut Option<(i32, usize)>| {
                        if old.is_some_and(|(v, _)| v != value) {
                            *old = None;
                        }
                    })
                    .or_insert(Some((value, n.start_position().row + 1)));
            }
        }
    }
    table
}

pub(in crate::guide::signals::boundary) fn apply(
    root: &Path,
    scope: &Path,
    targets: &[Target],
    sigs: &[Option<Signature>],
    cases: &mut [Case],
) {
    for (i, (t, sig)) in targets.iter().zip(sigs).enumerate() {
        let Some(def) = sig.as_ref().and_then(|s| s.native.as_ref()) else {
            continue;
        };
        if def.profile == Profile::Integer {
            continue;
        }
        let file = t
            .file
            .strip_suffix("afe/iio-rescale.c")
            .filter(|s| s.is_empty() || s.ends_with('/'))
            .map(|prefix| format!("{prefix}test/iio-test-rescale.c"));
        let data = file
            .as_deref()
            .filter(|f| def.profile == Profile::IioOffset && Path::new(f).starts_with(scope))
            .and_then(|f| source(root, f).map(|src| (f, offsets(&src))));
        for c in cases.iter_mut().filter(|c| c.target == i) {
            if let Some(expected) = iio::oracle(def.profile, &c.args) {
                c.expected = Some(expected);
            }
            let Some((file, table)) = &data else {
                continue;
            };
            let Ok(key) = <[i32; 5]>::try_from(
                c.args
                    .iter()
                    .filter_map(|v| i32::try_from(v.as_i64()?).ok())
                    .collect::<Vec<_>>(),
            ) else {
                continue;
            };
            if let Some(Some((expected, line))) = table.get(&key) {
                c.expected = Some(Expectation {
                    basis: "test",
                    expected: json!({"value":expected}),
                    evidence: Some(format!("{file}:{line}")),
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uses_only_unambiguous_designated_offset_rows() {
        let text = r#"static const struct rescale_tc_data offset_cases[] = {
           { .offset=6, .schan_scale_type=IIO_VAL_INT_PLUS_MICRO, .schan_val=-1,
             .schan_val2=500000, .schan_off=1, .expected_off="-3" },
           { .offset=1, .schan_scale_type=IIO_VAL_INT, .schan_val=2, .expected_off="1" },
           { .offset=1, .schan_scale_type=IIO_VAL_INT, .schan_val=2, .expected_off="3" },
           { .offset=OTHER, .schan_val=2, .expected_off="4" },
        };"#;
        let rows = offsets(text);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[&[6, 2, -1, 500000, 1]], Some((-3, 2)));
        assert_eq!(rows[&[1, 1, 2, 0, 0]], None);
    }
}
