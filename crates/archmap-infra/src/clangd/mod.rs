//! Trusted external clangd and one audited ARM GCC compilation database entry.
mod database;
mod identity;
mod locations;
mod session;

use serde_json::{json, Value};
use std::{
    fmt::Display,
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::Command,
};

type Result<T> = std::result::Result<T, String>;
fn fault(code: &str, e: impl Display) -> String {
    format!("{code}: {e}")
}
fn canonical(p: &Path) -> Result<PathBuf> {
    dunce::canonicalize(p).map_err(|e| fault("WORKSPACE_MISMATCH", e))
}
fn read_bounded(p: &Path, max: u64) -> Result<Vec<u8>> {
    let mut buf = vec![];
    fs::File::open(p)
        .and_then(|f| f.take(max + 1).read_to_end(&mut buf))
        .map_err(|e| fault("ENGINE_ERROR", e))?;
    if buf.len() as u64 > max {
        return Err(fault("UNSUPPORTED", "Compiler input exceeds size limit"));
    }
    Ok(buf)
}
fn version(exe: &Path) -> Result<String> {
    let mut cmd = Command::new(exe);
    cmd.arg("--version");
    let (out, _, code) = session::plain(cmd, 10)?;
    out.lines()
        .next()
        .filter(|s| code == 0 && !s.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| fault("ENGINE_ERROR", "Tool version unavailable"))
}
/// Return the legacy clangd-check response envelope. Position is one-based UTF-16.
pub fn check(
    repo: &Path,
    database: &Path,
    driver: &Path,
    clangd: &Path,
    file: &Path,
    position: Option<(u32, u32)>,
) -> Value {
    let mut answer = json!({"api_version":1,"status":"error","snapshot":null,"data":null,"warnings":[],"error":null,"request":{"repo_path":repo,"root":".","commit":null}});
    let result = (|| -> Result<()> {
        let repo = canonical(repo)?;
        if file.as_os_str().is_empty()
            || file.to_string_lossy().contains(['\\', ':'])
            || file.components().any(|c| {
                !matches!(
                    c,
                    std::path::Component::Normal(_) | std::path::Component::CurDir
                )
            })
        {
            return Err(fault(
                "INVALID_ARGUMENT",
                "Expected a repository-relative TU path",
            ));
        }
        let tu = canonical(&repo.join(file))?;
        let rel = tu
            .strip_prefix(&repo)
            .map_err(|_| fault("WORKSPACE_MISMATCH", "TU path is outside checkout"))?
            .to_string_lossy()
            .replace('\\', "/");
        if position.is_some_and(|(line, col)| line == 0 || col == 0) {
            return Err(fault("INVALID_ARGUMENT", "Line and column are one-based"));
        }
        let database = canonical(database)?;
        let driver = database::tool(driver, &repo, true)?;
        let clangd = database::tool(clangd, &repo, false)?;
        let inputs = [database.as_path(), driver.as_path(), clangd.as_path()];
        let before = identity::State::capture(&repo, &inputs)?;
        answer["request"] =
            json!({"repo_path":before.repo,"root":before.root,"commit":before.commit});
        let build = &before.config;
        let selection = database::select(&repo, &tu, &database, &driver)?;
        let scratch = tempfile::tempdir().map_err(|e| fault("ENGINE_ERROR", e))?;
        let entry = json!([{"directory":selection.cwd,"file":tu,"arguments":selection.args}]);
        fs::write(
            scratch.path().join("compile_commands.json"),
            entry.to_string(),
        )
        .map_err(|e| fault("ENGINE_ERROR", e))?;
        let command = || {
            let mut cmd = Command::new(&clangd);
            cmd.current_dir(&repo).args([
                "--enable-config=0",
                "--background-index=0",
                "--clang-tidy=0",
            ]);
            cmd.arg(format!(
                "--compile-commands-dir={}",
                scratch.path().display()
            ))
            .arg(format!("--query-driver={}", driver.display()));
            cmd
        };
        let mut verification = command();
        verification.arg(format!("--check={}", tu.display()));
        let (_, log, code) = session::plain(verification, 60)?;
        if !log.contains("Compile command from CDB") || log.contains("Generic fallback command") {
            return Err(fault(
                "INCOMPLETE_COVERAGE",
                "clangd did not use the selected compile command",
            ));
        }
        let diagnostics: Vec<_> = log.lines().filter(|l| l.starts_with("E[")).collect();
        let missing = diagnostics
            .iter()
            .filter(|l| l.contains("file not found"))
            .count();
        let (outline, definitions) = session::lsp(command(), &repo, &tu, position)?;
        let (symbols, locations, relations) =
            locations::facts(&repo, &rel, outline, definitions, position)?;
        let engine_version = version(&clangd)?;
        let driver_version = version(&driver)?;
        if identity::State::capture(&repo, &inputs)? != before {
            return Err(fault(
                "SOURCE_CHANGED",
                "Compile inputs changed during check",
            ));
        }
        let index_id = identity::digest(&json!([before.fingerprint, build, tu]));
        let snapshot = json!({"repo_path":before.repo,"root":before.root,"commit":before.commit,"worktree_fingerprint":before.fingerprint,
            "build_context_fingerprint":build,"engine":"clangd","engine_version":engine_version,"index_id":index_id,
            "indexed_at":chrono::Utc::now().to_rfc3339(),"coverage":"partial"});
        let targets: Vec<_> = selection
            .args
            .iter()
            .filter(|a| a.starts_with("-mcpu=") || a.starts_with("--target="))
            .collect();
        answer["status"] = if diagnostics.is_empty() && code == 0 {
            "ok"
        } else {
            "partial"
        }
        .into();
        answer["snapshot"] = snapshot;
        answer["data"] = json!({"file":file,"driver_version":driver_version,"target":targets,
            "omitted_gcc_reporting_flags":selection.omitted,"diagnostics":diagnostics,"exit_code":code,"missing_headers":missing,
            "symbols":symbols,"definitions":locations,"relations":relations,"evidence":"compiler",
            "certainty":if locations.is_empty(){"unknown"}else{"resolved"},"uncovered":before.gaps});
        answer["warnings"]=json!(["Only this translation unit and build configuration were checked. Dynamic calls are not resolved by this probe."]);
        Ok(())
    })();
    if let Err(message) = result {
        let code = message
            .split_once(": ")
            .map(|(c, _)| c)
            .filter(|s| s.chars().all(|c| c == '_' || c.is_ascii_uppercase()))
            .unwrap_or("ENGINE_ERROR");
        if code == "SOURCE_CHANGED" {
            answer["snapshot"] = Value::Null;
            answer["data"] = Value::Null;
        }
        answer["error"] = json!({"code":code,"message":message,"retryable":code=="SOURCE_CHANGED"||code=="TIMEOUT"});
    }
    answer
}
