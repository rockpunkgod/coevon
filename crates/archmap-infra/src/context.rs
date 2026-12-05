//! The exact UTF-8 material attached to a conversation. Only the manifest goes to the window.
use crate::i18n::say;
use archmap_core::MapDocument;
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeSet, HashMap};

pub const LIMIT: usize = 64 * 1024;

#[derive(Serialize)]
pub struct Item {
    kind: &'static str,
    label: String,
    bytes: usize,
    secret: bool,
}

#[derive(Default, Serialize)]
pub struct Manifest {
    pub items: Vec<Item>,
    pub total: usize,
    pub problem: Option<String>,
}

#[derive(Default)]
pub struct Material {
    pub manifest: Manifest,
    text: String,
    pub evidence: Vec<String>,
}

impl Material {
    /// The labels and separators sent to the agent count toward the same byte limit as the bodies.
    pub fn sections(parts: [(&str, String); 3]) -> Result<String, String> {
        let mut material = Self::default();
        for (label, body) in parts {
            material.push(
                "map",
                label.to_owned(),
                format!("\n{label}\n{body}\n"),
                false,
            );
        }
        if let Some(reason) = material.size_problem() {
            return Err(reason);
        }
        Ok(material.text)
    }

    fn size_problem(&self) -> Option<String> {
        (self.manifest.total > LIMIT).then(|| {
            let breakdown = self
                .manifest
                .items
                .iter()
                .map(|item| {
                    say(
                        "context-bytes",
                        &[("label", &item.label), ("bytes", &item.bytes)],
                    )
                })
                .collect::<Vec<_>>()
                .join(&say("list-sep", &[]));
            say(
                "context-what-would-be-sent",
                &[
                    ("total", &self.manifest.total),
                    ("LIMIT", &LIMIT),
                    ("breakdown", &breakdown),
                ],
            )
        })
    }

    fn push(&mut self, kind: &'static str, label: String, body: String, secret: bool) {
        self.manifest.total += body.len();
        if self.manifest.total <= LIMIT {
            self.text.push_str(&body);
        }
        self.manifest.items.push(Item {
            kind,
            label,
            bytes: body.len(),
            secret,
        });
    }

    pub fn for_send(&self, allow_secrets: bool) -> Result<&str, String> {
        if let Some(reason) = &self.manifest.problem {
            return Err(reason.clone());
        }
        if !allow_secrets {
            let names: Vec<_> = self
                .manifest
                .items
                .iter()
                .filter(|i| i.secret)
                .map(|i| i.label.as_str())
                .collect();
            if !names.is_empty() {
                return Err(say(
                    "context-attachment-looks-like-holds",
                    &[("join", &names.join(&say("context-text", &[])))],
                ));
            }
        }
        Ok(&self.text)
    }
}

fn title(node: &Value) -> std::borrow::Cow<'_, str> {
    node["title"]
        .as_str()
        .or_else(|| node["name"].as_str())
        .map_or_else(|| say("context-untitled", &[]).into(), Into::into)
}

pub fn build(
    doc: &MapDocument,
    details: &HashMap<String, Value>,
    steps: &[String],
    files: &[String],
    mut read: impl FnMut(&str) -> Result<String, String>,
) -> Material {
    let mut material = Material::default();
    let mut problems = Vec::new();
    let selected: BTreeSet<_> = steps.iter().map(String::as_str).collect();
    for &id in &selected {
        if let Some(node) = details.get(id) {
            material.push(
                "step",
                format!("{id} {}", title(node)),
                format!("\n上下文 {id}: {node}\n"),
                false,
            );
        } else {
            problems.push(say("context-selected-map-steps-are", &[]).to_owned());
        }
    }
    if !selected.is_empty() {
        let mut neighbors = BTreeSet::new();
        for edge in doc
            .edges()
            .into_iter()
            .filter(|e| !e.trace_only && e.kind != "loop")
        {
            if selected.contains(edge.source.as_str()) {
                neighbors.insert((
                    edge.source.clone(),
                    say("details-downstream", &[]),
                    edge.target.clone(),
                ));
            }
            if selected.contains(edge.target.as_str()) {
                neighbors.insert((edge.target, say("details-upstream", &[]), edge.source));
            }
        }
        for (from, direction, id) in neighbors {
            if let Some(node) = details.get(&id) {
                let label = say(
                    "context-text-2",
                    &[
                        ("from", &from),
                        ("direction", &direction),
                        ("id", &id),
                        ("title", &title(node)),
                    ],
                );
                let body = format!("\n{label}\n");
                material.push("neighbor", label, body, false);
            }
        }
        let facts = doc.criteria(steps);
        for (kind, field, name) in [
            (
                "criteria",
                "criteria",
                say("details-acceptance-criteria", &[]),
            ),
            ("decision", "decisions", say("chat-past-decisions", &[])),
        ] {
            for &id in &selected {
                let value = &facts[id][field];
                if value.is_null()
                    || value.as_object().is_some_and(|v| v.is_empty())
                    || value.as_array().is_some_and(|v| v.is_empty())
                {
                    continue;
                }
                let label = format!("{id} {name}");
                let body = format!("\n{label}：{value}\n");
                material.push(kind, label, body, false);
            }
        }
    }
    let filename = |name: &String| name.rsplit(['/', '\\']).next().unwrap_or(name).to_owned();
    let mut seen = BTreeSet::new();
    let files: Vec<_> = files.iter().filter(|name| seen.insert(*name)).collect();
    let mut counts = HashMap::new();
    for name in &files {
        *counts.entry(filename(name)).or_insert(0) += 1;
    }
    for (index, name) in files.into_iter().enumerate() {
        let mut label = filename(name);
        if counts[&label] > 1 {
            label = say(
                "context-attachment",
                &[("label", &label), ("index", &(index + 1))],
            );
        }
        let body = match read(name) {
            Ok(body) => body,
            Err(error) => {
                problems.push(say(
                    "context-attachment-can-t-be",
                    &[("label", &label), ("error", &error)],
                ));
                material.push("file", label, String::new(), false);
                continue;
            }
        };
        let secret = crate::redact::contains_secret(&body);
        material.evidence.push(format!(
            "宿主已读取 · {name} · {} B · SHA-256 {:x}",
            body.len(),
            Sha256::digest(body.as_bytes())
        ));
        material.push("file", label, format!("\n文件 {name}\n{body}\n"), secret);
    }
    if let Some(reason) = material.size_problem() {
        problems.push(reason);
    }
    if !problems.is_empty() {
        material.manifest.problem = Some(problems.join(&say("group-drawn-end", &[])));
    }
    material
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn selection_has_stable_bytes_and_only_direct_neighbors() {
        let raw = json!({"stages":[{"id":"A","nodes":[
            {"id":"A1","title":"入口"}, {"id":"A2","title":"构建","criteria":{"done":"可靠"}},
            {"id":"A3","title":"发送"},{"id":"A4","title":"归档"}
        ]}],"history":[{"kind":"decision","ids":["A2"],"answer":"沿用原格式"}]});
        let doc = serde_json::from_value(raw.clone()).unwrap();
        let details = raw["stages"][0]["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| (n["id"].as_str().unwrap().into(), n.clone()))
            .collect();
        let make = |id: &str| {
            build(
                &doc,
                &details,
                &[id.into()],
                &["b".into(), "a".into(), "b".into()],
                |name| Ok(format!("内容 {name}")),
            )
        };
        let a = make("A2");
        let b = make("A2");
        let text = a.for_send(false).unwrap();
        assert_eq!(text.as_bytes(), b.for_send(false).unwrap().as_bytes());
        assert_eq!(
            serde_json::to_vec(&a.manifest).unwrap(),
            serde_json::to_vec(&b.manifest).unwrap()
        );
        assert_ne!(text, make("A3").for_send(false).unwrap());
        assert!(text.contains("A1 入口") && text.contains("A3 发送") && !text.contains("A4"));
        assert!(text.contains("可靠") && text.contains("沿用原格式"));
        assert_eq!(
            a.manifest.items.iter().map(|i| i.kind).collect::<Vec<_>>(),
            ["step", "neighbor", "neighbor", "criteria", "decision", "file", "file"]
        );
        assert_eq!(a.manifest.total, text.len());
        assert_eq!(
            a.manifest.items.iter().map(|i| i.bytes).sum::<usize>(),
            text.len()
        );
    }

    #[test]
    fn limit_counts_the_framing_and_refuses_instead_of_truncating() {
        let doc = serde_json::from_value(json!({"stages":[]})).unwrap();
        let files = ["a".into(), "b".into()];
        let overhead = "\n文件 a\n\n".len() * 2;
        let make = |extra: usize| {
            build(&doc, &HashMap::new(), &[], &files, |name| {
                Ok("x".repeat((LIMIT - overhead) / 2 + usize::from(name == "b") * extra))
            })
        };
        assert_eq!(make(0).for_send(false).unwrap().len(), LIMIT);
        let over = make(1);
        assert_eq!(over.manifest.total, LIMIT + 1);
        let error = over.for_send(true).unwrap_err();
        for expected in ["a 32768 字节", "b 32769 字节", "65537 字节"] {
            assert!(error.contains(expected), "{error}");
        }
    }
}
