//! Reads the engine's JSON into plain structs. Every field may be missing, null or written loosely (a number where a
//! word is expected, one word where a list is), since a map is a file people edit by hand.

use indexmap::IndexMap;
use serde_json::Value;

pub type Map<T> = IndexMap<String, T>;

pub trait Take: Sized + Default {
    fn take(value: Value) -> Self;
}

/// A word, or whatever stands in its place as it was written.
pub fn word(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

impl Take for Value {
    fn take(value: Value) -> Self {
        value
    }
}
impl Take for String {
    fn take(value: Value) -> Self {
        match value {
            Value::String(s) => s,
            other => word(&other),
        }
    }
}
impl Take for bool {
    fn take(value: Value) -> Self {
        value.as_bool().unwrap_or(false)
    }
}
impl Take for f64 {
    fn take(value: Value) -> Self {
        value
            .as_f64()
            .or_else(|| value.as_str()?.parse().ok())
            .unwrap_or(0.0)
    }
}
macro_rules! whole {
    ($($t:ty),*) => {$(impl Take for $t {
        fn take(value: Value) -> Self {
            value.as_i64().map(|n| n as $t)
                .or_else(|| value.as_f64().map(|n| n as $t))
                .or_else(|| value.as_str()?.parse().ok())
                .unwrap_or_default()
        }
    })*};
}
whole!(i32, i64, u64, usize);

impl<T: Take> Take for Option<T> {
    fn take(value: Value) -> Self {
        if value.is_null() {
            None
        } else {
            Some(T::take(value))
        }
    }
}
impl<T: Take> Take for Vec<T> {
    fn take(value: Value) -> Self {
        match value {
            Value::Array(list) => list.into_iter().map(T::take).collect(),
            Value::String(_) => vec![T::take(value)],
            _ => Vec::new(),
        }
    }
}
impl<T: Take> Take for Map<T> {
    fn take(value: Value) -> Self {
        match value {
            Value::Object(fields) => fields.into_iter().map(|(k, v)| (k, T::take(v))).collect(),
            _ => Map::new(),
        }
    }
}

/// The field under its own name, or under the same name written `likeThis`.
pub fn field(fields: &mut serde_json::Map<String, Value>, name: &str) -> Value {
    let name = name.trim_start_matches("r#").trim_end_matches('_');
    if let Some(v) = fields.get_mut(name) {
        return v.take();
    }
    if !name.contains('_') {
        return Value::Null;
    }
    let mut camel = String::with_capacity(name.len());
    let mut up = false;
    for c in name.chars() {
        if c == '_' {
            up = true;
        } else if up {
            camel.extend(c.to_uppercase());
            up = false;
        } else {
            camel.push(c);
        }
    }
    fields
        .get_mut(&camel)
        .map(Value::take)
        .unwrap_or(Value::Null)
}

/// Structs read from JSON. A field ending in `_` is named without it there, for Rust's own words.
#[macro_export]
macro_rules! records {
    ($($(#[$m:meta])* $name:ident { $($(#[$fm:meta])* $f:ident : $t:ty),* $(,)? })*) => {$(
        $(#[$m])*
        #[derive(Clone, Debug, Default, PartialEq)]
        pub struct $name { $($(#[$fm])* pub $f: $t),* }
        impl $crate::json::Take for $name {
            #[allow(unused_mut, unused_variables)]
            fn take(value: serde_json::Value) -> Self {
                let serde_json::Value::Object(mut fields) = value else { return Self::default() };
                Self { $($f: $crate::json::Take::take($crate::json::field(&mut fields, stringify!($f)))),* }
            }
        }
    )*};
}
