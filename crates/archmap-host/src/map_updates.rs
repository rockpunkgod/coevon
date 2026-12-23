//! A map update an agent handed in beside the open map, read as soon as it appears and shown as items the person takes or
//! leaves. Nothing reaches the map without them: an item is taken only if it adds no problem the map check did not already
//! report. The update file goes away only after the person has decided something and nothing is left to decide: an agent
//! that has just copied the map, and not yet changed it, keeps its copy. The order that asks an agent for an update is
//! written here too, so it names the right files.
use crate::project::Project;
use archmap_core::MapDocument;
use archmap_infra::i18n::say;
use archmap_infra::{check, map_edit, map_update};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::PathBuf,
};

#[derive(Default)]
pub struct Updates {
    /// The map this update belongs to; another map starts over.
    map: PathBuf,
    /// The update file as last read, by its content.
    seen: Option<String>,
    proposed: Option<Value>,
    problem: Option<String>,
    /// Items worked out for this revision of the map.
    items: Vec<map_update::Item>,
    revision: String,
    /// Items the person left, and items the check would not let in, with why.
    left: BTreeSet<String>,
    refused: BTreeMap<String, String>,
    /// Whether the person has taken or left anything of this update yet.
    acted: bool,
}

/// The problems the map check reports for a map, as text.
fn problems(map: &Value, p: &Project) -> Result<BTreeSet<String>, String> {
    let doc: MapDocument = serde_json::from_value(map.clone()).map_err(|e| {
        eprintln!("map update: {e}");
        say("map-updates-map-update-agent-handed", &[]).to_owned()
    })?;
    Ok(check::problems(&doc, &p.repo, &p.source)?
        .into_iter()
        .map(|p| p.text)
        .collect())
}

impl Updates {
    /// Reads the update file again when its content changed, and works the items out again when the map changed.
    pub fn poll(&mut self, project: Option<&Project>) {
        let Some(p) = project else {
            *self = Self::default();
            return;
        };
        if self.map != p.path {
            *self = Self {
                map: p.path.clone(),
                ..Self::default()
            };
        }
        let path = map_update::proposal_path(&p.path);
        let Ok(raw) = fs::read(&path) else {
            if self.seen.is_some() {
                *self = Self {
                    map: p.path.clone(),
                    ..Self::default()
                };
            }
            return;
        };
        let digest = format!("{:x}", Sha256::digest(&raw));
        if self.seen.as_ref() != Some(&digest) {
            self.seen = Some(digest);
            self.left.clear();
            self.refused.clear();
            self.acted = false;
            self.revision.clear();
            (self.proposed, self.problem) = match read(&raw, p) {
                Ok(v) => (Some(v), None),
                Err(e) => (None, Some(e)),
            };
        }
        if self.revision != p.revision {
            self.revision = p.revision.clone();
            self.items = match (&self.proposed, fs::read(&p.path)) {
                (Some(proposed), Ok(raw)) => serde_json::from_slice(&raw)
                    .map(|current| map_update::items(&current, proposed))
                    .unwrap_or_default(),
                _ => Vec::new(),
            };
        }
    }

    pub fn view(&self) -> Value {
        if self.seen.is_none() {
            return Value::Null;
        }
        let items: Vec<Value> = self
            .items
            .iter()
            .filter(|i| !self.left.contains(&i.key))
            .map(|i| {
                json!({
                    "key": i.key, "kind": i.kind, "title": i.title, "before": i.before, "after": i.after,
                    "refused": self.refused.get(&i.key),
                })
            })
            .collect();
        json!({"items": items, "problem": self.problem})
    }

    /// Takes these items (with none named, all of them) into the map. Says which the check refused.
    pub fn take(&mut self, p: &Project, keys: &[String]) -> Result<(), String> {
        let proposed = self
            .proposed
            .clone()
            .ok_or(say("map-updates-no-map-update-waiting", &[]))?;
        let keys: Vec<String> = if keys.is_empty() {
            self.items
                .iter()
                .map(|i| i.key.clone())
                .filter(|k| !self.left.contains(k))
                .collect()
        } else {
            keys.to_vec()
        };
        // Tried again, an item says why only if it is refused again.
        for key in &keys {
            self.refused.remove(key);
        }
        let mut refused = Vec::new();
        map_edit::mutate(
            &p.path,
            Some(&p.repo),
            Some(&p.revision),
            |doc| {
                let before = problems(doc, p)?;
                // Most updates go in whole: one check for all of it, since on a map with anchors each check reads the
                // code again. Only when that adds a problem is each item checked alone, to say which one.
                let mut whole = doc.clone();
                if map_update::take_all(&mut whole, &proposed, &keys, &|_| Ok(())).is_empty()
                    && problems(&whole, p)?.is_subset(&before)
                {
                    *doc = whole;
                    return Ok(());
                }
                let allowed = |next: &Value| -> Result<(), String> {
                    let new: Vec<String> =
                        problems(next, p)?.difference(&before).cloned().collect();
                    match new.first() {
                        None => Ok(()),
                        Some(first) => Err(say(
                            "map-updates-after-accepting-map-check",
                            &[("first", &first)],
                        )),
                    }
                };
                refused = map_update::take_all(doc, &proposed, &keys, &allowed);
                Ok(())
            },
            |_| Ok(()),
        )?;
        for (key, why) in refused {
            self.refused.insert(key, why);
        }
        self.acted = true;
        // The map changed, so the items are worked out again on the next turn.
        self.revision.clear();
        Ok(())
    }

    /// Leaves these items out (with none named, the whole update).
    pub fn leave(&mut self, p: &Project, keys: &[String]) {
        if keys.is_empty() {
            self.discard(p);
            return;
        }
        self.left.extend(keys.iter().cloned());
        self.acted = true;
    }

    /// Once the person has decided something and nothing is left to decide, the update file goes away. An update nobody
    /// has acted on stays, even with nothing in it: an agent that has just copied the map is about to change the copy.
    pub fn settle(&mut self, p: &Project) {
        if self.acted
            && self.proposed.is_some()
            && !self.revision.is_empty()
            && self.items.iter().all(|i| self.left.contains(&i.key))
        {
            self.discard(p);
        }
    }

    fn discard(&mut self, p: &Project) {
        let _ = fs::remove_file(map_update::proposal_path(&p.path));
        *self = Self {
            map: p.path.clone(),
            ..Self::default()
        };
    }
}

/// The update file, read and checked: it must be a map that passes the map check by itself.
fn read(raw: &[u8], p: &Project) -> Result<Value, String> {
    let map: Value = serde_json::from_slice(raw).map_err(|e| {
        eprintln!("map update: {e}");
        say(
            "map-updates-map-update-agent-handed-2",
            &[("line", &e.line())],
        )
    })?;
    if !map.get("stages").is_some_and(Value::is_array) {
        return Err(say("map-updates-what-agent-handed-in", &[]));
    }
    let found = problems(&map, p)?;
    if let Some(first) = found.iter().next() {
        return Err(say(
            "map-updates-map-update-agent-handed-3",
            &[("found_count", &found.len()), ("first", &first)],
        ));
    }
    Ok(map)
}

/// The order that asks any agent to improve the open map and hand the result in beside it.
pub fn order(p: &Project) -> Result<String, String> {
    let cli = std::env::current_exe()
        .ok()
        .and_then(|exe| {
            exe.parent()
                .map(|d| d.join(format!("coevon{}", std::env::consts::EXE_SUFFIX)))
        })
        .filter(|c| c.is_file())
        .map_or_else(|| "coevon".to_owned(), |c| format!("\"{}\"", c.display()));
    let update = map_update::proposal_path(&p.path);
    let first = p.doc.extra.contains_key("draft");
    let guide = crate::project::maps::section("json 结构")?;
    Ok(format!(
        "【改动位置】整张地图（{project} 架构地图{kind}）
【要做的】在这张地图的基础上把它改好，让第一次看这个项目的人看得懂：
  - 段和步骤起{naming}名，十个字以内，用这一块在业务上做的事来叫；
  - 每一步写“现在怎么做”（what）：一两句，写出条件和例外；段写清 where（在哪）和 handoff（交给下一段的东西）；
  - 分得不合理的段合并或拆开，步骤放到该在的段，按执行顺序排；主路上的段标 main: true；
  - 补段之间的交接（links）、回路（loops）、出口（exits）；接口模块起好名字，写清做什么。
【不能做的】
  - 不改源代码；
  - 不编没有代码的步骤：每一步的 code 都必须是代码里真实存在的位置（文件:函数，或 文件:类.方法）；
  - 保留每一步原来的第一个代码位置，Coevon 靠它认出这一步；
  - 不改 history、retired、draft、team 和 rules（改了也不会被采用）。
【怎么交】
  1. 把地图 \"{map}\" 复制成 \"{update}\"，只在副本上改，不要动原地图；
  2. 改完运行 {cli} --map \"{update}\" --repo \"{repo}\" check，直到显示“结构检查通过”；
  3. 告诉用户改好了。Coevon 会把改动列成一条条，由用户决定要哪些。
【代码在】\"{repo}\"
【地图写法】
{guide}",
        project = p.doc.project,
        naming = if archmap_infra::i18n::current() == "zh-CN" { "中文" } else { "" },
        kind = if first { "，由代码推出的草图" } else { "" },
        map = p.path.display(),
        update = update.display(),
        repo = p.repo.display(),
    ) + &archmap_infra::i18n::reply_line())
}
