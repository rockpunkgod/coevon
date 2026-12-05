use super::{review, tree, TaskHost};
use crate::{
    integration::{Confirmation, MergeOutcome},
    journal::Source,
};
use archmap_infra::i18n::say;
use serde_json::json;
impl TaskHost {
    /// Recheck external reports as well as the Git worktree when presenting the confirmation form.
    pub fn prepare_integration(&self) -> Result<Confirmation, String> {
        let _lease = tree::lease(&self.folder)?;
        self.require_open()?;
        self.check_map()?;
        let s = self.session()?;
        for r in s.state.reviews.values() {
            review::recheck_artifacts(&self.folder, &self.work.repo, r)?;
        }
        s.state.prepare(&self.work)
    }
    /// Called only after a person confirms the rendered target, files and commit message.
    pub fn integrate(&self, confirmed: &Confirmation) -> Result<MergeOutcome, String> {
        let _lease = tree::lease(&self.folder)?;
        self.require_open()?;
        let mut s = self.session()?;
        let accepted = s.state.receipt().map(|r| r.snapshot.clone());
        s.log("",("user","manual"),Source::Manual,"merge_requested",
            json!({"attempt":confirmed.attempt,"target":confirmed.target,"base":confirmed.base,"snapshot":accepted,"confirmed_snapshot":confirmed.snapshot,"files":confirmed.files,"message":confirmed.message,"external_confirmed":confirmed.confirm_external,"external_digest":confirmed.external_map.as_ref().map(|e|&e.candidate_digest)}))?;
        let outcome = (|| {
            self.check_map()?;
            for review in s.state.reviews.values() {
                review::recheck_artifacts(&self.folder, &self.work.repo, review)?;
            }
            s.state.commit_and_merge(&self.work, confirmed)
        })();
        let result = match outcome {
            Ok(result) => result,
            Err(err) => {
                let saved = s.log(
                    "",
                    ("host", "git"),
                    Source::Git,
                    "merge_refused",
                    json!({"reason":err}),
                );
                return Err(match saved {
                    Ok(()) => err,
                    Err(store) => say(
                        "integrate-writing-task-log-failed",
                        &[("err", &err), ("store", &store)],
                    ),
                });
            }
        };
        let (kind, commit, reason) = match &result {
            MergeOutcome::CommittedOnly { commit, reason } => {
                ("committed_only", commit, reason.as_str())
            }
            MergeOutcome::ExternalMapApplied {
                commit,
                code_merged,
                ..
            } => (
                if *code_merged {
                    "merged"
                } else {
                    "external_map_applied"
                },
                commit,
                "",
            ),
            MergeOutcome::Merged { commit } => ("merged", commit, ""),
            MergeOutcome::MergedWithWarning { commit, reason } => {
                ("merged_with_warning", commit, reason.as_str())
            }
        };
        let external_backup = match &result {
            MergeOutcome::ExternalMapApplied { backup, .. } => Some(backup),
            _ => None,
        };
        if let Err(error)=s.log("",("host","git"),Source::Git,kind,
            json!({"commit":commit,"target":confirmed.target,"base":confirmed.base,"snapshot":accepted,"confirmed_snapshot":confirmed.snapshot,"files":confirmed.files,"reason":reason,"external_backup":external_backup})){
            let reason=say("integrate-git-operation-done-but", &[("reason", &reason), ("error", &error)]);
            return Ok(match result{MergeOutcome::ExternalMapApplied{backup,code_merged:false,..}=>return Err(say("integrate-external-map-updated-backup", &[("backup", &backup.display()), ("error", &error)])),
                MergeOutcome::ExternalMapApplied{commit,code_merged:true,..}=>MergeOutcome::MergedWithWarning{commit,reason},
                MergeOutcome::CommittedOnly{commit,..}=>MergeOutcome::CommittedOnly{commit,reason},
                MergeOutcome::Merged{commit}|MergeOutcome::MergedWithWarning{commit,..}=>MergeOutcome::MergedWithWarning{commit,reason}});
        }
        Ok(result)
    }
}
