use super::text;
use archmap_core::MapDocument;
use serde_json::Value;
use std::fmt::Write;
fn items(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}
fn join(v: &Value, q: bool) -> String {
    items(v)
        .map(|x| {
            if q {
                format!("\x60{}\x60", text(x))
            } else {
                text(x).into()
            }
        })
        .collect::<Vec<_>>()
        .join("、")
}
fn label<'a>(raw: &'a Value, list: &str, key: &'a str) -> &'a str {
    items(&raw[list])
        .find(|v| v["id"] == key)
        .and_then(|v| v["label"].as_str())
        .unwrap_or(key)
}
pub(super) fn render(doc: &MapDocument, raw: &Value) -> Result<String, String> {
    let mut out = String::new();
    writeln!(out, "# {} 架构地图\n", text(&raw["project"])).unwrap();
    let exe = text(&raw["tool"]);
    writeln!(out,"> 由 \x60docs/arch-map.json\x60 生成（\x60\"{exe}\" build\x60），对应代码 {}。不要手改本文件。\n",text(&raw["version"])).unwrap();
    if let Some(s) = raw["summary"].as_str().filter(|s| !s.is_empty()) {
        writeln!(out, "{s}\n").unwrap();
    }
    writeln!(out,"用户在架构地图页面上选出要优化的步骤、一段流程或接口模块，复制“改动单”（可能是多条的改动清单）交给 Agent。改动单里有编号（如 \x60C10\x60、\x60C6–C14\x60、模块 \x60usart3\x60）、动作、目标和代码位置。").unwrap();
    writeln!(out,"收到后先运行 \x60\"{exe}\" where <编号>\x60 看这一段，\x60impact <编号>\x60 看会波及哪里；改完运行 \x60touched\x60 列出动到的步骤和模块，在回复里写明编号；流程变了就改 \x60docs/arch-map.json\x60 再 \x60build\x60，最后 \x60record\x60。\n").unwrap();
    let team = &raw["resolved"]["team"];
    let owners = &team["owners"];
    let labels = crate::lookup::role_labels(doc)?;
    writeln!(
        out,
        "## 分工\n\n{}。只改自己负责的文件，别人的部分写成改动单交过去。\n",
        format!("{}。{}", text(&team["source"]), text(&team["note"])).trim_end_matches('。')
    )
    .unwrap();
    let by_role = |role: &Value, shared: bool| {
        owners
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(_, ids)| {
                if shared {
                    items(ids).skip(1).any(|id| id == role)
                } else {
                    ids.get(0) == Some(role)
                }
            })
            .map(|(id, _)| id.as_str())
            .collect::<Vec<_>>()
    };
    for r in items(&team["roles"]) {
        // The division names the job, the agent and the model it runs.
        let model = r["model"]
            .as_str()
            .filter(|m| !m.trim().is_empty())
            .unwrap_or_else(|| {
                archmap_core::team::default_model(r["agent"].as_str().unwrap_or(""))
            });
        let runs = if model.is_empty() {
            text(&r["agent_name"]).to_string()
        } else {
            format!("{} · {}", text(&r["agent_name"]), model.trim())
        };
        write!(
            out,
            "- **{}（{}）**：{}",
            text(&r["label"]),
            runs,
            text(&r["duty"])
        )
        .unwrap();
        if let Some(s) = r["brief"].as_str().filter(|s| !s.is_empty()) {
            write!(out, "交接和验收标准见 \x60{s}\x60。").unwrap();
        }
        write!(out, "\n  - 负责的文件：{}", join(&r["owns"], true)).unwrap();
        if !join(&r["except"], true).is_empty() {
            write!(out, "，不含 {}", join(&r["except"], true)).unwrap();
        }
        out.push('。');
        let mine = by_role(&r["id"], false);
        let shared = by_role(&r["id"], true);
        if mine.len() * 2 > owners.as_object().map_or(0, |v| v.len()) {
            out.push_str("按代码位置，下面没列出的步骤和模块都归它。")
        } else if !mine.is_empty() {
            write!(out, "按代码位置归它：{}。", mine.join("、")).unwrap();
        }
        if !shared.is_empty() {
            write!(out, "{} 也有一部分代码归它。", shared.join("、")).unwrap();
        }
        out.push('\n');
    }
    writeln!(out, "- **用户**：{}\n", text(&team["user"])).unwrap();
    if doc.stages.iter().any(|s| s.main) {
        out.push_str("## 主路\n\n\x60\x60\x60\n");
        let mut chain = vec![];
        for s in items(&raw["stages"]).filter(|s| s["main"] == true) {
            chain.push(format!(
                "{} {}（{}）",
                text(&s["id"]),
                text(&s["name"]),
                label(raw, "lanes", text(&s["lane"]))
            ));
            if let Some(h) = s["handoff"].as_str().filter(|s| !s.is_empty()) {
                chain.push(format!("──{h}──▶"));
            }
        }
        writeln!(out, "{}", chain.join(" ")).unwrap();
        for (k, name) in [("loops", "回路"), ("links", "连接")] {
            for v in items(&raw[k]) {
                writeln!(
                    out,
                    "{name} {} → {}：{}",
                    text(&v["from"]),
                    text(&v["to"]),
                    text(&v["label"])
                )
                .unwrap();
            }
        }
        for v in items(&raw["exits"]) {
            writeln!(
                out,
                "出口 {} → {}：{}",
                text(&v["from"]),
                text(&v["label"]),
                text(&v["note"])
            )
            .unwrap();
        }
        out.push_str("\x60\x60\x60\n\n");
    }
    for (stage, s) in doc.stages.iter().zip(items(&raw["stages"])) {
        let sys = text(&s["system"]);
        let system = items(&raw["systems"])
            .find(|i| i["id"] == sys)
            .map(|i| format!("{} · ", i["label"].as_str().unwrap_or(sys)))
            .unwrap_or_default();
        writeln!(
            out,
            "## {} {}（{system}{} · {}）\n",
            stage.id,
            stage.name,
            label(raw, "lanes", text(&s["lane"])),
            if stage.main { "主路" } else { "旁路" }
        )
        .unwrap();
        let mut meta = vec![];
        if let Some(w) = s["where"].as_str().filter(|s| !s.is_empty()) {
            meta.push(w.into())
        }
        if let Some(st) = s["states"].as_str().filter(|s| !s.is_empty()) {
            meta.push(format!("状态：{st}"))
        }
        if !meta.is_empty() {
            writeln!(out, "{}。\n", meta.join("。")).unwrap();
        }
        for n in &stage.nodes {
            if let Some(g) = n
                .extra
                .get("group")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
            {
                writeln!(out, "**{g}**\n").unwrap();
            }
            let v = crate::lookup::node(doc, stage, n, owners, &labels, &raw["resolved"]["links"]);
            if let Some((_, body)) = v.split_once('\n') {
                out.push('#');
                out.push_str(body);
            }
        }
    }
    if !doc.modules.is_empty() {
        out.push_str("## 接口模块\n\n");
        let mut groups = Vec::new();
        for m in &doc.modules {
            let g = m
                .extra
                .get("group")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .unwrap_or("其他");
            if !groups.contains(&g) {
                groups.push(g);
            }
        }
        for g in groups {
            writeln!(out, "### {g}\n").unwrap();
            for m in doc.modules.iter().filter(|m| {
                m.extra
                    .get("group")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                    .unwrap_or("其他")
                    == g
            }) {
                out.push_str("##");
                out.push_str(&crate::lookup::module(doc, m, &raw["resolved"]["links"]));
            }
        }
    }
    if items(&raw["excluded_functions"]).next().is_some() {
        out.push_str("## 不属于流程的函数\n\n");
        for v in items(&raw["excluded_functions"]) {
            writeln!(out, "- {}", text(v)).unwrap();
        }
        out.push('\n');
    }
    if let Some(r) = raw["retired"].as_object().filter(|o| !o.is_empty()) {
        out.push_str("## 退役的编号\n\n");
        for (k, v) in r {
            writeln!(out, "- {k}：{}", text(v)).unwrap();
        }
        out.push('\n');
    }
    if !doc.history.is_empty() {
        out.push_str("## 最近改动\n\n");
        for v in doc.history.iter().rev().take(15) {
            write!(
                out,
                "- {} {}：{}",
                text(&v["at"]),
                join(&v["ids"], false),
                text(&v["note"])
            )
            .unwrap();
            if let Some(r) = v["rev"].as_str().filter(|s| !s.is_empty()) {
                write!(out, "（{r}）").unwrap();
            }
            out.push('\n');
        }
    }
    Ok(format!("{}\n", out.trim_end()))
}
