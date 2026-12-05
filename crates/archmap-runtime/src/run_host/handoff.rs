use super::*;
use std::io::Write;
impl TaskHost {
    pub(super) fn valid_deliveries(
        &self,
        s: &Session,
        mut redo: BTreeSet<String>,
    ) -> Result<BTreeMap<String, Delivery>, String> {
        let plan = s.state.plan();
        let current = tree::files(&self.work)?;
        let snapshot = self.work.snapshot()?;
        for (id, a) in &plan.assignments {
            let valid = match s.state.deliveries.get(id) {
                Some(d) => match &d.scope_hash {
                    Some(digest) => tree::scope_hash(&a.files, &current)? == *digest,
                    None => d.content == snapshot,
                },
                None => false,
            };
            if !valid {
                redo.insert(id.clone());
            }
        }
        loop {
            let before = redo.len();
            for (stage, a) in &plan.assignments {
                if !a.depends_on.is_disjoint(&redo) {
                    redo.insert(stage.clone());
                }
            }
            if redo.len() == before {
                break;
            }
        }
        Ok(s.state
            .deliveries
            .iter()
            .filter(|(k, _)| !redo.contains(*k))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect())
    }
    /// A user may reassign one returned stage without widening its frozen file or business scope.
    pub fn handoff(
        &self,
        id: &str,
        new_provider: &str,
        new_model: &str,
        new_effort: &str,
        reason: &str,
    ) -> Result<(), String> {
        if reason.trim().is_empty() || new_model.trim().is_empty() {
            return Err("接力需填写新模型与交接说明".into());
        }
        provider(new_provider)?;
        let _guard = tree::lease(&self.folder)?;
        self.check_original()?;
        let mut s = self.session()?;
        if !s.state.stopped && !s.state.reviews.get(id).is_some_and(|r| !r.passed) {
            return Err("只有已停止或该阶段被退回的任务才能接力".into());
        }
        let mut assignments = s.state.plan().assignments.clone();
        let current = assignments.get_mut(id).ok_or("未知实施阶段")?;
        let old =
            json!({"provider":current.provider,"model":current.model,"effort":current.effort});
        if current.provider == new_provider
            && current.model == new_model.trim()
            && current.effort == new_effort.trim()
        {
            return Err("模型与强度没有变更，请使用继续执行".into());
        }
        current.provider = new_provider.into();
        current.model = new_model.trim().into();
        current.effort = new_effort.trim().into();
        let reviewer = &self.config.inputs[id].reviewer;
        if reviewer.provider == new_provider && reviewer.model.trim() == new_model.trim() {
            return Err("接力执行器与冻结的独立验收模型相同".into());
        }
        let kept = self.valid_deliveries(&s, BTreeSet::from([id.to_owned()]))?;
        let previous = s
            .state
            .deliveries
            .get(id)
            .map(|d| d.note.as_str())
            .unwrap_or("尚无交付");
        let mut inputs = self.config.inputs.clone();
        for (stage, input) in &mut inputs {
            input.limits = self.stage_limits(&s, stage)?;
        }
        let input = inputs.get_mut(id).ok_or("缺少冻结任务")?;
        input.prompt = format!(
            "{}\n\n接力说明：{}\n本阶段上次交付：{}",
            input.prompt,
            reason.trim(),
            previous
        );
        s.state.retry(Some(assignments))?;
        s.state.deliveries = kept;
        let config = Config {
            requirements: self.config.requirements.clone(),
            approved: self.config.approved.clone(),
            inputs,
            plan_hash: plan_hash(s.state.plan())?,
        };
        let mut saved = tempfile::Builder::new()
            .prefix("v31-handoff-")
            .suffix(".json")
            .tempfile_in(&self.folder)
            .map_err(|e| e.to_string())?;
        serde_json::to_writer_pretty(&mut saved, &config).map_err(|e| e.to_string())?;
        saved
            .flush()
            .and_then(|_| saved.as_file().sync_all())
            .map_err(|e| e.to_string())?;
        let filename = saved
            .path()
            .file_name()
            .ok_or("交接文件名无效")?
            .to_string_lossy()
            .into_owned();
        let digest = git::digest_file(saved.path())?;
        // The file must durably precede the journal transaction. A crash can leave an unreferenced file.
        let (_handle, _path) = saved.keep().map_err(|e| e.error.to_string())?;
        s.log(id,("user","manual"),Source::Manual,"handoff",json!({"old":old,"provider":new_provider,"model":new_model.trim(),"effort":new_effort.trim(),"reason":reason.trim(),"file":filename,"inputs":digest,"retained_stages":s.state.deliveries.keys().collect::<Vec<_>>()}))
    }
}
pub(super) fn load(folder: &Path, base: Config) -> Result<Config, String> {
    use rusqlite::OptionalExtension;
    let id = folder
        .file_name()
        .and_then(|p| p.to_str())
        .ok_or("无效任务目录")?;
    let db = rusqlite::Connection::open_with_flags(
        folder.join("v31.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .map_err(|e| e.to_string())?;
    let row:Option<(String,String)>=db.query_row("SELECT json_extract(body,'$.payload.file'),json_extract(body,'$.payload.inputs') FROM v31_activity WHERE task=?1 AND json_extract(body,'$.kind')='handoff' AND json_extract(body,'$.source')='manual' ORDER BY seq DESC LIMIT 1",[id],|r|Ok((r.get(0)?,r.get(1)?))).optional().map_err(|e|e.to_string())?;
    let Some((filename, hash)) = row else {
        return Ok(base);
    };
    if !filename.starts_with("v31-handoff-")
        || !filename.ends_with(".json")
        || Path::new(&filename).file_name().and_then(|s| s.to_str()) != Some(&filename)
    {
        return Err("接力配置路径无效".into());
    }
    let file = dunce::canonicalize(folder.join(filename)).map_err(|e| e.to_string())?;
    if file.parent() != Some(folder) || git::digest_file(&file)? != hash {
        return Err("接力配置与冻结回执不符".into());
    }
    serde_json::from_slice(&fs::read(file).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}
