use super::{Event, Journal};
use rusqlite::{params, Connection, OpenFlags, OptionalExtension};
use std::path::Path;
#[derive(Debug, Clone)]
pub struct LoggedEvent {
    pub seq: u64,
    pub attempt: u64,
    pub at: String,
    pub event: Event,
}
impl Journal {
    pub(crate) fn latest_host_stage_payload(
        &self,
        task: &str,
        attempt: u64,
        stage: &str,
        source: &str,
        kind: &str,
    ) -> Result<Option<serde_json::Value>, String> {
        let payload: Option<String> = self.0.query_row(
            "SELECT json_extract(body,'$.payload') FROM v31_activity WHERE task=?1 AND attempt=?2 AND json_extract(body,'$.stage_id')=?3 AND json_extract(body,'$.source')=?4 AND json_extract(body,'$.kind')=?5 ORDER BY seq DESC LIMIT 1",
            params![task, attempt, stage, source, kind], |row| row.get(0),
        ).optional().map_err(|e| e.to_string())?;
        payload
            .map(|raw| serde_json::from_str(&raw).map_err(|e| e.to_string()))
            .transpose()
    }
    pub fn board_links(
        &self,
        task: &str,
    ) -> Result<std::collections::BTreeSet<crate::run_host::BoardLink>, String> {
        let mut statement=self.0.prepare("SELECT json_extract(body,'$.payload.references') FROM v31_activity WHERE task=?1 AND json_extract(body,'$.kind')='external_references' AND json_extract(body,'$.source')='manual'").map_err(|e|e.to_string())?;
        let values = statement
            .query_map([task], |row| row.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        let mut links = std::collections::BTreeSet::new();
        for value in values {
            links.extend(
                serde_json::from_str::<Vec<crate::run_host::BoardLink>>(
                    &value.map_err(|e| e.to_string())?,
                )
                .map_err(|e| e.to_string())?,
            );
        }
        Ok(links)
    }
    pub fn open_readonly(path: &Path) -> Result<Self, String> {
        Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map(Self)
            .map_err(|e| e.to_string())
    }
    /// A later display event cannot undo a completed fast-forward.
    pub fn merged(&self, task: &str) -> Result<Option<Event>, String> {
        self.integration_event(task, false)
    }
    /// Latest Git integration outcome, including a successful revert.
    pub fn terminal(&self, task: &str) -> Result<Option<Event>, String> {
        self.integration_event(task, true)
    }
    fn integration_event(
        &self,
        task: &str,
        include_reverted: bool,
    ) -> Result<Option<Event>, String> {
        let body:Option<String>=self.0.query_row(
            "SELECT body FROM v31_activity WHERE task=?1 AND json_extract(body,'$.source')='git'
            AND (json_extract(body,'$.kind') IN ('merged','merged_with_warning','external_map_applied')
                 OR (?2 AND json_extract(body,'$.kind')='merge_reverted')) ORDER BY seq DESC LIMIT 1",
            params![task, include_reverted], |r|r.get(0)).optional().map_err(|e|e.to_string())?;
        body.map(|raw| serde_json::from_str(&raw).map_err(|e| e.to_string()))
            .transpose()
    }
    pub(crate) fn was_committed_only(&self, task: &str) -> Result<bool, String> {
        self.0.query_row(
            "SELECT EXISTS(SELECT 1 FROM v31_activity WHERE task=?1
             AND json_extract(body,'$.source')='git' AND json_extract(body,'$.kind')='committed_only')",
            [task], |r| r.get(0)).map_err(|e|e.to_string())
    }
    /// Only a validated confirmation carries a candidate commit. Refusals and
    /// incomplete form submissions cannot hide an interrupted fast-forward.
    pub(crate) fn requested_revert(
        &self,
        task: &str,
        commit: &str,
    ) -> Result<Option<String>, String> {
        self.0.query_row(
            "SELECT json_extract(body,'$.payload.revert') FROM v31_activity WHERE task=?1
             AND json_extract(body,'$.source')='manual' AND json_extract(body,'$.kind')='revert_requested'
             AND json_extract(body,'$.payload.commit')=?2 AND json_type(body,'$.payload.revert')='text'
             ORDER BY seq DESC LIMIT 1",
            params![task, commit], |r| r.get(0)).optional().map_err(|e|e.to_string())
    }
    pub fn has_merge_reverted(&self, task: &str) -> Result<bool, String> {
        self.0
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM v31_activity WHERE task=?1
                 AND json_extract(body,'$.kind')='merge_reverted'
                 AND json_extract(body,'$.source')='git')",
                [task],
                |row| row.get(0),
            )
            .map_err(|e| e.to_string())
    }
    /// Timestamp of the highest-sequence event, without loading its body.
    pub fn latest_event_at(&self, task: &str) -> Result<Option<String>, String> {
        self.0
            .query_row(
                "SELECT at FROM v31_activity WHERE task=?1 ORDER BY seq DESC LIMIT 1",
                [task],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())
    }
    /// Newest first; exclusive sequence cursor permits loading older pages without duplicates.
    pub fn events(
        &self,
        task: &str,
        before: Option<u64>,
        limit: usize,
    ) -> Result<Vec<LoggedEvent>, String> {
        self.page_rows(task, before, limit, false)
    }
    /// Ascending sequence order from an exclusive cursor, for a previous or oldest page.
    pub fn events_after(
        &self,
        task: &str,
        after: Option<u64>,
        limit: usize,
    ) -> Result<Vec<LoggedEvent>, String> {
        self.page_rows(task, after, limit, true)
    }
    fn page_rows(
        &self,
        task: &str,
        cursor: Option<u64>,
        limit: usize,
        ascending: bool,
    ) -> Result<Vec<LoggedEvent>, String> {
        let sql = match (ascending, cursor.is_some()) {
            (true, true) => {
                "SELECT seq,attempt,at,body FROM v31_activity WHERE task=?1 AND seq>?2 ORDER BY seq ASC LIMIT ?3"
            }
            (false, true) => {
                "SELECT seq,attempt,at,body FROM v31_activity WHERE task=?1 AND seq<?2 ORDER BY seq DESC LIMIT ?3"
            }
            (true, false) => {
                "SELECT seq,attempt,at,body FROM v31_activity WHERE task=?1 ORDER BY seq ASC LIMIT ?3"
            }
            (false, false) => {
                "SELECT seq,attempt,at,body FROM v31_activity WHERE task=?1 ORDER BY seq DESC LIMIT ?3"
            }
        };
        let mut stmt = self.0.prepare(sql).map_err(|e| e.to_string())?;
        let mut rows = stmt
            .query(params![task, cursor, limit.min(1000)])
            .map_err(|e| e.to_string())?;
        let mut events = vec![];
        while let Some(row) = rows.next().map_err(|e| e.to_string())? {
            let body: String = row.get(3).map_err(|e| e.to_string())?;
            events.push(LoggedEvent {
                seq: row.get(0).map_err(|e| e.to_string())?,
                attempt: row.get(1).map_err(|e| e.to_string())?,
                at: row.get(2).map_err(|e| e.to_string())?,
                event: serde_json::from_str(&body).map_err(|e| e.to_string())?,
            })
        }
        Ok(events)
    }
    /// Where a page starts: how many entries are newer than its first one, and how many there are in all.
    pub fn position(&self, task: &str, first: Option<u64>) -> Result<(u64, u64), String> {
        let (newer, total): (i64, i64) = self
            .0
            .query_row(
                "SELECT (SELECT COUNT(*) FROM v31_activity WHERE task=?1 AND seq>?2),(SELECT COUNT(*) FROM v31_activity WHERE task=?1)",
                params![task, first],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .map_err(|e| e.to_string())?;
        Ok((newer.max(0) as u64, total.max(0) as u64))
    }
    pub fn sequence_bounds(&self, task: &str) -> Result<(Option<u64>, Option<u64>), String> {
        self.0.query_row("SELECT (SELECT seq FROM v31_activity WHERE task=?1 ORDER BY seq LIMIT 1),(SELECT seq FROM v31_activity WHERE task=?1 ORDER BY seq DESC LIMIT 1)",
                         [task], |r| Ok((r.get(0)?,r.get(1)?))).map_err(|e|e.to_string())
    }
    pub fn last_unmerged_outcome(&self, task: &str, attempt: u64) -> Result<Option<Event>, String> {
        let body:Option<String>=self.0.query_row("SELECT body FROM v31_activity WHERE task=?1 AND attempt=?2 AND json_extract(body,'$.source')='git' AND json_extract(body,'$.kind') IN ('committed_only','merge_refused') ORDER BY seq DESC LIMIT 1",
                params![task,attempt],|r|r.get(0)).optional().map_err(|e|e.to_string())?;
        body.map(|value| serde_json::from_str(&value).map_err(|e| e.to_string()))
            .transpose()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal::Source;

    #[test]
    fn latest_timestamp_uses_task_sequence_without_reading_event_bodies() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("v31.sqlite");
        let writer = Journal::open(&path).unwrap();
        for (task, seq, at) in [
            ("one", 1, "2026-12-02T01:00:00Z"),
            ("one", 2, "2026-12-02T00:00:00Z"),
            ("other", 3, "2026-12-02T02:00:00Z"),
        ] {
            writer
                .0
                .execute(
                    "INSERT INTO v31_activity(task,seq,attempt,at,body) VALUES(?1,?2,1,?3,'{}')",
                    params![task, seq, at],
                )
                .unwrap();
        }
        let reader = Journal::open_readonly(&path).unwrap();
        assert_eq!(
            reader.latest_event_at("one").unwrap().as_deref(),
            Some("2026-12-02T00:00:00Z")
        );
        assert_eq!(reader.latest_event_at("missing").unwrap(), None);
        assert!(reader.events("one", None, 24).is_err());
    }

    #[test]
    fn pagination_handles_gaps_and_preserves_the_recorded_outcome() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("v31.sqlite");
        let writer = Journal::open(&path).unwrap();
        for (task, seq, attempt, kind, source) in [
            ("one", 1, 1, "merge_refused", Source::Git),
            ("one", 5, 2, "committed_only", Source::Git),
            ("one", 9, 2, "external_map_applied", Source::Git),
            ("one", 17, 2, "merged", Source::SelfReport),
            ("other", 19, 1, "merged", Source::Git),
        ] {
            let body = Event {
                stage_id: String::new(),
                role_id: "fixture".into(),
                agent: String::new(),
                steps: vec![],
                source,
                kind: kind.into(),
                payload: serde_json::Value::Null,
            };
            writer
                .0
                .execute(
                    "INSERT INTO v31_activity(task,seq,attempt,body) VALUES(?1,?2,?3,?4)",
                    params![task, seq, attempt, serde_json::to_string(&body).unwrap()],
                )
                .unwrap();
        }
        let reader = Journal::open_readonly(&path).unwrap();
        let ids = |events: Vec<LoggedEvent>| events.into_iter().map(|e| e.seq).collect::<Vec<_>>();
        assert_eq!(ids(reader.events("one", None, 2).unwrap()), [17, 9]);
        assert_eq!(ids(reader.events("one", Some(9), 2).unwrap()), [5, 1]);
        assert_eq!(ids(reader.events_after("one", None, 2).unwrap()), [1, 5]);
        assert_eq!(
            ids(reader.events_after("one", Some(5), 2).unwrap()),
            [9, 17]
        );
        assert_eq!(reader.sequence_bounds("one").unwrap(), (Some(1), Some(17)));
        assert_eq!(reader.sequence_bounds("missing").unwrap(), (None, None));
        assert_eq!(
            reader.merged("one").unwrap().unwrap().kind,
            "external_map_applied"
        );
        assert_eq!(
            reader
                .last_unmerged_outcome("one", 1)
                .unwrap()
                .unwrap()
                .kind,
            "merge_refused"
        );
        assert_eq!(
            reader
                .last_unmerged_outcome("one", 2)
                .unwrap()
                .unwrap()
                .kind,
            "committed_only"
        );
    }
}
