//! Human-mediated links to an external company task board. ArchMap is the status authority.
use super::*;
use archmap_infra::i18n::say;

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoardLink {
    pub system: String,
    pub reference: String,
}

impl BoardLink {
    fn validate(&self) -> Result<(), String> {
        if self.system.trim() != self.system
            || self.system.is_empty()
            || self.system.len() > 64
            || self.system.chars().any(char::is_control)
        {
            return Err(say("exchange-external-system-s-name", &[]));
        }
        let value = &self.reference;
        if value.is_empty()
            || value.len() > 512
            || value.chars().any(|c| c.is_control() || c.is_whitespace())
        {
            return Err(say("exchange-enter-external-task-number", &[]));
        }
        if value.contains(':') {
            let url =
                url::Url::parse(value).map_err(|_| say("exchange-external-link-isn-t", &[]))?;
            if !matches!(url.scheme(), "http" | "https")
                || url.host().is_none()
                || !url.username().is_empty()
                || url.password().is_some()
                || url.query().is_some()
            {
                return Err(say("exchange-external-link-must-be", &[]));
            }
        } else if !value
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '/' | '.' | '#'))
        {
            return Err(say("exchange-external-number-has-characters", &[]));
        }
        Ok(())
    }
}

#[derive(Serialize, Deserialize)]
pub struct TaskExchange {
    pub format: String,
    pub task: String,
    pub base: String,
    pub map_revision: String,
    pub references: BTreeSet<BoardLink>,
    #[serde(default)]
    pub status: Value,
}

impl TaskHost {
    pub fn export_exchange(&self) -> Result<TaskExchange, String> {
        let s = self.session()?;
        let plan = s.state.plan();
        let terminal = s.journal.terminal(&plan.task)?;
        let references = s.journal.board_links(&plan.task)?;
        let steps: BTreeSet<_> = plan
            .assignments
            .values()
            .flat_map(|a| a.steps.iter())
            .collect();
        Ok(TaskExchange {
            format: "archmap-task-link-v1".into(),
            task: plan.task.clone(),
            base: plan.base.clone(),
            map_revision: plan.map_revision.clone(),
            references,
            status: json!({"attempt":s.state.attempt(),"target_branch":plan.branch,"steps":steps,
                "active_stage":s.state.active(),"stopped":s.state.stopped,
                "delivered_stages":s.state.deliveries().keys().collect::<Vec<_>>(),
                "reviewed_stages":s.state.reviews().keys().collect::<Vec<_>>(),
                "accepted_snapshot":s.state.receipt().map(|r|&r.snapshot),
                "terminal":terminal.as_ref().map(|e|&e.kind),"revision":s.seq}),
        })
    }

    pub fn link_board(&self, system: String, reference: String) -> Result<usize, String> {
        let mut packet = self.export_exchange()?;
        packet.references = BTreeSet::from([BoardLink { system, reference }]);
        self.import_links(&packet)
    }
    pub fn import_links(&self, packet: &TaskExchange) -> Result<usize, String> {
        let _lease = tree::lease(&self.folder)?;
        let mut s = self.session()?;
        let plan = s.state.plan();
        if packet.format != "archmap-task-link-v1"
            || packet.task != plan.task
            || packet.base != plan.base
            || packet.map_revision != plan.map_revision
            || packet.references.len() > 64
        {
            return Err(say("exchange-external-reference-isn-t", &[]));
        }
        for item in &packet.references {
            item.validate()?;
        }
        let previous = s.journal.board_links(&plan.task)?;
        let new: Vec<_> = packet.references.difference(&previous).collect();
        if previous.len() + new.len() > 64 {
            return Err(say("exchange-each-task-keeps-at", &[]));
        }
        if !new.is_empty() {
            s.log(
                "",
                ("user", "manual"),
                Source::Manual,
                "external_references",
                json!({"references":new}),
            )?;
        }
        Ok(new.len())
    }
}
