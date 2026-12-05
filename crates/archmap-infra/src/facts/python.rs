//! Native Python definitions and versioned structural identities. The serializer
//! here belongs to the pinned RustPython AST model; it is never compared to a
//! token-v1 CPython ast.dump digest. Future serializer changes need a new version.
use regex::Regex;
use rustpython_ast::{self as ast, text_size::TextRange, Fold, Ranged, Stmt, Visitor};
use rustpython_parser::{lexer, Mode, Parse, Tok};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    convert::Infallible,
    fmt::{Debug, Write},
    sync::LazyLock,
};

pub const VERSION: &str = "rustpython-ast-v1";
static DIRECTIVE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:type:\s*|noqa\b|fmt:|pragma\b|pylint:|ruff:|pyright:|mypy:|nosec\b|(?:-\*-\s*)?coding[:=]|clang-format\s+(?:on|off)\b|go:|@formatter:(?:on|off)\b)|\b(?:NOLINT(?:NEXTLINE|BEGIN|END)?\b|IWYU\s+pragma:)").unwrap()
});
static ENCODING: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?m)^[\t\x0c ]*\#.*?coding[:=][ \t]*([-_.a-zA-Z0-9]+)").unwrap());

fn decode(bytes: &[u8]) -> Option<String> {
    let bom = bytes.starts_with(b"\xef\xbb\xbf");
    let raw = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    let lines: Vec<_> = raw.splitn(3, |b| *b == b'\n').take(2).collect();
    let first = String::from_utf8_lossy(lines.first().copied().unwrap_or_default());
    let declaration = |s: &str| {
        ENCODING
            .captures(s)
            .map(|c| c[1].to_ascii_lowercase().replace('_', "-"))
    };
    let cookie = declaration(&first).or_else(|| {
        let f = first.trim_start();
        if f.is_empty() || f.starts_with('#') {
            lines
                .get(1)
                .and_then(|line| declaration(&String::from_utf8_lossy(line)))
        } else {
            None
        }
    });
    let decoded = match cookie.as_deref() {
        None | Some("utf-8" | "utf8" | "utf-8-sig") => std::str::from_utf8(raw).ok()?.to_owned(),
        Some("latin-1" | "latin1" | "iso-8859-1" | "iso-latin-1") if !bom => {
            raw.iter().map(|&x| char::from(x)).collect()
        }
        Some("ascii" | "us-ascii") if !bom && raw.is_ascii() => {
            String::from_utf8(raw.to_vec()).ok()?
        }
        _ => return None,
    };
    Some(decoded.replace("\r\n", "\n").replace('\r', "\n"))
}

struct Erase;
impl Fold<TextRange> for Erase {
    type TargetU = ();
    type Error = Infallible;
    type UserContext = ();
    fn will_map_user(&mut self, _: &TextRange) {}
    fn map_user(&mut self, _: TextRange, _: ()) -> Result<(), Infallible> {
        Ok(())
    }
}

struct HashStream(Sha256);
impl Write for HashStream {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.0.update(s.as_bytes());
        Ok(())
    }
}
fn digest(domain: &str, data: &impl Debug) -> String {
    let mut stream = HashStream(Sha256::new());
    write!(&mut stream, "{VERSION}\0python\0{domain}\0{data:?}")
        .expect("digest writer cannot fail");
    format!("sha256:{:x}", stream.0.finalize())
}
struct StmtOffsets(Vec<usize>);
impl Visitor for StmtOffsets {
    fn visit_stmt(&mut self, s: Stmt) {
        self.0.push(s.start().to_usize());
        self.generic_visit_stmt(s);
    }
}
struct Normalizer {
    lines: Vec<usize>,
    comments: Vec<(usize, String)>,
    scope: Vec<String>,
    output: Vec<Value>,
}
impl Normalizer {
    fn line(&self, offset: usize) -> usize {
        self.lines.partition_point(|&v| v <= offset)
    }
    fn visit_def(&mut self, node: Stmt) {
        let mut head = node.clone();
        let (name, kind, body, decorators) = match &mut head {
            Stmt::FunctionDef(d) => (
                d.name.to_string(),
                "function",
                std::mem::take(&mut d.body),
                &d.decorator_list,
            ),
            Stmt::AsyncFunctionDef(d) => (
                d.name.to_string(),
                "function",
                std::mem::take(&mut d.body),
                &d.decorator_list,
            ),
            Stmt::ClassDef(d) => (
                d.name.to_string(),
                "class",
                std::mem::take(&mut d.body),
                &d.decorator_list,
            ),
            _ => unreachable!(),
        };
        let begin = decorators
            .iter()
            .map(|d| d.start().to_usize())
            .fold(node.start().to_usize(), usize::min);
        let first = self.line(begin);
        let last = self.line(node.end().to_usize().saturating_sub(1));
        let mut stmt_lines = StmtOffsets(vec![]);
        stmt_lines.visit_stmt(node);
        let mut statement_rows: Vec<_> =
            stmt_lines.0.into_iter().map(|pos| self.line(pos)).collect();
        statement_rows.sort_unstable();
        let active: Vec<_> = self
            .comments
            .iter()
            .filter(|(row, _)| *row >= first && *row <= last)
            .map(|(row, text)| (statement_rows.partition_point(|v| v <= row), text))
            .collect();
        let mut normalized = Erase.fold_stmt(head).unwrap();
        let signature_hash = digest("signature", &normalized);
        match &mut normalized {
            Stmt::ClassDef(d) => d.name = ast::Identifier::new(""),
            Stmt::FunctionDef(d) => d.name = ast::Identifier::new(""),
            Stmt::AsyncFunctionDef(d) => d.name = ast::Identifier::new(""),
            _ => unreachable!(),
        }
        let shape_hash = digest("shape", &normalized);
        let statements: Vec<_> = body
            .iter()
            .cloned()
            .map(|s| Erase.fold_stmt(s).unwrap())
            .collect();
        let body_hash = digest("body", &(statements, active));
        self.scope.push(name);
        self.output.push(json!({"qualified_name":self.scope.join("."),"kind":kind,"language":"python","evidence":"adapter",
            "range":{"start_line":first,"end_line":last},"signature_hash":signature_hash,"shape_hash":shape_hash,"body_hash":body_hash,"hash_version":VERSION}));
        for stmt in body {
            self.visit_stmt(stmt)
        }
        self.scope.pop();
    }
}
impl Visitor for Normalizer {
    fn visit_stmt(&mut self, n: Stmt) {
        match n {
            Stmt::FunctionDef(_) | Stmt::AsyncFunctionDef(_) | Stmt::ClassDef(_) => {
                self.visit_def(n)
            }
            _ => self.generic_visit_stmt(n),
        }
    }
}
/// (definitions, complete). Unavailable encoding or parser coverage never yields a verified empty file.
pub fn definitions(bytes: &[u8]) -> Result<(Vec<Value>, bool), String> {
    let Some(source) = decode(bytes) else {
        return Ok((vec![], false));
    };
    let Ok(suite) = ast::Suite::parse(&source, "<source>") else {
        return Ok((vec![], false));
    };
    let mut n = Normalizer {
        lines: std::iter::once(0)
            .chain(source.match_indices('\n').map(|(i, _)| i + 1))
            .collect(),
        comments: vec![],
        scope: vec![],
        output: vec![],
    };
    for item in lexer::lex(&source, Mode::Module) {
        match item {
            Ok((Tok::Comment(text), range))
                if DIRECTIVE.is_match(text.trim_start_matches(['#', ' '])) =>
            {
                n.comments.push((n.line(range.start().to_usize()), text));
            }
            Err(_) => return Ok((vec![], false)),
            _ => {}
        }
    }
    for stmt in suite {
        n.visit_stmt(stmt)
    }
    Ok((n.output, true))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directives_attach_to_statements_not_blank_lines() {
        let def = |s: &str| {
            definitions(s.as_bytes())
                .unwrap()
                .0
                .into_iter()
                .next()
                .unwrap()
        };
        let a = def("def f():\n  x=1 # noqa\n  return x\n");
        let b = def("def f():\n\n  x = 0x1 # noqa\n  return x\n");
        let c = def("def f():\n  x=1\n  return x # noqa\n");
        assert_eq!(a["body_hash"], b["body_hash"]);
        assert_ne!(a["body_hash"], c["body_hash"]);
        assert_eq!(a["signature_hash"], c["signature_hash"]);
        assert_eq!(a["hash_version"], VERSION);
    }

    #[test]
    fn unsupported_source_is_not_certified_as_empty() {
        assert!(!definitions(b"# coding: unsupported\nx=1").unwrap().1);
        assert!(!definitions(b"def f(:").unwrap().1);
        assert!(definitions(b"\n# comment\na = 1").unwrap().1);
    }
}
