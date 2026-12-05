use super::*;
use archmap_infra::i18n::say;
use archmap_infra::worktree::EXTERNAL_MAP;

impl TaskHost {
    pub(super) fn external_request(
        &self,
        assignment: &Assignment,
        map_work: Option<&MapWork>,
        prompt: &mut String,
    ) -> Result<Option<(String, tempfile::NamedTempFile)>, String> {
        if !assignment.files.contains(EXTERNAL_MAP) {
            return Ok(None);
        }
        if self.work.map.starts_with(&self.work.repo) {
            return Err(say("external-external-map-mark-doesn", &[]));
        }
        let bytes = fs::read(&self.work.map).map_err(|e| e.to_string())?;
        if map_work.is_none() && bytes.len() > 256 * 1024 {
            return Err(say("external-external-map-over-material", &[]));
        }
        let revision = map_edit::revision(&self.work.map, &bytes)?;
        if map_work.is_some_and(|w| w.kind == MapKind::Fix) {
            prompt.push_str("\n请返回 JSON 对象，delivery 填交付说明，map_steps 以步骤编号为键。更新填保留原编号的完整步骤对象，删除填非空去向说明。宿主会更新任务副本并记录退役编号。");
        } else {
            prompt.push_str("\n对已授权的外置地图副本使用 RFC 7396 JSON Merge Patch；数组提供完整新值，空对象表示无改动。禁止改变 repo、root、schema 的绑定。只返回一个具有 delivery（非空交付说明）与 map_merge_patch（对象）字段的 JSON 对象。宿主只会更新任务副本。\n");
            if map_work.is_none() {
                let map: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
                prompt.push_str(&map.to_string());
            }
        }
        use std::io::Write;
        let mut before =
            tempfile::NamedTempFile::new_in(&self.folder).map_err(|e| e.to_string())?;
        before
            .write_all(&bytes)
            .and_then(|_| before.flush())
            .map_err(|e| e.to_string())?;
        Ok(Some((revision, before)))
    }

    pub(super) fn apply_external_response(
        &self,
        revision: &str,
        raw: &str,
        map_work: Option<&MapWork>,
    ) -> Result<String, String> {
        if raw.len() > 1024 * 1024 {
            return Err(say("external-external-map-delivery-over", &[]));
        }
        let reply: Value = serde_json::from_str(raw.trim())
            .map_err(|e| say("external-external-map-delivery-s", &[("e", &e)]))?;
        let note = reply["delivery"]
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .ok_or(say("external-external-map-delivery-s-2", &[]))?;
        let fix = map_work.filter(|w| w.kind == MapKind::Fix);
        let field = if fix.is_some() {
            "map_steps"
        } else {
            "map_merge_patch"
        };
        let patch = reply[field]
            .as_object()
            .ok_or(say("external-external-map-delivery-missing", &[]))?;
        if fix.is_none()
            && ["repo", "root", "schema"]
                .iter()
                .any(|k| patch.contains_key(*k))
        {
            return Err(say("external-external-map-patch-can", &[]));
        }
        if patch.is_empty() {
            let bytes = fs::read(&self.work.map).map_err(|e| e.to_string())?;
            if map_edit::revision(&self.work.map, &bytes)? != revision {
                return Err(say("external-external-map-copy-changed", &[]));
            }
        } else {
            map_edit::mutate(
                &self.work.map,
                Some(&self.work.repo),
                Some(revision),
                |map| {
                    if let Some(work) = fix {
                        work.apply_steps(map, patch)?;
                    } else {
                        merge_patch(map, &reply[field]);
                    }
                    serde_json::from_value::<archmap_core::MapDocument>(map.clone())
                        .map(|_| ())
                        .map_err(|e| e.to_string())
                },
                |_| Ok(()),
            )?;
        }
        Ok(note.to_owned())
    }
}

fn merge_patch(target: &mut Value, patch: &Value) {
    let Some(fields) = patch.as_object() else {
        *target = patch.clone();
        return;
    };
    if !target.is_object() {
        *target = json!({});
    }
    let object = target.as_object_mut().expect("object initialized above");
    for (key, value) in fields {
        if value.is_null() {
            object.remove(key);
        } else {
            merge_patch(object.entry(key).or_insert(Value::Null), value);
        }
    }
}
