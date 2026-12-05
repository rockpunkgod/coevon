//! Worktask command observations. Only the host computes these Git/file observations.
//! A supplied read path is a human claim, never evidence a process actually opened it.
use super::*;
use archmap_core::{anchor_text::split_anchor, MapDocument};
use archmap_infra::i18n::say;
use std::io::Write;

impl TaskHost {
    pub fn checkpoint(&self, previous: Option<&str>) -> Result<Value, String> {
        let _lease = tree::lease(&self.folder)?;
        self.check_original()?;
        let mut session = self.session()?;
        let before = self.work.snapshot()?;
        let current = tree::files(&self.work)?;
        let mut net = self.work.changed_files()?;
        if !self.work.map.starts_with(&self.work.repo)
            && git::digest_file(&self.work.map)? != git::digest_file(&self.work.original_map)?
        {
            net.insert("@external-map".into());
        }
        let changed = if let Some(token) = previous {
            let seq = token
                .strip_prefix("stage-")
                .filter(|s| {
                    s.len() == 32
                        && s.bytes()
                            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                })
                .and_then(|s| u64::from_str_radix(&s[16..], 16).ok())
                .ok_or(say("worktask-not-valid-checkpoint-number", &[]))?;
            let before = seq
                .checked_add(1)
                .ok_or(say("worktask-not-valid-checkpoint-number", &[]))?;
            let old = session
                .journal
                .events(&session.state.plan().task, Some(before), 1)?
                .into_iter()
                .next()
                .filter(|e| {
                    e.seq == seq
                        && e.attempt == session.state.attempt()
                        && e.event.kind == "checkpoint"
                        && e.event.payload["token"] == token
                        && matches!(e.event.source, Source::Git)
                })
                .ok_or(say("worktask-task-round-has-no", &[]))?;
            let name = old.event.payload["file"]
                .as_str()
                .ok_or(say("worktask-checkpoint-file-missing", &[]))?;
            let path = dunce::canonicalize(self.folder.join(name)).map_err(|e| e.to_string())?;
            if !name.starts_with("v31-checkpoint-")
                || path.parent() != Some(&self.folder)
                || path.file_name().and_then(|n| n.to_str()) != Some(name)
                || git::digest_file(&path)? != old.event.payload["hash"]
            {
                return Err(say("worktask-checkpoint-file-changed", &[]));
            }
            let files = serde_json::from_slice(&fs::read(path).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
            tree::delta(&files, &current)
        } else {
            net.clone()
        };
        let scope: BTreeSet<_> = session
            .state
            .plan()
            .assignments
            .values()
            .flat_map(|a| &a.files)
            .collect();
        let outside: Vec<_> = changed.iter().filter(|f| !scope.contains(*f)).collect();
        if self.work.snapshot()? != before {
            return Err(say("worktask-worktree-changed-while-taking", &[]));
        }
        let mut file = tempfile::Builder::new()
            .prefix("v31-checkpoint-")
            .tempfile_in(&self.folder)
            .map_err(|e| e.to_string())?;
        serde_json::to_writer(&mut file, &current).map_err(|e| e.to_string())?;
        file.flush()
            .and_then(|_| file.as_file().sync_all())
            .map_err(|e| e.to_string())?;
        let retained = file.into_temp_path();
        let name = retained
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or(say("worktask-not-valid-checkpoint-file", &[]))?
            .to_owned();
        let hash = git::digest_file(&retained)?;
        let seq = session
            .seq
            .checked_add(1)
            .ok_or(say("worktask-checkpoint-numbers-are-used", &[]))?;
        use sha2::{Digest, Sha256};
        let identity = format!(
            "{:x}",
            Sha256::digest(
                serde_json::to_vec(&(
                    session.state.plan().task.as_str(),
                    session.state.attempt(),
                    seq,
                    &name,
                    &hash
                ))
                .map_err(|e| e.to_string())?
            )
        );
        let token = format!("stage-{}{:016x}", &identity[..16], seq);
        let result = json!({"token":token,"head":self.work.base,"changed":changed,"net":net,"record_files":[],"out_of_scope":outside,"content":before});
        retained.keep().map_err(|e| e.to_string())?;
        session.log(
            "",
            ("host", "git"),
            Source::Git,
            "checkpoint",
            json!({"token":token,"snapshot":before,"file":name,"hash":hash,"out_of_scope":outside}),
        )?;
        Ok(result)
    }
    pub fn observe_paths(
        &self,
        phase: &str,
        read_paths: &[String],
        status: &str,
    ) -> Result<Value, String> {
        let _lease = tree::lease(&self.folder)?;
        self.check_original()?;
        let mut s = self.session()?;
        let before = self.work.snapshot()?;
        let doc: MapDocument =
            serde_json::from_slice(&fs::read(&self.work.map).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
        let ws = archmap_infra::Workspace::bind(&self.work.map, &doc, Some(&self.work.repo))?;
        let changed = matches!(status, "modified" | "pending" | "returned");
        let (source, mut response) = if changed {
            let d = archmap_infra::change_diff::difference(
                &self.work.map,
                &ws,
                &doc,
                Some(&self.work.base),
            )?;
            let steps: BTreeSet<_> = doc
                .nodes()
                .map(|n| n.id.as_str())
                .filter(|id| {
                    d["touched"]
                        .as_array()
                        .is_some_and(|v| v.iter().any(|s| s == *id))
                })
                .collect();
            (
                Source::Git,
                json!({"steps":steps,"files":d["files"],"source":"git"}),
            )
        } else {
            if !matches!(status, "reading" | "idle" | "running") {
                return Err(say("worktask-unknown-watch-state", &[]));
            }
            let mut paths = BTreeSet::new();
            for file in read_paths {
                let path = std::path::absolute(ws.repo.join(file)).map_err(|e| e.to_string())?;
                let path = dunce::canonicalize(path).map_err(|e| e.to_string())?;
                if !path.starts_with(&ws.repo) {
                    return Err(say("worktask-read-path-outside-task", &[]));
                }
                paths.insert(path);
            }
            let steps: BTreeSet<_> = doc
                .nodes()
                .filter(|n| {
                    n.code
                        .iter()
                        .map(|a| ws.source.join(split_anchor(a).0))
                        .chain(
                            n.extra
                                .get("anchors")
                                .and_then(Value::as_array)
                                .into_iter()
                                .flatten()
                                .filter_map(|a| a["file"].as_str())
                                .map(|a| ws.repo.join(a)),
                        )
                        .any(|p| dunce::canonicalize(p).is_ok_and(|v| paths.contains(&v)))
                })
                .map(|n| &n.id)
                .collect();
            (
                Source::Manual,
                json!({"steps":steps,"source":"manual","verified_process_read":false}),
            )
        };
        if self.work.snapshot()? != before {
            return Err(say("worktask-worktree-changed-while-watching", &[]));
        }
        response["snapshot"] = before.into();
        s.log(
            "",
            ("user", "worktask"),
            source,
            "observation",
            json!({"phase":phase,"requested_status":status,"observation":response}),
        )?;
        Ok(response)
    }

    pub fn verify_task(&self) -> Result<Value, String> {
        let _lease = tree::lease(&self.folder)?;
        self.check_original()?;
        let s = self.session()?;
        let (before, mut candidate) = (self.work.snapshot()?, s.state.clone());
        let map_hash = git::digest_file(&self.work.map)?;
        let mut issues = Vec::new();
        if let Err(e) = self.check_acceptance(&candidate, &[], &before) {
            issues.push(json!({"owner_id":"","status":"unverified","reason":e}));
        }
        if let Err(e) = self.verify_map() {
            issues.push(json!({"owner_id":"","status":"unverified","reason":e}))
        }
        for (id, review) in candidate.reviews() {
            if let Err(e) = review::recheck_artifacts(&self.folder, &self.work.repo, review) {
                issues.push(json!({"owner_id":id,"status":"unverified","reason":e}))
            }
        }
        let mut net = self.work.changed_files()?;
        if !self.work.map.starts_with(&self.work.repo)
            && git::digest_file(&self.work.original_map)? != map_hash
        {
            net.insert("@external-map".into());
        }
        if let Err(e) = candidate.accept(&before, &net) {
            issues.push(json!({"owner_id":"","status":"unverified","reason":e}))
        }
        let mut tests = BTreeMap::new();
        for key in s.state.plan().assignments.keys() {
            tests.insert(key, self.required_tests(key)?);
        }
        use sha2::{Digest, Sha256};
        let tree = crate::integration::AcceptedTree::capture(&self.work)?;
        let delivery = format!(
            "{:x}",
            Sha256::digest(serde_json::to_vec(&tree).map_err(|e| e.to_string())?)
        );
        if self.work.snapshot()? != before {
            return Err(say("worktask-worktree-changed-while-checking", &[]));
        }
        Ok(
            json!({"snapshot":{"engine":"git","commit":self.work.base,"content":before},
            "issues":issues,"content":before,"delivery":delivery,"deliveries":s.state.deliveries(),"map_hash":map_hash,"approved":self.approved_results()?,
            "tests":tests,"attempt":s.state.attempt(),"reviews":s.state.reviews()}),
        )
    }
}
