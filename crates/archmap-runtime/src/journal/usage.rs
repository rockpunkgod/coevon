use super::Journal;
use crate::limits::{LimitReached, RunLimits};
use archmap_infra::agents::RunUsage;
use rusqlite::{params, OptionalExtension};
use serde::Deserialize;
use std::collections::{btree_map::Entry, BTreeMap};

#[derive(Default)]
pub struct StageUsage {
    pub usage: RunUsage,
    pub wall_ms: u64,
}

impl Journal {
    /// Reads only completed invocations, independent of the window's current journal page.
    pub fn stage_usage(
        &self,
        task: &str,
        attempt: Option<u64>,
        stage: Option<&str>,
    ) -> Result<BTreeMap<String, StageUsage>, String> {
        #[derive(Deserialize)]
        struct Recorded {
            #[serde(flatten)]
            usage: RunUsage,
            #[serde(default)]
            wall_ms: Option<u64>,
        }
        let mut stmt = self.0.prepare(
            "SELECT json_extract(body,'$.stage_id'), json_extract(body,'$.payload') FROM v31_activity
             WHERE task=?1 AND json_extract(body,'$.kind')='usage' AND json_extract(body,'$.source')='runner'
             AND (?2 IS NULL OR attempt=?2) AND (?3 IS NULL OR json_extract(body,'$.stage_id')=?3)"
        ).map_err(|e| e.to_string())?;
        let mut rows = stmt
            .query(params![task, attempt, stage])
            .map_err(|e| e.to_string())?;
        let mut totals = BTreeMap::<String, StageUsage>::new();
        while let Some(row) = rows.next().map_err(|e| e.to_string())? {
            let id = row.get(0).map_err(|e| e.to_string())?;
            let raw: String = row.get(1).map_err(|e| e.to_string())?;
            let Recorded { usage, wall_ms } =
                serde_json::from_str(&raw).map_err(|e| e.to_string())?;
            let wall_ms = wall_ms.unwrap_or_else(|| usage.seconds.saturating_mul(1000));
            match totals.entry(id) {
                Entry::Vacant(slot) => {
                    slot.insert(StageUsage { usage, wall_ms });
                }
                Entry::Occupied(mut slot) => {
                    let total = slot.get_mut();
                    total.usage.add(usage);
                    total.wall_ms = total.wall_ms.saturating_add(wall_ms);
                }
            }
        }
        Ok(totals)
    }

    pub fn retry_limits(
        &self,
        task: &str,
        stage: &str,
        attempt: u64,
    ) -> Result<Option<RunLimits>, String> {
        let raw: Option<String> = self.0.query_row(
            "SELECT coalesce(json_extract(body,'$.payload.limits'),'{}') FROM v31_activity
             WHERE task=?1 AND json_extract(body,'$.kind')='stage_limits' AND json_extract(body,'$.source')='manual'
             AND json_extract(body,'$.stage_id')=?2 AND attempt<=?3 ORDER BY seq DESC LIMIT 1",
            params![task,stage,attempt], |row| row.get(0)
        ).optional().map_err(|e| e.to_string())?;
        raw.map(|s| serde_json::from_str(&s).map_err(|e| e.to_string()))
            .transpose()
    }

    /// Why the task was sent back, oldest first, with the round that each reason opened.
    pub fn retry_reasons(&self, task: &str) -> Result<Vec<(u64, String)>, String> {
        let mut stmt = self
            .0
            .prepare(
                "SELECT attempt, json_extract(body,'$.payload.reason') FROM v31_activity
             WHERE task=?1 AND json_extract(body,'$.kind')='retry' AND json_extract(body,'$.source')='manual'
             AND json_type(body,'$.payload.reason')='text' ORDER BY seq",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([task], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<_, _>>().map_err(|e| e.to_string())
    }

    pub fn reached_limit(
        &self,
        task: &str,
        attempt: u64,
    ) -> Result<Option<(String, LimitReached)>, String> {
        let row: Option<(String,String)> = self.0.query_row(
            "SELECT json_extract(body,'$.stage_id'), json_extract(body,'$.payload') FROM v31_activity
             WHERE task=?1 AND json_extract(body,'$.kind')='limit_reached' AND json_extract(body,'$.source')='runner'
             AND attempt=?2 ORDER BY seq DESC LIMIT 1", params![task,attempt], |r| Ok((r.get(0)?, r.get(1)?))
        ).optional().map_err(|e| e.to_string())?;
        row.map(|(id, raw)| Ok((id, serde_json::from_str(&raw).map_err(|e| e.to_string())?)))
            .transpose()
    }
}
