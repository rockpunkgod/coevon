mod across;
mod blocked;
mod browser;
mod check;
mod commits;
mod connect;
mod facts;
mod finish;
mod guard;
#[cfg(unix)]
mod interrupt;
mod lookup;
mod mcp;
mod mcp_config;
mod offline_viewer;
mod oneshot;
mod publishing;
mod quick;
mod scan;
mod setup;
mod task;
mod team;
mod windows_entry;
use archmap_core::{
    graph::BusinessGraph, lookup::IdIndex, team::Ownership, Direction, MapDocument,
};
use clap::{Parser, Subcommand};
use std::{
    collections::HashMap,
    fmt::Write as _,
    ops::Range,
    path::{Path, PathBuf},
};
// A path where a command would go is `coevon map <PATH>`, and the map's flags come with it. A command's name is always
// the command (a folder named like one is written ./check); nothing at all prints the help, as before.
#[derive(Parser)]
#[command(name = "coevon", version = option_env!("COEVON_RELEASE").unwrap_or(env!("CARGO_PKG_VERSION")), about = "Coevon 原生架构地图查询")]
#[command(arg_required_else_help = true)]
struct Args {
    #[arg(long, global = true)]
    map: Option<PathBuf>,
    #[arg(long, global = true)]
    repo: Option<PathBuf>,
    /// A folder to map and open in the browser, as `coevon map <PATH>` (a folder named like a command: ./check)
    #[arg(value_name = "PATH")]
    path: Option<PathBuf>,
    #[command(flatten)]
    map_flags: oneshot::Flags,
    #[command(subcommand)]
    command: Option<Command>,
}

// A shell can exit successfully without executing anything. Reject an
// empty --test before creating hooks or using it as acceptance evidence.
fn test_command(value: &str) -> Result<String, &'static str> {
    if value.trim().is_empty() {
        return Err("expected a non-blank test command");
    }
    Ok(value.to_owned())
}

/// The command line as read: the command to run, with the options every command takes.
struct Parsed {
    map: Option<PathBuf>,
    repo: Option<PathBuf>,
    command: Command,
}

impl Args {
    /// The command, with `coevon <PATH>` read as `coevon map <PATH>`. Options without a command or a path ask for one,
    /// as they always have; a path or the map's flags go with no other command.
    fn parsed(self) -> Result<Parsed, clap::Error> {
        use clap::{error::ErrorKind, CommandFactory};
        let mut cli = Args::command();
        let command = match (self.command, self.path) {
            (Some(_), Some(path)) => {
                return Err(cli.error(
                    ErrorKind::ArgumentConflict,
                    format!(
                        "a folder ({}) and a command go one at a time: `coevon <PATH>` is `coevon map <PATH>`",
                        path.display()
                    ),
                ))
            }
            (Some(_), None) if self.map_flags != oneshot::Flags::default() => {
                return Err(cli.error(
                    ErrorKind::ArgumentConflict,
                    "--no-open, --refresh, --lang, --json, --full and --out go with `coevon map` or `coevon <PATH>`",
                ))
            }
            (Some(command), None) => command,
            (None, Some(path)) => {
                if let Some(mistyped) = mistyped_command(&mut cli, &path) {
                    return Err(mistyped);
                }
                Command::Map(oneshot::Request {
                    path: Some(path),
                    flags: self.map_flags,
                })
            }
            (None, None) => {
                let name = cli.get_name().to_owned();
                return Err(cli.error(
                    ErrorKind::MissingSubcommand,
                    format!("'{name}' requires a subcommand but one was not provided"),
                ));
            }
        };
        Ok(Parsed {
            map: self.map,
            repo: self.repo,
            command,
        })
    }
}

/// A word in a command's place that is no folder here but close to a command's name (`coevon chek`): said as clap says
/// a mistyped command, with the command it may be and clap's usage exit code, not as a folder that isn't there.
fn mistyped_command(cli: &mut clap::Command, path: &Path) -> Option<clap::Error> {
    use clap::error::{ContextKind, ContextValue, ErrorKind};
    let word = path.to_str()?;
    if word.is_empty()
        || !word
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        || path.exists()
    {
        return None;
    }
    // clap's own guess, from the commands' names and aliases; what is said comes from `cli` itself.
    let commands = clap::Command::new("coevon").subcommands(cli.get_subcommands().cloned());
    let guess = commands.try_get_matches_from(["coevon", word]).err()?;
    let suggested = guess.get(ContextKind::SuggestedSubcommand)?.clone();
    let mut error = clap::Error::new(ErrorKind::InvalidSubcommand).with_cmd(cli);
    error.insert(
        ContextKind::InvalidSubcommand,
        ContextValue::String(word.to_owned()),
    );
    error.insert(ContextKind::SuggestedSubcommand, suggested);
    error.insert(
        ContextKind::Usage,
        ContextValue::StyledStr(cli.render_usage()),
    );
    Some(error)
}
#[derive(clap::Args)]
struct EditArgs {
    #[arg(long)]
    expected: String,
    #[arg(long)]
    data: String,
}
#[derive(Subcommand)]
enum Command {
    /// L0. Start with stages, or find steps by text, ID or path.
    Entry {
        target: Option<String>,
        #[command(flatten)]
        page: quick::Page,
    },
    /// L1. Show map neighbors and indexed candidates for an ID, file or symbol.
    Blast {
        target: String,
        #[command(flatten)]
        page: quick::Page,
    },
    /// L2. Read numbered source lines, e.g. src/auth.ts:15-35.
    Slice {
        target: String,
        #[command(flatten)]
        page: quick::Page,
    },
    /// Refresh local symbol and web hints. Does not edit code or the map.
    Index,
    /// Check structured edits against explicitly selected files (0 allow, 2 deny).
    Guard(guard::Options),
    /// List pending refusals and files explicitly allowed under the current limit, as JSON
    Blocked(blocked::Options),
    /// Refuse a commit that holds files outside the allowed ones. Run by the project's pre-commit hook.
    #[command(hide = true)]
    CommitCheck(commits::Options),
    /// Report on what an AI tool changed. Run by Claude Code and Codex when they have finished.
    #[command(hide = true)]
    Finish(finish::Options),
    /// Map a folder and open it in the browser: its stages, steps, functions and calls, from the code (no model)
    Map(oneshot::Request),
    /// Find where an error, a URL or a stack comes from, and open it on the map. Reads the code only
    Trace(oneshot::trace::Request),
    /// Report in plain words what an AI tool or a person changed: what it affects, whether it kept to the allowed files, whether your test passed
    Report(oneshot::report::Request),
    Team(team::Request),
    #[command(alias = "task")]
    Worktask(task::Request),
    /// Query the client model catalog without starting a model turn.
    Models {
        provider: String,
    },
    // Windows-only (the desktop app and its Start menu entry): left out of the help elsewhere.
    #[cfg_attr(not(windows), command(hide = true))]
    InstallApp(windows_entry::InstallApp),
    #[cfg_attr(not(windows), command(hide = true))]
    Shortcut(windows_entry::Shortcut),
    Import {
        path: PathBuf,
        #[arg(long)]
        root: Option<PathBuf>,
        #[arg(long)]
        merge: bool,
        #[arg(long)]
        json: bool,
    },
    ClangdCheck {
        #[arg(long)]
        database: PathBuf,
        #[arg(long)]
        driver: PathBuf,
        #[arg(long)]
        clangd: PathBuf,
        #[arg(long)]
        file: PathBuf,
        #[arg(long)]
        line: Option<u32>,
        #[arg(long, default_value_t = 1)]
        column: u32,
    },
    Scan {
        #[arg(long)]
        root: Option<PathBuf>,
        #[arg(long)]
        all: bool,
        #[arg(long, hide = true)]
        legacy_output: bool,
    },
    Draft {
        #[arg(long)]
        root: Option<PathBuf>,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// 不调模型，用代码事实给仓库起一张草图地图；只写到 --out 或标准输出，不往仓库里写
    FirstMap {
        /// 只读取这个目录。相对路径从 --repo 指定的仓库或当前目录开始
        #[arg(long)]
        root: Option<PathBuf>,
        #[arg(long)]
        out: Option<PathBuf>,
        /// Draft language (defaults to English): en, fr, es, ru, ar or zh-CN
        #[arg(long)]
        lang: Option<String>,
    },
    /// Create a blank map, or use --agents for lightweight project instructions.
    Init(setup::Options),
    Build {
        #[arg(long)]
        html: bool,
        /// 将同一仓库的子目录地图嵌入离线总览，可多次指定
        #[arg(long, requires = "html")]
        submap: Vec<PathBuf>,
        /// 网页里带上函数和调用关系，能从步骤一路点到函数（要重新读一遍代码；读不到就照常生成不带的网页）
        #[arg(long, requires = "html")]
        drill: bool,
    },
    Export {
        #[arg(long)]
        out: Option<PathBuf>,
    },
    Open {
        #[arg(long)]
        select: Option<String>,
        #[arg(long)]
        web: bool,
        /// 网页版带上函数和调用关系（要重新读一遍代码）；上次的网页带着它们时，不加这一项也照样带上
        #[arg(long)]
        drill: bool,
    },
    Record {
        #[arg(long)]
        ids: String,
        #[arg(long)]
        note: String,
        #[arg(long)]
        rev: Option<String>,
        #[arg(long)]
        by: Option<String>,
    },
    Touched {
        #[arg(long)]
        since: Option<String>,
        #[arg(long)]
        ids_only: bool,
    },
    Preview {
        ids: Vec<String>,
        #[arg(long)]
        approval: Vec<String>,
        /// Keep per-function coverage and conflicts, omit repeated call graphs.
        #[arg(long)]
        summary: bool,
    },
    MapDiff {
        #[arg(long)]
        since: Option<String>,
    },
    IncludeFunction(EditArgs),
    ExcludeFunction(EditArgs),
    AddModule {
        #[arg(long)]
        id: String,
        #[arg(long)]
        name: String,
        #[arg(long, default_value = "")]
        kind: String,
        #[arg(long, default_value = "")]
        group: String,
        #[arg(long, default_value = "")]
        what: String,
        #[arg(long)]
        code: Vec<String>,
        #[arg(long)]
        step: Vec<String>,
    },
    ReviewProposal {
        #[arg(long)]
        data: String,
    },
    ImportJunit {
        #[arg(long)]
        file: String,
        #[arg(long, default_value = "human")]
        source: String,
    },
    AttachEvidence {
        #[arg(long)]
        file: String,
        #[arg(long)]
        module: String,
        #[arg(long)]
        format: String,
        #[arg(long, default_value = "human")]
        source: String,
    },
    Answer {
        #[arg(long)]
        question: String,
        #[arg(long)]
        answer: String,
        #[arg(long)]
        expected: String,
    },
    Anchors {
        action: String,
        #[arg(long)]
        owner: Option<String>,
        #[arg(long)]
        choices: Option<String>,
    },
    SetCriteria(EditArgs),
    BindTests(EditArgs),
    Decision(EditArgs),
    Check,
    Where {
        #[arg(num_args=1..)]
        query: Vec<String>,
    },
    Facts(facts::Request),
    /// Read-only business view of the map, web routes and possible impact.
    Guide,
    /// Locate stack frames from standard input in this project. Does not execute the project.
    LocateError,
    /// Run a specified Python or Node.js reproduction in a disposable, sandboxed checkout.
    SignalProbe {
        #[arg(long, required = true, action=clap::ArgAction::SetTrue)]
        confirm: bool,
        #[arg(long)]
        expected: String,
    },
    /// Generate and run boundary cases for selected functions in disposable worktrees.
    SignalBoundary {
        #[arg(long, required = true, action=clap::ArgAction::SetTrue)]
        confirm: bool,
        #[arg(long)]
        expected: String,
    },
    /// Find symptom paths and local Git evidence. Reads a stack, URL or text from stdin.
    Signals {
        /// Recent non-merge commits (1..500). Defaults to the past seven days.
        #[arg(long)]
        commits: Option<usize>,
        /// Focus on these selected map steps (repeat for a chain).
        #[arg(long)]
        step: Vec<String>,
    },
    /// Check requests, literal field types, web links and Fluent resources without running project code.
    Diagnose {
        /// Return a nonzero exit status on a mismatch or incomplete check.
        #[arg(long)]
        strict: bool,
    },
    /// Detect editors. Only --apply with one client configures a read-only connection.
    Connect(connect::Options),
    Overlay,
    /// 把 Coevon 的 MCP 接进 Claude Code、Codex、Cursor 的用户级配置（先列出要改的地方，确认后再改）；在有地图的项目里不带新选项时，照旧打印这张地图的配置
    McpConfig(mcp_config::Request),
    /// MCP 服务（stdio）。不给 --map 时用 Agent 所在项目的地图，没有地图就在第一次调用时现画一张（只读）
    Mcp(mcp::Server),
    Impact {
        #[arg(num_args=1..)]
        ids: Vec<String>,
        #[arg(long)]
        up: bool,
        #[arg(long)]
        both: bool,
    },
    Owners {
        #[arg(num_args=1..)]
        ids: Vec<String>,
    },
    Criteria {
        #[arg(num_args=1..)]
        ids: Vec<String>,
    },
}
fn find_map(path: Option<PathBuf>) -> Result<PathBuf, String> {
    let rel = Path::new("docs/arch-map.json");
    if let Some(p) = path {
        return Ok(if p.is_dir() { p.join(rel) } else { p });
    }
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    cwd.ancestors()
        .map(|a| a.join(rel))
        .find(|p| p.is_file())
        .ok_or_else(|| {
            "找不到 docs/arch-map.json：在项目目录里运行，或用 --map 指定，或先运行 init".into()
        })
}
fn impact(
    path: &Path,
    bytes: &[u8],
    doc: &MapDocument,
    ws: &archmap_infra::Workspace,
    ids: Vec<String>,
    dir: Direction,
) -> Result<String, String> {
    let index = IdIndex::new(doc);
    let words = match dir {
        Direction::Both => "上下游一共连到",
        Direction::Down => "往下会影响到",
        Direction::Up => "数据和条件来自",
    };
    let resolved = archmap_infra::module_links::project(doc, ws)?;
    let edges = archmap_infra::module_links::edges(doc, &resolved);
    let graph = BusinessGraph::new(&edges);
    let mut output = String::new();
    let mut rendered = HashMap::<&str, Range<usize>>::new();
    for token in &ids {
        let token = token.as_str();
        if let Some(previous) = rendered.get(token) {
            output.extend_from_within(previous.clone());
            continue;
        }
        let begin = output.len();
        render_impact(&index, &graph, token, dir, words, &mut output);
        rendered.insert(token, begin..output.len());
    }
    // In a repo group, a change can reach the other repositories too.
    if let Some(more) = across::impact_across(&ws.repo, path, bytes, doc, &ids, dir, &edges) {
        output.push_str(&more);
    }
    Ok(output)
}

fn render_impact(
    index: &IdIndex<'_>,
    graph: &BusinessGraph<'_>,
    token: &str,
    dir: Direction,
    words: &str,
    output: &mut String,
) {
    let mut starts = index.expand(token);
    if starts.is_empty() && index.order(token).is_some() {
        starts.push(token);
    }
    if starts.is_empty() {
        writeln!(output, "没有找到 {token}").unwrap();
        return;
    }
    let mut reached: Vec<_> = graph
        .trace_many(starts, dir)
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    writeln!(output, "{token} {words} {} 处：", reached.len()).unwrap();
    reached.sort_by_key(|id| index.order(id).unwrap_or(usize::MAX));
    for id in reached {
        if let Some((_, node)) = index.node(&id) {
            writeln!(output, "  {id} {}", node.title).unwrap();
        } else if let Some(module) = index.module(&id) {
            writeln!(output, "  {id} 接口模块 {}", module.name).unwrap();
        } else {
            writeln!(output, "  {id} ").unwrap();
        }
    }
    output.push('\n');
}
fn run(mut args: Parsed) -> Result<(), String> {
    if let Command::Map(req) = args.command {
        return oneshot::run(req, args.repo.as_deref());
    }
    if let Command::Trace(req) = args.command {
        return oneshot::run_trace(req, args.repo.as_deref());
    }
    if let Command::Report(req) = args.command {
        return oneshot::run_report(req, args.repo.as_deref(), args.map.as_deref());
    }
    if let Command::Team(req) = args.command {
        return team::run(req, args.repo.as_deref().unwrap_or(Path::new(".")));
    }
    if let Command::Worktask(req) = args.command {
        return task::run(req, args.map.as_deref(), args.repo.as_deref());
    }
    if let Command::Facts(request) = args.command {
        let ok = facts::run(request, args.repo.as_deref().unwrap_or(Path::new(".")))?;
        if !ok {
            std::process::exit(1)
        }
        return Ok(());
    }
    if let Command::CommitCheck(_) = args.command {
        let repo = args.repo.as_deref().unwrap_or(Path::new("."));
        if !commits::concerns(repo) {
            return Ok(());
        }
        // Without its map a limit can be neither read nor taken back, and no commit would go through again.
        if args.map.as_ref().is_some_and(|map| !map.exists()) {
            eprintln!("{}", archmap_infra::i18n::say("commit-no-map", &[]));
            return Ok(());
        }
    }
    if let Command::Init(options) = args.command {
        return setup::run(args.map, args.repo, options);
    }
    match args.command {
        Command::Models { ref provider } => {
            use archmap_infra::agents::{models, Provider};
            let route = match provider.as_str() {
                "codex" => Provider::Codex,
                "claude" => Provider::Claude,
                "gemini" | "antigravity" => Provider::Gemini,
                _ => return Err("需要 codex、claude 或 gemini".into()),
            };
            let result = models(route, &std::sync::atomic::AtomicBool::new(false))?;
            println!(
                "{}",
                serde_json::to_string(&result).map_err(|e| e.to_string())?
            );
            return Ok(());
        }
        Command::InstallApp(cmd) => return cmd.run(),
        Command::Shortcut(cmd) => return cmd.run(),
        Command::Import {
            path,
            root,
            merge,
            json,
        } => {
            if merge && args.repo.is_some() {
                return Err("--repo 只用于核对和查看，请用 --map 选择要写入的地图。".into());
            }
            let map = if merge {
                Some(find_map(args.map)?)
            } else {
                None
            };
            println!(
                "{}",
                archmap_infra::importer::command(map.as_deref(), &path, root.as_deref(), json)?
            );
            return Ok(());
        }
        Command::ClangdCheck {
            database,
            driver,
            clangd,
            file,
            line,
            column,
        } => {
            let requested = args.repo.as_deref().unwrap_or(Path::new("."));
            let repo = dunce::canonicalize(requested).map_err(|e| e.to_string())?;
            if let Some(task) = std::env::var_os("ARCHMAP_TASK_REPO") {
                if repo != dunce::canonicalize(task).map_err(|e| e.to_string())? {
                    return Err("WORKSPACE_MISMATCH".into());
                }
            }
            let reply = archmap_infra::clangd::check(
                &repo,
                &database,
                &driver,
                &clangd,
                &file,
                line.map(|l| (l, column)),
            );
            println!("{}", archmap_infra::python_json(&reply));
            if reply["status"] != "ok" {
                std::process::exit(1)
            }
            return Ok(());
        }
        Command::Scan {
            root,
            all,
            legacy_output,
        } => return scan::run(args.map, args.repo, root, all, false, None, legacy_output),
        Command::Draft { root, out } => {
            return scan::run(args.map, args.repo, root, false, true, out, false)
        }
        Command::FirstMap { root, out, lang } => {
            return scan::first_map(args.repo, root, out, lang.as_deref())
        }
        // Without --map the server works in any project: it is bound and its map found when first needed.
        Command::Mcp(mcp::Server {
            profile:
                mcp::Profile {
                    ref agent,
                    read_only,
                    compact: false,
                },
            host_events,
            ref activity_root,
        }) if args.map.is_none() => {
            return mcp::serve_anywhere(
                args.repo.as_deref(),
                &mcp::McpAccess {
                    actor: archmap_infra::activity::Assignment::external(agent),
                    read_only,
                    compact: false,
                    host_events,
                    activity_root: activity_root.as_deref(),
                },
                std::io::stdin().lock(),
                std::io::stdout().lock(),
            );
        }
        // Setting up the agents needs no map; without the new options and with a map, the map's configuration as before.
        Command::McpConfig(ref request)
            if !request.compact
                && (!request.legacy() || (args.map.is_none() && find_map(None).is_err())) =>
        {
            return mcp_config::run(request);
        }
        _ => {}
    }
    // A discovered map may have been copied from another checkout. Use the
    // project where it was found, even if its metadata names the old repo.
    let discover = args.map.is_none()
        && match &args.command {
            Command::Entry { .. }
            | Command::Blast { .. }
            | Command::Slice { .. }
            | Command::Index
            | Command::Guard(_)
            | Command::Blocked(_)
            | Command::CommitCheck(_)
            | Command::Finish(_)
            | Command::Connect(_) => true,
            Command::McpConfig(request) => request.compact,
            Command::Mcp(server) => server.profile.compact,
            _ => false,
        };
    if discover {
        args.map = args.repo.as_ref().map(|p| p.join("docs/arch-map.json"));
    }
    let path = find_map(args.map)?;
    let full = std::path::absolute(&path).map_err(|e| e.to_string())?;
    if discover && args.repo.is_none() && std::env::var_os("ARCHMAP_TASK_REPO").is_none() {
        args.repo = full.parent().and_then(Path::parent).map(Path::to_owned);
    }
    use archmap_infra::map_edit::{self, Edit};
    let edit = match &args.command {
        Command::SetCriteria(a) => Some((Edit::SetCriteria, a)),
        Command::BindTests(a) => Some((Edit::BindTests, a)),
        Command::Decision(a) => Some((Edit::Decision, a)),
        _ => None,
    };
    if let Some((kind, req)) = edit {
        let input = serde_json::from_str(&req.data).map_err(|e| e.to_string())?;
        println!(
            "{}",
            map_edit::write(&full, args.repo.as_deref(), &req.expected, kind, &input)?
        );
        return Ok(());
    }
    // A hook can be started long before its pipe is closed. Resolve the map and the
    // selection for the complete request, never for a previous permission snapshot.
    let guard_event = match &args.command {
        Command::Guard(options) => options.read_event()?,
        _ => None,
    };
    let bytes = std::fs::read(&full).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            format!("没有地图文件：{}", full.display())
        } else {
            e.to_string()
        }
    })?;
    let doc: MapDocument =
        serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", full.display()))?;
    let quick = |op, target: &str, page| {
        let ws = archmap_infra::Workspace::bind(&full, &doc, args.repo.as_deref())?;
        let view = quick::View {
            ws: &ws,
            doc: &doc,
            path: &full,
            bytes: &bytes,
            activity_root: None,
        };
        println!("{}", view.run(op, target, page)?);
        Ok::<(), String>(())
    };
    let committing = matches!(args.command, Command::CommitCheck(_));
    let result = match args.command {
        Command::Entry { target, page } => {
            return quick(quick::Op::Entry, target.as_deref().unwrap_or(""), page)
        }
        Command::Blast { target, page } => return quick(quick::Op::Blast, &target, page),
        Command::Slice { target, page } => return quick(quick::Op::Slice, &target, page),
        Command::Index => {
            let ws = archmap_infra::Workspace::bind(&full, &doc, args.repo.as_deref())?;
            serde_json::to_value(archmap_infra::guide::index::refresh(
                &doc, &ws, &full, &bytes,
            )?)
            .map_err(|e| e.to_string())?
        }
        Command::Guard(mut options) => {
            let activity_root = options.activity_root.take();
            let ws = archmap_infra::Workspace::bind(&full, &doc, args.repo.as_deref())?;
            return guard::run(
                &quick::View {
                    ws: &ws,
                    doc: &doc,
                    path: &full,
                    bytes: &bytes,
                    activity_root: activity_root.as_deref(),
                },
                options,
                guard_event,
            );
        }
        Command::CommitCheck(commits::Options { activity_root })
        | Command::Finish(finish::Options { activity_root }) => {
            let ws = archmap_infra::Workspace::bind(&full, &doc, args.repo.as_deref())?;
            let view = quick::View {
                ws: &ws,
                doc: &doc,
                path: &full,
                bytes: &bytes,
                activity_root: activity_root.as_deref(),
            };
            if committing {
                return commits::run(&view);
            }
            if let Some(said) = finish::run(&view)? {
                println!("{}", finish::answer(&said));
            }
            return Ok(());
        }
        Command::Map(_)
        | Command::Trace(_)
        | Command::Report(_)
        | Command::Team(_)
        | Command::Worktask(_)
        | Command::InstallApp(_)
        | Command::Shortcut(_)
        | Command::Models { .. } => unreachable!(),
        Command::ClangdCheck { .. }
        | Command::Import { .. }
        | Command::Scan { .. }
        | Command::Draft { .. }
        | Command::FirstMap { .. }
        | Command::Init(_)
        | Command::Facts(_)
        | Command::SetCriteria(_)
        | Command::BindTests(_)
        | Command::Decision(_) => unreachable!(),
        command @ (Command::Connect(_) | Command::Blocked(_)) => {
            let ws = archmap_infra::Workspace::bind(&full, &doc, args.repo.as_deref())?;
            archmap_infra::map_edit::check_scope(&full, Some(&ws.repo))?;
            let view = quick::View {
                path: &full,
                bytes: &bytes,
                doc: &doc,
                ws: &ws,
                activity_root: None,
            };
            match command {
                Command::Connect(options) => connect::run(&view, options)?,
                Command::Blocked(options) => blocked::run(&view, options)?,
                _ => unreachable!(),
            }
        }
        Command::Guide => {
            let ws = archmap_infra::Workspace::bind(&full, &doc, args.repo.as_deref())?;
            archmap_infra::map_edit::check_scope(&full, Some(&ws.repo))?;
            archmap_infra::guide::for_map(&doc, &ws, &full, &bytes)?
        }
        Command::SignalProbe {
            confirm,
            ref expected,
        }
        | Command::SignalBoundary {
            confirm,
            ref expected,
        } => {
            use std::io::Read;
            let ws = archmap_infra::Workspace::bind(&full, &doc, args.repo.as_deref())?;
            archmap_infra::map_edit::check_scope(&full, Some(&ws.repo))?;
            if !confirm || *expected != archmap_infra::map_edit::revision(&full, &bytes)? {
                return Err("Confirm the current map revision".into());
            }
            let mut request = String::new();
            std::io::stdin()
                .lock()
                .take(16385)
                .read_to_string(&mut request)
                .map_err(|e| e.to_string())?;
            if request.len() > 16384 {
                return Err("Probe request too large".into());
            }
            if matches!(args.command, Command::SignalBoundary { .. }) {
                archmap_infra::guide::signals::boundary::run(&ws, &request)?
            } else {
                archmap_infra::guide::signals::probe::run(&ws, &request)?
            }
        }
        Command::LocateError | Command::Signals { .. } => {
            use std::io::Read;
            let ws = archmap_infra::Workspace::bind(&full, &doc, args.repo.as_deref())?;
            archmap_infra::map_edit::check_scope(&full, Some(&ws.repo))?;
            let mut trace = Vec::new();
            std::io::stdin()
                .lock()
                .take(archmap_infra::guide::TRACE_BYTES as u64 + 1)
                .read_to_end(&mut trace)
                .map_err(|e| e.to_string())?;
            let input = String::from_utf8_lossy(&trace);
            let mut result = if let Command::Signals { commits, step } = args.command {
                archmap_infra::guide::signals::inspect(&doc, &ws, &input, commits, &step)?
            } else {
                archmap_infra::guide::locate_error(&doc, &ws, &input)?
            };
            result["revision"] = archmap_infra::map_edit::revision(&full, &bytes)?.into();
            result
        }
        Command::Diagnose { strict } => {
            let ws = archmap_infra::Workspace::bind(&full, &doc, args.repo.as_deref())?;
            archmap_infra::map_edit::check_scope(&full, Some(&ws.repo))?;
            let report = archmap_infra::guide::diagnose(&doc, &ws, &full, &bytes)?;
            if strict
                && (report["errors"] != 0
                    || report["review"] != 0
                    || report["truncated"] == true
                    || report["coverage"]["limited"] == true
                    || report["incompleteImpacts"]
                        .as_array()
                        .is_some_and(|a| !a.is_empty()))
            {
                println!("{}", archmap_infra::python_json(&report));
                std::process::exit(1);
            }
            report
        }
        Command::McpConfig(request) => {
            let ws = archmap_infra::Workspace::bind(&full, &doc, args.repo.as_deref())?;
            println!(
                "{}",
                mcp::configuration(
                    &full,
                    &ws.repo,
                    request.agent.as_deref().unwrap_or("external"),
                    request.read_only,
                    request.compact,
                )?
            );
            if !request.compact {
                mcp_config::legacy_hint();
            }
            return Ok(());
        }
        Command::Mcp(mcp::Server {
            profile:
                mcp::Profile {
                    agent,
                    read_only,
                    compact,
                },
            host_events,
            activity_root,
        }) => {
            let ws = archmap_infra::Workspace::bind(&full, &doc, args.repo.as_deref())?;
            archmap_infra::map_edit::check_scope(&full, Some(&ws.repo))?;
            return mcp::serve_with(
                &full,
                &ws.repo,
                &mcp::McpAccess {
                    actor: archmap_infra::activity::Assignment::external(&agent),
                    read_only: read_only || compact,
                    compact,
                    host_events,
                    activity_root: activity_root.as_deref(),
                },
                std::io::stdin().lock(),
                std::io::stdout().lock(),
            );
        }
        Command::Build {
            html,
            submap,
            drill,
        } => {
            let options = publishing::PageOptions {
                html,
                submaps: &submap,
                drill,
                start: None,
            };
            return publishing::build(&full, &doc, &bytes, args.repo.as_deref(), &options);
        }
        Command::Export { out } => {
            return publishing::export(&full, &doc, &bytes, args.repo.as_deref(), out.as_deref())
        }
        Command::Open { select, web, drill } => {
            return publishing::open(
                &full,
                &doc,
                &bytes,
                args.repo.as_deref(),
                select.as_deref(),
                web,
                drill,
            )
        }
        Command::Record { ids, note, rev, by } => {
            return publishing::record(
                &full,
                &doc,
                &bytes,
                args.repo.as_deref(),
                &ids,
                &note,
                rev,
                by,
            )
        }
        Command::AddModule {
            id,
            name,
            kind,
            group,
            what,
            code,
            step,
        } => {
            let options = archmap_infra::module_edit::ModuleOptions {
                id,
                name,
                kind,
                group,
                what,
                code,
                steps: step,
            };
            println!(
                "{}",
                archmap_infra::module_edit::add_module(&full, args.repo.as_deref(), &options)?
            );
            return Ok(());
        }
        Command::Preview {
            ids,
            approval,
            summary,
        } => {
            let ws = archmap_infra::Workspace::bind(&full, &doc, args.repo.as_deref())?;
            let preview = archmap_infra::preview::preview(&full, &ws, &ids, &approval)?;
            if summary {
                archmap_infra::preview::compact(preview)
            } else {
                preview
            }
        }
        Command::MapDiff { since } => {
            let ws = archmap_infra::Workspace::bind(&full, &doc, args.repo.as_deref())?;
            archmap_infra::change_diff::difference(&full, &ws, &doc, since.as_deref())?
        }
        Command::Touched { since, ids_only } => {
            return publishing::touched(
                &full,
                &doc,
                args.repo.as_deref(),
                since.as_deref(),
                ids_only,
            )
        }
        Command::IncludeFunction(ref req) | Command::ExcludeFunction(ref req) => {
            let data: serde_json::Value =
                serde_json::from_str(&req.data).map_err(|e| e.to_string())?;
            let step = if matches!(args.command, Command::IncludeFunction(_)) {
                Some(data["step"].as_str().ok_or("找不到步骤")?)
            } else {
                None
            };
            println!(
                "{}",
                archmap_infra::module_edit::classify(
                    &full,
                    args.repo.as_deref(),
                    &req.expected,
                    step,
                    data["code"].as_str().ok_or("缺少 code")?
                )?
            );
            return Ok(());
        }
        Command::Answer {
            question,
            answer,
            expected,
        } => {
            let ws = archmap_infra::Workspace::bind(&full, &doc, args.repo.as_deref())?;
            archmap_infra::activity::Journal::open(&full, &ws.repo, None)?
                .answer(&question, &answer, &expected)?
                .into()
        }
        Command::ReviewProposal { data } => {
            let ws = archmap_infra::Workspace::bind(&full, &doc, args.repo.as_deref())?;
            archmap_infra::activity::Journal::open(&full, &ws.repo, None)?
                .review(&serde_json::from_str(&data).map_err(|e| e.to_string())?)?
        }
        Command::ImportJunit { file, source } => {
            let ws = archmap_infra::Workspace::bind(&full, &doc, args.repo.as_deref())?;
            archmap_infra::activity::Journal::open(&full, &ws.repo, None)?.evidence(
                &archmap_infra::activity::Assignment::external(&source),
                "test_result",
                &serde_json::json!({"file":file}),
                false,
            )?
        }
        Command::AttachEvidence {
            file,
            module,
            format,
            source,
        } => {
            let ws = archmap_infra::Workspace::bind(&full, &doc, args.repo.as_deref())?;
            archmap_infra::activity::Journal::open(&full, &ws.repo, None)?.evidence(
                &archmap_infra::activity::Assignment::external(&source),
                "module_evidence",
                &serde_json::json!({"file":file,"module":module,"format":format}),
                false,
            )?
        }
        Command::Overlay => {
            let ws = archmap_infra::Workspace::bind(&full, &doc, args.repo.as_deref())?;
            let mut view = archmap_infra::evidence::view(
                &archmap_infra::activity::Journal::open(&full, &ws.repo, None)?,
                &ws,
                &doc,
            )?;
            let mut scan = archmap_infra::board::scan_project(
                &full,
                &ws.repo,
                None,
                &archmap_infra::board::task_root()?,
            )?;
            // Native task state and map activity are separate. Include the map's
            // pending questions/proposals in the same overlay the window already reads.
            for task in scan.tasks.iter_mut().filter(|t| t["overlay"].is_null()) {
                if let Err(error) = archmap_infra::board::include_map_activity(task) {
                    scan.warnings.push(error);
                }
            }
            view["tasks"] = scan.tasks.into();
            if !scan.warnings.is_empty() {
                view["task_warnings"] = scan.warnings.into();
            }
            view
        }
        Command::Anchors {
            action,
            owner,
            choices,
        } => {
            let ws = archmap_infra::Workspace::bind(&full, &doc, args.repo.as_deref())?;
            if action != "status" {
                let opt = choices
                    .map(|s| serde_json::from_str(&s))
                    .transpose()
                    .map_err(|e| e.to_string())?
                    .unwrap_or_else(|| serde_json::json!({}));
                archmap_infra::anchors::confirm(
                    &full,
                    &ws,
                    owner.as_deref().ok_or("Specify --owner")?,
                    &action,
                    &opt,
                    &bytes,
                )?;
                return Ok(());
            }
            serde_json::json!(archmap_infra::anchors::diagnostics(&doc, &ws)?)
        }
        Command::Check => {
            let ws = archmap_infra::Workspace::bind(&full, &doc, args.repo.as_deref())?;
            let (ok, msg) = check::run(&doc, &ws.repo, &ws.source)?;
            print!("{msg}");
            if !ok {
                std::process::exit(1)
            }
            return Ok(());
        }
        Command::Where { query } => {
            let ws = archmap_infra::Workspace::bind(&full, &doc, args.repo.as_deref())?;
            print!("{}", lookup::render(&doc, &ws.repo, &ws.source, &query)?);
            return Ok(());
        }
        Command::Impact { ids, up, both } => {
            print!(
                "{}",
                impact(
                    &full,
                    &bytes,
                    &doc,
                    &archmap_infra::Workspace::bind(&full, &doc, args.repo.as_deref())?,
                    ids,
                    if both {
                        Direction::Both
                    } else if up {
                        Direction::Up
                    } else {
                        Direction::Down
                    }
                )?
            );
            return Ok(());
        }
        Command::Criteria { ids } => doc.criteria(&ids),
        Command::Owners { ids } => {
            let bound = archmap_infra::Workspace::bind(&full, &doc, args.repo.as_deref())?;
            Ownership::from_map(&doc)?.owners(&doc, &bound.repo, &bound.source, &ids)
        }
    };
    println!("{}", archmap_infra::python_json(&result));
    Ok(())
}
fn main() {
    // Windows gives a program's first thread 1 MiB, which a debug build's larger commands outgrow; Linux and macOS
    // give it 8. The same everywhere, so that what works in one place works in the others.
    let work = std::thread::Builder::new()
        .name("main".into())
        .stack_size(8 * 1024 * 1024)
        .spawn(command_line)
        .expect("a thread to work on");
    if work.join().is_err() {
        // The panic has been reported already.
        std::process::exit(101);
    }
}

fn command_line() {
    // The command line speaks Chinese, for agents and for people at a terminal. The window starts it with its own
    // language, so the problems it shows from `export` are in the person's language.
    if let Ok(code) = std::env::var("ARCHMAP_LANGUAGE") {
        archmap_infra::i18n::set(&code);
    }
    #[cfg(unix)]
    interrupt::install();
    let args = Args::parse().parsed().unwrap_or_else(|e| e.exit());
    let hook = matches!(args.command, Command::Guard(_));
    let finishing = matches!(args.command, Command::Finish(_));
    if (hook
        || finishing
        || matches!(
            args.command,
            Command::CommitCheck(_) | Command::Init(_) | Command::FirstMap { .. }
        ))
        && std::env::var_os("ARCHMAP_LANGUAGE").is_none()
    {
        // Shown to the person in their coding tool or terminal, so it is said in their language.
        archmap_infra::i18n::set(archmap_infra::i18n::system_language(None));
    }
    let result = run(args);
    #[cfg(unix)]
    if archmap_infra::cancel::requested() {
        // Stopped by Ctrl-C or a request to stop: the reader is stopped and its folders removed by now.
        std::process::exit(interrupt::STOPPED);
    }
    if let Err(e) = result {
        if finishing {
            // The tool's work is done; a report that can't be made must not look like a failure of it.
            eprintln!("{e}");
            return;
        }
        if hook {
            eprintln!(
                "{}\n{}",
                archmap_infra::i18n::say("guard-blocked", &[]),
                quick::clip(&quick::clean(&e), 300)
            );
            std::process::exit(2);
        }
        eprintln!("{e}");
        std::process::exit(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::error::ErrorKind;

    fn parse(args: &[&str]) -> Result<Parsed, ErrorKind> {
        Args::try_parse_from(std::iter::once("coevon").chain(args.iter().copied()))
            .and_then(Args::parsed)
            .map_err(|e| e.kind())
    }

    fn map_request(args: &[&str]) -> oneshot::Request {
        match parse(args) {
            Ok(Parsed {
                command: Command::Map(request),
                ..
            }) => request,
            _ => panic!("not read as coevon map: {args:?}"),
        }
    }

    #[test]
    fn a_path_where_a_command_goes_is_mapped_and_commands_are_read_as_before() {
        assert_eq!(map_request(&["map"]), oneshot::Request::default());
        let all = map_request(&[
            "map",
            "../shop",
            "--no-open",
            "--refresh",
            "--lang",
            "fr",
            "--json",
            "--full",
            "--out",
            "maps",
        ]);
        assert_eq!(all.path.as_deref(), Some(Path::new("../shop")));
        assert_eq!(
            all.flags,
            oneshot::Flags {
                no_open: true,
                refresh: true,
                lang: Some("fr".into()),
                json: true,
                full: true,
                out: Some("maps".into()),
            }
        );
        // The shorthand takes the same flags.
        let short = map_request(&["../shop", "--json", "--no-open"]);
        assert_eq!(short.path.as_deref(), Some(Path::new("../shop")));
        assert!(short.flags.json && short.flags.no_open && !short.flags.full);
        assert_eq!(
            map_request(&["./check"]).path.as_deref(),
            Some(Path::new("./check"))
        );
        // A command's name is the command, also after the options every command takes.
        assert!(matches!(
            parse(&["check"]),
            Ok(Parsed {
                command: Command::Check,
                ..
            })
        ));
        let repo = parse(&["--repo", "shop", "map"]).ok().unwrap();
        assert_eq!(repo.repo.as_deref(), Some(Path::new("shop")));
        assert!(matches!(repo.command, Command::Map(ref r) if r.path.is_none()));
        assert!(matches!(
            parse(&["--map", "m.json", "--repo", "shop", "export"]),
            Ok(Parsed {
                command: Command::Export { .. },
                ..
            })
        ));
        assert!(matches!(
            parse(&["first-map", "--out", "draft.json"]),
            Ok(Parsed {
                command: Command::FirstMap { .. },
                ..
            })
        ));
        // Nothing, or options alone, ask for a command as before. A folder or the map's flags go with no other command.
        assert_eq!(
            parse(&[]).err(),
            Some(ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand)
        );
        assert_eq!(
            parse(&["--repo", "shop"]).err(),
            Some(ErrorKind::MissingSubcommand)
        );
        for args in [
            &["--json", "check"][..],
            &["shop", "check"],
            &["check", "--json"],
        ] {
            assert!(parse(args).is_err(), "{args:?}");
        }
    }

    #[test]
    fn a_mistyped_command_is_said_as_one_with_the_command_it_may_be() {
        // The tests run in the crate's folder, which has no `chek` or `xyzzy` in it.
        let said = Args::try_parse_from(["coevon", "chek"])
            .and_then(Args::parsed)
            .err()
            .unwrap();
        assert_eq!(said.kind(), ErrorKind::InvalidSubcommand);
        assert_eq!(said.exit_code(), 2);
        let text = said.to_string();
        assert!(
            text.contains("unrecognized subcommand 'chek'") && text.contains("'check'"),
            "{text}"
        );
        assert!(text.contains("Usage: coevon"), "{text}");
        assert_eq!(
            parse(&["first-mpa"]).err(),
            Some(ErrorKind::InvalidSubcommand)
        );
        // A folder that is there, a path, or a word like no command: the folder to map.
        assert_eq!(
            map_request(&["src"]).path.as_deref(),
            Some(Path::new("src"))
        );
        assert_eq!(
            map_request(&["./chek"]).path.as_deref(),
            Some(Path::new("./chek"))
        );
        assert_eq!(
            map_request(&["xyzzy"]).path.as_deref(),
            Some(Path::new("xyzzy"))
        );
    }
}
