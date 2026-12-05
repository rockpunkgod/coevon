//! Human-mediated links to an external company task board. ArchMap is the status authority.
use super::*;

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
            return Err("外部系统名称无效".into());
        }
        let value = &self.reference;
        if value.is_empty()
            || value.len() > 512
            || value.chars().any(|c| c.is_control() || c.is_whitespace())
        {
            return Err("请输入外部任务编号或网页链接".into());
        }
        if value.contains(':') {
            let url = url::Url::parse(value).map_err(|_| "外部链接格式有误")?;
            if !matches!(url.scheme(), "http" | "https")
                || url.host().is_none()
                || !url.username().is_empty()
                || url.password().is_some()
                || url.query().is_some()
            {
                return Err("外部链接须为不含凭据和查询参数的任务页地址".into());
            }
        } else if !value
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '/' | '.' | '#'))
        {
            return Err("外部编号包含无效字符".into());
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
            return Err("外部引用未绑定当前项目任务或超过数量限制".into());
        }
        for item in &packet.references {
            item.validate()?;
        }
        let previous = s.journal.board_links(&plan.task)?;
        let new: Vec<_> = packet.references.difference(&previous).collect();
        if previous.len() + new.len() > 64 {
            return Err("每项任务最多保留64条外部引用".into());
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
