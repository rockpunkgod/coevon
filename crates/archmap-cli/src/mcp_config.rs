//! `coevon mcp-config`: puts Coevon's MCP server into the user-level settings of Claude Code, Codex and Cursor, so their
//! agents can use it in any project (`coevon mcp` without `--map`, see `mcp::anywhere`), or prints what to add. Each
//! client changes only in its `coevon` entry, the way it expects: Claude Code through its own `claude mcp` commands (its
//! settings file is its running state and is only read here), Codex's `config.toml` keeping its comments and layout,
//! Cursor's `mcp.json` keeping every other server. A file is backed up before it changes, replaced whole or not at all,
//! and left alone when nothing would change.
mod claude;
mod codex;
mod cursor;
mod file;

use archmap_infra::i18n::say;
use std::{
    ffi::{OsStr, OsString},
    io::{self, BufRead, IsTerminal, Write},
    path::{Path, PathBuf},
};

#[derive(clap::Args)]
pub struct Request {
    /// Agent 在 Coevon 记录里的名字（默认是各家自己的名字；打印地图配置时默认 external）
    #[arg(long)]
    pub agent: Option<String>,
    /// 只给查询工具，Agent 不能记录进展、提问或提方案
    #[arg(long)]
    pub read_only: bool,
    /// Print a map-bound, read-only configuration with just coevon_query and coevon_check.
    #[arg(long, conflicts_with_all = ["client", "print", "yes", "remove", "scope"])]
    pub compact: bool,
    /// 接哪几家：claude、codex、cursor 或 all（默认）；可以重复，也可以用逗号隔开
    #[arg(long, value_enum, value_delimiter = ',')]
    pub client: Vec<Choice>,
    /// 只打印要加进各家配置的内容，什么都不改
    #[arg(long)]
    pub print: bool,
    /// 不问，直接改
    #[arg(long)]
    pub yes: bool,
    /// 从各家的配置里去掉 coevon
    #[arg(long)]
    pub remove: bool,
    /// 写进哪一级配置；目前只有 user（你自己的用户级配置）
    #[arg(long)]
    pub scope: Option<String>,
}

impl Request {
    /// None of the options for setting up the agents: in a project with a map, the command prints that map's
    /// configuration, as it always did.
    pub fn legacy(&self) -> bool {
        self.client.is_empty() && !self.print && !self.yes && !self.remove && self.scope.is_none()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Choice {
    Claude,
    Codex,
    Cursor,
    All,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Client {
    Claude,
    Codex,
    Cursor,
}

impl Client {
    const ALL: [Client; 3] = [Client::Claude, Client::Codex, Client::Cursor];

    /// The client's own name: shown to people, and the agent's name in Coevon's records unless `--agent` says another.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Client::Claude => "Claude Code",
            Client::Codex => "Codex",
            Client::Cursor => "Cursor",
        }
    }
}

/// The clients asked for, each once, in a fixed order; all of them when none is named.
pub(crate) fn chosen(choices: &[Choice]) -> Vec<Client> {
    let all = choices.is_empty() || choices.contains(&Choice::All);
    Client::ALL
        .into_iter()
        .filter(|client| all || named(choices, *client))
        .collect()
}

/// Whether the person named this client, rather than all of them.
fn named(choices: &[Choice], client: Client) -> bool {
    !choices.contains(&Choice::All)
        && choices.contains(&match client {
            Client::Claude => Choice::Claude,
            Client::Codex => Choice::Codex,
            Client::Cursor => Choice::Cursor,
        })
}

/// The server entry a client starts: Coevon's command and its arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Entry {
    pub command: String,
    pub args: Vec<String>,
}

/// Claude Code and Codex start a server in the project's folder, which `coevon mcp` binds to; Cursor's user-level
/// servers start elsewhere, so it is told the project (Cursor fills in `${workspaceFolder}`).
pub(crate) fn entry(client: Client, command: &str, agent: Option<&str>, read_only: bool) -> Entry {
    let mut args = vec![
        "mcp".to_owned(),
        "--agent".to_owned(),
        agent.unwrap_or(client.name()).to_owned(),
    ];
    if read_only {
        args.push("--read-only".into());
    }
    if client == Client::Cursor {
        args.extend(["--repo".into(), "${workspaceFolder}".into()]);
    }
    Entry {
        command: command.to_owned(),
        args,
    }
}

/// What the command reads from the computer: given whole, so tests never touch the person's own settings.
pub(crate) struct Env {
    pub home: Option<PathBuf>,
    /// `CODEX_HOME`.
    pub codex_home: Option<PathBuf>,
    /// `CLAUDE_CONFIG_DIR`.
    pub claude_config: Option<PathBuf>,
    /// `PATH`.
    pub path: Option<OsString>,
    /// `COEVON_ENTRY`: the stable command that started this program (Windows' `bin\coevon.exe`).
    pub entry: Option<PathBuf>,
    /// This program.
    pub exe: Option<PathBuf>,
}

impl Env {
    fn current() -> Self {
        let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty());
        Self {
            home: var(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
                .map(PathBuf::from)
                .or_else(std::env::home_dir),
            codex_home: var("CODEX_HOME").map(PathBuf::from),
            claude_config: var("CLAUDE_CONFIG_DIR").map(PathBuf::from),
            path: var("PATH"),
            entry: var("COEVON_ENTRY").map(PathBuf::from),
            exe: std::env::current_exe().ok(),
        }
    }
}

/// The files named `names` in the folders of `PATH`, in its order. Relative entries are passed over: an agent starts
/// the server from another folder.
pub(crate) fn on_path(path: Option<&OsStr>, names: &[&str]) -> Vec<PathBuf> {
    let Some(path) = path else {
        return vec![];
    };
    std::env::split_paths(path)
        .filter(|dir| dir.is_absolute())
        .flat_map(|dir| names.iter().map(move |name| dir.join(name)))
        .filter(|file| runnable(file))
        .collect()
}

fn runnable(file: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(file).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    }
    #[cfg(not(unix))]
    {
        file.is_file()
    }
}

fn same_file(a: &Path, b: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        match (std::fs::metadata(a), std::fs::metadata(b)) {
            (Ok(a), Ok(b)) => a.dev() == b.dev() && a.ino() == b.ino(),
            _ => false,
        }
    }
    #[cfg(not(unix))]
    {
        matches!((dunce::canonicalize(a), dunce::canonicalize(b)), (Ok(a), Ok(b)) if a == b)
    }
}

const COEVON: &str = if cfg!(windows) {
    "coevon.exe"
} else {
    "coevon"
};

/// The command the clients start, one that stays the same when Coevon is upgraded: `COEVON_ENTRY` (Windows' `coevon`
/// command, which runs the selected release), else the `coevon` on PATH when it is this program, named as PATH names it
/// (not resolved into a versioned folder behind a link), else this program.
pub(crate) fn stable_command(env: &Env) -> Result<String, String> {
    let chosen = env
        .entry
        .clone()
        .filter(|entry| entry.is_file())
        .or_else(|| {
            let exe = env.exe.as_deref()?;
            on_path(env.path.as_deref(), &[COEVON])
                .into_iter()
                .find(|found| same_file(found, exe))
        })
        .or_else(|| env.exe.clone())
        .ok_or_else(|| say("mcp-config-no-program", &[]))?;
    let chosen = std::path::absolute(&chosen).map_err(|_| say("mcp-config-no-program", &[]))?;
    chosen
        .to_str()
        .map(str::to_owned)
        .ok_or_else(|| say("mcp-config-not-utf8", &[("path", &chosen.display())]))
}

/// A command line as the person's shell reads it: PowerShell's quoting on Windows, POSIX sh elsewhere.
pub(crate) fn command_line(words: &[String], powershell: bool) -> String {
    words
        .iter()
        .map(|word| quote(word, powershell))
        .collect::<Vec<_>>()
        .join(" ")
}

fn quote(word: &str, powershell: bool) -> String {
    let safe = |c: char| {
        c.is_ascii_alphanumeric()
            || if powershell {
                "-_./:\\=+".contains(c)
            } else {
                "-_./:=@%+,".contains(c)
            }
    };
    // A bare `--` ends PowerShell's own parameters: it is taken away before a script (npm's claude.ps1) sees it.
    let token = powershell && word == "--";
    if !word.is_empty() && !token && word.chars().all(safe) {
        return word.to_owned();
    }
    if powershell {
        // PowerShell reads the typographic single quotes as quotes too; each is doubled inside a single-quoted string.
        let mut quoted = String::from("'");
        for c in word.chars() {
            if matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}') {
                quoted.push(c);
            }
            quoted.push(c);
        }
        quoted.push('\'');
        quoted
    } else {
        format!("'{}'", word.replace('\'', "'\\''"))
    }
}

/// An entry as people read it: the command with its arguments.
fn shown(command: &str, args: &[String]) -> String {
    let mut words = vec![command.to_owned()];
    words.extend(args.iter().cloned());
    command_line(&words, cfg!(windows))
}

/// What a client's `coevon` entry is now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Now {
    /// Its settings could not be read.
    Unknown,
    Absent,
    /// The command and arguments it starts.
    Present(String, Vec<String>),
}

/// What happens to one client.
#[derive(Debug)]
enum Step {
    /// Not on this computer.
    Missing,
    /// Already as asked: set up, or (removing) without a `coevon` entry.
    Same,
    /// The file and what it will hold; `old` is what it holds now, when it exists.
    Write {
        path: PathBuf,
        old: Option<String>,
        new: String,
    },
    /// Claude Code's own commands, run by Coevon.
    Run {
        program: PathBuf,
        commands: Vec<Vec<String>>,
        /// Removing an entry that might not be there: a failed removal is then not a failure.
        unsure: bool,
    },
    /// Commands the person runs themselves.
    Manual { commands: Vec<Vec<String>> },
    /// Left as it is, and why; `failed` when it was meant to change.
    Leave { why: String, failed: bool },
}

struct Plan {
    client: Client,
    now: Now,
    /// The new entry, when setting up.
    then: Option<Entry>,
    step: Step,
}

impl Plan {
    fn changes(&self) -> bool {
        matches!(self.step, Step::Write { .. } | Step::Run { .. })
    }

    /// Left as it is although it was meant to change: what to add by hand is shown with it.
    fn failed(&self) -> bool {
        matches!(self.step, Step::Leave { failed: true, .. })
    }
}

/// `named` when the person asked for this client by name, not through `all`.
fn plan(client: Client, env: &Env, entry: Option<&Entry>, named: bool) -> Plan {
    let (now, step) = match client {
        Client::Claude => claude::plan(env, entry, named),
        Client::Codex => codex::plan(env, entry),
        Client::Cursor => cursor::plan(env, entry),
    };
    Plan {
        client,
        now,
        then: entry.cloned(),
        step,
    }
}

fn line(out: &mut dyn Write, text: &str) -> io::Result<()> {
    writeln!(out, "  {text}")
}

/// The plan as people read it: for each client, what changes where, and its `coevon` entry now and after.
fn describe(plans: &[Plan], removing: bool, out: &mut dyn Write) -> io::Result<()> {
    let heading = if removing {
        "mcp-config-plan-remove"
    } else {
        "mcp-config-plan-set"
    };
    writeln!(out, "{}", say(heading, &[]))?;
    for plan in plans {
        writeln!(out)?;
        writeln!(out, "{}", plan.client.name())?;
        match &plan.step {
            Step::Missing => line(out, &say("mcp-config-missing", &[]))?,
            Step::Same if removing => line(out, &say("mcp-config-nothing-to-remove", &[]))?,
            Step::Same => line(out, &say("mcp-config-same", &[]))?,
            Step::Leave { why, .. } => line(out, why)?,
            Step::Write { path, .. } => {
                line(out, &say("mcp-config-file", &[("path", &path.display())]))?
            }
            Step::Run { commands, .. } => {
                for command in commands {
                    let command = command_line(command, cfg!(windows));
                    line(out, &say("mcp-config-runs", &[("command", &command)]))?;
                }
            }
            Step::Manual { commands } => {
                line(out, &say("mcp-config-manual", &[]))?;
                for command in commands {
                    writeln!(out, "    {}", command_line(command, cfg!(windows)))?;
                }
            }
        }
        if matches!(
            plan.step,
            Step::Write { .. } | Step::Run { .. } | Step::Manual { .. }
        ) {
            let now = match &plan.now {
                Now::Present(command, args) => {
                    say("mcp-config-now", &[("entry", &shown(command, args))])
                }
                Now::Absent => say("mcp-config-now-none", &[]),
                Now::Unknown => say("mcp-config-now-unknown", &[]),
            };
            line(out, &now)?;
            let then = match &plan.then {
                Some(entry) => say(
                    "mcp-config-becomes",
                    &[("entry", &shown(&entry.command, &entry.args))],
                ),
                None => say("mcp-config-becomes-none", &[]),
            };
            line(out, &then)?;
        }
    }
    Ok(())
}

/// What the client's settings need, to be added by hand.
fn snippet(client: Client, entry: &Entry) -> String {
    match client {
        Client::Claude => command_line(
            &claude::add_by_hand(entry, None, cfg!(windows)),
            cfg!(windows),
        ),
        Client::Codex => codex::snippet(entry),
        Client::Cursor => cursor::snippet(entry),
    }
}

/// What happened to one client.
enum Outcome {
    Done { backup: Option<PathBuf> },
    Same,
    Missing,
    Manual(Vec<Vec<String>>),
    Left(String),
    Failed(String),
}

fn apply(plan: Plan, stamp: &str) -> Outcome {
    match plan.step {
        Step::Missing => Outcome::Missing,
        Step::Same => Outcome::Same,
        Step::Manual { commands } => Outcome::Manual(commands),
        Step::Leave { why, failed } => {
            if failed {
                Outcome::Failed(why)
            } else {
                Outcome::Left(why)
            }
        }
        Step::Write { path, old, new } => match file::write(&path, old.is_some(), &new, stamp) {
            Ok(backup) => Outcome::Done { backup },
            Err(why) => Outcome::Failed(why),
        },
        Step::Run {
            program,
            commands,
            unsure,
        } => match claude::run(&program, &commands, unsure) {
            Ok(true) => Outcome::Done { backup: None },
            Ok(false) => Outcome::Same,
            Err(why) => Outcome::Failed(why),
        },
    }
}

fn report(
    client: Client,
    outcome: &Outcome,
    removing: bool,
    out: &mut dyn Write,
) -> io::Result<()> {
    let name = client.name();
    let said = |id: &str| say(id, &[("client", &name)]);
    match outcome {
        Outcome::Done { backup } => {
            writeln!(
                out,
                "{}",
                said(if removing {
                    "mcp-config-removed"
                } else {
                    "mcp-config-done"
                })
            )?;
            if let Some(backup) = backup {
                writeln!(
                    out,
                    "  {}",
                    say("mcp-config-backup", &[("path", &backup.display())])
                )?;
            }
        }
        Outcome::Same => writeln!(
            out,
            "{}",
            said(if removing {
                "mcp-config-removed-none"
            } else {
                "mcp-config-done-same"
            })
        )?,
        Outcome::Missing => writeln!(out, "{}", said("mcp-config-skipped"))?,
        Outcome::Manual(commands) => {
            writeln!(out, "{}", said("mcp-config-do-yourself"))?;
            for command in commands {
                writeln!(out, "    {}", command_line(command, cfg!(windows)))?;
            }
        }
        Outcome::Left(why) | Outcome::Failed(why) => writeln!(
            out,
            "{}",
            say("mcp-config-left", &[("client", &name), ("why", why)])
        )?,
    }
    Ok(())
}

/// The run itself, with the computer given (see `Env`): `interactive` when a person can answer at a terminal, `ask`
/// reads their answer (None at the end of the input).
pub(crate) fn run_with(
    request: &Request,
    env: &Env,
    interactive: bool,
    ask: &mut dyn FnMut() -> io::Result<Option<String>>,
    out: &mut dyn Write,
) -> Result<(), String> {
    if let Some(scope) = request.scope.as_deref().filter(|s| *s != "user") {
        return Err(say("mcp-config-scope-unsupported", &[("scope", &scope)]));
    }
    let clients = chosen(&request.client);
    let written = |e: io::Error| file::plain_io(&e);
    // Removing needs no command, so it works even when this program cannot say where it is.
    let entries: Vec<Option<Entry>> = if request.remove {
        vec![None; clients.len()]
    } else {
        let command = stable_command(env)?;
        clients
            .iter()
            .map(|c| {
                Some(entry(
                    *c,
                    &command,
                    request.agent.as_deref(),
                    request.read_only,
                ))
            })
            .collect()
    };
    if request.print && !request.remove {
        let several = clients.len() > 1;
        for (i, (client, entry)) in clients.iter().zip(&entries).enumerate() {
            let entry = entry.as_ref().expect("an entry when setting up");
            if several {
                if i > 0 {
                    writeln!(out).map_err(written)?;
                }
                writeln!(out, "# {}", client.name()).map_err(written)?;
            }
            writeln!(out, "{}", snippet(*client, entry)).map_err(written)?;
        }
        return Ok(());
    }
    let plans: Vec<Plan> = clients
        .iter()
        .zip(&entries)
        .map(|(client, entry)| {
            let named = named(&request.client, *client);
            plan(*client, env, entry.as_ref(), named)
        })
        .collect();
    if !request.remove && plans.iter().all(|p| matches!(p.step, Step::Missing)) {
        writeln!(out, "{}", say("mcp-config-none-found", &[])).map_err(written)?;
        return Ok(());
    }
    let changes = plans.iter().any(Plan::changes);
    if request.print || (!interactive && !request.yes) {
        // Shown, not done: what would change, and what to add by hand. Nobody can answer here without a terminal.
        describe(&plans, request.remove, out).map_err(written)?;
        for plan in plans.iter().filter(|p| p.changes() || p.failed()) {
            if let Some(entry) = &plan.then {
                writeln!(out).map_err(written)?;
                writeln!(out, "# {}", plan.client.name()).map_err(written)?;
                writeln!(out, "{}", snippet(plan.client, entry)).map_err(written)?;
            }
        }
        if changes && !request.print {
            writeln!(out).map_err(written)?;
            writeln!(out, "{}", say("mcp-config-not-terminal", &[])).map_err(written)?;
        }
        return Ok(());
    }
    if changes && !request.yes {
        describe(&plans, request.remove, out).map_err(written)?;
        writeln!(out).map_err(written)?;
        write!(out, "{} ", say("mcp-config-ask", &[])).map_err(written)?;
        out.flush().map_err(written)?;
        // Only an answer is a yes: the end of the input (Ctrl-D, Ctrl-Z) or a failed read is how people stop here.
        let answer = ask();
        let agreed = match &answer {
            Ok(Some(text)) => matches!(text.trim().to_lowercase().as_str(), "" | "y" | "yes"),
            Ok(None) | Err(_) => false,
        };
        if !agreed {
            if !matches!(answer, Ok(Some(_))) {
                // Their terminal did not end the question's line.
                writeln!(out).map_err(written)?;
            }
            writeln!(out, "{}", say("mcp-config-nothing-changed", &[])).map_err(written)?;
            return Ok(());
        }
        writeln!(out).map_err(written)?;
    }
    let stamp = chrono::Utc::now().format("%Y%m%dT%H%M%SZ").to_string();
    let mut failed = false;
    let mut done = false;
    for plan in plans {
        let client = plan.client;
        let snippet_for = plan.then.clone();
        let outcome = apply(plan, &stamp);
        report(client, &outcome, request.remove, out).map_err(written)?;
        match &outcome {
            Outcome::Failed(_) => {
                failed = true;
                // What to add by hand, when Coevon could not.
                if let Some(entry) = snippet_for {
                    writeln!(out, "{}", indent(&snippet(client, &entry))).map_err(written)?;
                }
            }
            Outcome::Done { .. } => done = true,
            _ => {}
        }
    }
    if done && !request.remove {
        writeln!(out).map_err(written)?;
        writeln!(out, "{}", say("mcp-config-restart", &[])).map_err(written)?;
    }
    if failed {
        return Err(say("mcp-config-some-failed", &[]));
    }
    Ok(())
}

fn indent(text: &str) -> String {
    text.lines()
        .map(|line| format!("    {line}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// `coevon mcp-config` with the options for setting up the agents, or without a map to print.
pub fn run(request: &Request) -> Result<(), String> {
    let env = Env::current();
    let interactive = io::stdin().is_terminal() && io::stdout().is_terminal();
    let mut ask = || {
        let mut line = String::new();
        io::stdin()
            .lock()
            .read_line(&mut line)
            .map(|read| (read > 0).then_some(line))
    };
    run_with(
        request,
        &env,
        interactive,
        &mut ask,
        &mut io::stdout().lock(),
    )
}

/// After a map's configuration, printed for a person at a terminal: how to set up the agents instead.
pub fn legacy_hint() {
    if io::stdout().is_terminal() {
        eprintln!("{}", say("mcp-config-legacy-hint", &[]));
    }
}

#[cfg(test)]
mod tests;
