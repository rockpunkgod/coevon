//! A callable definition plus a finite, typed input domain. Source is selected
//! by the host's parser, never supplied as part of an agent proposal.
mod compile;
mod harness;
mod iio;
mod kunit;
mod signature;
#[cfg(test)]
mod tests;

use super::{Case, Signature, Target};
pub(super) use compile::{execute, Compilers};
pub(super) use kunit::apply as apply_iio_contract;
use serde::Serialize;
use serde_json::{json, Value};
pub(super) use signature::signature;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Language {
    C,
    Cpp,
    Rust,
}

impl Language {
    pub(super) fn of(file: &str) -> Option<Self> {
        match file.rsplit_once('.')?.1 {
            "c" | "h" => Some(Self::C),
            "cc" | "cpp" | "cxx" | "hpp" | "hh" | "hxx" => Some(Self::Cpp),
            "rs" => Some(Self::Rust),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
enum Profile {
    Integer,
    IioOffset,
    IioScale,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Integer {
    bits: u8,
    signed: bool,
    nullable: bool,
    // Source spelling is taken from a closed list of primitive types.
    name: String,
}

impl Integer {
    fn bounds(&self) -> (i128, i128) {
        let limit = 1i128 << (self.bits - u8::from(self.signed));
        (if self.signed { -limit } else { 0 }, limit - 1)
    }

    fn accepts(&self, arg: &Value) -> bool {
        let (min, max) = self.bounds();
        if arg.is_null() {
            return self.nullable;
        }
        arg.as_i64()
            .map(i128::from)
            .or_else(|| arg.as_u64().map(i128::from))
            .is_some_and(|n| (min..=max).contains(&n))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(super) struct Definition {
    language: Language,
    profile: Profile,
    parameters: Vec<Integer>,
    result: Integer,
    fallible: bool,
    #[serde(skip)]
    namespace: Vec<String>,
}

impl Definition {
    pub(super) fn accepts(&self, args: &[Value], expected: &Value) -> bool {
        self.parameters.len() == args.len()
            && self
                .parameters
                .iter()
                .zip(args)
                .all(|(ty, v)| ty.accepts(v))
            && expected.get("value").is_none_or(|v| self.result.accepts(v))
            && expected
                .get("kind")
                .is_none_or(|k| k == "integer" || k == "number" || (self.fallible && k == "Err"))
            && (self.profile == Profile::Integer || iio::valid_inputs(self.profile, args))
    }
}

fn number(n: i128) -> Value {
    if n < 0 {
        json!(n as i64)
    } else {
        json!(n as u64)
    }
}

pub(super) fn generate(target: usize, def: &Definition) -> Vec<Case> {
    if def.profile != Profile::Integer {
        return iio::generate(target, def.profile);
    }
    let mut cases: Vec<Case> = vec![];
    let mut push = |category, args: Vec<Value>| {
        if !cases.iter().any(|case| case.args == args) {
            cases.push(Case {
                target,
                category,
                args,
                expected: None,
            });
        }
    };
    let baseline = vec![json!(1); def.parameters.len()];
    // Vary each parameter in its own representable range. A null is never
    // silently coerced to integer zero and unsigned arguments never get -1.
    for (index, ty) in def.parameters.iter().enumerate() {
        let (min, max) = ty.bounds();
        for (category, value) in [
            ("negative", json!(-1)),
            ("zero", json!(0)),
            ("null", Value::Null),
            ("minimum", number(min)),
            ("maximum", number(max)),
            ("positive", json!(1)),
        ] {
            if !ty.accepts(&value) {
                continue;
            }
            let mut args = baseline.clone();
            args[index] = value;
            push(category, args);
        }
    }
    // Cover MIN / -1, MIN * -1 and MAX * 2 in addition to per-argument extrema.
    // Test every other argument once as the denominator, including a reversed
    // operand order, without enumerating a cartesian product.
    for (i, ty) in def.parameters.iter().enumerate() {
        if def.parameters.len() < 2 {
            break;
        }
        let (min, max) = ty.bounds();
        for (category, a, b) in [("minneg", min, -1), ("product", max, 2), ("signs", -1, -1)] {
            let mut args = baseline.clone();
            args[i] = number(a);
            for (j, other) in def.parameters.iter().enumerate() {
                if i != j && other.accepts(&number(b)) {
                    args[j] = number(b);
                }
            }
            if ty.accepts(&args[i]) && args.iter().enumerate().any(|(j, x)| i != j && *x != 1) {
                push(category, args);
            }
        }
    }
    cases
}
