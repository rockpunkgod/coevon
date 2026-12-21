//! Small, read-only views shared by the CLI and the two-tool MCP profile.
//! A byte ceiling is reproducible across clients. The envelope and any
//! client's tokenizer remain outside this contract.
mod blast;
mod mcp;
mod slice;
pub use mcp::{invoke, tools};

use archmap_core::{anchor_text::split_anchor, MapDocument};
use archmap_infra::{guide, map_code, map_edit, Workspace};
use clap::Args;
use serde::Deserialize;
use serde_json::Value;
use std::path::Path;

pub const DEFAULT: usize = 500;
pub const MIN: usize = 128;
pub const MAX: usize = 8192;

#[derive(Args, Clone, Copy)]
pub struct Page {
    /// Maximum UTF-8 bytes including the trailing newline (128..8192).
    #[arg(long, default_value_t = DEFAULT)]
    pub budget: usize,
    /// Continue with the offset shown by a previous query and the same budget.
    #[arg(long, default_value_t = 0)]
    pub offset: usize,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Op {
    Entry,
    Blast,
    Slice,
    Check,
}

pub struct View<'a> {
    pub path: &'a Path,
    pub bytes: &'a [u8],
    pub ws: &'a Workspace,
    pub doc: &'a MapDocument,
    pub activity_root: Option<&'a Path>,
}

impl View<'_> {
    pub fn run(&self, op: Op, target: &str, page: Page) -> Result<String, String> {
        if !(MIN..=MAX).contains(&page.budget) {
            return Err(format!("--budget {MIN}..{MAX} UTF-8 bytes"));
        }
        if target.len() > 4096 || target.chars().any(char::is_control) {
            return Err("查询太长或含控制字符".into());
        }
        map_edit::check_scope(self.path, Some(&self.ws.repo))?;
        if !self.ws.source.starts_with(&self.ws.repo) {
            return Err("WORKSPACE_MISMATCH".into());
        }
        match op {
            Op::Entry => self.entry(target.trim(), page),
            Op::Blast => self.blast(target.trim(), page),
            Op::Slice => self.slice(target, page),
            Op::Check => self.check(page),
        }
    }

    fn items(&self) -> impl Iterator<Item = Item<'_>> {
        self.doc
            .stages
            .iter()
            .flat_map(|stage| {
                stage.nodes.iter().map(move |n| Item {
                    stage: &stage.id,
                    id: &n.id,
                    title: &n.title,
                    code: &n.code,
                })
            })
            .chain(self.doc.modules.iter().map(|m| Item {
                stage: "",
                id: &m.id,
                title: &m.name,
                code: &m.code,
            }))
    }

    fn entry(&self, target: &str, page: Page) -> Result<String, String> {
        let start = self
            .doc
            .extra
            .get("start")
            .and_then(Value::as_str)
            .filter(|id| self.doc.nodes().any(|n| n.id == *id))
            .or_else(|| {
                self.doc
                    .stages
                    .iter()
                    .filter(|s| s.main)
                    .find_map(|s| s.nodes.first())
                    .map(|n| n.id.as_str())
            })
            .or_else(|| self.doc.nodes().next().map(|n| n.id.as_str()));
        let prefix = map_code::root_of(self.ws);
        if let Some(item) = self.items().find(|i| !target.is_empty() && i.id == target) {
            return page.format(
                &format!("# entry {} {} | {}", item.id, item.title, item.code.len()),
                item.code
                    .iter()
                    .map(|anchor| map_code::in_repo(&prefix, anchor))
                    .collect(),
                &command("blast", item.id),
            );
        }
        let mut rows = vec![];
        if target.is_empty() {
            for stage in &self.doc.stages {
                if let Some(node) = stage.nodes.first() {
                    rows.push(format!(
                        "{} {}  {}  ({})",
                        stage.id,
                        stage.name,
                        node.id,
                        stage.nodes.len()
                    ));
                }
            }
            for m in &self.doc.modules {
                rows.push(format!("+ {} {}", m.id, m.name));
            }
        } else {
            let needle = target.replace('\\', "/").to_lowercase();
            let exact = self.items().any(|i| i.stage == target);
            for item in self.items() {
                let whole =
                    item.stage == target || !exact && item.title.to_lowercase().contains(&needle);
                if whole && item.code.is_empty() {
                    rows.push(format!("{} {}", item.id, item.title));
                }
                for code in item.code {
                    let name = map_code::in_repo(&prefix, code);
                    if whole || !exact && name.to_lowercase().contains(&needle) {
                        rows.push(format!("{} {}  {}", item.id, item.title, name));
                    }
                }
            }
            if rows.is_empty() {
                return Err("地图没有匹配项，试试 coevon entry 或 coevon blast <符号>".into());
            }
        }
        let hint = if target.is_empty() {
            start
        } else {
            rows.first().and_then(|s| s.split_whitespace().next())
        };
        let head = if target.is_empty() {
            let total = self.doc.nodes().count();
            format!(
                "# {} | start {} | {total} {}",
                self.doc.project,
                start.unwrap_or("-"),
                if total == 1 { "step" } else { "steps" }
            )
        } else {
            format!("# entry {target} | {}", rows.len())
        };
        let hint = hint.map_or_else(
            || "next: coevon first-map".into(),
            |id| command("blast", id),
        );
        page.format(&head, rows, &hint)
    }

    fn check(&self, page: Page) -> Result<String, String> {
        let d = guide::diagnose(self.doc, self.ws, self.path, self.bytes)?;
        let mut rows = vec![];
        let num = |k: &str| d[k].as_u64().unwrap_or_default();
        for e in d["entries"].as_array().into_iter().flatten() {
            if e["code"] == "matched" {
                continue;
            }
            rows.push(format!(
                "{} {}:{} {}",
                e["code"].as_str().unwrap_or("?"),
                e["at"]["file"].as_str().unwrap_or("-"),
                e["at"]["line"],
                e["subject"].as_str().unwrap_or("")
            ));
        }
        let partial = d["truncated"] == true
            || d["coverage"]["limited"] == true
            || d["coverage"]["skipped"].as_u64().unwrap_or_default() > 0
            || d["incompleteImpacts"]
                .as_array()
                .is_some_and(|a| !a.is_empty());
        page.format(
            &format!(
                "# static | {} errors {} review {} matched {} http{}",
                num("errors"),
                num("review"),
                num("passed"),
                num("matchedHttp"),
                if partial { " | partial" } else { "" }
            ),
            rows,
            "next: coevon diagnose",
        )
    }
}

#[derive(Clone, Copy)]
struct Item<'a> {
    stage: &'a str,
    id: &'a str,
    title: &'a str,
    code: &'a [String],
}

impl Item<'_> {
    fn files<'a>(&'a self, root: &'a str) -> impl Iterator<Item = String> + 'a {
        self.code
            .iter()
            .map(move |a| map_code::in_repo(root, split_anchor(a).0))
    }
}

fn command(op: &str, arg: &str) -> String {
    if arg.len() <= 100
        && !arg.starts_with('-')
        && arg
            .chars()
            .all(|c| c.is_alphanumeric() || "_./:-".contains(c))
    {
        format!("next: coevon {op} {arg}")
    } else {
        format!("next: coevon {op} <target>")
    }
}

pub fn clean(text: &str) -> String {
    text.replace(
        |c: char| c.is_control() || matches!(c, '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}'),
        " ",
    )
}

pub fn clip(s: &str, cap: usize) -> String {
    if s.len() <= cap {
        s.to_string()
    } else {
        format!(
            "{}…",
            &s[..s.floor_char_boundary(cap.saturating_sub('…'.len_utf8()))]
        )
    }
}

impl Page {
    fn format(&self, title: &str, rows: Vec<String>, hint: &str) -> Result<String, String> {
        self.window(title, rows.len(), rows.into_iter().skip(self.offset), hint)
    }

    fn window(
        &self,
        title: &str,
        total: usize,
        rows: impl Iterator<Item = String>,
        hint: &str,
    ) -> Result<String, String> {
        if self.offset > 0 && self.offset >= total {
            return Err("--offset 超出结果范围".into());
        }
        let mut out = clip(&clean(title), self.budget / 3);
        out.push('\n');
        let mut next = self.offset;
        let tail = |pos: usize| {
            let mut t = format!("+{} | --offset {pos}", total - pos);
            if hint.len() <= self.budget / 5 {
                t.push('\n');
                t.push_str(hint);
            }
            t
        };
        for row in rows {
            let footer = if next + 1 < total {
                tail(next + 1).len()
            } else {
                0
            };
            let room = self.budget.saturating_sub(out.len() + footer + 2);
            if (room == 0 || row.len() > room) && next > self.offset {
                break;
            }
            out.push_str(&clip(&clean(&row), room));
            out.push('\n');
            next += 1;
        }
        if next < total {
            out.push_str(&tail(next));
        } else if out.len() + hint.len() < self.budget {
            out.push_str(hint);
        } else {
            out.pop();
        }
        debug_assert!(out.len() < self.budget);
        Ok(out)
    }
}
