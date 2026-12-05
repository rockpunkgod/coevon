//! Atomic per-task compare-and-swap, with a host event in the same transaction.
use crate::Coordinator;
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::path::Path;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Source {
    #[serde(rename = "self_report")]
    SelfReport,
    #[serde(rename = "runner")]
    Runner,
    #[serde(rename = "git")]
    Git,
    #[serde(rename = "compiler")]
    Compiler,
    #[serde(rename = "manual")]
    Manual,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Event {
    pub stage_id: String,
    pub role_id: String,
    pub agent: String,
    pub steps: Vec<String>,
    pub source: Source,
    pub kind: String,
    pub payload: serde_json::Value,
}
pub struct Journal(Connection);
impl Journal {
    pub fn open(file: &Path) -> Result<Self, String> {
        let conn = Connection::open(file).map_err(|e| e.to_string())?;
        conn.execute_batch("CREATE TABLE IF NOT EXISTS v31_tasks(task TEXT PRIMARY KEY,rev INTEGER NOT NULL,state TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS v31_activity(task TEXT NOT NULL,seq INTEGER NOT NULL,attempt INTEGER NOT NULL, at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),body TEXT NOT NULL,PRIMARY KEY(task,seq));
        CREATE INDEX IF NOT EXISTS v31_activity_by_kind ON v31_activity(task,json_extract(body,'$.kind'),seq);").map_err(|e|e.to_string())?;
        Ok(Self(conn))
    }
    pub fn load(&self, key: &str) -> Result<Option<(u64, Coordinator)>, String> {
        let row: Option<(u64, String)> = self
            .0
            .query_row(
                "SELECT rev,state FROM v31_tasks WHERE task=?1",
                [key],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        row.map(|(r, s)| {
            serde_json::from_str(&s)
                .map(|state| (r, state))
                .map_err(|e| e.to_string())
        })
        .transpose()
    }
    pub fn save(
        &mut self,
        expected: u64,
        state: &Coordinator,
        event: &Event,
    ) -> Result<u64, String> {
        self.save_events(expected, state, std::slice::from_ref(event))
    }
    pub(crate) fn save_events(
        &mut self,
        expected: u64,
        state: &Coordinator,
        events: &[Event],
    ) -> Result<u64, String> {
        let tx = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| e.to_string())?;
        let id = &state.plan().task;
        let old: Option<u64> = tx
            .query_row("SELECT rev FROM v31_tasks WHERE task=?1", [id], |r| {
                r.get(0)
            })
            .optional()
            .map_err(|e| e.to_string())?;
        if old.unwrap_or(0) != expected {
            return Err("STALE: another writer advanced this task".into());
        }
        let mut seq = expected;
        for event in events {
            seq = seq.checked_add(1).ok_or("revision overflow")?;
            tx.execute(
                "INSERT INTO v31_activity(task,seq,attempt,body) VALUES(?1,?2,?3,?4)",
                params![
                    id,
                    seq,
                    state.attempt(),
                    serde_json::to_string(event).map_err(|e| e.to_string())?
                ],
            )
            .map_err(|e| e.to_string())?;
        }
        let data = serde_json::to_string(state).map_err(|e| e.to_string())?;
        tx.execute("INSERT INTO v31_tasks VALUES(?1,?2,?3) ON CONFLICT(task) DO UPDATE SET rev=excluded.rev,state=excluded.state",params![id,seq,data]).map_err(|e|e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(seq)
    }
}
mod read;
pub use read::LoggedEvent;
mod usage;
pub use usage::StageUsage;
