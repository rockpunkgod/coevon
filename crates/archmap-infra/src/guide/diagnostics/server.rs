//! Read a Serde method/params enum and its named or single-struct payloads.
//! Unsupported shapes stay unverified. Never guess the fields of a type.
use super::{walk, JsonKind, Site};
use std::collections::{BTreeMap, BTreeSet};
use tree_sitter::Node;

#[derive(Default)]
pub(super) struct Server {
    pub endpoints: Vec<Endpoint>,
    structs: Vec<(String, Shape)>,
}

pub(super) struct Endpoint {
    pub at: Site,
    pub partial: bool,
    pub methods: BTreeMap<String, Method>,
}

pub(super) struct Method {
    pub at: Site,
    pub handler: Option<Site>,
    shape: Option<Shape>,
    external: Option<String>,
}

#[derive(Default)]
pub(super) struct Shape {
    pub at: Option<Site>,
    pub required: BTreeSet<String>,
    pub known: BTreeSet<String>,
    pub types: BTreeMap<String, JsonKind>,
    pub nullable: BTreeSet<String>,
    pub deny_unknown: bool,
}

impl Method {
    pub(super) fn shape<'a>(
        &'a self,
        servers: impl Iterator<Item = &'a Server>,
    ) -> Option<&'a Shape> {
        let Some(name) = &self.external else {
            return self.shape.as_ref();
        };
        let mut hits = servers.flat_map(|s| &s.structs).filter(|(n, _)| n == name);
        let (_, shape) = hits.next()?;
        hits.next().is_none().then_some(shape)
    }
}

#[derive(Default)]
struct Attributes(BTreeMap<String, String>);

impl Attributes {
    fn of(node: Node<'_>, src: &str) -> Self {
        let mut attrs = Self::default();
        let mut prev = node.prev_named_sibling();
        while let Some(item) = prev {
            prev = item.prev_named_sibling();
            if item.is_extra() {
                continue;
            }
            if item.kind() != "attribute_item" {
                break;
            }
            let raw: String = src[item.byte_range()]
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect();
            if raw.starts_with("#[cfg") {
                attrs.0.insert("cfg".into(), String::new());
            }
            let Some(text) = raw
                .strip_prefix("#[serde(")
                .and_then(|s| s.strip_suffix(")]"))
            else {
                continue;
            };
            for part in text.split(',') {
                let (key, value) = part.split_once('=').unwrap_or((part, ""));
                if key.contains('(') || value.contains('\\') {
                    attrs.0.insert("complex".into(), String::new());
                }
                attrs.0.insert(key.into(), value.trim_matches('"').into());
            }
        }
        attrs
    }
    fn get(&self, key: &str) -> &str {
        self.0.get(key).map_or("", String::as_str)
    }
    fn has(&self, key: &str) -> bool {
        self.0.contains_key(key)
    }
    fn rename(&self, name: &str, style: &str) -> Option<String> {
        if self.has("complex") {
            return None;
        }
        if self.has("rename") {
            return Some(self.get("rename").to_owned());
        }
        match style {
            "" => Some(name.into()),
            "camelCase" => {
                let mut result = String::new();
                let mut capital = false;
                for c in name.chars() {
                    if c == '_' {
                        capital = true;
                        continue;
                    }
                    result.push(if result.is_empty() {
                        c.to_ascii_lowercase()
                    } else if capital {
                        c.to_ascii_uppercase()
                    } else {
                        c
                    });
                    capital = false;
                }
                Some(result)
            }
            "snake_case" if !name.chars().any(char::is_uppercase) => Some(name.into()),
            _ => None,
        }
    }
}

// Restrict comparisons to standard types with an unambiguous JSON kind.
// No inference for project-specific payloads or custom deserializers.
fn json_kind(ty: &str) -> Option<JsonKind> {
    match ty.trim() {
        "String" | "std::string::String" | "&str" | "PathBuf" | "std::path::PathBuf" => {
            Some(JsonKind::Text)
        }
        "bool" => Some(JsonKind::Boolean),
        "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32" | "u64" | "u128"
        | "usize" | "f32" | "f64" => Some(JsonKind::Number),
        ty => match ty.split_once('<')?.0.trim() {
            "Vec"
            | "std::vec::Vec"
            | "BTreeSet"
            | "HashSet"
            | "std::collections::BTreeSet"
            | "std::collections::HashSet" => Some(JsonKind::List),
            "HashMap" | "BTreeMap" | "std::collections::HashMap" | "std::collections::BTreeMap" => {
                Some(JsonKind::Object)
            }
            _ => None,
        },
    }
}

fn fields(body: Node<'_>, src: &str, style: &str, attrs: &Attributes) -> Option<Shape> {
    if body.kind() != "field_declaration_list"
        || body.has_error()
        || attrs.has("from")
        || attrs.has("try_from")
        || attrs.has("complex")
        || attrs.has("transparent")
        || attrs.has("cfg")
    {
        return None;
    }
    let mut shape = Shape {
        deny_unknown: attrs.has("deny_unknown_fields"),
        ..Default::default()
    };
    for f in body
        .named_children(&mut body.walk())
        .filter(|n| n.kind() == "field_declaration")
    {
        let attr = Attributes::of(f, src);
        if attr.has("flatten") || attr.has("cfg") || attr.has("alias") {
            return None;
        }
        if attr.has("skip") || attr.has("skip_deserializing") {
            continue;
        }
        let raw = &src[f.child_by_field_name("name")?.byte_range()];
        let name = attr.rename(raw.trim_start_matches("r#"), style)?;
        let ty = &src[f.child_by_field_name("type")?.byte_range()];
        let optional = ty.split('<').next()?.trim().rsplit("::").next() == Some("Option");
        if !optional && !attr.has("default") && !attrs.has("default") {
            shape.required.insert(name.clone());
        }
        let inner = if optional {
            shape.nullable.insert(name.clone());
            ty.split_once('<')?.1.strip_suffix('>')?
        } else {
            ty
        };
        if !attr.has("with") && !attr.has("deserialize_with") {
            if let Some(kind) = json_kind(inner) {
                shape.types.insert(name.clone(), kind);
            }
        }
        shape.known.insert(name);
    }
    Some(shape)
}

impl Server {
    pub(super) fn read(&mut self, file: &str, src: &str, root: Node<'_>) {
        let mut handlers: BTreeMap<String, Vec<Site>> = BTreeMap::new();
        let text = |node: Node<'_>| &src[node.byte_range()];
        for n in root.named_children(&mut root.walk()) {
            if !matches!(n.kind(), "enum_item" | "struct_item") {
                continue;
            }
            let (Some(name), Some(body)) =
                (n.child_by_field_name("name"), n.child_by_field_name("body"))
            else {
                continue;
            };
            let attr = Attributes::of(n, src);
            if n.kind() == "struct_item" {
                if let Some(mut shape) = fields(body, src, attr.get("rename_all"), &attr) {
                    shape.at = Some(Site::node(file, name));
                    self.structs.push((text(name).to_owned(), shape));
                }
                continue;
            }
            if attr.get("tag") != "method" || attr.get("content") != "params" {
                continue;
            }
            if handlers.is_empty() {
                walk(root, |node| {
                    if node.kind() != "match_arm" {
                        return;
                    }
                    let Some(pattern) = node.child_by_field_name("pattern") else {
                        return;
                    };
                    let path = text(pattern).split(['{', '(']).next().unwrap_or("").trim();
                    if path.contains("::") && !path.contains('|') {
                        handlers
                            .entry(path.to_string())
                            .or_default()
                            .push(Site::node(file, pattern));
                    }
                });
            }
            let mut protocol = Endpoint {
                at: Site::node(file, name),
                partial: body.has_error(),
                methods: BTreeMap::new(),
            };
            for variant in body
                .named_children(&mut body.walk())
                .filter(|n| n.kind() == "enum_variant")
            {
                let v = Attributes::of(variant, src);
                let Some(id) = variant.child_by_field_name("name") else {
                    protocol.partial = true;
                    continue;
                };
                if v.has("alias") || v.has("other") || v.has("cfg") {
                    protocol.partial = true;
                }
                if v.has("skip") || v.has("skip_deserializing") {
                    continue;
                }
                let Some(method) = v.rename(text(id), attr.get("rename_all")) else {
                    protocol.partial = true;
                    continue;
                };
                let path = format!("{}::{}", text(name), text(id));
                let handler = handlers
                    .get(&path)
                    .and_then(|sites| match sites.as_slice() {
                        [one] => Some(one.clone()),
                        _ => None,
                    });
                let mut definition = Method {
                    at: Site::node(file, id),
                    handler,
                    shape: None,
                    external: None,
                };
                if let Some(params) = variant.child_by_field_name("body") {
                    if params.kind() == "ordered_field_declaration_list" {
                        let types: Vec<_> = params
                            .children_by_field_name("type", &mut params.walk())
                            .collect();
                        if let [one] = types.as_slice() {
                            definition.external = text(*one).rsplit("::").next().map(str::to_owned);
                        }
                    } else {
                        let style = if v.has("rename_all") {
                            v.get("rename_all")
                        } else {
                            attr.get("rename_all_fields")
                        };
                        definition.shape = fields(params, src, style, &attr);
                    }
                }
                if protocol.methods.insert(method, definition).is_some() {
                    protocol.partial = true;
                }
            }
            self.endpoints.push(protocol);
        }
    }
}
