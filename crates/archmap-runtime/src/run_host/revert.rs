//! A confirmation names a detached commit. The target checkout is only written
//! by the fast-forward following a matching, journalled user decision.
mod checkout;
use super::{tree, Session, TaskHost};
use crate::{integration::content, journal::Source};
use archmap_infra::i18n::say;
use archmap_infra::{
    git,
    worktree::{ExternalRestore, Worktree},
};
use checkout::{ancestor, target_head, PreviewTree};
use serde::Serialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

fn stale() -> String {
    say("revert-revert-form-changed-prepare", &[])
}

#[derive(Debug, Serialize)]
struct Conflict {
    file: String,
    commits: Vec<LaterCommit>,
}

#[derive(Debug, Serialize)]
struct LaterCommit {
    subject: String,
    when: String,
}

#[derive(Debug, Default, Serialize)]
pub struct RevertPreparation {
    ready: bool,
    target: String,
    message: String,
    files: BTreeSet<String>,
    external: bool,
    conflicts: Vec<Conflict>,
    why: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    form: Option<String>,
    #[serde(skip)]
    candidate: Option<Candidate>,
}

#[derive(Debug)]
struct Candidate {
    tree: PreviewTree,
    revert: String,
}

#[derive(Serialize)]
struct Context {
    task: String,
    target: String,
    base: String,
    commit: String,
    head: String,
    map_only: bool,
    external: Option<ExternalRestore>,
    map_restored: bool,
    /// A previous confirmed fast-forward can outlive its final journal write.
    landed: Option<String>,
}

type FileContents = Vec<(String, Option<String>)>;

impl Candidate {
    fn evidence(&self, ctx: &Context) -> Result<(String, FileContents), String> {
        if git::text(self.tree.path(), &["rev-parse", "HEAD"]).as_deref()
            != Ok(self.revert.as_str())
            || !crate::integration::dirty_paths(self.tree.path())
                .map_err(|_| stale())?
                .is_empty()
        {
            return Err(stale());
        }
        let parent = git::text(self.tree.path(), &["rev-parse", "HEAD^"]).map_err(|_| stale())?;
        match &ctx.landed {
            Some(landed) if *landed == self.revert => {}
            None if ctx.head == parent => {}
            _ => return Err(stale()),
        }
        let files = checkout::paths(
            self.tree.path(),
            &[
                "diff",
                "--no-renames",
                "--name-only",
                "-z",
                &parent,
                &self.revert,
                "--",
            ],
        )?;
        let bytes = content(self.tree.path(), &files)
            .map_err(|_| say("revert-revert-content-in-temporary", &[]))?;
        let encoded = serde_json::to_vec(&(ctx, &self.revert, &bytes)).map_err(|_| stale())?;
        Ok((format!("{:x}", Sha256::digest(encoded)), bytes))
    }

    fn apply(
        &self,
        w: &Worktree,
        ctx: &Context,
        files: &BTreeSet<String>,
        bytes: &FileContents,
    ) -> Result<(), String> {
        let forward = || {
            if target_head(w, &mut BTreeSet::new())? != ctx.head {
                return Err(stale());
            }
            let expected = if ctx.landed.is_some() {
                &ctx.head
            } else {
                git::run(
                    &w.main,
                    &[
                        "merge",
                        "--ff-only",
                        "--no-autostash",
                        "--no-overwrite-ignore",
                        &self.revert,
                    ],
                )
                .map_err(|_| say("revert-target-branch-couldn-t", &[]))?;
                &self.revert
            };
            if target_head(w, &mut BTreeSet::new())? != *expected
                || content(&w.main, files).as_ref() != Ok(bytes)
            {
                return Err(say("revert-revert-content-in-target", &[]));
            }
            Ok(())
        };
        let applied = match &ctx.external {
            Some(map) => map.restore_after(w, ctx.map_restored, forward),
            None => forward(),
        };
        applied.map_err(|reason| {
            if ancestor(&w.main, &self.revert, "HEAD").unwrap_or(false) {
                say("revert-revert-commit-has-landed", &[("reason", &reason)])
            } else {
                reason
            }
        })
    }
}

impl TaskHost {
    fn revert_context(
        &self,
        s: &Session,
        preview: &mut RevertPreparation,
    ) -> Result<Context, String> {
        let plan = s.state.plan();
        let event = s
            .journal
            .terminal(&plan.task)
            .map_err(|_| say("revert-task-s-merge-record", &[]))?;
        let Some(event) = event else {
            if s.journal
                .was_committed_only(&plan.task)
                .map_err(|_| say("revert-task-s-commit-record", &[]))?
            {
                return Err(say("revert-merge-didn-t-land", &[]));
            }
            return Err(say("revert-task-has-no-merge", &[]));
        };
        if event.kind == "merge_reverted" {
            return Err(say("revert-merge-has-already-been", &[]));
        }
        let record = &event.payload;
        let commit = record["commit"]
            .as_str()
            .filter(|id| checkout::object_id(id))
            .ok_or(say("revert-checkable-merge-commit-missing", &[]))?;
        if record["target"].as_str() != Some(&self.work.target)
            || plan.branch != self.work.target
            || record["base"]
                .as_str()
                .is_some_and(|base| base != plan.base)
        {
            return Err(say("revert-merge-record-doesn-t", &[]));
        }
        let map_only = event.kind == "external_map_applied";
        preview.external = map_only || record["external_backup"].is_string();
        let external = if let Some(backup) = record["external_backup"].as_str() {
            // Existing journals stored the applied digest on the preceding manual
            // merge request, not on the Git outcome or in the editable task copy.
            let request = s
                .journal
                .latest_host_stage_payload(
                    &plan.task,
                    s.state.attempt(),
                    "",
                    "manual",
                    "merge_requested",
                )
                .map_err(|_| say("revert-external-map-s-merge", &[]))?
                .ok_or(say("revert-map-check-record-applied", &[]))?;
            if request["external_confirmed"] != true
                || request["target"] != record["target"]
                || request["confirmed_snapshot"] != record["confirmed_snapshot"]
            {
                return Err(say("revert-external-map-doesn-t", &[]));
            }
            Some(ExternalRestore {
                backup: backup.into(),
                original_revision: plan.map_revision.clone(),
                applied_digest: request["external_digest"]
                    .as_str()
                    .ok_or(say("revert-map-check-record-applied", &[]))?
                    .into(),
            })
        } else if map_only {
            return Err(say("revert-map-backup-from-before", &[]));
        } else {
            None
        };
        let head = target_head(&self.work, &mut preview.files)?;
        if !ancestor(&self.work.main, commit, &head)? {
            return Err(say("revert-target-branch-s-current", &[]));
        }
        // A refused candidate that never landed can have been garbage-collected.
        let requested = s
            .journal
            .requested_revert(&plan.task, commit)
            .map_err(|_| say("revert-earlier-revert-confirmation-can", &[]))?;
        let landed = match requested {
            Some(oid)
                if checkout::object_id(&oid)
                    && git::run(&self.work.main, &["cat-file", "-e", &oid]).is_ok()
                    && ancestor(&self.work.main, &oid, &head)? =>
            {
                Some(oid)
            }
            _ => None,
        };
        let map_restored = match &external {
            Some(map) => map.is_restored(&self.work, landed.is_some())?,
            None => false,
        };
        Ok(Context {
            task: plan.task.clone(),
            target: plan.branch.clone(),
            base: plan.base.clone(),
            commit: commit.into(),
            head,
            map_only,
            external,
            map_restored,
            landed,
        })
    }

    pub fn prepare_revert(&self) -> Result<RevertPreparation, String> {
        self.prepare_revert_with_name(&say("view-task", &[]))
    }

    pub fn prepare_revert_with_name(&self, task_name: &str) -> Result<RevertPreparation, String> {
        let _lease =
            tree::lease(&self.folder).map_err(|_| say("revert-task-has-another-action", &[]))?;
        let mut s = self.session()?;
        let mut preview = RevertPreparation {
            target: self.work.target.clone(),
            message: format!("撤回{task_name}"),
            ..Default::default()
        };
        let result = (|| {
            let ctx = self.revert_context(&s, &mut preview)?;
            let start = ctx.landed.as_ref().unwrap_or(&ctx.head);
            let tree = PreviewTree::new(&self.work.main, &self.folder, start)?;
            let revert = match &ctx.landed {
                Some(commit) => {
                    let landed_message = git::text(
                        tree.path(),
                        &["log", "-1", "--no-show-signature", "--format=%B", commit],
                    )
                    .map_err(|_| say("revert-landed-revert-commit-s", &[]))?;
                    // Older Git-generated messages include the original commit ID.
                    if landed_message.starts_with("撤回") {
                        preview.message = landed_message;
                    }
                    commit.clone()
                }
                None => tree.build(&ctx, &mut preview)?,
            };
            let candidate = Candidate { tree, revert };
            let (form, bytes) = candidate.evidence(&ctx)?;
            if target_head(&self.work, &mut preview.files)? != ctx.head {
                return Err(stale());
            }
            preview
                .files
                .extend(bytes.iter().map(|(file, _)| file.clone()));
            if let Some(map) = &ctx.external {
                if map.is_restored(&self.work, ctx.landed.is_some())? != ctx.map_restored {
                    return Err(stale());
                }
            }
            if ctx.landed.is_some()
                && content(&self.work.main, &preview.files).as_ref() != Ok(&bytes)
            {
                return Err(say("revert-revert-commit-has-landed-2", &[]));
            }
            preview.form = Some(form);
            preview.candidate = Some(candidate);
            preview.ready = true;
            Ok::<_, String>(())
        })();
        if let Err(reason) = result {
            log_refusal(&mut s, &reason)?;
            preview.why = reason;
        }
        Ok(preview)
    }

    pub fn revert(
        &self,
        prepared: Option<&RevertPreparation>,
        form: &str,
        message: &str,
    ) -> Result<(), String> {
        let _lease =
            tree::lease(&self.folder).map_err(|_| say("revert-task-has-another-action-2", &[]))?;
        let mut s = self.session()?;
        let mut request = json!({"message":message});
        let validated = (|| -> Result<_, String> {
            let preview = prepared
                .filter(|p| p.form.as_deref() == Some(form) && !message.trim().is_empty())
                .ok_or(stale())?;
            let candidate = preview.candidate.as_ref().ok_or(stale())?;
            let ctx = self.revert_context(&s, &mut RevertPreparation::default())?;
            let (live, bytes) = candidate.evidence(&ctx)?;
            if live != form {
                return Err(stale());
            }
            request["commit"] = json!(ctx.commit);
            request["head"] = json!(ctx.head);
            request["target"] = json!(ctx.target);
            request["revert"] = json!(candidate.revert);
            Ok((ctx, candidate, &preview.files, bytes))
        })();
        s.log(
            "",
            ("user", "manual"),
            Source::Manual,
            "revert_requested",
            request,
        )
        .map_err(|_| say("revert-revert-confirmation-couldn-t", &[]))?;
        let result = validated.and_then(|(ctx, candidate, files, bytes)| {
            candidate.apply(&self.work, &ctx, files, &bytes)?;
            Ok(json!({"commit":ctx.commit,"revert":candidate.revert,"target":ctx.target,"files":files}))
        });
        match result {
            Ok(payload) => s
                .log("", ("host", "git"), Source::Git, "merge_reverted", payload)
                .map_err(|_| say("revert-revert-has-landed-but", &[])),
            Err(reason) => {
                log_refusal(&mut s, &reason)?;
                Err(reason)
            }
        }
    }
}

fn log_refusal(s: &mut Session, reason: &str) -> Result<(), String> {
    s.log(
        "",
        ("host", "git"),
        Source::Git,
        "revert_refused",
        json!({"reason":reason}),
    )
    .map_err(|_| say("revert-reason-for-refusing-couldn", &[("reason", &reason)]))
}
