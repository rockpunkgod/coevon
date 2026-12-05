use super::*;
use archmap_infra::i18n::say;

pub const MAP_CHECK: &str = "地图核对";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MapKind {
    Draft,
    Fix,
}

impl MapKind {
    pub fn duplicate(self) -> String {
        match self {
            Self::Draft => say("map-work-there-s-already-map", &[]),
            Self::Fix => say("map-work-there-s-already-map-2", &[]),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MapWork {
    pub kind: MapKind,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<String>,
}

impl MapWork {
    pub fn title(&self) -> String {
        match self.kind {
            MapKind::Draft => say("map-work-draw-architecture-map", &[]),
            MapKind::Fix => say(
                "map-work-update-map-match-code",
                &[("steps_count", &self.steps.len())],
            ),
        }
    }

    /// An external repair names each changed node. A retirement supplies its destination as text.
    /// Apply replacements in place so a partial answer cannot replace the entire stages array.
    pub(super) fn apply_steps(
        &self,
        map: &mut Value,
        changes: &serde_json::Map<String, Value>,
    ) -> Result<(), String> {
        let mut remaining: BTreeSet<_> = changes.keys().map(String::as_str).collect();
        if !remaining
            .iter()
            .all(|id| self.steps.iter().any(|step| step == id))
        {
            return Err(say("map-work-delivery-includes-steps-outside", &[]));
        }
        let mut retired = BTreeMap::new();
        for stage in map["stages"]
            .as_array_mut()
            .ok_or(say("map-work-map-has-no-stages", &[]))?
        {
            let Some(nodes) = stage.get_mut("nodes").and_then(Value::as_array_mut) else {
                continue;
            };
            for node in nodes.iter_mut() {
                let id = node["id"]
                    .as_str()
                    .ok_or(say("map-work-step-has-no-id", &[]))?;
                let Some(change) = changes.get(id) else {
                    continue;
                };
                remaining.remove(id);
                if let Some(reason) = change.as_str().filter(|s| !s.trim().is_empty()) {
                    retired.insert(id.to_owned(), reason);
                    *node = Value::Null;
                } else if change.is_object() && change["id"] == id {
                    *node = change.clone();
                } else {
                    return Err(say("map-work-fixing-map-must-keep", &[]));
                }
            }
            nodes.retain(|n| !n.is_null());
        }
        if !remaining.is_empty() {
            return Err(say("map-work-step-change-no-longer", &[]));
        }
        for (id, reason) in retired {
            if map["retired"].is_null() {
                map["retired"] = json!({});
            }
            map["retired"]
                .as_object_mut()
                .ok_or(say("map-work-map-s-retirement-record", &[]))?
                .insert(id, reason.into());
        }
        Ok(())
    }

    pub(super) fn check_fix(&self, mut original: Value, candidate: &Value) -> Result<(), String> {
        let mut changes = serde_json::Map::new();
        for node in candidate["stages"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|s| s["nodes"].as_array().into_iter().flatten())
        {
            if let Some(id) = node["id"]
                .as_str()
                .filter(|id| self.steps.iter().any(|s| s == id))
            {
                changes.insert(id.to_owned(), node.clone());
            }
        }
        for id in &self.steps {
            if !changes.contains_key(id) {
                let why = candidate["retired"][id]
                    .as_str()
                    .filter(|s| !s.trim().is_empty())
                    .ok_or(say("map-work-deleted-step-must-move", &[]))?;
                changes.insert(id.clone(), why.into());
            }
        }
        self.apply_steps(&mut original, &changes)?;
        if original != *candidate {
            return Err(say("map-work-map-fix-goes-beyond", &[]));
        }
        Ok(())
    }
}
