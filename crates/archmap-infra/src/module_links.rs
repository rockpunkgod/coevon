//! Source-backed interface relationships. Inferred labels never become resolved facts.
use super::{anchors, facts::safe_file, source_code, Workspace};
use archmap_core::{anchor_text::split_anchor, Edge, Fields, MapDocument};
use regex::Regex;
use serde_json::{json, Map, Value};
use std::{cell::OnceCell, collections::HashMap, fs, path::Path, sync::LazyLock};

macro_rules! pattern {
    ($name:ident,$pattern:expr) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| Regex::new($pattern).unwrap());
    };
}
pattern!(
    INIT,
    r"(?i)^MX_\w+|(?:^|_)(?:init|setup|configure|config|begin)(?:_|$)|^(?:init|setup|configure|begin)[A-Z_]|Init$|Setup$|Config$"
);
pattern!(ASSIGN, r"\.init\.\w+\s*=|\.instance\s*=");
pattern!(
    RX,
    r"irqhandler|callback|_isr\b|onmessage|addlistener|\.on\(|\bsubscribe|onreceive|rxcplt|\b\w*_rx\b|getrx|rxfifo"
);
pattern!(
    DECL,
    r"^\s*(?:static\s+|const\s+|auto\s+|inline\s+)*([\w:]+(?:<[^>]*>)?)\s+(\w+)\s*[({]"
);
pattern!(
    CONFIG,
    r"\bentry\s*<|hardwarecontainer|\.instance\s*=|setconfig|set_config|configure|(?:\.|->)init\s*\(|findorexit|\bfind\w*\s*<|device_get_binding|device_dt_get|getdevice|get_device|getservice|get_service|\.lookup\(|\b\w*_init\b|\binit\w*\(|\bconfig\w*\(|\bsetup\w*\(|\bbegin\(|\bopen\(|\bconnect\(|\bregister\w*\(|\bcreate\w*\(|\binstall"
);
pattern!(
    READ,
    r"\breceive|\bread\w*\(|\brecv|\.get\(|\bget_\w+\(|\bload\w*\(|\bfetch|\bquery|\bselect\b|\btake\(|\bwait\w*\(|getvalue"
);
pattern!(
    WRITE,
    r"\btransmit|\bwrite|\bsend|\bpost\(|\bput\(|\.set\w*\(|\bset_\w*\(|\bpublish|\bemit|\bsave|\binsert|\bupdate\b|\bgive|\bnotify|\bstart\w*\(|addtx|\b\w*_tx\b|\boutput"
);
pattern!(QUOTES, r#""(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*'"#);
pattern!(STRINGS, r#""(?:[^"\\]|\\.)*""#);
pattern!(
    IMPORT,
    r#"^\s*(?:from\s+[\w.]+\s+import\b|import\s+[\w.{*]|#\s*include\b|using\s+[\w.]+\s*;|use\s+[\w:]+)|\brequire\s*\(\s*['"]"#
);
const HOW: [&str; 5] = ["收", "读", "写", "配置", "用"];

fn classify(line: &str) -> usize {
    let lower = line.to_lowercase();
    if ASSIGN.is_match(&lower) {
        return 3;
    }
    if RX.is_match(&lower) {
        return 0;
    }
    let declaration = DECL.captures(line).is_some_and(|m| {
        !matches!(
            &m[1],
            "return"
                | "else"
                | "case"
                | "delete"
                | "throw"
                | "new"
                | "co_return"
                | "yield"
                | "await"
                | "goto"
        )
    });
    if declaration || CONFIG.is_match(&lower) {
        3
    } else if READ.is_match(&lower) {
        1
    } else if WRITE.is_match(&lower) {
        2
    } else {
        4
    }
}
fn statement(source: &Source, start: usize, line_number: usize) -> String {
    let window = start.max(line_number.saturating_sub(8));
    let mut head = window;
    let mut depth = 0i32;
    for (k, original) in source.lines(window, line_number - 1).enumerate() {
        let masked = STRINGS.replace_all(original, "\"\"");
        let line = masked
            .split(if source.python { "#" } else { "//" })
            .next()
            .unwrap_or("")
            .trim();
        depth = (depth
            + line
                .chars()
                .map(|c| match c {
                    '(' | '[' => 1,
                    ')' | ']' => -1,
                    _ => 0,
                })
                .sum::<i32>())
        .max(0);
        if depth == 0
            && (line.is_empty()
                || source.python
                || line.ends_with([';', '{', '}', ':'])
                || line.starts_with('#'))
        {
            head = window + k + 1
        }
    }
    source
        .lines(head, line_number)
        .map(str::trim)
        .collect::<Vec<_>>()
        .join(" ")
}
fn searchable_lines(
    lines: std::str::Lines<'_>,
    python: bool,
) -> impl Iterator<Item = (usize, &str)> {
    let mut terminator = None;
    lines.enumerate().filter_map(move |(index, line)| {
        let s = line.trim();
        if let Some(end) = terminator {
            if s.contains(end) {
                terminator = None
            }
            return None;
        }
        let prose = if python {
            terminator = ["\"\"\"", "'''"]
                .into_iter()
                .find(|q| s.matches(q).count() % 2 == 1);
            ["\"\"\"", "'''", "r\"\"\"", "r'''", "f\"\"\""]
                .iter()
                .any(|prefix| s.starts_with(prefix))
        } else {
            if s.split_once("/*")
                .is_some_and(|(_, rest)| !rest.contains("*/"))
            {
                terminator = Some("*/")
            }
            s.starts_with("/*") || s.starts_with("* ") || s.starts_with("*/") || s == "*"
        };
        (!prose
            && !s.is_empty()
            && !["//", "#", "/*", "* "].iter().any(|p| s.starts_with(p))
            && !IMPORT.is_match(line))
        .then_some((index, s))
    })
}
pub(crate) fn contains_token(line: &str, token: &str) -> bool {
    fn part(c: char) -> bool {
        c == '_' || c == '$' || c.is_alphanumeric()
    }
    line.match_indices(token).any(|(offset, text)| {
        !line[..offset].chars().next_back().is_some_and(part)
            && !line[offset + text.len()..].chars().next().is_some_and(part)
    })
}
struct Source {
    text: String,
    line_starts: Vec<usize>,
    python: bool,
    definitions: OnceCell<Vec<source_code::Definition>>,
}
impl Source {
    fn lines(&self, start: usize, end: usize) -> std::str::Lines<'_> {
        let offset = |line: usize| {
            self.line_starts
                .get(line)
                .copied()
                .unwrap_or(self.text.len())
        };
        self.text[offset(start - 1)..offset(end)].lines()
    }

    fn legacy_span(&self, file: &str, symbol: &str) -> Option<&source_code::Definition> {
        let lang = source_code::language(Path::new(file))?;
        let defs = self
            .definitions
            .get_or_init(|| source_code::definitions(&self.text, lang));
        let name = symbol.replace("::", ".");
        let mut parts = name.split('.').filter(|s| !s.is_empty()).rev();
        let base = parts.next()?;
        let candidates = || defs.iter().filter(|d| d.name == base && d.block);
        parts
            .next()
            .and_then(|outer| {
                candidates().find(|d| {
                    defs.iter().any(|scope| {
                        scope.block
                            && scope.name == outer
                            && scope.line <= d.line
                            && d.line <= scope.end
                    })
                })
            })
            .or_else(|| candidates().next())
            .or_else(|| defs.iter().find(|d| d.name == base))
    }
}
fn source<'a>(
    cache: &'a mut HashMap<String, Source>,
    ws: &Workspace,
    file: &str,
) -> Result<Option<&'a Source>, String> {
    if !cache.contains_key(file) {
        let path = safe_file(&ws.source, file)?;
        if !path.is_file() {
            return Ok(None);
        }
        let bytes = fs::read(path).map_err(|e| e.to_string())?;
        let text =
            source_code::normalize_standalone_cr(String::from_utf8_lossy(&bytes)).into_owned();
        let line_starts = std::iter::once(0)
            .chain(text.match_indices('\n').map(|(i, _)| i + 1))
            .collect();
        let filename = file.to_lowercase();
        cache.insert(
            file.into(),
            Source {
                text,
                line_starts,
                python: filename.ends_with(".py") || filename.ends_with(".pyw"),
                definitions: OnceCell::new(),
            },
        );
    }
    Ok(cache.get(file))
}
struct ModuleMatch<'a> {
    id: &'a str,
    tokens: &'a [&'a str],
    best: Option<(usize, String)>,
    count: usize,
}

fn scan(
    source: &Source,
    file: &str,
    start: usize,
    end: usize,
    name: &str,
    modules: &mut [ModuleMatch<'_>],
) {
    let init = INIT.is_match(name);
    let mut active: Vec<_> = modules.iter_mut().collect();
    for (i, s) in searchable_lines(source.lines(start, end), source.python) {
        let filtered = OnceCell::new();
        let score = OnceCell::new();
        active.retain_mut(|module| {
            if !module.tokens.iter().any(|t| contains_token(s, t)) {
                return true;
            }
            let filtered = filtered.get_or_init(|| {
                QUOTES.replace_all(s, |m: &regex::Captures| {
                    let text = &m[0];
                    if text.chars().any(|c| c.is_whitespace() || !c.is_ascii()) {
                        String::from("\"\"")
                    } else {
                        text.to_owned()
                    }
                })
            });
            if matches!(filtered, std::borrow::Cow::Owned(_))
                && !module.tokens.iter().any(|t| contains_token(filtered, t))
            {
                return true;
            }
            let score = *score.get_or_init(|| {
                if init {
                    3
                } else {
                    classify(&statement(source, start, start + i))
                }
            });
            if module.best.as_ref().is_none_or(|(old, _)| score < *old) {
                module.best = Some((score, format!("{file}:{}", start + i)))
            }
            module.count += 1;
            // The legacy scanner stops after this hit for this body, then starts the next body.
            module.count < 12
        });
        if active.is_empty() {
            break;
        }
    }
}
pub fn resolve(doc: &MapDocument, ws: &Workspace, rows: &[Value]) -> Result<Value, String> {
    let mut result = Map::new();
    let mut cache = HashMap::new();
    let tokens: Vec<_> = doc
        .modules
        .iter()
        .map(|m| {
            (
                &m.id,
                m.extra
                    .get("match")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .filter(|s| s.chars().count() >= 3)
                    .collect::<Vec<_>>(),
            )
        })
        .filter(|(_, tokens)| !tokens.is_empty())
        .collect();
    for node in doc.nodes() {
        let mut links = Map::new();
        for item in &node.modules {
            let (module, how) = item.split_once(':').unwrap_or((item, "用"));
            links.insert(module.into(),json!({"how":if how.is_empty(){"用"}else{how},"auto":false,"evidence":"manual","certainty":"resolved"}));
        }
        let anchored = node.extra.contains_key("anchors");
        let has_source = if anchored {
            !rows.is_empty()
        } else {
            node.code
                .iter()
                .any(|code| !split_anchor(code).1.is_empty())
        };
        let available = if has_source { tokens.as_slice() } else { &[] };
        let mut pending: Vec<_> = available
            .iter()
            .filter(|(id, _)| !links.contains_key(id.as_str()))
            .map(|(id, tokens)| ModuleMatch {
                id,
                tokens,
                best: None,
                count: 0,
            })
            .collect();
        if !pending.is_empty() {
            if anchored {
                for row in rows.iter().filter(|r| {
                    r["owner_id"] == node.id
                        && matches!(
                            r["status"].as_str(),
                            Some("verified" | "changed" | "relocated")
                        )
                }) {
                    let location = &row["source"];
                    let Some((file, (lo, hi))) = location["file"].as_str().zip(
                        location["range"]["start_line"]
                            .as_u64()
                            .zip(location["range"]["end_line"].as_u64()),
                    ) else {
                        continue;
                    };
                    let resolved = safe_file(&ws.repo, file)?;
                    let Ok(rel) = resolved.strip_prefix(&ws.source) else {
                        continue;
                    };
                    let rel = rel.to_string_lossy().replace('\\', "/");
                    if lo > 0 && hi >= lo {
                        let Some(source) = source(&mut cache, ws, &rel)? else {
                            continue;
                        };
                        let name = row["candidate"]["symbol"]
                            .as_str()
                            .unwrap_or("")
                            .rsplit('.')
                            .next()
                            .unwrap_or("");
                        scan(source, &rel, lo as usize, hi as usize, name, &mut pending);
                    }
                }
            } else {
                for code in &node.code {
                    let (file, name) = split_anchor(code);
                    if name.is_empty() {
                        continue;
                    }
                    let Some(text) = source(&mut cache, ws, file)? else {
                        continue;
                    };
                    if let Some(span) = text.legacy_span(file, name) {
                        if span.line > 0 && span.end >= span.line {
                            scan(text, file, span.line, span.end, &span.name, &mut pending);
                        }
                    }
                }
            }
        }
        for module in pending {
            if let Some((rank, at)) = module.best {
                links.entry(module.id).or_insert_with(||json!({"how":HOW[rank],"auto":true,"evidence":"adapter","certainty":"inferred","legacy":!node.extra.contains_key("anchors"),"at":at}));
            }
        }
        if !links.is_empty() {
            result.insert(node.id.clone(), Value::Object(links));
        }
    }
    Ok(Value::Object(result))
}
pub fn project(doc: &MapDocument, ws: &Workspace) -> Result<Value, String> {
    // Only anchored step bodies can consume a fact range here. A new file-only module
    // with no match tokens must not launch an indexer just to draw its explicit links.
    let inferred_modules: Vec<_> = doc
        .modules
        .iter()
        .filter(|m| {
            m.extra
                .get("match")
                .and_then(Value::as_array)
                .is_some_and(|items| {
                    items
                        .iter()
                        .filter_map(Value::as_str)
                        .any(|s| s.chars().count() >= 3)
                })
        })
        .collect();
    let needs_ranges = doc.nodes().any(|n| {
        n.extra
            .get("anchors")
            .and_then(Value::as_array)
            .is_some_and(|anchors| anchors.iter().any(|a| a["kind"] == "symbol"))
            && inferred_modules.iter().any(|m| {
                !n.modules
                    .iter()
                    .any(|link| link.split(':').next() == Some(m.id.as_str()))
            })
    });
    if needs_ranges {
        resolve(doc, ws, &anchors::diagnostics(doc, ws)?)
    } else {
        resolve(doc, ws, &[])
    }
}
pub fn edges(doc: &MapDocument, links: &Value) -> Vec<Edge> {
    let mut edges = doc.edges();
    edges.retain(|edge| edge.kind != "uses");
    let mut uses = vec![];
    for node in doc.nodes() {
        let Some(modules) = links[&node.id].as_object() else {
            continue;
        };
        for (module, info) in modules {
            let label = info["how"].as_str().unwrap_or("用");
            let inbound = matches!(label, "读" | "收" | "中断");
            let (from, to) = if inbound {
                (module, &node.id)
            } else {
                (&node.id, module)
            };
            let mut metadata = info.as_object().cloned().unwrap_or_else(Fields::new);
            metadata.remove("how");
            metadata.entry("legacy").or_insert(false.into());
            let mut edge = Edge {
                source: from.clone(),
                target: to.clone(),
                kind: "uses".into(),
                label: label.into(),
                metadata,
                trace_only: false,
            };
            uses.push(edge.clone());
            if label == "用" {
                std::mem::swap(&mut edge.source, &mut edge.target);
                edge.trace_only = true;
                uses.push(edge);
            }
        }
    }
    let position = edges
        .iter()
        .position(|edge| edge.kind == "via")
        .unwrap_or(edges.len());
    edges.splice(position..position, uses);
    edges
}

#[cfg(test)]
mod tests {
    use super::*;
    use archmap_core::{graph::BusinessGraph, Direction};

    #[test]
    fn a_later_body_can_improve_a_match_after_the_hit_limit() {
        let temp = tempfile::tempdir().unwrap();
        let repo = dunce::canonicalize(temp.path()).unwrap();
        let ws = Workspace {
            source: repo.clone(),
            repo,
        };
        let source = format!("def first():\n{}    receive(sensor_bus)\ndef second():\n    write(sensor_bus)\n    subscribe(sensor_bus)\ndef third():\n    read(sensor_bus)",
            "    write(sensor_bus)\n".repeat(12));
        fs::write(ws.source.join("driver.py"), source).unwrap();
        let map = serde_json::from_value(json!({
            "stages": [{"id":"A","nodes":[{"id":"A1","title":"poll","code":[
                "driver.py:first","driver.py:second","driver.py:third"
            ]}]}],
            "modules": [{"id":"bus","name":"Bus","match":["sensor_bus"]}]
        }))
        .unwrap();
        let links = resolve(&map, &ws, &[]).unwrap();
        assert_eq!(links["A1"]["bus"]["how"], "读");
        assert_eq!(links["A1"]["bus"]["at"], "driver.py:19");
    }

    #[test]
    fn preserves_module_relationships_and_line_numbers_with_standalone_cr() {
        let temp = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(temp.path()).unwrap();
        let workspace = Workspace {
            repo: root.clone(),
            source: root.clone(),
        };
        let map = serde_json::from_value(json!({
            "stages": [{"id": "A", "parallel": true, "nodes": [
                {"id": "A1", "title": "Read", "code": ["driver.py:read_input"]},
                {"id": "A2", "title": "Write", "code": ["driver.py:write_output"]}
            ]}],
            "modules": [{"id": "sensor", "name": "Sensor", "match": ["sensor_bus"]}]
        }))
        .unwrap();
        for source in [
            "def read_input():\r    return read(sensor_bus)\rdef write_output():\r    write(sensor_bus)\r",
            "def read_input():\r\n    return read(sensor_bus)\rdef write_output():\n    write(sensor_bus)\r\n",
        ] {
            fs::write(root.join("driver.py"), source).unwrap();
            let links = project(&map, &workspace).unwrap();
            assert_eq!(links["A1"]["sensor"]["how"], "读");
            assert_eq!(links["A1"]["sensor"]["at"], "driver.py:2");
            assert_eq!(links["A2"]["sensor"]["how"], "写");
            assert_eq!(links["A2"]["sensor"]["at"], "driver.py:4");

            let edges = edges(&map, &links);
            let graph = BusinessGraph::new(&edges);
            assert_eq!(graph.trace("sensor", Direction::Down), vec![("A1".into(), 1)]);
            assert_eq!(graph.trace("sensor", Direction::Up), vec![("A2".into(), 1)]);
        }
    }
}
