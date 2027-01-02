use super::{Project, Todo};
use archmap_infra::i18n::say;
use archmap_infra::{
    Workspace,
    activity::{inside, resolved},
    check,
    context::Material,
    importer,
    scanner::Scan,
};
use archmap_runtime::run_host::{MapKind, MapWork};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    io::Write,
    path::{Path, PathBuf},
};

pub fn import_notice() -> String {
    say("pmaps-interface-modules-couldn-t", &[])
}

/// The map Coevon keeps for a repository, when there is one.
pub fn kept(repo: &Path, settings: &Path) -> Option<PathBuf> {
    // place reports a repository map (even a dangling link) before considering any external map.
    if !matches!(fs::symlink_metadata(repo.join("docs/arch-map.json")), Err(e) if e.kind() == io::ErrorKind::NotFound)
    {
        return None;
    }
    let kept = kept_for(repo, settings)?;
    (kept.is_file() && resolved(&kept).ok().as_ref() == Some(&kept)).then_some(kept)
}

const SKILL: &str = include_str!("../../../../SKILL.md");

use archmap_infra::repo_group::file::{data_dir, kept_folder, kept_map as kept_for};

/// Different source folders in one checkout have separate maps, all outside that checkout.
pub fn place(
    ws: Workspace,
    requested: Option<&Path>,
    settings: &Path,
) -> Result<(Workspace, String, PathBuf), String> {
    let name = ws
        .source
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or(say("pmaps-repository-folder-has-no", &[]))?
        .to_owned();
    let internal = ws.source.join("docs/arch-map.json");
    let check_internal = || match fs::symlink_metadata(&internal) {
        Ok(_) => Err(say("pmaps-repository-already-has-map", &[])),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(say("pmaps-can-t-check-whether", &[])),
    };
    check_internal()?;
    let state = std::path::absolute(settings).map_err(|_| say("pmaps-can-t-find-archmap", &[]))?;
    let data = data_dir(settings).ok_or(say("pmaps-can-t-find-archmap", &[]))?;
    ws.source
        .to_str()
        .ok_or(say("pmaps-can-t-read-repository", &[]))?;
    // A place someone names has to be in the data folder. Coevon's own choice is in its maps folder, which macOS and
    // Linux keep apart from the settings.
    let (target, allowed) = match requested {
        Some(path) => (data.join(path), data.clone()),
        None => kept_for(&ws.source, settings)
            .zip(kept_folder(settings))
            .ok_or(say("pmaps-can-t-find-archmap", &[]))?,
    };
    let exists = say("pmaps-there-s-already-file", &[]);
    if fs::symlink_metadata(&target).is_ok() {
        return Err(exists);
    }
    let parent = resolved(
        target
            .parent()
            .ok_or(say("pmaps-choose-where-map-file", &[]))?,
    )
    .map_err(|_| say("pmaps-can-t-find-map", &[]))?;
    if !inside(&parent, &allowed) || inside(&parent, &ws.repo) {
        return Err(say("pmaps-choose-place-in-archmap", &[]));
    }
    let target = parent.join(
        target
            .file_name()
            .ok_or(say("pmaps-choose-where-map-file", &[]))?,
    );
    if inside(
        &target,
        &data.join(
            state
                .file_name()
                .ok_or(say("pmaps-can-t-find-project", &[]))?,
        ),
    ) {
        return Err(say("pmaps-place-keeps-project-preferences", &[]));
    }
    Ok((ws, name, target))
}

/// A map with no steps yet, only the interfaces the project's configuration names. Whether the import failed is said too.
pub fn empty_draft(ws: &Workspace, name: &str) -> (Value, bool) {
    let imported = importer::draft_modules(&ws.source);
    let notify = imported.is_err();
    let root = archmap_infra::map_code::root_of(ws);
    let draft = json!({"schema":2, "project":name, "repo":ws.repo, "root":if root.is_empty() { "." } else { &root }, "stages":[],
        "modules":imported.unwrap_or_else(|_| json!([])), "history":[]});
    (draft, notify)
}

/// Where the open map can be drafted from its code: only a map with no steps, kept in Coevon's own folder (a first map
/// never writes into the repository). The repository, the project's name and the map's file.
pub fn redraw_place(p: &Project) -> Result<(Workspace, String, PathBuf), String> {
    if p.doc.nodes().next().is_some() {
        return Err(say("pmaps-map-has-steps-now", &[]));
    }
    let mut ws = p.binding();
    ws.repo = archmap_infra::git::checkout_root(&ws.repo)?;
    if !ws.source.starts_with(&ws.repo) {
        return Err(say("lib-workspace-mismatch-source-folder", &[]));
    }
    if p.map_file != archmap_infra::worktree::EXTERNAL_MAP || inside(&resolved(&p.path)?, &ws.repo)
    {
        return Err(say("pmaps-map-in-repository", &[]));
    }
    Ok((ws, draft_name(p)?, p.path.clone()))
}

fn draft_name(p: &Project) -> Result<String, String> {
    Some(p.doc.project.trim())
        .filter(|n| !n.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            p.source
                .file_name()
                .and_then(|s| s.to_str())
                .map(str::to_owned)
        })
        .ok_or(say("pmaps-repository-folder-has-no", &[]))
}

/// Each rebuild is a separate project map, with its own folder for any later proposals or activity.
pub fn rebuild_place(
    p: &Project,
    settings: &Path,
    attempt: u64,
) -> Result<(Workspace, String, PathBuf), String> {
    let base = if cfg!(unix) && std::env::var_os("ARCHMAP_DESKTOP_STATE").is_none() {
        kept_folder(settings)
    } else {
        data_dir(settings)
    }
    .ok_or_else(|| say("pmaps-can-t-find-archmap", &[]))?;
    let parent = base.join("rebuilt-maps").join(format!(
        "{}-{}-{attempt}",
        crate::timeline::epoch_millis(),
        std::process::id()
    ));
    let ws = p.binding();
    if inside(&parent, &ws.repo) || resolved(&parent).ok().as_ref() != Some(&parent) {
        return Err(say("pmaps-choose-place-in-archmap", &[]));
    }
    Ok((ws, draft_name(p)?, parent.join("arch-map.json")))
}

/// A redraw can outlive both an edit to an empty map and a switch to
/// another project. Use the revision captured before the worker started
/// and the same lock and last-moment checks as other map editors.
pub fn replace_empty(target: &Path, revision: &str, draft: Value) -> Result<(), String> {
    archmap_infra::map_edit::mutate(
        target,
        None,
        Some(revision),
        |now| {
            if now["stages"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|s| s["nodes"].as_array().is_some_and(|n| !n.is_empty()))
            {
                return Err(say("pmaps-map-has-steps-now", &[]));
            }
            *now = draft;
            Ok(())
        },
        |_| Ok(()),
    )
    .map(|_| ())
}

/// Writes a draft without overwriting another map. A rebuilt copy can coexist with a repository map.
pub fn save(
    ws: &Workspace,
    target: &Path,
    draft: &Value,
    rebuilt_copy: bool,
) -> Result<(), String> {
    let internal = ws.source.join("docs/arch-map.json");
    let check_internal = || {
        if rebuilt_copy {
            return Ok(());
        }
        match fs::symlink_metadata(&internal) {
            Ok(_) => Err(say("pmaps-repository-already-has-map", &[])),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(say("pmaps-can-t-check-whether", &[])),
        }
    };
    check_internal()?;
    let exists = say("pmaps-there-s-already-file", &[]);
    let parent = target
        .parent()
        .ok_or(say("pmaps-choose-where-map-file", &[]))?;
    let actual = resolved(parent)?;
    if inside(&actual, &ws.repo) || rebuilt_copy && actual != parent {
        return Err(say("pmaps-map-in-repository", &[]));
    }
    fs::create_dir_all(parent).map_err(|_| say("pmaps-can-t-make-map", &[]))?;
    let mut tmp =
        tempfile::NamedTempFile::new_in(parent).map_err(|_| say("pmaps-can-t-make-map-2", &[]))?;
    serde_json::to_writer_pretty(&mut tmp, &draft)
        .map_err(|_| say("pmaps-can-t-write-map", &[]))?;
    tmp.write_all(b"\n")
        .and_then(|_| tmp.as_file().sync_all())
        .map_err(|_| say("pmaps-can-t-write-map", &[]))?;
    check_internal()?;
    if rebuilt_copy && resolved(parent)? != parent {
        return Err(say("pmaps-choose-place-in-archmap", &[]));
    }
    tmp.persist_noclobber(target).map_err(|e| {
        // A creation that got there first may still be finishing its move, so the name is taken but cannot be read yet:
        // anything but "not found" means the place is taken.
        let free = matches!(fs::symlink_metadata(target), Err(ref m) if m.kind() == io::ErrorKind::NotFound);
        if e.error.kind() == io::ErrorKind::AlreadyExists || !free {
            exists
        } else {
            say("pmaps-can-t-save-map", &[])
        }
    })?;
    Ok(())
}

/// The old way, all at once: a map with no steps, for an agent to draw. The dispatch tests use it.
#[cfg(test)]
pub fn create(
    repo: &Path,
    requested: Option<&Path>,
    settings: &Path,
) -> Result<(PathBuf, bool), String> {
    let (ws, name, target) = place(Workspace::for_source(repo)?, requested, settings)?;
    let (draft, notify) = empty_draft(&ws, &name);
    save(&ws, &target, &draft, false)?;
    Ok((target, notify))
}

impl Project {
    pub fn refresh_problems(&mut self) {
        self.problems = check::problems(&self.doc, &self.repo, &self.source);
    }

    pub fn map_todo(&self, kind: MapKind) -> Result<Todo, String> {
        let steps = match kind {
            MapKind::Draft => Vec::new(),
            MapKind::Fix => {
                let problems = self
                    .problems
                    .as_ref()
                    .map_err(|_| "未能完成地图核对，请重新核对后再补地图")?;
                if problems.is_empty() {
                    return Err("地图和代码是一致的，没有要补的".into());
                }
                let mut ids: BTreeSet<_> =
                    problems.iter().filter_map(|p| p.step.as_deref()).collect();
                if ids.is_empty() {
                    return Err("核对问题没有对应的步骤，可以用画架构地图处理".into());
                }
                self.doc
                    .nodes()
                    .filter(|node| ids.remove(node.id.as_str()))
                    .map(|node| node.id.clone())
                    .collect()
            }
        };
        let map = MapWork { kind, steps };
        Ok(Todo {
            step: map.title(),
            map: Some(map),
            checked: true,
            ..Todo::default()
        })
    }
}

pub(crate) fn section(heading: &str) -> Result<&'static str, String> {
    let start = SKILL
        .find(&format!("\n## {heading}\n"))
        .or_else(|| SKILL.find(&format!("\n## {heading}\r\n")))
        .ok_or("未能读取内置建图方法")?;
    let body = &SKILL[start + 1..];
    Ok(body
        .split_once("\n## ")
        .map_or(body, |(section, _)| section)
        .trim_end())
}

pub fn criteria(kind: MapKind) -> &'static [&'static str] {
    match kind {
        MapKind::Draft => &[
            "地图核对通过",
            "主路的段按执行顺序排列，每段 2 到 17 步",
            "每一步至少有一个代码位置",
            "程序和外界之间的每个接口都有接口模块，或者在交付单里说明为什么没有",
        ],
        MapKind::Fix => &[
            "地图核对通过",
            "只改了列出的步骤（编号不变，删掉的步骤移到 retired）",
        ],
    }
}

pub fn material(p: &Project, work: &MapWork, raw: &[u8]) -> Result<String, String> {
    match work.kind {
        MapKind::Draft => {
            let rules = [
                section("为一个项目建立地图")?,
                section("维护规则")?,
                section("json 结构")?,
            ]
            .join("\n\n");
            let scan = Scan::run(&p.source, false).map_err(|_| "未能完成仓库扫描")?;
            let mut clues = scan.draft(&p.source);
            clues["handoffs"] = json!(scan.handoffs);
            clues["files"] = json!(scan.files);
            clues["sizes"] = json!(scan.sizes);
            clues["skipped"] = json!(scan.skipped);
            let map = std::str::from_utf8(raw).map_err(|_| "未能读取当前地图全文")?;
            Material::sections([
                ("建图方法", rules),
                ("本机扫描", clues.to_string()),
                ("当前地图全文", map.to_owned()),
            ])
        }
        MapKind::Fix => {
            let problems =
                check::problems(&p.doc, &p.repo, &p.source).map_err(|_| "未能完成地图核对")?;
            let mut grouped = BTreeMap::<&str, Vec<&str>>::new();
            for problem in &problems {
                if let Some(step) = &problem.step {
                    grouped.entry(step).or_default().push(&problem.text);
                }
            }
            let selected: BTreeSet<_> = work.steps.iter().map(String::as_str).collect();
            if selected.is_empty() || grouped.keys().copied().ne(selected.iter().copied()) {
                return Err("要补的步骤已变化，请移除这条待办后重新补地图".into());
            }
            let diagnostics = work
                .steps
                .iter()
                .map(|id| format!("{id}\n{}", grouped[id.as_str()].join("\n")))
                .collect::<Vec<_>>()
                .join("\n\n");
            let map: Value = serde_json::from_slice(raw).map_err(|_| "未能读取要补的步骤")?;
            let nodes: Vec<_> = map["stages"]
                .as_array()
                .into_iter()
                .flatten()
                .flat_map(|stage| stage["nodes"].as_array().into_iter().flatten())
                .filter(|node| node["id"].as_str().is_some_and(|id| selected.contains(id)))
                .collect();
            Material::sections([
                ("步骤核对问题", diagnostics),
                ("维护规则", section("维护规则")?.into()),
                ("待补步骤", json!(nodes).to_string()),
            ])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_subfolder_map_cannot_be_saved_elsewhere_in_the_same_checkout() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = resolved(tmp.path()).unwrap();
        let source = repo.join("src");
        fs::create_dir(&source).unwrap();
        let settings = repo.join("data/workspace.json");
        let inside_checkout = Some(Path::new("maps/arch-map.json"));
        assert!(place(Workspace { repo, source }, inside_checkout, &settings).is_err());
        assert!(!settings.parent().unwrap().exists());
    }

    #[test]
    fn simultaneous_creates_publish_one_complete_external_map() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path().join("repo");
        fs::create_dir(&repo).unwrap();
        let state = tmp.path().join("data/workspace.json");
        let gate = std::sync::Barrier::new(2);
        let results = std::thread::scope(|threads| {
            let create_one = || {
                gate.wait();
                create(&repo, Some(Path::new("maps/repo/arch-map.json")), &state)
            };
            let other = threads.spawn(create_one);
            [create_one(), other.join().unwrap()]
        });
        let (path, error) = match &results {
            [Ok((path, _)), Err(error)] | [Err(error), Ok((path, _))] => (path, error),
            outcomes => panic!("expected exactly one map: {outcomes:?}"),
        };
        assert!(error.contains("已有文件"), "{error}");
        assert_eq!(Project::open(path).unwrap().doc.project, "repo");
        assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
        for target in [
            repo.join("nested/map.json"),
            tmp.path().join("elsewhere/map.json"),
        ] {
            assert!(create(&repo, Some(&target), &state).is_err());
            assert!(!target.parent().unwrap().exists());
        }
    }

    #[test]
    fn an_empty_map_is_drawn_over_and_one_with_steps_is_left_alone() {
        let tmp = tempfile::tempdir().unwrap();
        let target = tmp.path().join("arch-map.json");
        let draft = json!({"schema": 2, "project": "p", "stages": [{"id": "A", "name": "a", "nodes": [{"id": "A1"}]}]});
        fs::write(
            &target,
            r#"{"schema": 2, "project": "p", "stages": [], "modules": []}"#,
        )
        .unwrap();
        let revision =
            || archmap_infra::map_edit::revision(&target, &fs::read(&target).unwrap()).unwrap();
        let before = revision();
        let empty = fs::read(&target).unwrap();
        let edit = String::from_utf8(empty.clone())
            .unwrap()
            .replace("\"p\"", "\"q\"");
        fs::write(&target, &edit).unwrap();
        assert!(replace_empty(&target, &before, draft.clone()).is_err());
        assert_eq!(fs::read_to_string(&target).unwrap(), edit);
        fs::write(&target, empty).unwrap();
        replace_empty(&target, &before, draft).unwrap();
        let now: Value = serde_json::from_slice(&fs::read(&target).unwrap()).unwrap();
        assert_eq!(now["stages"][0]["nodes"][0]["id"], "A1");
        let other = json!({"schema": 2, "project": "p", "stages": []});
        assert!(
            replace_empty(&target, &revision(), other).is_err(),
            "it has steps now"
        );
        let kept: Value = serde_json::from_slice(&fs::read(&target).unwrap()).unwrap();
        assert_eq!(kept, now);
        assert_eq!(
            fs::read_dir(tmp.path()).unwrap().count(),
            1,
            "no temporary file left"
        );
    }
}
