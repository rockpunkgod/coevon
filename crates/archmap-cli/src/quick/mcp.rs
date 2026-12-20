use super::{clean, clip, Op, Page, View, Workspace, DEFAULT, MAX, MIN};
use serde_json::{json, Value};
use std::path::Path;

pub fn tools() -> Value {
    let mut schema = json!({"type":"object","additionalProperties":false,"properties":{
        "budget":{"type":"integer","minimum":MIN,"maximum":MAX,"default":DEFAULT},
        "offset":{"type":"integer","minimum":0}
    }});
    let check = json!({"name":"coevon_check","description":"Static checks. No execution. Budget in UTF-8 bytes.","inputSchema":schema});
    schema["properties"]["op"] = json!({"type":"string","enum":["entry","blast","slice"]});
    schema["properties"]["target"] = json!({"type":"string","maxLength":4096});
    schema["required"] = json!(["op"]);
    json!({"tools":[{"name":"coevon_query","description":"Entry, blast ID/file/symbol, slice path:line-line. Budget in UTF-8 bytes.","inputSchema":schema},check]})
}

pub fn invoke(path: &Path, repo: &Path, root: Option<&Path>, name: &str, args: &Value) -> Value {
    let mut limit = DEFAULT;
    let mut run = || -> Result<String, String> {
        let empty = serde_json::Map::new();
        let invalid = "参数与工具定义不符";
        let fields = if args.is_null() {
            &empty
        } else {
            args.as_object().ok_or(invalid)?
        };
        let number = |k: &str, default: usize| match fields.get(k) {
            None => Ok(default),
            Some(v) => v
                .as_u64()
                .and_then(|n| usize::try_from(n).ok())
                .ok_or(invalid),
        };
        let budget = number("budget", DEFAULT)?;
        if !(MIN..=MAX).contains(&budget) {
            return Err(invalid.into());
        }
        limit = budget;
        let page = Page {
            budget,
            offset: number("offset", 0)?,
        };
        let query = name == "coevon_query";
        if fields.keys().any(|k| {
            !matches!(k.as_str(), "budget" | "offset")
                && !(query && matches!(k.as_str(), "op" | "target"))
        }) {
            return Err(invalid.into());
        }
        let op = if query {
            match args["op"].as_str() {
                Some("entry") => Op::Entry,
                Some("blast") => Op::Blast,
                Some("slice") => Op::Slice,
                _ => return Err(invalid.into()),
            }
        } else {
            Op::Check
        };
        let target = match fields.get("target") {
            Some(v) => v.as_str().ok_or(invalid)?,
            None if matches!(op, Op::Entry | Op::Check) => "",
            None => return Err(invalid.into()),
        };
        let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        let doc = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        let ws = Workspace::bind(path, &doc, Some(repo))?;
        View {
            path,
            bytes: &bytes,
            doc: &doc,
            ws: &ws,
            activity_root: root,
        }
        .run(op, target, page)
    };
    match run() {
        Ok(text) => json!({"content":[{"type":"text","text":text}]}),
        Err(e) => json!({"isError":true,"content":[{"type":"text","text":clip(&clean(&e),limit)}]}),
    }
}
