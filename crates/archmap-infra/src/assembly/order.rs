//! The assembly order: one order for any agent that puts the new project together from its planned steps. For each
//! module it lists only what that module takes along (files and functions), how it is used, what to add and take out,
//! the other steps it depends on, and its source's license; it says to read only those files and how to check the
//! result, and how much reading that saves.
use super::{license::License, plan::how_said, take::Take};
use serde_json::Value;
use std::fmt::Write;

/// One planned step and what was worked out for it.
pub struct Module<'a> {
    /// The step in the new project's map.
    pub step: &'a Value,
    /// Where the source repository is on this computer, for the agent to read from.
    pub source_dir: String,
    pub take: &'a Take,
    pub license: Option<&'a License>,
}

/// The order. `files_in_sources` is how many source files there are in all, for the saving.
pub fn write(
    project: &str,
    target: &str,
    modules: &[Module],
    files_in_sources: usize,
    check: &str,
) -> String {
    let mut o = String::new();
    let files: usize = modules.iter().map(|m| m.take.files()).sum();
    let lines: u64 = modules.iter().map(|m| m.take.lines()).sum();
    let _ = writeln!(
        o,
        "【组装单】{project}：用 {} 个现成模块拼新项目。",
        modules.len()
    );
    let _ = writeln!(
        o,
        "【省下多少】Agent 要读 {files} 个文件、约 {lines} 行；来源仓库一共 {files_in_sources} 个源文件。"
    );
    let _ = writeln!(o, "【新项目】{target}");
    let _ = writeln!(
        o,
        "【范围】只读下面列出的文件；需要单子以外的文件，先说明为什么。来源仓库只读，不改。"
    );
    for m in modules {
        let s = |key: &str| m.step[key].as_str().unwrap_or_default().to_owned();
        let from = &m.step["from"];
        let plan = &m.step["plan"];
        let _ = writeln!(o);
        let _ = writeln!(
            o,
            "—— {} {}（{}，来自 {} 的 {}，提交 {}）——",
            s("id"),
            s("title"),
            how_said(plan["how"].as_str().unwrap_or("as_is")),
            from["source"].as_str().unwrap_or_default(),
            from["step"].as_str().unwrap_or_default(),
            from["commit"]
                .as_str()
                .unwrap_or_default()
                .chars()
                .take(10)
                .collect::<String>()
        );
        if !s("what").is_empty() {
            let _ = writeln!(o, "【现在做什么】{}", s("what"));
        }
        let _ = writeln!(o, "【来源】{}", m.source_dir);
        let _ = writeln!(o, "【要带的代码】");
        for (file, functions) in &m.take.functions {
            let names: Vec<&str> = functions.iter().map(|f| f.name.as_str()).collect();
            let _ = writeln!(o, "  - {file}  {}", names.join("、"));
        }
        for gone in &m.take.missing {
            let _ = writeln!(o, "  - {gone}（来源的地图写着，代码里已经找不到）");
        }
        if !m.take.needs.is_empty() {
            let needs: Vec<&str> = m.take.needs.iter().map(String::as_str).collect();
            let _ = writeln!(o, "【依赖】它调用来源里 {} 的函数：一起带来，或者在新项目里换成别的，先说明怎么处理。", needs.join("、"));
        }
        if !m.take.outside.is_empty() {
            let libs: Vec<&str> = m.take.outside.iter().take(12).map(String::as_str).collect();
            let _ = writeln!(o, "【用到的库】{}", libs.join("、"));
        }
        let (add, remove) = (
            plan["add"].as_str().unwrap_or(""),
            plan["remove"].as_str().unwrap_or(""),
        );
        if !add.is_empty() {
            let _ = writeln!(o, "【要加的】{add}");
        }
        if !remove.is_empty() {
            let _ = writeln!(o, "【要删的】{remove}");
        }
        let dropped: Vec<&str> = plan["drop"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        if !dropped.is_empty() {
            let _ = writeln!(
                o,
                "【不要的】{}：不带过来，删掉对它们的调用",
                dropped.join("、")
            );
        }
        match m.license {
            Some(License {
                id: Some(id),
                share_alike,
                ..
            }) => {
                let _ = writeln!(
                    o,
                    "【许可证】{id}{}",
                    if *share_alike {
                        "：要求衍生作品同样开源，新项目的许可证要和它相容，请你确认"
                    } else {
                        ""
                    }
                );
            }
            Some(License { id: None, from, .. }) => {
                let _ = writeln!(o, "【许可证】{from} 没认出来，请自己看");
            }
            None => {
                let _ = writeln!(o, "【许可证】来源仓库里没有找到许可证，请自己确认能不能用");
            }
        }
    }
    let _ = writeln!(o);
    let _ = writeln!(
        o,
        "【做完怎么核对】新项目地图上每一步的代码位置都要在新项目里找得到；运行 {check}，通过才算完成。原样用的保持原来的文件路径和函数名，地图就能认出它已经落地。"
    );
    o.push_str(&crate::i18n::reply_line());
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::facts::Function;
    use serde_json::json;
    use std::collections::{BTreeMap, BTreeSet};

    #[test]
    fn the_order_lists_only_what_each_module_takes_and_what_it_saves() {
        let step = json!({"id": "A1", "title": "PID 控制", "what": "按目标速度算占空比", "code": ["Core/Src/motor.c:pid_update"],
            "from": {"source": "motor-fw", "step": "B3", "commit": "abc1234567890"},
            "plan": {"how": "rework", "add": "加积分限幅", "remove": ""}});
        let f = Function {
            key: "k".into(),
            name: "pid_update".into(),
            file: "Core/Src/motor.c".into(),
            kind: "function".into(),
            line: 10,
            end_line: 49,
            linked: true,
        };
        let take = Take {
            functions: BTreeMap::from([("Core/Src/motor.c".to_owned(), vec![f])]),
            needs: BTreeSet::from(["B5".to_owned()]),
            outside: BTreeSet::from(["HAL_TIM_PWM_Start".to_owned()]),
            missing: vec![],
        };
        let gpl = License {
            id: Some("GPL-3.0-only".into()),
            from: "COPYING".into(),
            share_alike: true,
        };
        let text = write(
            "新板子",
            "D:/work/new-board",
            &[Module {
                step: &step,
                source_dir: "D:/src/motor-fw".into(),
                take: &take,
                license: Some(&gpl),
            }],
            240,
            "archmap check",
        );
        assert!(
            text.contains("Agent 要读 1 个文件、约 40 行；来源仓库一共 240 个源文件"),
            "{text}"
        );
        assert!(text.contains("A1 PID 控制（改造，来自 motor-fw 的 B3，提交 abc1234567）"));
        assert!(text.contains("  - Core/Src/motor.c  pid_update"));
        assert!(text.contains("【依赖】它调用来源里 B5 的函数"));
        assert!(text.contains("【要加的】加积分限幅"));
        assert!(text.contains("GPL-3.0-only：要求衍生作品同样开源"));
        assert!(text.contains("【范围】只读下面列出的文件"));
    }
}
