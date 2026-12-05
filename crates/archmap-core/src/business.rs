//! A proposal preserves business intent until a person freezes a dispatch. It never mutates a map.
use crate::{
    team::{profile, Ownership},
    MapDocument,
};
use serde::{Deserialize, Serialize};

use std::{collections::BTreeSet, path::Path};

#[derive(Clone, Copy, Default, Deserialize, Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum MapAction {
    #[default]
    None,
    Evidence,
    Update,
    AcceptBaseline,
}
impl MapAction {
    pub fn writes(self) -> bool {
        matches!(self, Self::Update | Self::AcceptBaseline)
    }
}
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BusinessWork {
    pub role: String,
    pub title: String,
    pub detail: String,
    pub targets: Vec<String>,
    #[serde(default)]
    pub map_action: MapAction,
}
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq, Eq)]
pub struct BusinessProposal {
    pub goal: String,
    pub journey: Vec<String>,
    pub acceptance: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub alternatives: Vec<String>,
    pub work: Vec<BusinessWork>,
}
const NOTICE:&str="只应用已确认的候选。另需接受的新基线会先展示给用户确认。没有对应提交时无需填写 last_verified_commit。";
fn context(
    doc: &MapDocument,
    repo: &Path,
    map: &Path,
) -> Result<(BTreeSet<String>, Option<String>), String> {
    let team = profile(doc, None)?;
    let roles = team["roles"].as_array().ok_or("无角色")?;
    let owner = match map.strip_prefix(repo) {
        Ok(rel) => Some(
            Ownership::from_map(doc)?
                .owner(&rel.to_string_lossy())
                .to_owned(),
        ),
        Err(_) => roles
            .iter()
            .find(|r| r["accepts"].is_string())
            .and_then(|r| r["id"].as_str())
            .map(str::to_owned),
    };
    Ok((
        roles
            .iter()
            .filter_map(|r| r["id"].as_str().map(str::to_owned))
            .collect(),
        owner,
    ))
}
impl BusinessProposal {
    pub fn parse(reply: &str, doc: &MapDocument, repo: &Path, map: &Path) -> Result<Self, String> {
        let text = reply.trim();
        let fenced = text
            .strip_prefix("\x60\x60\x60json\n")
            .or_else(|| text.strip_prefix("\x60\x60\x60\n"))
            .and_then(|s| s.strip_suffix("\x60\x60\x60"));
        let mut result: Self = serde_json::from_str(fenced.unwrap_or(text))
            .map_err(|e| format!("业务方案格式无效：{e}"))?;
        let (roles, owner) = context(doc, repo, map)?;
        let ids = doc
            .nodes()
            .map(|n| n.id.as_str())
            .chain(doc.modules.iter().map(|m| m.id.as_str()))
            .collect::<BTreeSet<_>>();
        let nonempty = |a: &[String]| !a.is_empty() && a.iter().all(|s| !s.trim().is_empty());
        if result.goal.trim().is_empty()
            || !nonempty(&result.journey)
            || !nonempty(&result.acceptance)
            || result.work.is_empty()
        {
            return Err("缺少业务目标、使用流程、验收条件或派工项".into());
        }
        for w in &mut result.work {
            if !roles.contains(&w.role)
                || w.title.trim().is_empty()
                || w.detail.trim().is_empty()
                || w.targets.iter().any(|s| !ids.contains(s.as_str()))
            {
                return Err("方案中有无效角色、派工说明或目标编号".into());
            }
            if w.map_action.writes() {
                w.role = owner
                    .as_ref()
                    .ok_or("项目没有负责此地图写入的角色")?
                    .clone();
            }
            if w.map_action == MapAction::AcceptBaseline && !w.detail.ends_with(NOTICE) {
                w.detail.push('\n');
                w.detail.push_str(NOTICE);
            }
        }
        Ok(result)
    }
    pub fn instructions(doc: &MapDocument, repo: &Path, map: &Path) -> Result<String, String> {
        let (roles, owner) = context(doc, repo, map)?;
        let ids = doc
            .nodes()
            .map(|n| (&n.id, &n.title))
            .chain(doc.modules.iter().map(|m| (&m.id, &m.name)))
            .collect::<Vec<_>>();
        Ok(format!("把业务需求拆成可审核、可派工的方案。以需求人的语言写明目标、使用流程和可检验结果。保留用户约束。可用角色 {}，地图写入角色 {}，现有业务编号/名称 {}。只输出一个 JSON 对象，键为 goal(文字)、journey(文字列表)、acceptance(文字列表)、alternatives(可选做法及其取舍，没有时为空列表)、work(工作项列表)。每个工作项均含 role、title、detail、targets（现有编号列表，纯前端或暂未映射工作可留空）和 mapAction（none、evidence、update、acceptBaseline）。地图更新或显式接受基线独立成项。实施者可附 evidence。",serde_json::to_string(&roles).unwrap(),owner.as_deref().unwrap_or("无"),serde_json::to_string(&ids).unwrap()))
    }
    pub fn preview(&self) -> String {
        let numbered = |rows: &[String]| {
            rows.iter()
                .enumerate()
                .map(|(i, s)| format!("{}. {s}", i + 1))
                .collect::<Vec<_>>()
                .join("\n")
        };
        format!(
            "{}\n\n使用流程\n{}\n\n业务验收\n{}",
            self.goal,
            numbered(&self.journey),
            numbered(&self.acceptance)
        )
    }
    pub fn work_note(&self, request: &str, index: usize) -> Option<String> {
        let w = self.work.get(index)?;
        let scope = match w.map_action {
            MapAction::None => "本项不写地图结构或锚点基线。",
            MapAction::Evidence => "在本项交付中附可核验的地图候选和依据，不写地图结构或锚点基线。",
            MapAction::Update => "按本项已确认的范围更新地图结构。",
            MapAction::AcceptBaseline => "仅应用已确认的锚点候选。另需接受的新基线须先展示给用户。",
        };
        Some(format!(
            "用户需求：{request}\n{}\n\n本项交付：{}\n{}\n地图操作范围：{scope}",
            self.preview(),
            w.title,
            w.detail
        ))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};
    #[test]
    fn ordinary_frontend_work_and_explicit_map_changes_remain_distinct() {
        let doc: MapDocument = serde_json::from_value(
            json!({"project":"Order","stages":[{"id":"A","nodes":[{"id":"A1","title":"Create"}]}]}),
        )
        .unwrap();
        let mut src = json!({"goal":"下单后查看订单","journey":["查看订单"],"acceptance":["确认订单可见"],"work":[
   {"role":"backend","title":"代码","detail":"保留证据","targets":[],"mapAction":"evidence"},
   {"role":"backend","title":"接受基线","detail":"更新已确认项","targets":["A1"],"mapAction":"acceptBaseline"}]});
        let parse = |v: &Value| {
            BusinessProposal::parse(
                &v.to_string(),
                &doc,
                Path::new("project"),
                Path::new("project/docs/arch-map.json"),
            )
        };
        let valid = parse(&src).unwrap();
        assert_eq!(valid.work[0].role, "backend");
        assert_eq!(valid.work[1].role, "design");
        assert!(valid.work[1].detail.ends_with(NOTICE));
        assert!(valid
            .work_note("业务请求", 0)
            .unwrap()
            .contains("不写地图结构"));
        src["work"][0]["targets"] = json!(["A404"]);
        assert!(parse(&src).is_err());
    }
}
