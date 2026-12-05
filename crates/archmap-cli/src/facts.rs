use archmap_core::{
    facts::{FactProvider, SymbolQuery},
    Direction,
};
use archmap_infra::{
    facts::{BuildContext, Index},
    git, Workspace,
};
use clap::Args;
use serde_json::{json, Value};
use std::path::{Component, Path, PathBuf};
#[derive(Args)]
pub struct Request {
    pub operation: String,
    #[arg(long)]
    kind: Option<String>,
    #[arg(long)]
    language: Option<String>,
    #[arg(long)]
    signature_hash: Option<String>,
    #[arg(long, default_value = "up")]
    direction: String,
    #[arg(long, default_value_t = 3)]
    depth: usize,
    #[arg(long, default_value_t = 200)]
    limit: usize,
    #[arg(long, default_value = ".")]
    root: PathBuf,
    /// Compilation database selected for snapshot identity.
    #[arg(long)]
    database: Option<PathBuf>,
    /// Compiler driver selected for snapshot identity.
    #[arg(long)]
    driver: Option<PathBuf>,
    #[arg(long)]
    symbol: Option<String>,
    #[arg(long)]
    file: Option<String>,
}
pub fn run(request: Request, repo: &Path) -> Result<bool, String> {
    let info = json!({"repo_path":repo,"root":request.root,"commit":git::text(repo,&["rev-parse","--verify","HEAD"]).ok()});
    let mut answer = json!({"api_version":1,"status":"ok","snapshot":null,"data":null,"warnings":[],"error":null,"request":info});
    let result = (|| -> Result<(), String> {
        let base = dunce::canonicalize(repo).map_err(|e| format!("INVALID_ARGUMENT: {e}"))?;
        if request.root.as_os_str().is_empty()
            || request.root.as_os_str().to_string_lossy().contains('\\')
            || request
                .root
                .components()
                .any(|c| !matches!(c, Component::Normal(_) | Component::CurDir))
        {
            return Err("INVALID_ARGUMENT: expected a relative source directory".into());
        }
        let source = dunce::canonicalize(base.join(&request.root))
            .map_err(|e| format!("INVALID_ARGUMENT: {e}"))?;
        if !source.starts_with(&base) {
            return Err("WORKSPACE_MISMATCH".into());
        }
        if !source.is_dir() {
            return Err("INVALID_ARGUMENT: Source directory does not exist".into());
        }
        let repo = match git::text(&base, &["rev-parse", "--show-toplevel"]) {
            Ok(path) => {
                dunce::canonicalize(path).map_err(|e| format!("WORKSPACE_MISMATCH: {e}"))?
            }
            Err(_) if base.ancestors().any(|d| d.join(".git").exists()) => {
                return Err("WORKSPACE_MISMATCH: Git checkout cannot be inspected".into())
            }
            Err(_) => base,
        };
        let scope = source
            .strip_prefix(&repo)
            .map_err(|_| "WORKSPACE_MISMATCH")?
            .to_string_lossy()
            .replace('\\', "/");
        answer["request"]["repo_path"] = json!(repo);
        answer["request"]["root"] = json!(if scope.is_empty() { "." } else { &scope });
        let build = match (request.database.as_deref(), request.driver.as_deref()) {
            (Some(database), Some(driver)) => Some(BuildContext::open(database, driver)?),
            (None, None) => None,
            _ => return Err(
                "INVALID_ARGUMENT: Both --database and --driver are required for build identity"
                    .into(),
            ),
        };
        if request.operation == "capabilities" {
            answer["data"] = json!({"api_version":1,"engine_version":"0.9.0","operations":["refresh","locate","symbols_in_file","callers","callees","impact"],"languages":["python","c","cpp","csharp","javascript","typescript","go","rust","java"],"fingerprints":["python","c","cpp"],"normalizer_by_language":{"python":"rustpython-ast-v1","c":"token-v1","cpp":"token-v1"},"build_context":false,"coverage_report":true});
            return Ok(());
        }
        if ![
            "refresh", "locate", "symbols", "callers", "callees", "impact",
        ]
        .contains(&request.operation.as_str())
        {
            return Err("UNSUPPORTED".into());
        }
        if (request.operation == "symbols" && request.file.as_deref().is_none_or(str::is_empty))
            || (!matches!(request.operation.as_str(), "refresh" | "symbols")
                && request.symbol.as_deref().is_none_or(str::is_empty))
        {
            return Err("INVALID_ARGUMENT".into());
        }
        let file = request
            .file
            .map(|raw| {
                if raw.contains('\\') {
                    return Err("INVALID_ARGUMENT: expected repository-relative file".into());
                }
                let cleaned: PathBuf = Path::new(&raw)
                    .components()
                    .filter(|c| *c != Component::CurDir)
                    .collect();
                let file = cleaned.to_string_lossy().replace('\\', "/");
                archmap_infra::facts::safe_file(&repo, &file)?;
                Ok::<_, String>(file)
            })
            .transpose()?;
        let index =
            Index::refresh_with_context(&Index::installed(), &Workspace { repo, source }, build)?;
        let snapshot = json!(index.snapshot());
        let query = SymbolQuery {
            symbol: request.symbol,
            file,
            language: request.language,
            kind: request.kind,
            signature_hash: request.signature_hash,
        };
        let op = request.operation.as_str();
        let data = match op {
            "refresh" => snapshot.clone(),
            "symbols" => {
                let symbols = index.locate(
                    index.snapshot(),
                    &SymbolQuery {
                        file: query.file,
                        ..Default::default()
                    },
                )?;
                if symbols.is_empty() {
                    answer["status"] = "partial".into();
                }
                Value::from(symbols)
            }
            _ => {
                let symbols = index.locate(index.snapshot(), &query)?;
                if symbols.len() != 1 {
                    if symbols.is_empty() && query.signature_hash.is_none() {
                        if let Some(file) = query.file.as_deref() {
                            if index.verified_python_file(file)? {
                                answer["data"] = json!([]);
                                return Err("NOT_FOUND: Direct source parse found no matching definition in this file".into());
                            }
                        }
                    }
                    let (code, message) = if symbols.is_empty() {
                        ("INCOMPLETE_COVERAGE", "No indexed candidate")
                    } else {
                        ("AMBIGUOUS", "Multiple candidates")
                    };
                    answer["status"] = "partial".into();
                    answer["error"] = json!({"code":code,"message":message,"retryable":false});
                    Value::from(symbols)
                } else if op == "locate" {
                    Value::from(symbols)
                } else {
                    let (dir, depth, limit) = match op {
                        "callers" => (Direction::Up, 1, 100001),
                        "callees" => (Direction::Down, 1, 100001),
                        _ => (
                            match request.direction.as_str() {
                                "up" => Direction::Up,
                                "down" => Direction::Down,
                                "both" => Direction::Both,
                                _ => return Err("INVALID_ARGUMENT".into()),
                            },
                            request.depth,
                            request.limit,
                        ),
                    };
                    let graph = index.impact(index.snapshot(), &query, dir, depth, limit)?;
                    if op == "impact" {
                        graph
                    } else {
                        graph["relations"].clone()
                    }
                }
            }
        };
        answer["data"] = data;
        answer["snapshot"] = snapshot;
        answer["warnings"] = json!(["CBM 图谱覆盖有限；没有候选不证明源码中不存在。"]);
        Ok(())
    })();
    if let Err(msg) = &result {
        answer["status"] = "error".into();
        let typed = msg.split(':').next().unwrap_or("");
        let code = match typed {
            "INVALID_ARGUMENT"
            | "ENGINE_UNAVAILABLE"
            | "UNSUPPORTED"
            | "INDEX_NOT_READY"
            | "INDEX_STALE"
            | "WORKSPACE_MISMATCH"
            | "SOURCE_CHANGED"
            | "INCOMPLETE_COVERAGE"
            | "AMBIGUOUS"
            | "NOT_FOUND"
            | "TIMEOUT"
            | "CANCELLED" => typed,
            _ => "ENGINE_ERROR",
        };
        answer["error"] = json!({"code":code,"message":msg,"retryable":matches!(code,"INDEX_STALE"|"SOURCE_CHANGED"|"TIMEOUT"|"CANCELLED"|"ENGINE_ERROR")});
    }
    println!("{}", archmap_infra::python_json(&answer));
    Ok(answer["status"] == "ok")
}
