//! Render calls exclusively from AST-validated identifiers, primitive types
//! and integer literals. Even an agent-supplied input never becomes source text.
use super::{Case, Definition, Integer, Language, Profile, Signature, Target};
use serde_json::Value;
use std::{fmt::Write as _, io::Write, path::Path};

pub(super) struct Invocation<'a> {
    pub id: usize,
    pub target: &'a Target,
    pub def: &'a Definition,
    pub case: &'a Case,
}

pub(super) struct Unit<'a> {
    pub file: &'a str,
    pub language: Language,
    pub driver: bool,
    pub definitions: Vec<&'a Signature>,
    pub calls: Vec<Invocation<'a>>,
}

fn c_number(arg: &Value) -> String {
    if arg.as_i64() == Some(i64::MIN) {
        "(-9223372036854775807LL - 1LL)".into()
    } else if let Some(n) = arg.as_i64() {
        format!("{n}LL")
    } else {
        format!("{}ULL", arg.as_u64().expect("validated integer"))
    }
}

fn c_call(out: &mut String, call: &Invocation) {
    let def = call.def;
    let name = &call.target.symbol;
    writeln!(out, "case {}: {{", call.id).unwrap();
    match def.profile {
        Profile::Integer => {
            let mut args = vec![];
            for (i, (ty, v)) in def.parameters.iter().zip(&call.case.args).enumerate() {
                let param = &ty.name;
                if v.is_null() {
                    args.push(format!("({param} *)0"));
                } else {
                    writeln!(out, "{param} coevon_a{i}=({param})({});", c_number(v)).unwrap();
                    args.push(format!("{}coevon_a{i}", if ty.nullable { "&" } else { "" }));
                }
            }
            let (ty, fmt) = if def.result.signed {
                ("long long", "lld")
            } else {
                ("unsigned long long", "llu")
            };
            let prefix = def
                .namespace
                .iter()
                .map(|s| format!("{s}::"))
                .collect::<String>();
            writeln!(
                out,
                "{ty} coevon_value=({ty}){prefix}{name}({});",
                args.join(",")
            )
            .unwrap();
            writeln!(
                out,
                r#"COEVON_RECORD("%c %{fmt}", coevon_note?'W':'V', coevon_value);"#
            )
            .unwrap();
        }
        Profile::IioOffset | Profile::IioScale => {
            let nums = call
                .case
                .args
                .iter()
                .map(c_number)
                .collect::<Vec<_>>()
                .join(",");
            writeln!(
                out,
                "int v[5]={{{nums}}}; int a=v[3],b=v[4]; struct rescale config={{0}};"
            )
            .unwrap();
            if def.profile == Profile::IioOffset {
                writeln!(out, "config.offset=v[0]; a=v[2]; b=v[3]; int tag={name}(&config,v[1],v[2],v[3],v[4],&a,&b);").unwrap();
            } else {
                writeln!(out, "config.numerator=v[0]; config.denominator=v[1]; int tag={name}(&config,v[2],&a,&b);").unwrap();
            }
            out.push_str("COEVON_RECORD(\"%c %d %d %d\",coevon_note?'J':'I',tag,a,b);\n");
        }
    }
    out.push_str("break; }\n");
}

fn rust_arg(ty: &Integer, v: &Value) -> String {
    let input = if v.is_null() {
        "None".to_owned()
    } else {
        let n = v
            .as_i64()
            .map(i128::from)
            .or_else(|| v.as_u64().map(i128::from))
            .expect("validated integer");
        let literal = format!("{n}_{}", ty.name);
        if ty.nullable {
            format!("Some({literal})")
        } else {
            literal
        }
    };
    format!("::std::hint::black_box({input})")
}

fn rust_module(unit: &Unit, src: &str) -> String {
    // Use a sibling of the original module to keep its relative includes
    // valid. The module can have private functions and its own main().
    let mut out = src.to_owned();
    out.push_str(
        "\npub(super) fn coevon_test_one(id:usize)->::std::result::Result<::std::option::Option<i128>,()>{match id {\n",
    );
    for call in &unit.calls {
        let args = call
            .def
            .parameters
            .iter()
            .zip(&call.case.args)
            .map(|(ty, v)| rust_arg(ty, v))
            .collect::<Vec<_>>()
            .join(",");
        let expr = format!("{}({args})", call.target.symbol);
        // Preserve explicit refusal as Err, without recording potentially
        // sensitive payloads or requiring the error type to implement Debug.
        let expr = if call.def.fallible {
            format!("{expr}.map_err(|_|())?")
        } else {
            expr
        };
        let result = if call.def.result.nullable {
            format!("{expr}.map(|n|n as i128)")
        } else {
            format!("::std::option::Option::Some({expr} as i128)")
        };
        writeln!(out, "{} => ::std::result::Result::Ok({result}),", call.id).unwrap();
    }
    out.push_str("_=>unreachable!(),}}\n");
    out
}

impl Unit<'_> {
    pub(super) fn render(
        &self,
        root: &Path,
        src: &str,
        marker: &str,
    ) -> Result<(String, Option<tempfile::NamedTempFile>), String> {
        if self.calls.iter().any(|c| {
            c.def.parameters.len() != c.case.args.len()
                || !c
                    .def
                    .parameters
                    .iter()
                    .zip(&c.case.args)
                    .all(|(t, v)| t.accepts(v))
        }) {
            return Err("Invalid native test arguments".into());
        }
        let ids = self
            .calls
            .iter()
            .map(|c| c.id.to_string())
            .collect::<Vec<_>>()
            .join(",");
        if self.language == Language::Rust {
            let path = root.join(self.file);
            let mut sibling = tempfile::Builder::new()
                .prefix("coevon_test_")
                .suffix(".rs")
                .tempfile_in(path.parent().ok_or("Missing module directory")?)
                .map_err(|e| e.to_string())?;
            sibling
                .write_all(rust_module(self, src).as_bytes())
                .and_then(|_| sibling.flush())
                .map_err(|e| e.to_string())?;
            let module = sibling
                .path()
                .strip_prefix(root)
                .ok()
                .and_then(Path::to_str)
                .ok_or("Invalid module path")?
                .replace('\\', "/");
            let suite = include_str!("run.rs.in")
                .replace("@IDS@", &ids)
                .replace("@MARK@", marker)
                .replace("@MODULE@", &format!("../{module}"));
            return Ok((suite, Some(sibling)));
        }
        let mut out = format!(
            "#define COEVON_MARK \"{marker}\"\n{}\n",
            include_str!("checked.h")
        );
        out.push_str(include_str!("signs.h"));
        if self.driver {
            out.push_str(include_str!("iio.h"));
            for sig in &self.definitions {
                out.push('\n');
                out.push_str(
                    src.get(sig.source.clone())
                        .ok_or("Selected source changed")?,
                );
                out.push('\n');
            }
        } else {
            writeln!(
                out,
                "#define main coevon_original_main\n#include \"../{}\"\n#undef main",
                self.file
            )
            .unwrap();
        }
        out.push_str("#ifdef COEVON_STATIC_SIGNS\n#pragma clang diagnostic pop\n#endif\n");
        let mut calls = String::new();
        for c in &self.calls {
            c_call(&mut calls, c);
        }
        out.push_str(
            &include_str!("run.c.in")
                .replace("@IDS@", &ids)
                .replace("@CALLS@", &calls),
        );
        Ok((out, None))
    }
}
