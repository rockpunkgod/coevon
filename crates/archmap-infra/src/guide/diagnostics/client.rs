//! Infer the sender from the serialized envelope, then follow thin C#
//! wrappers. Record property names and known JSON kinds, never their values.
use super::{walk, JsonKind, Site};
use std::collections::BTreeMap;
use tree_sitter::Node;

#[derive(Default)]
pub(super) struct Client {
    pub senders: Vec<Sender>,
    pub incomplete: Vec<(Site, Vec<String>)>,
    calls: Vec<Invocation>,
    wraps: Vec<Wrapper>,
    helpers: Vec<(String, Keys)>,
}

pub(super) struct Sender {
    pub at: Site,
    pub reply_id_check: Option<Site>,
    name: String,
    owner: String,
    public: bool,
    camel: Option<bool>,
    forwards_method: bool,
    forwards_payload: bool,
}

pub(super) type Keys = BTreeMap<String, Option<JsonKind>>;

// Keep separate key sets for a conditional payload. A key sent by just one
// branch cannot be used to certify that the other branch meets the contract.
enum Payload {
    Known(Vec<Keys>),
    Helper(String),
    Unknown,
}

struct Invocation {
    target: Target,
    at: Site,
    caller: String,
    method: String,
    payload: Payload,
}

pub(super) struct Call {
    pub at: Site,
    pub caller: String,
    pub method: String,
    pub fields: Option<Vec<Keys>>,
}

struct Target {
    callee: String,
    // A private forwarding method can be called from other parts of a
    // partial class, but not through an unrelated object such as s.Replace().
    local: Option<String>,
}

struct Wrapper {
    caller: String,
    scope: String,
    public: bool,
    target: Target,
    // A wrapper can build a fixed object instead of forwarding the payload.
    fixed: Option<Keys>,
}

// System.Text.Json lowercases the initial uppercase sequence, keeping the
// last capital when it starts the next word (URLValue → urlValue).
pub(super) fn camel_case(s: &str) -> String {
    let mut name = s.to_owned();
    let bytes = s.as_bytes();
    let mut n = 0;
    while n < bytes.len() && bytes[n].is_ascii_uppercase() {
        if n > 0 && bytes.get(n + 1).is_some_and(u8::is_ascii_lowercase) {
            break;
        }
        n += 1;
    }
    name[..n].make_ascii_lowercase();
    name
}

fn literal(item: Node<'_>) -> Option<JsonKind> {
    // Skip the right-hand side entirely for shorthand fields. Expressions,
    // converters, array element types and variable values need runtime evidence.
    let equal =
        std::iter::successors(item.next_sibling(), |n| n.next_sibling()).find(|n| !n.is_extra())?;
    if equal.kind() != "=" {
        return None;
    }
    let value = std::iter::successors(equal.next_named_sibling(), |n| n.next_named_sibling())
        .find(|n| !n.is_extra())?;
    match value.kind() {
        "string_literal"
        | "verbatim_string_literal"
        | "raw_string_literal"
        | "character_literal" => Some(JsonKind::Text),
        "integer_literal" | "real_literal" => Some(JsonKind::Number),
        "boolean_literal" => Some(JsonKind::Boolean),
        "anonymous_object_creation_expression" => Some(JsonKind::Object),
        "null_literal" => Some(JsonKind::Null),
        "cast_expression" if value.child_by_field_name("value")?.kind() == "null_literal" => {
            Some(JsonKind::Null)
        }
        _ => None,
    }
}

// A top-level anonymous member is a name, a member access (scope.Files)
// or a named value (files = ...). Never descend into nested values.
fn fields(obj: Node<'_>, src: &str) -> Option<Keys> {
    let obj = if obj.kind() == "cast_expression" {
        obj.child_by_field_name("value")?
    } else {
        obj
    };
    if obj.kind() != "anonymous_object_creation_expression" || obj.has_error() {
        return None;
    }
    let mut names = Keys::new();
    let mut first = true;
    for item in obj.children(&mut obj.walk()) {
        if item.kind() == "," {
            first = true;
            continue;
        }
        if !first || item.is_extra() || !item.is_named() {
            continue;
        }
        let name = match item.kind() {
            "identifier" => item,
            "member_access_expression" => item.child_by_field_name("name")?,
            _ => return None,
        };
        let name = src[name.byte_range()].trim_start_matches('@').to_owned();
        if names.insert(name, literal(item)).is_some() {
            return None;
        }
        first = false;
    }
    Some(names)
}

fn word(s: &str) -> bool {
    !s.is_empty() && s.len() <= 96 && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}

fn enclosing_type(node: Node<'_>) -> Option<Node<'_>> {
    std::iter::successors(node.parent(), |n| n.parent()).find(|n| {
        matches!(
            n.kind(),
            "class_declaration" | "struct_declaration" | "record_declaration"
        )
    })
}

fn owner_type<'a>(node: Node<'_>, src: &'a str) -> Option<&'a str> {
    let owner = enclosing_type(node)?;
    Some(&src[owner.child_by_field_name("name")?.byte_range()])
}

fn modifier(node: Node<'_>, src: &str, name: &str) -> bool {
    let mut cursor = node.walk();
    let found = node
        .named_children(&mut cursor)
        .any(|n| n.kind() == "modifier" && &src[n.byte_range()] == name);
    found
}

fn exposed(node: Node<'_>, src: &str) -> bool {
    modifier(node, src, "public") || modifier(node, src, "internal")
}

// Follow the options passed to Serialize. An unrelated naming policy in the
// same file is not evidence. Leave custom and ambiguous policies unknown.
fn naming(method: Node<'_>, options: Option<Node<'_>>, src: &str) -> Option<bool> {
    let Some(arg) = options else {
        return Some(false);
    };
    let text = |n: Node<'_>| &src[n.byte_range()];
    let policy = |obj: Node<'_>| {
        if [
            "Converters",
            "NumberHandling",
            "TypeInfoResolver",
            "DefaultIgnoreCondition",
        ]
        .iter()
        .any(|option| text(obj).contains(option))
        {
            return None;
        }
        let mut camel = None;
        walk(obj, |n| {
            if n.kind() == "assignment_expression"
                && n.child_by_field_name("left").map(text) == Some("PropertyNamingPolicy")
            {
                camel = match n.child_by_field_name("right").map(text) {
                    Some("JsonNamingPolicy.CamelCase") => Some(true),
                    Some("null") => Some(false),
                    _ => None,
                }
            }
        });
        camel
    };
    match arg.kind() {
        "null_literal" => Some(false),
        "object_creation_expression" => policy(arg),
        "identifier" => {
            let mut matches = Vec::new();
            walk(method.parent()?, |n| {
                if n.kind() == "variable_declarator"
                    && n.child_by_field_name("name").map(text) == Some(text(arg))
                {
                    matches.push(policy(n));
                }
            });
            if let [one] = matches.as_slice() {
                *one
            } else {
                None
            }
        }
        _ => None,
    }
}

// Check the values for method and @params, not only the presence of their
// keys. In particular a fixed object does not forward the caller's payload.
fn forwarded(method: Node<'_>, obj: Node<'_>, src: &str, camel: bool) -> Option<(bool, bool)> {
    let text = |n: Node<'_>| &src[n.byte_range()];
    let params = method.child_by_field_name("parameters")?;
    let mut cur = params.walk();
    let mut names = params
        .named_children(&mut cur)
        .filter(|n| n.kind() == "parameter")
        .filter_map(|n| n.child_by_field_name("name").map(text));
    let first = names.next();
    let second = names.next();
    let (mut method_key, mut payload_key) = (false, false);
    let mut key = String::new();
    for n in obj.children(&mut obj.walk()) {
        if n.kind() == "," {
            key.clear();
            continue;
        }
        if n.is_extra() || !n.is_named() {
            continue;
        }
        if key.is_empty() {
            let name = text(n).trim_start_matches('@');
            key = if camel {
                camel_case(name)
            } else {
                name.to_owned()
            };
        }
        match key.as_str() {
            "method" => method_key = Some(text(n)) == first,
            "params" => {
                payload_key = Some(text(n)) == second
                    || (n.kind() == "binary_expression"
                        && n.child_by_field_name("operator").map(text) == Some("??")
                        && n.child_by_field_name("left").map(text) == second
                        && n.child_by_field_name("right")
                            .and_then(|r| fields(r, src))
                            .is_some_and(|f| f.is_empty()));
            }
            _ => {}
        }
    }
    Some((method_key, payload_key))
}

// An id is optional for notifications. Only question a missing or fixed id
// if this method tracks [id] and the same class reads "id" in replies.
fn reply_id(file: &str, method: Node<'_>, src: &str) -> Option<Site> {
    let text = |n: Node<'_>| &src[n.byte_range()];
    let mut tracked = false;
    walk(method, |n| {
        if n.kind() == "assignment_expression" {
            if let Some(left) = n.child_by_field_name("left") {
                tracked |= left.kind() == "element_access_expression"
                    && left.named_child(1).is_some_and(|args| {
                        args.named_child_count() == 1 && args.named_child(0).map(text) == Some("id")
                    });
            }
        }
    });
    if !tracked {
        return None;
    }
    let scope = enclosing_type(method)?;
    let mut read = None;
    walk(scope, |n| {
        if read.is_none()
            && n.kind() == "invocation_expression"
            && n.child_by_field_name("function")
                .map(text)
                .is_some_and(|f| f.ends_with(".TryGetProperty") || f.ends_with(".GetProperty"))
            && n.child_by_field_name("arguments")
                .and_then(|a| a.named_child(0))
                .map(text)
                == Some(r#""id""#)
            && enclosing_type(n) == Some(scope)
        {
            read = Some(Site::node(file, n));
        }
    });
    read
}

// Accept only an adjacent single declaration. Do not follow a stale local
// across assignments, other statements, lambdas or another block.
fn local_value<'a>(arg: Node<'a>, src: &str) -> Option<Node<'a>> {
    let mut statement = arg;
    loop {
        let parent = statement.parent()?;
        match parent.kind() {
            "block" => break,
            "lambda_expression" | "anonymous_method_expression" => return None,
            _ => statement = parent,
        }
    }
    let prev = statement.prev_named_sibling()?;
    if prev.kind() != "local_declaration_statement" {
        return None;
    }
    let decl = prev.named_child(0)?;
    let var = decl.named_child(1)?;
    if decl.kind() != "variable_declaration"
        || decl.named_child_count() != 2
        || var.kind() != "variable_declarator"
        || src[var.child_by_field_name("name")?.byte_range()] != src[arg.byte_range()]
    {
        return None;
    }
    var.named_child(1)
}

fn payload(arg: Node<'_>, src: &str) -> Option<Payload> {
    let arg = if arg.kind() == "identifier" {
        local_value(arg, src)?
    } else {
        arg
    };
    match arg.kind() {
        "conditional_expression" => Some(Payload::Known(vec![
            fields(arg.child_by_field_name("consequence")?, src)?,
            fields(arg.child_by_field_name("alternative")?, src)?,
        ])),
        "invocation_expression" => {
            let func = &src[arg.child_by_field_name("function")?.byte_range()];
            let (ty, name) = func.split_once('.')?;
            (word(ty) && word(name)).then(|| Payload::Helper(func.into()))
        }
        _ => Some(Payload::Known(vec![fields(arg, src)?])),
    }
}

impl Client {
    pub(super) fn read(&mut self, file: &str, src: &str, root: Node<'_>) {
        walk(root, |node| {
            if node.kind() == "invocation_expression" && !node.has_error() {
                self.invocation(file, src, node);
            }
            if node.kind() == "method_declaration" && modifier(node, src, "static") {
                self.helper(src, node);
            }
        });
    }

    fn helper(&mut self, src: &str, node: Node<'_>) -> Option<()> {
        let body = node.child_by_field_name("body")?;
        if body.kind() != "arrow_expression_clause" {
            return None;
        }
        let keys = fields(body.named_child(0)?, src)?;
        let owner = owner_type(node, src)?;
        let name = &src[node.child_by_field_name("name")?.byte_range()];
        self.helpers.push((format!("{owner}.{name}"), keys));
        Some(())
    }

    fn invocation(&mut self, file: &str, src: &str, node: Node<'_>) -> Option<()> {
        let text = |n: Node<'_>| &src[n.byte_range()];
        let func = text(node.child_by_field_name("function")?);
        let callee = func.rsplit('.').next()?;
        if !word(callee) {
            return None;
        }
        let args = node.child_by_field_name("arguments")?;
        let mut cursor = args.walk();
        let mut values = args
            .named_children(&mut cursor)
            .filter(|n| n.kind() == "argument")
            .map(|a| a.named_child(a.named_child_count().checked_sub(1)?));
        let first = values.next()??;
        let owner = std::iter::successors(node.parent(), |n| n.parent())
            .find(|n| matches!(n.kind(), "method_declaration" | "constructor_declaration"))?;
        let caller = text(owner.child_by_field_name("name")?);
        let ty = owner_type(owner, src)?;
        if func == "JsonSerializer.Serialize" || func.ends_with(".JsonSerializer.Serialize") {
            let keys = fields(first, src)?;
            let camel = naming(owner, values.next().flatten(), src);
            // Keep a possible PascalCase envelope visible under an unknown
            // policy, but do not certify it or a key collision as a match.
            let normalize = camel.unwrap_or(true);
            let count = keys.len();
            let names: Keys = keys
                .into_iter()
                .map(|(k, v)| (if normalize { camel_case(&k) } else { k }, v))
                .collect();
            let camel = camel.filter(|_| count == names.len());
            let missing: Vec<_> = ["method", "params"]
                .into_iter()
                .filter(|k| !names.contains_key(*k))
                .map(str::to_owned)
                .collect();
            if missing.is_empty() {
                let (forwards_method, forwards_payload) = forwarded(owner, first, src, normalize)?;
                self.senders.push(Sender {
                    name: caller.into(),
                    owner: ty.into(),
                    public: exposed(owner, src),
                    at: Site::node(file, node),
                    reply_id_check: if camel.is_some() && !matches!(names.get("id"), Some(None)) {
                        reply_id(file, owner, src)
                    } else {
                        None
                    },
                    camel,
                    forwards_method,
                    forwards_payload,
                });
            } else if missing.len() == 1
                || owner
                    .child_by_field_name("parameters")
                    .and_then(|p| p.named_child(0))
                    .and_then(|p| p.child_by_field_name("name"))
                    .map(text)
                    == Some("method")
            {
                self.incomplete.push((Site::node(file, node), missing));
            }
            return None;
        }
        let target = || Target {
            callee: callee.to_owned(),
            local: (func == callee || func.strip_prefix("this.") == Some(callee))
                .then(|| ty.to_owned()),
        };
        let second = values.next().flatten();
        if first.kind() == "identifier" && owner.kind() == "method_declaration" {
            let parameters = owner.child_by_field_name("parameters")?;
            let mut pc = parameters.walk();
            let mut names = parameters
                .named_children(&mut pc)
                .filter(|p| p.kind() == "parameter")
                .filter_map(|p| p.child_by_field_name("name").map(text));
            let fixed = second.map_or_else(|| Some(Keys::new()), |arg| fields(arg, src));
            if names.next() == Some(text(first))
                && (fixed.is_some() || second.map(text) == names.next())
            {
                self.wraps.push(Wrapper {
                    caller: caller.to_owned(),
                    scope: ty.into(),
                    public: exposed(owner, src),
                    target: target(),
                    fixed,
                });
                return None;
            }
        }
        let mut add = |arg: Node<'_>| {
            let method = text(arg)
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .filter(|s| word(s))
                .unwrap_or_default();
            self.calls.push(Invocation {
                target: target(),
                caller: caller.to_owned(),
                at: Site::node(file, arg),
                method: method.to_owned(),
                payload: match second {
                    Some(n) => payload(n, src).unwrap_or(Payload::Unknown),
                    None => Payload::Known(vec![Keys::new()]),
                },
            });
        };
        if first.kind() == "conditional_expression" {
            add(first.child_by_field_name("consequence")?);
            add(first.child_by_field_name("alternative")?);
        } else {
            add(first);
        }
        Some(())
    }
}

type Bindings<'a> = BTreeMap<(&'a str, Option<&'a str>), Option<&'a Keys>>;

fn lookup<'a>(known: &Bindings<'a>, target: &Target) -> Option<Option<&'a Keys>> {
    let name = target.callee.as_str();
    known.get(&(name, target.local.as_deref())).copied()
}

pub(super) fn calls<'a>(clients: impl Iterator<Item = &'a Client>) -> Option<(Vec<Call>, bool)> {
    let clients: Vec<_> = clients.collect();
    let mut senders = clients.iter().flat_map(|c| &c.senders);
    let sender = senders.next()?;
    if senders.next().is_some() {
        return None;
    }
    let mut known: Bindings<'_> = BTreeMap::new();
    known.insert((&sender.name, Some(&sender.owner)), None);
    if sender.public {
        known.insert((&sender.name, None), None);
    }
    for _ in 0..4 {
        let previous = known.clone();
        for wrapper in clients.iter().flat_map(|c| &c.wraps) {
            if let Some(fixed) = lookup(&previous, &wrapper.target) {
                let keys = fixed.or(wrapper.fixed.as_ref());
                known
                    .entry((&wrapper.caller, Some(&wrapper.scope)))
                    .or_insert(keys);
                if wrapper.public {
                    known.entry((&wrapper.caller, None)).or_insert(keys);
                }
            }
        }
        if known.len() == previous.len() {
            break;
        }
    }
    let mut result = Vec::new();
    for call in clients.iter().flat_map(|c| &c.calls) {
        let Some(fixed) = lookup(&known, &call.target) else {
            continue;
        };
        let fields = if !sender.forwards_payload || sender.camel.is_none() {
            None
        } else if let Some(fixed) = fixed {
            Some(vec![fixed.clone()])
        } else {
            match &call.payload {
                Payload::Known(sets) => Some(sets.clone()),
                Payload::Unknown => None,
                Payload::Helper(name) => {
                    let mut hits = clients
                        .iter()
                        .flat_map(|c| &c.helpers)
                        .filter(|(key, _)| key == name);
                    hits.next()
                        .filter(|_| hits.next().is_none())
                        .map(|(_, keys)| vec![keys.clone()])
                }
            }
        };
        result.push(Call {
            caller: call.caller.clone(),
            method: if sender.forwards_method {
                call.method.clone()
            } else {
                String::new()
            },
            at: call.at.clone(),
            fields,
        });
    }
    Some((result, sender.camel.unwrap_or_default()))
}
