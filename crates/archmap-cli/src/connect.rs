//! Opt-in, read-only editor setup for the currently bound workspace.
use archmap_infra::{activity, i18n::say};
use clap::{Args, ValueEnum};
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

#[derive(Args)]
pub struct Options {
    #[arg(long, value_enum)]
    client: Option<Client>,
    /// Write only after the user selects and confirms a client.
    #[arg(long, requires = "client")]
    apply: bool,
}

#[derive(
    Clone, Copy, Debug, ValueEnum, Serialize, serde::Deserialize, PartialEq, Eq, PartialOrd, Ord,
)]
#[serde(rename_all = "lowercase")]
pub enum Client {
    Cursor,
    Windsurf,
    Claude,
    Codex,
}

impl Client {
    pub fn name(self) -> &'static str {
        match self {
            Self::Cursor => "Cursor",
            Self::Windsurf => "Windsurf",
            Self::Claude => "Claude Code",
            Self::Codex => "Codex",
        }
    }

    fn config(self) -> Option<&'static str> {
        match self {
            Self::Cursor => Some(".cursor/mcp.json"),
            Self::Windsurf => Some(".codeium/windsurf/mcp_config.json"),
            Self::Claude | Self::Codex => None,
        }
    }

    fn executable(self, home: &Path, repo: &Path, paths: &[PathBuf]) -> Option<PathBuf> {
        let bin = match self {
            Self::Cursor => "cursor",
            Self::Windsurf => "windsurf",
            Self::Claude => "claude",
            Self::Codex => "codex",
        };
        let native = format!("{bin}{}", env::consts::EXE_SUFFIX);
        let mut dirs = vec![home.join(".local/bin")];
        if cfg!(windows) {
            dirs.push(home.join("AppData/Local/Programs").join(bin));
            if let Some(local) = env::var_os("LOCALAPPDATA") {
                dirs.push(PathBuf::from(local).join("Programs").join(bin));
            }
        }
        dirs.extend_from_slice(paths);
        let mut names = vec![native];
        if cfg!(windows) && self != Self::Claude {
            names.push(format!("{bin}.cmd"));
        }
        dirs.into_iter()
            .filter(|d| d.is_absolute())
            .flat_map(|dir| names.iter().map(move |n| dir.join(n)))
            .filter(|p| p.is_file())
            .filter_map(|p| dunce::canonicalize(p).ok())
            .find(|p| !activity::inside(p, repo))
    }
}

pub fn detect(repo: &Path) -> Result<Vec<Client>, String> {
    let home = env::home_dir()
        .and_then(|p| dunce::canonicalize(p).ok())
        .ok_or_else(|| say("guide-editor-home", &[]))?;
    let paths: Vec<_> = env::split_paths(&env::var_os("PATH").unwrap_or_default()).collect();
    Ok(Client::value_variants()
        .iter()
        .copied()
        .filter(|c| {
            let settings = match c {
                Client::Codex => env::var_os("CODEX_HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| home.join(".codex")),
                Client::Claude => home.join(".claude"),
                Client::Cursor => home.join(".cursor"),
                Client::Windsurf => home.join(".codeium/windsurf"),
            };
            settings.is_dir() || c.executable(&home, repo, &paths).is_some()
        })
        .collect())
}

pub fn run(view: &crate::quick::View, options: Options) -> Result<Value, String> {
    let (map, repo) = (view.path, view.ws.repo.as_path());
    let home = env::home_dir()
        .and_then(|p| dunce::canonicalize(p).ok())
        .ok_or_else(|| say("guide-editor-home", &[]))?;
    let paths: Vec<_> = env::split_paths(&env::var_os("PATH").unwrap_or_default()).collect();
    let mut clients = Vec::new();
    let installed = detect(repo)?;
    for &client in Client::value_variants() {
        if options.client.is_some_and(|wanted| wanted != client) {
            continue;
        }
        let config = if client == Client::Codex {
            Some(repo.join(".codex/config.toml"))
        } else {
            client.config().map(|p| home.join(p))
        };
        let detected = installed.contains(&client);
        if !options.apply {
            clients.push(
                json!({"key":client, "name":client.name(),"detected":detected,"config":config,"hook":matches!(client,Client::Claude|Client::Codex),"rules":if client==Client::Claude{"CLAUDE.md"}else{"AGENTS.md"}}),
            );
            continue;
        }
        if !detected {
            return Err(say("guide-editor-missing", &[]));
        }
        let mut entry = super::mcp::configuration(map, repo, client.name(), true, true)?
            ["mcpServers"]["coevon"]
            .take();
        super::setup::verify_mcp(&entry)?;
        if client == Client::Codex {
            return super::setup::codex_mcp(repo, &entry);
        }
        if let Some(file) = config {
            return install(&home, &file, &entry);
        }
        entry["type"] = "stdio".into();
        let exe = client
            .executable(&home, repo, &paths)
            .ok_or_else(|| say("guide-editor-missing", &[]))?;
        let mut command = Command::new(exe);
        command
            .current_dir(repo)
            .args([
                "mcp",
                "add-json",
                "coevon",
                &entry.to_string(),
                "--scope",
                "local",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        let error = || say("guide-editor-claude", &[]);
        let mut child = command.spawn().map_err(|_| error())?;
        let start = Instant::now();
        loop {
            match child.try_wait() {
                Ok(Some(s)) if s.success() => return Ok(json!({"changed":true,"backup":null})),
                Ok(Some(_)) => return Err(error()),
                Ok(None) if start.elapsed() < Duration::from_secs(20) => {
                    std::thread::sleep(Duration::from_millis(60))
                }
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(error());
                }
            }
        }
    }
    let saved = crate::guard::Selection::load(view);
    let scope = match &saved {
        Ok(Some(s)) => json!({"files":s.files,"groups":s.groups,"clients":s.clients}),
        Ok(None) => Value::Null,
        Err(_) => json!({"stale":true}),
    };
    Ok(
        json!({"clients":clients,"scope":scope,"installed":repo.join(".coevon/local/cli.json").is_file()}),
    )
}

fn read(file: &Path) -> Result<Option<Vec<u8>>, String> {
    match fs::symlink_metadata(file) {
        Ok(m) if m.is_file() && m.len() <= 4 * 1024 * 1024 => {
            fs::read(file).map(Some).map_err(|e| e.to_string())
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        _ => Err(say("guide-editor-invalid", &[])),
    }
}

fn install(home: &Path, file: &Path, entry: &Value) -> Result<Value, String> {
    let invalid = || say("guide-editor-invalid", &[]);
    let io = |e: io::Error| e.to_string();
    let parent = file.parent().ok_or_else(invalid)?;
    // Do not follow junctions, symlinks, or broken links out of the known profile path.
    if !file.starts_with(home) || activity::resolved(file)? != file {
        return Err(invalid());
    }
    let old = read(file)?;
    let mut doc = match &old {
        None => json!({}),
        Some(bytes) => {
            serde_json::from_slice(bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes))
                .map_err(|_| invalid())?
        }
    };
    let servers = doc
        .as_object_mut()
        .ok_or_else(invalid)?
        .entry("mcpServers")
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .ok_or_else(invalid)?;
    if let Some(previous) = servers.get("coevon") {
        return if previous == entry {
            Ok(json!({"changed":false,"backup":null}))
        } else {
            Err(say("guide-editor-conflict", &[]))
        };
    }
    servers.insert("coevon".to_string(), entry.clone());
    fs::create_dir_all(parent).map_err(io)?;
    let staged = |bytes: &[u8]| {
        let mut temp = tempfile::Builder::new()
            .prefix(".coevon-")
            .suffix(".bak")
            .tempfile_in(parent)
            .map_err(io)?;
        temp.write_all(bytes).map_err(io)?;
        temp.as_file().sync_all().map_err(io)?;
        Ok::<_, String>(temp)
    };
    let new = staged(format!("{doc:#}\n").as_bytes())?;
    if activity::resolved(file)? != file || read(file)? != old {
        return Err(say("guide-editor-conflict", &[]));
    }
    let backup = if let Some(old) = old {
        let (_, backup) = staged(&old)?.keep().map_err(|e| io(e.error))?;
        new.persist(file).map_err(|e| io(e.error))?;
        Some(backup)
    } else {
        new.persist_noclobber(file).map_err(|e| io(e.error))?;
        None
    };
    Ok(json!({"changed":true,"backup":backup}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn connection_preserves_user_entries_and_never_replaces_a_different_project() {
        let tmp = tempfile::tempdir().unwrap();
        let home = dunce::canonicalize(tmp.path()).unwrap();
        let file = home.join(Client::Cursor.config().unwrap());
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        let old = br#"{"mcpServers":{"mine":{"command":"mine"}},"enabled":true}"#;
        fs::write(&file, old).unwrap();
        let entry =
            json!({"command":"coevon","args":["--map","dir with spaces","mcp","--read-only"]});
        let result = install(&home, &file, &entry).unwrap();
        assert_eq!(fs::read(result["backup"].as_str().unwrap()).unwrap(), old);
        let saved = fs::read(&file).unwrap();
        let state: Value = serde_json::from_slice(&saved).unwrap();
        assert_eq!(state["mcpServers"]["coevon"], entry);
        assert_eq!(state["mcpServers"]["mine"]["command"], "mine");
        assert_eq!(state["enabled"], true);
        assert_eq!(install(&home, &file, &entry).unwrap()["changed"], false);
        assert!(install(&home, &file, &json!({})).is_err());
        assert_eq!(fs::read(&file).unwrap(), saved);
    }
    #[test]
    fn connection_rejects_invalid_settings_and_can_create_new_files() {
        let tmp = tempfile::tempdir().unwrap();
        let home = dunce::canonicalize(tmp.path()).unwrap();
        let file = home.join(Client::Windsurf.config().unwrap());
        assert!(install(&home, &file, &json!({})).unwrap()["backup"].is_null());
        for text in ["[]", "bad", r#"{"mcpServers":null}"#] {
            fs::write(&file, text).unwrap();
            assert!(install(&home, &file, &json!({})).is_err());
            assert_eq!(fs::read_to_string(&file).unwrap(), text);
        }
    }
}
