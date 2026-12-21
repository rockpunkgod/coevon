//! Explicit, project-local setup. Detection never invokes an editor. The
//! legacy blank-map init and personal MCP setup remain separate opt-ins.
mod managed;
mod mcp;
mod plan;
pub(crate) use mcp::{codex_mcp, verify_mcp};
pub(crate) use plan::read as read_managed;

use super::{
    connect::{self, Client},
    guard::{self, Selection},
    quick::View,
};
use archmap_core::MapDocument;
use archmap_infra::{activity, guide, i18n::say, map_edit, Workspace};
use clap::Args;
use plan::Plan;
use serde_json::{json, Value};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

#[derive(Args)]
pub struct Options {
    #[arg(long, conflicts_with = "agents")]
    project: Option<String>,
    #[arg(long, conflicts_with = "agents")]
    root: Option<String>,
    /// Prepare a map if missing, project rules and a local index. No global settings.
    #[arg(long)]
    agents: bool,
    /// Override auto-detection for project instructions and optional hooks.
    #[arg(long, requires = "agents", value_enum, value_delimiter = ',')]
    client: Vec<Client>,
    /// Protect structured Codex/Claude edits. Repeat for each selected guide group.
    #[arg(long,requires="agents",value_name="GROUP",conflicts_with_all=["remove","unprotect"])]
    allow: Vec<String>,
    /// Add a compact project MCP server for codex, claude or cursor.
    #[arg(long,requires="agents",value_enum,hide_possible_values=true,value_delimiter=',',conflicts_with_all=["remove","unprotect"])]
    mcp: Vec<Client>,
    /// Remove just the managed edit hooks and selection.
    #[arg(long, requires = "agents", conflicts_with = "remove")]
    unprotect: bool,
    /// Remove managed instructions, local binding and hooks. Keeps the map and MCP servers.
    #[arg(long, requires = "agents")]
    remove: bool,
    /// Preview paths, without changing any files.
    #[arg(long, requires = "agents")]
    preview: bool,
    /// Require the same map revision that was reviewed in the desktop.
    #[arg(long, requires = "agents")]
    expected: Option<String>,
}

fn canonical(p: &Path) -> Result<PathBuf, String> {
    dunce::canonicalize(p).map_err(|e| e.to_string())
}

impl Options {
    fn targets<'a>(&'a self, detected: &'a [Client]) -> &'a [Client] {
        if self.client.is_empty() {
            detected
        } else {
            &self.client
        }
    }

    fn instructions(
        &self,
        repo: &Path,
        map: &Path,
        exe: &Path,
        detected: &[Client],
    ) -> Result<(Vec<Client>, Plan), String> {
        let mut clients = self.targets(detected).to_vec();
        clients.extend_from_slice(&self.mcp);
        clients.sort();
        clients.dedup();
        let mut plan = Plan::default();
        if !self.unprotect {
            let general = clients.is_empty() || clients.iter().any(|c| *c != Client::Claude);
            for (name, needed) in [
                ("AGENTS.md", general),
                ("CLAUDE.md", clients.contains(&Client::Claude)),
            ] {
                if needed || self.remove {
                    plan.change(repo.join(name), |old| managed::rules(old, self.remove))?;
                }
            }
            managed::locator(&mut plan, repo, map, exe, self.remove)?;
        }
        Ok((clients, plan))
    }
}

pub fn run(map: Option<PathBuf>, repo: Option<PathBuf>, options: Options) -> Result<(), String> {
    if !options.agents {
        return super::publishing::init(
            map.as_deref(),
            options.project,
            options.root,
            repo.as_deref(),
        );
    }
    if std::env::var_os("ARCHMAP_TASK_REPO").is_some() {
        return Err("任务中不能修改编辑器接入".into());
    }
    if options.mcp.contains(&Client::Windsurf) {
        return Err(mcp::WINDSURF.into());
    }
    let repo = canonical(repo.as_deref().unwrap_or(Path::new(".")))?;
    let default = repo.join("docs/arch-map.json");
    let path = match map {
        None => default.clone(),
        Some(p) if p.is_dir() => p.join("docs/arch-map.json"),
        Some(p) => p,
    };
    let path = std::path::absolute(path).map_err(|e| e.to_string())?;
    if !path.try_exists().map_err(|e| e.to_string())? {
        if path != default
            || options.remove
            || options.unprotect
            || options.expected.is_some()
            || !options.allow.is_empty()
            || activity::resolved(&path)? != path
        {
            return Err("请先指定当前项目已有的地图".into());
        }
        if options.preview {
            let exe = canonical(&std::env::current_exe().map_err(|e| e.to_string())?)?;
            let detected = connect::detect(&repo)?;
            let (clients, plan) = options.instructions(&repo, &path, &exe, &detected)?;
            let mut paths = vec![path.clone()];
            paths.extend(plan.paths().into_iter().map(Path::to_owned));
            for client in options.mcp.into_iter().collect::<BTreeSet<_>>() {
                paths.push(repo.join(mcp::project_file(client)?));
            }
            println!(
                "{}",
                json!({"createMap":path,"detected":detected,"clients":clients,"paths":paths,"changed":false,"preview":true})
            );
            return Ok(());
        }
        // Don't leave a draft behind if a rule conflict or a failed probe
        // prevents the rest of setup. Roll back only our unchanged draft.
        let text = super::scan::first_map_text(Some(repo.clone()), None)?;
        let mut draft = Plan::default();
        draft.change(path.clone(), |old| match old {
            None => Ok(Some(text)),
            Some(_) => Err(plan::conflict()),
        })?;
        return draft.apply(|| existing(&path, &repo, options, true));
    }
    existing(&path, &repo, options, false)
}

fn existing(path: &Path, repo: &Path, options: Options, created: bool) -> Result<(), String> {
    let path = canonical(path)?;
    let bytes = fs::read(&path).map_err(|e| e.to_string())?;
    let doc: MapDocument = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let ws = Workspace::bind(&path, &doc, Some(repo))?;
    let view = View {
        ws: &ws,
        path: &path,
        bytes: &bytes,
        doc: &doc,
        activity_root: None,
    };
    println!("{}", configure(&view, options, created)?);
    Ok(())
}

fn configure(view: &View, options: Options, created: bool) -> Result<Value, String> {
    let revision = map_edit::revision(view.path, view.bytes)?;
    if options
        .expected
        .as_ref()
        .is_some_and(|expected| expected != &revision)
    {
        return Err(say("guide-agent-stale", &[]));
    }
    let repo = &view.ws.repo;
    let exe = canonical(&std::env::current_exe().map_err(|e| e.to_string())?)?;
    let detected = connect::detect(repo)?;
    let (clients, mut plan) = options.instructions(repo, view.path, &exe, &detected)?;
    let hook_clients: Vec<_> = options
        .targets(&detected)
        .iter()
        .copied()
        .filter(|c| matches!(c, Client::Claude | Client::Codex))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let removing = options.remove || options.unprotect;
    let mut new = None;
    if !options.allow.is_empty() {
        if hook_clients.is_empty() {
            return Err(say("guide-agent-no-hook", &[]));
        }
        let cmd = managed::command(&exe, view)?;
        new = Some(Selection::new(view, options.allow, hook_clients, cmd)?);
    }
    if removing || new.is_some() {
        let file = guard::location(view)?;
        let prev = plan::read(&file)?;
        let prior = prev
            .as_deref()
            .map(serde_json::from_str::<Selection>)
            .transpose()
            .map_err(|_| plan::conflict())?;
        managed::hooks(&mut plan, repo, prior.as_ref(), new.as_mut())?;
        plan.change(file, |v| {
            if v != prev.as_deref() {
                return Err(plan::conflict());
            }
            new.as_ref()
                .map(serde_json::to_string)
                .transpose()
                .map_err(|e| e.to_string())
        })?;
    }
    for client in options.mcp.into_iter().collect::<BTreeSet<_>>() {
        let mut entry = super::mcp::configuration(view.path, repo, client.name(), true, true)?
            ["mcpServers"]["coevon"]
            .take();
        if !options.preview {
            verify_mcp(&entry)?;
        }
        if client == Client::Claude {
            entry["type"] = "stdio".into();
        }
        mcp::add(&mut plan, repo, client, &entry)?;
    }
    let mut stats = None;
    if !options.preview {
        if !removing {
            stats = Some(guide::index::refresh(
                view.doc, view.ws, view.path, view.bytes,
            )?);
            let args = [
                "--repo",
                repo.to_str().ok_or("UTF-8")?,
                "--map",
                view.path.to_str().ok_or("UTF-8")?,
                "entry",
            ];
            if !mcp::probe(&args, b"", 0)?.starts_with(b"# ") {
                return Err(say("guide-agent-probe", &[]));
            }
        }
        plan.apply(|| {
            if fs::read(view.path).map_err(|e| e.to_string())? != view.bytes {
                return Err(say("guide-agent-stale", &[]));
            }
            if let Some(selection) = &new {
                verify_guard(view, selection)?;
            }
            Ok(())
        })?;
    }
    let mut paths = plan.paths();
    if created {
        paths.insert(0, view.path);
    }
    Ok(
        json!({"detected":detected,"clients":clients,"revision":revision,"preview":options.preview,
        "changed":!options.preview && !paths.is_empty(),"paths":paths,"index":stats,
        "protect":new.as_ref().map(|s|&s.clients),"allowed":new.as_ref().map(|s|&s.files)}),
    )
}

fn verify_guard(view: &View, selection: &Selection) -> Result<(), String> {
    let repo = &view.ws.repo;
    let args = [
        "--repo",
        repo.to_str().ok_or("UTF-8")?,
        "--map",
        view.path.to_str().ok_or("UTF-8")?,
        "guard",
    ];
    let allowed = selection.files.first().ok_or_else(plan::conflict)?;
    for client in &selection.clients {
        for (file, code) in [(allowed.as_str(), 0), (".git/config", 2)] {
            let (tool, data) = if *client == Client::Codex {
                (
                    "apply_patch",
                    json!({"command":format!("*** Begin Patch\n*** Update File: {file}\n@@\n-a\n+b\n*** End Patch")}),
                )
            } else {
                ("Edit", json!({"file_path":repo.join(file)}))
            };
            let event = json!({"cwd":repo,"hook_event_name":"PreToolUse","tool_name":tool,"tool_input":data});
            let out = mcp::probe(&args, event.to_string().as_bytes(), code)?;
            if !out.is_empty() {
                return Err(say("guide-agent-probe", &[]));
            }
        }
    }
    Ok(())
}
