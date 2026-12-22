use crate::Session;
use archmap_core::facts::{FactProvider, SymbolQuery};
use archmap_infra::i18n::say;
use archmap_infra::{
    Workspace,
    facts::{Index, safe_file},
    git,
};
use serde_json::Value;
use std::{
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};

#[derive(PartialEq, Eq, Debug)]
struct SymbolKey {
    project: PathBuf,
    checkout: Option<(String, String)>,
    source_root: PathBuf,
    file: PathBuf,
    file_sha: String,
    engine_sha: String,
    symbol: String,
}
impl SymbolKey {
    fn read(
        project: &Path,
        ws: &Workspace,
        file: &Path,
        engine: &Path,
        symbol: &str,
    ) -> Result<Self, String> {
        Ok(Self {
            project: project.to_owned(),
            checkout: git::text(
                &ws.repo,
                &["rev-parse", "--absolute-git-dir", "--abbrev-ref", "HEAD"],
            )
            .ok()
            .zip(git::text(&ws.repo, &["rev-parse", "--verify", "HEAD"]).ok()),
            source_root: ws.source.clone(),
            file: file.to_owned(),
            file_sha: git::digest_file(file)?,
            engine_sha: git::digest_file(engine)?,
            symbol: symbol.to_owned(),
        })
    }
}
#[derive(Default)]
pub struct SymbolCache(Mutex<Option<(SymbolKey, u64)>>);
impl SymbolCache {
    fn get(&self, key: &SymbolKey) -> Option<u64> {
        key.checkout.as_ref()?;
        self.0
            .lock()
            .ok()?
            .as_ref()
            .filter(|(old, _)| old == key)
            .map(|(_, n)| *n)
    }
    fn remember(&self, key: SymbolKey, line: u64) {
        if key.checkout.is_some()
            && let Ok(mut previous) = self.0.lock()
        {
            *previous = Some((key, line));
        }
    }
}

#[derive(Debug, Clone)]
pub struct Link {
    file: String,
    symbol: String,
    config: bool,
    in_repo: bool,
    line: Option<u64>,
}
impl Link {
    pub fn parse(v: &Value, in_repo: bool) -> Option<Self> {
        if let Some(raw) = v.as_str() {
            let (file, symbol) = archmap_core::anchor_text::split_anchor(raw);
            return Some(Self {
                file: file.replace('\\', "/"),
                symbol: symbol.into(),
                config: false,
                in_repo: false,
                line: None,
            });
        }
        let file = v["file"].as_str()?;
        Some(Self {
            file: file.replace('\\', "/"),
            symbol: v["symbol"].as_str().unwrap_or_default().into(),
            config: v["kind"] == "config",
            in_repo,
            line: v["range"]["start_line"]
                .as_u64()
                .or_else(|| v["line"].as_u64()),
        })
    }
    fn resolve(
        &self,
        ws: &Workspace,
        project: &Path,
        cache: &SymbolCache,
        cancel: Arc<AtomicBool>,
    ) -> Result<(PathBuf, Option<u64>), String> {
        let root = if self.in_repo { &ws.repo } else { &ws.source };
        safe_file(root, &self.file)?;
        let relative = crate::dispatch::scope_file(root, &ws.repo, &self.file)?;
        let path = safe_file(&ws.repo, &relative)?;
        if !path.is_file() {
            return Err(say("srcl-source-file-can-t", &[("file", &self.file)]));
        }
        if self.symbol.is_empty() || self.symbol.bytes().all(|b| b.is_ascii_digit()) {
            let line = if self.symbol.is_empty() {
                self.line
            } else {
                Some(
                    self.symbol
                        .parse()
                        .map_err(|_| say("srcl-line-number-too-large", &[]))?,
                )
            };
            if let Some(line) = line {
                let wanted =
                    usize::try_from(line).map_err(|_| say("srcl-line-number-too-large", &[]))?;
                let mut lines =
                    BufReader::new(std::fs::File::open(&path).map_err(|e| e.to_string())?).lines();
                if wanted == 0
                    || lines
                        .nth(wanted - 1)
                        .transpose()
                        .map_err(|e| e.to_string())?
                        .is_none()
                {
                    return Err(say("srcl-line-number-outside-current", &[]));
                }
            }
            return Ok((path, line));
        }
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        if self.config
            || ["ioc", "asm", "s", "dts", "dtsi", "overlay", "ld"].contains(&ext.as_str())
        {
            let reader = BufReader::new(std::fs::File::open(&path).map_err(|e| e.to_string())?);
            let mut found = None;
            for (i, line) in reader.lines().enumerate() {
                let line = line.map_err(|e| e.to_string())?;
                if line
                    .trim_start_matches('\u{feff}')
                    .trim_start()
                    .strip_prefix(&self.symbol)
                    .is_some_and(|rest| rest.trim_start().starts_with([':', '=']))
                {
                    if found.is_some() {
                        return Err(say("srcl-setting-defined-in-several", &[]));
                    }
                    found = Some(i as u64 + 1);
                }
            }
            return found
                .map(|n| (path, Some(n)))
                .ok_or_else(|| say("srcl-setting-can-t-be", &[]));
        }
        let relative = path
            .strip_prefix(&ws.repo)
            .map_err(|_| say("srcl-file-outside-worktree", &[]))?
            .to_string_lossy()
            .replace('\\', "/");
        let engine = Index::installed();
        let key = SymbolKey::read(project, ws, &path, &engine, &self.symbol)?;
        if let Some(line) = cache.get(&key) {
            return Ok((path, Some(line)));
        }
        let index = Index::refresh_controlled(&engine, ws, None, cancel)?;
        let rows = index.locate(
            index.snapshot(),
            &SymbolQuery {
                file: Some(relative),
                symbol: Some(self.symbol.clone()),
                ..Default::default()
            },
        )?;
        let [item] = rows.as_slice() else {
            return Err(say(
                "srcl-symbol-matches-in-current",
                &[("symbol", &self.symbol), ("rows_count", &rows.len())],
            ));
        };
        let line = item["range"]["start_line"]
            .as_u64()
            .filter(|n| *n > 0)
            .ok_or(say("srcl-function-s-place-in", &[]))?;
        index.ensure_fresh()?;
        if key != SymbolKey::read(project, ws, &path, &engine, &self.symbol)? {
            return Err(say("srcl-code-changed-while-finding", &[]));
        }
        cache.remember(key, line);
        Ok((path, Some(line)))
    }
}

pub fn editor(repo: &Path) -> Result<PathBuf, String> {
    let dirs = std::env::var_os("PATH").unwrap_or_default();
    let root = repo.canonicalize().map_err(|e| e.to_string())?;
    let candidates: Vec<PathBuf> = if cfg!(windows) {
        std::env::split_paths(&dirs)
            .filter(|d| d.is_absolute() && d.ends_with("bin") && d.join("code.cmd").is_file())
            .filter_map(|d| d.parent().map(|p| p.join("Code.exe")))
            .collect()
    } else {
        // An app opened from the Dock or a launcher does not get the terminal's PATH.
        let app = "Applications/Visual Studio Code.app/Contents/Resources/app/bin";
        let home = std::env::var_os("HOME").map(|home| PathBuf::from(home).join(app));
        std::env::split_paths(&dirs)
            .chain(home)
            .chain([Path::new("/").join(app)])
            .chain(["/usr/local/bin", "/usr/bin", "/snap/bin"].map(PathBuf::from))
            .filter(|d| d.is_absolute())
            .map(|d| d.join("code"))
            .collect()
    };
    candidates
        .into_iter()
        .filter_map(|p| p.canonicalize().ok())
        .find(|p| p.is_file() && !p.starts_with(&root))
        .ok_or_else(|| say("srcl-vs-code-can-t", &[]))
}
struct Location {
    file: PathBuf,
    line: Option<u64>,
    symbol: String,
}
pub struct Pending {
    key: PathBuf,
    rx: mpsc::Receiver<Result<Location, String>>,
    copy: bool,
    cancel: Arc<AtomicBool>,
}
impl Drop for Pending {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
    }
}
pub fn start(s: &mut Session, link: Link, copy: bool) {
    let Some(p) = &s.project else { return };
    if p.is_overview() && !link.config && !link.symbol.bytes().all(|b| b.is_ascii_digit()) {
        s.notice = say("overview-no-index", &[]);
        return;
    }
    let ws = p.binding();
    let project = p.key.clone();
    let cache = s.symbols.clone();
    let wake = s.wake.clone();
    let (tx, rx) = mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    s.source_pending = Some(Pending {
        key: p.key.clone(),
        rx,
        copy,
        cancel: cancel.clone(),
    });
    s.notice = say("srcl-finding-current-source", &[]);
    std::thread::spawn(move || {
        let result = link
            .resolve(&ws, &project, &cache, cancel)
            .map(|(file, line)| Location {
                file,
                line,
                symbol: link.symbol,
            });
        let _ = tx.send(result);
        wake.now();
    });
}
pub fn poll(s: &mut Session) {
    let Some(job) = &s.source_pending else { return };
    if s.project
        .as_ref()
        .is_none_or(|project| project.key != job.key)
    {
        s.source_pending = None;
        return;
    }
    let result = match job.rx.try_recv() {
        Ok(r) => r,
        Err(mpsc::TryRecvError::Empty) => return,
        Err(_) => Err(say("srcl-source-finding-thread-has", &[])),
    };
    let task = s.source_pending.take().unwrap();
    let Some(p) = s.project.as_ref().filter(|p| p.key == task.key) else {
        return;
    };
    let result = result.and_then(|Location { file, line, symbol }| {
        let rel = file
            .strip_prefix(&p.repo)
            .map_err(|_| say("srcl-file-outside-worktree", &[]))?
            .to_string_lossy()
            .replace('\\', "/");
        let safe = safe_file(&p.repo, &rel)?;
        if !safe.is_file() {
            return Err(say("srcl-source-file-has-been", &[]));
        }
        let location = if let Some(n) = line {
            format!("{}:{n}", safe.display())
        } else {
            safe.to_string_lossy().into_owned()
        };
        if task.copy {
            let text = if symbol.is_empty() || symbol.bytes().all(|b| b.is_ascii_digit()) {
                location.clone()
            } else {
                format!("{location}  {symbol}")
            };
            s.events
                .push(serde_json::json!({"event": "copy", "text": text}));
            Ok(say("srcl-copied", &[("location", &location)]))
        } else {
            let editor = editor(&p.repo)?;
            let mut cmd = std::process::Command::new(editor);
            cmd.arg("--new-window");
            if line.is_some() {
                cmd.arg("--goto");
            }
            cmd.arg(&location).spawn().map_err(|e| e.to_string())?;
            Ok(say("srcl-opened", &[("location", &location)]))
        }
    });
    match result {
        Ok(message) => {
            s.notice = message;
            s.error.clear()
        }
        Err(e) => {
            s.notice.clear();
            s.error = e
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plain_and_unborn_project_files_bypass_the_checkout_cache() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path().join("firmware");
        std::fs::create_dir(&repo).unwrap();
        let doc = repo.join("arch-map.json");
        std::fs::write(&doc, r#"{"stages":[]}"#).unwrap();
        let source = repo.join("board.py");
        std::fs::write(&source, "def bring_up():\n    return 1\n").unwrap();
        let binary = tmp.path().join("cbm-fingerprint");
        std::fs::write(&binary, "engine fixture").unwrap();
        let binding = crate::project::Project::open(&doc).unwrap().binding();
        let cache = SymbolCache::default();
        for unborn in [false, true] {
            if unborn {
                git::run(&repo, &["init", "-b", "unborn"]).unwrap();
            }
            let key = || SymbolKey::read(&doc, &binding, &source, &binary, "bring_up").unwrap();
            assert!(key().checkout.is_none());
            cache.remember(key(), 123);
            assert_eq!(cache.get(&key()), None);
        }
    }
    #[test]
    #[ignore = "requires pinned CBM 0.9.0 binary set in ARCHMAP_CBM"]
    fn real_named_symbol_in_an_unversioned_directory_uses_current_contents() {
        let tmp = tempfile::tempdir().unwrap();
        let doc = tmp.path().join("arch-map.json");
        std::fs::write(&doc, r#"{"stages":[]}"#).unwrap();
        let file = tmp.path().join("device.py");
        let ws = crate::project::Project::open(&doc).unwrap().binding();
        let link = Link::parse(&Value::from("device.py:bring_up"), false).unwrap();
        let cache = SymbolCache::default();
        for (contents, line) in [
            ("def bring_up():\n    return 1\n", 1),
            ("# moved\n\ndef bring_up():\n    return 2\n", 3),
        ] {
            std::fs::write(&file, contents).unwrap();
            let found = link
                .resolve(&ws, &doc, &cache, Arc::new(AtomicBool::new(false)))
                .unwrap();
            assert_eq!(found.1, Some(line));
        }
    }
    #[test]
    fn verified_symbol_line_cache_requires_same_checkout_contents_and_engine() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path().join("repo");
        std::fs::create_dir(&repo).unwrap();
        let doc = repo.join("arch-map.json");
        std::fs::write(&doc, r#"{"stages":[]}"#).unwrap();
        let source = repo.join("program.rs");
        let binary = tmp.path().join("engine-fixture");
        std::fs::write(&source, "fn act() {}").unwrap();
        std::fs::write(&binary, "engine-v1").unwrap();
        for args in [
            vec!["init", "-b", "initial"],
            vec!["add", "."],
            vec![
                "-c",
                "user.name=Tester",
                "-c",
                "user.email=t@test",
                "commit",
                "-m",
                "fixture",
            ],
        ] {
            git::run(&repo, &args).unwrap();
        }
        let ws = crate::project::Project::open(&doc).unwrap().binding();
        let cache = SymbolCache::default();
        let key = || SymbolKey::read(&doc, &ws, &source, &binary, "act").unwrap();
        cache.remember(key(), 1);
        assert_eq!(cache.get(&key()), Some(1));
        std::fs::write(&source, "\nfn act() {}").unwrap();
        assert_eq!(cache.get(&key()), None);
        std::fs::write(&source, "fn act() {}").unwrap();
        assert_eq!(cache.get(&key()), Some(1));
        std::fs::write(&binary, "engine-v2").unwrap();
        assert_eq!(cache.get(&key()), None);
        std::fs::write(&binary, "engine-v1").unwrap();
        assert_eq!(
            cache.get(
                &SymbolKey::read(&repo.join("other-map.json"), &ws, &source, &binary, "act")
                    .unwrap()
            ),
            None
        );
        assert_eq!(
            cache.get(&SymbolKey::read(&doc, &ws, &source, &binary, "different").unwrap()),
            None
        );
        git::run(&repo, &["switch", "-c", "another-checkout"]).unwrap();
        assert_eq!(cache.get(&key()), None);
    }
    #[test]
    fn only_current_in_scope_file_lines_can_open() {
        let dir = tempfile::tempdir().unwrap();
        let doc = dir.path().join("arch-map.json");
        std::fs::write(&doc, r#"{"stages":[]}"#).unwrap();
        let ws = crate::project::Project::open(&doc).unwrap().binding();
        std::fs::write(
            ws.repo.join("board.ioc"),
            "// test\nUSART.BaudRate=115200\n",
        )
        .unwrap();
        let cache = SymbolCache::default();
        let code = |s: &str| {
            Link::parse(&Value::from(s), false).unwrap().resolve(
                &ws,
                &doc,
                &cache,
                Arc::new(AtomicBool::new(false)),
            )
        };
        assert_eq!(code("board.ioc:USART.BaudRate").unwrap().1, Some(2));
        assert_eq!(code("board.ioc:1").unwrap().1, Some(1));
        for invalid in [
            "board.ioc:3",
            "board.ioc:999999999999999999999999",
            "../board.ioc",
            ".git/config",
        ] {
            assert!(code(invalid).is_err());
        }
        std::fs::write(
            ws.repo.join("board.ioc"),
            "USART.BaudRate=1\nUSART.BaudRate=2\n",
        )
        .unwrap();
        assert!(code("board.ioc:USART.BaudRate").is_err());
    }
}
