//! `mcp-config` with the computer given (`Env`): each client's edits, the plan, and what is printed. Every test works in
//! its own folders; none reads or changes the person's own settings.
use super::*;
use serde_json::{json, Value};
use std::fs;

fn request(clients: &[Choice]) -> Request {
    Request {
        agent: None,
        read_only: false,
        compact: false,
        client: clients.to_vec(),
        print: false,
        yes: false,
        remove: false,
        scope: None,
    }
}

/// A computer with a home folder and nothing installed, and a program to name.
struct Machine {
    _temp: tempfile::TempDir,
    home: PathBuf,
    bin: PathBuf,
    program: PathBuf,
}

impl Machine {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(temp.path()).unwrap();
        let home = root.join("home");
        let bin = root.join("bin");
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(&bin).unwrap();
        let program = root.join("release").join(COEVON);
        fs::create_dir_all(program.parent().unwrap()).unwrap();
        fs::write(&program, "coevon").unwrap();
        Self {
            _temp: temp,
            home,
            bin,
            program,
        }
    }

    fn env(&self) -> Env {
        Env {
            home: Some(self.home.clone()),
            codex_home: None,
            claude_config: None,
            path: Some(self.bin.clone().into_os_string()),
            entry: None,
            exe: Some(self.program.clone()),
        }
    }

    fn codex(&self) -> PathBuf {
        let dir = self.home.join(".codex");
        fs::create_dir_all(&dir).unwrap();
        dir.join("config.toml")
    }

    fn cursor(&self) -> PathBuf {
        let dir = self.home.join(".cursor");
        fs::create_dir_all(&dir).unwrap();
        dir.join("mcp.json")
    }

    fn run(
        &self,
        request: &Request,
        interactive: bool,
        answer: &str,
    ) -> (Result<(), String>, String) {
        self.run_in(&self.env(), request, interactive, answer)
    }

    fn run_in(
        &self,
        env: &Env,
        request: &Request,
        interactive: bool,
        answer: &str,
    ) -> (Result<(), String>, String) {
        self.run_answering(env, request, interactive, || Ok(Some(answer.to_owned())))
    }

    /// As `run_in`, with what reading the person's answer gives.
    fn run_answering(
        &self,
        env: &Env,
        request: &Request,
        interactive: bool,
        mut reply: impl FnMut() -> io::Result<Option<String>>,
    ) -> (Result<(), String>, String) {
        let mut out = Vec::new();
        let mut asked = false;
        let mut ask = || {
            asked = true;
            reply()
        };
        let result = run_with(request, env, interactive, &mut ask, &mut out);
        let text = String::from_utf8(out).unwrap();
        assert_eq!(
            asked,
            text.contains(say("mcp-config-ask", &[]).trim_end()),
            "{text}"
        );
        (result, text)
    }

    fn backups(&self, file: &Path) -> Vec<PathBuf> {
        let name = file.file_name().unwrap().to_string_lossy().into_owned();
        let mut found: Vec<PathBuf> = fs::read_dir(file.parent().unwrap())
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with(&format!("{name}.coevon-backup-"))
            })
            .collect();
        found.sort();
        found
    }
}

fn entry_for(client: Client) -> Entry {
    entry(client, "/opt/coevon/bin/coevon", None, false)
}

#[test]
fn clients_are_chosen_once_in_order_and_all_by_default() {
    assert_eq!(chosen(&[]), Client::ALL);
    assert_eq!(chosen(&[Choice::All, Choice::Codex]), Client::ALL);
    assert_eq!(
        chosen(&[Choice::Cursor, Choice::Claude, Choice::Cursor]),
        [Client::Claude, Client::Cursor]
    );
    use clap::Parser;
    #[derive(Parser)]
    struct Line {
        #[command(flatten)]
        request: Request,
    }
    let parsed = Line::parse_from(["x", "--client", "cursor,codex", "--client", "claude"]);
    assert_eq!(
        parsed.request.client,
        [Choice::Cursor, Choice::Codex, Choice::Claude]
    );
    assert!(!parsed.request.legacy());
    assert!(Line::parse_from(["x", "--agent", "A", "--read-only"])
        .request
        .legacy());
    assert!(Line::try_parse_from(["x", "--client", "vim"]).is_err());
}

#[test]
fn each_client_starts_the_server_its_own_way() {
    assert_eq!(
        entry(Client::Claude, "/c", None, false).args,
        ["mcp", "--agent", "Claude Code"]
    );
    assert_eq!(
        entry(Client::Codex, "/c", None, true).args,
        ["mcp", "--agent", "Codex", "--read-only"]
    );
    assert_eq!(
        entry(Client::Cursor, "/c", Some("Ana"), false).args,
        ["mcp", "--agent", "Ana", "--repo", "${workspaceFolder}"]
    );
}

#[test]
fn the_command_is_the_stable_one() {
    let machine = Machine::new();
    let mut env = machine.env();
    // This program, when nothing else names it.
    assert_eq!(
        stable_command(&env).unwrap(),
        machine.program.to_str().unwrap()
    );
    // Windows' `coevon` command says which it is; a name that is not a file is passed over.
    let entry = machine.bin.join(COEVON);
    env.entry = Some(machine.bin.join("missing").join(COEVON));
    assert_eq!(
        stable_command(&env).unwrap(),
        machine.program.to_str().unwrap()
    );
    fs::write(&entry, "shim").unwrap();
    env.entry = Some(entry.clone());
    assert_eq!(stable_command(&env).unwrap(), entry.to_str().unwrap());
    // Another coevon on PATH is not this program.
    env.entry = None;
    assert_eq!(
        stable_command(&env).unwrap(),
        machine.program.to_str().unwrap()
    );
    // This program's own folder on PATH names it as PATH does.
    env.path = Some(
        std::env::join_paths([machine.bin.as_path(), machine.program.parent().unwrap()]).unwrap(),
    );
    #[cfg(unix)]
    fs::set_permissions(
        &machine.program,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .unwrap();
    assert_eq!(
        stable_command(&env).unwrap(),
        machine.program.to_str().unwrap()
    );
}

/// A `coevon` on PATH that is a link to this program in a versioned folder (Homebrew's, or an installer's) is named by
/// the link, which stays the same across upgrades.
#[cfg(unix)]
#[test]
fn a_linked_command_on_path_is_named_by_its_link() {
    use std::os::unix::fs::PermissionsExt;
    let machine = Machine::new();
    fs::set_permissions(&machine.program, fs::Permissions::from_mode(0o755)).unwrap();
    let link = machine.bin.join("coevon");
    std::os::unix::fs::symlink(&machine.program, &link).unwrap();
    assert_eq!(
        stable_command(&machine.env()).unwrap(),
        link.to_str().unwrap()
    );
    // A hard link is the same file too.
    fs::remove_file(&link).unwrap();
    fs::hard_link(&machine.program, &link).unwrap();
    assert_eq!(
        stable_command(&machine.env()).unwrap(),
        link.to_str().unwrap()
    );
}

#[test]
fn command_lines_are_quoted_for_the_shell() {
    let words: Vec<String> = [
        "claude",
        "mcp",
        "add-json",
        "coevon",
        r#"{"command":"/home/ana/it's/coevon","args":["--agent","Claude Code"]}"#,
        "--scope",
        "user",
    ]
    .map(str::to_owned)
    .to_vec();
    assert_eq!(
        command_line(&words, false),
        r#"claude mcp add-json coevon '{"command":"/home/ana/it'\''s/coevon","args":["--agent","Claude Code"]}' --scope user"#
    );
    assert_eq!(
        command_line(&words, true),
        r#"claude mcp add-json coevon '{"command":"/home/ana/it''s/coevon","args":["--agent","Claude Code"]}' --scope user"#
    );
    let path = [
        r"C:\Users\Ana\bin\coevon.exe".to_owned(),
        "a,b".into(),
        "".into(),
    ];
    assert_eq!(
        command_line(&path, true),
        r"C:\Users\Ana\bin\coevon.exe 'a,b' ''"
    );
    assert_eq!(
        command_line(&path, false),
        r"'C:\Users\Ana\bin\coevon.exe' a,b ''"
    );
    assert_eq!(
        command_line(&["it\u{2019}s".to_owned()], true),
        "'it\u{2019}\u{2019}s'"
    );
    // PowerShell's end of its own parameters is quoted to reach the program; POSIX sh passes it on as it is.
    let dashes = ["a".to_owned(), "--".into(), "--scope".into()];
    assert_eq!(command_line(&dashes, true), "a '--' --scope");
    assert_eq!(command_line(&dashes, false), "a -- --scope");
}

/// What Windows prints for Claude Code works pasted into Windows PowerShell or PowerShell 7, through npm's claude.ps1
/// or claude.cmd: no argument carries a double quote, which those would hand on unescaped.
#[test]
fn claude_codes_command_for_powershell_has_no_double_quotes() {
    let wanted = entry(
        Client::Claude,
        r"C:\Program Files\Coevon\bin\coevon.exe",
        None,
        true,
    );
    let env = json!({"COEVON_HOME": r"D:\Coevon data"});
    let line = command_line(&claude::add_by_hand(&wanted, Some(&env), true), true);
    assert_eq!(
        line,
        r"claude mcp add coevon --scope user -e 'COEVON_HOME=D:\Coevon data' '--' 'C:\Program Files\Coevon\bin\coevon.exe' mcp --agent 'Claude Code' --read-only"
    );
    assert!(!line.contains('"'), "{line}");
    // A POSIX shell keeps add-json's JSON whole in single quotes.
    let line = command_line(&claude::add_by_hand(&wanted, None, false), false);
    assert!(
        line.starts_with("claude mcp add-json coevon '{\"type\":\"stdio\""),
        "{line}"
    );
}

#[test]
fn claude_code_is_changed_only_through_its_own_commands() {
    let machine = Machine::new();
    let settings = machine.home.join(".claude.json");
    let wanted = entry_for(Client::Claude);
    let program = machine.bin.join("claude");
    // Not installed: neither its command nor its settings.
    let (_, step) = claude::plan_with(
        claude::Cli::Missing,
        Some(settings.clone()),
        Some(&wanted),
        false,
        false,
    );
    assert!(matches!(step, Step::Missing), "{step:?}");
    // Asked for by name: the commands to run once it is there.
    let (_, step) = claude::plan_with(
        claude::Cli::Missing,
        Some(settings.clone()),
        Some(&wanted),
        true,
        false,
    );
    assert!(
        matches!(&step, Step::Manual { commands } if commands.len() == 1),
        "{step:?}"
    );
    let (_, step) = claude::plan_with(
        claude::Cli::Missing,
        Some(settings.clone()),
        None,
        true,
        false,
    );
    assert!(matches!(step, Step::Missing), "nothing to remove: {step:?}");
    // Installed without a coevon entry: added.
    let (now, step) = claude::plan_with(
        claude::Cli::Runs(program.clone()),
        Some(settings.clone()),
        Some(&wanted),
        false,
        false,
    );
    assert_eq!(now, Now::Absent);
    let Step::Run { commands, .. } = step else {
        panic!("{step:?}")
    };
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0][..4], ["claude", "mcp", "add-json", "coevon"]);
    assert_eq!(commands[0][5..], ["--scope", "user"]);
    let server: Value = serde_json::from_str(&commands[0][4]).unwrap();
    assert_eq!(
        server,
        json!({"type": "stdio", "command": "/opt/coevon/bin/coevon", "args": ["mcp", "--agent", "Claude Code"]})
    );
    // Its settings say the same entry: nothing to do, whether or not the command is there.
    fs::write(
        &settings,
        json!({"numStartups": 3, "mcpServers": {"coevon": {"type": "stdio", "command": wanted.command, "args": wanted.args, "env": {}}}}).to_string(),
    )
    .unwrap();
    for cli in [claude::Cli::Runs(program.clone()), claude::Cli::Missing] {
        let (_, step) = claude::plan_with(cli, Some(settings.clone()), Some(&wanted), false, false);
        assert!(matches!(step, Step::Same), "{step:?}");
    }
    // Another entry: removed first (add-json refuses a taken name), its env kept.
    fs::write(
        &settings,
        json!({"mcpServers": {"coevon": {"command": "/old/coevon", "args": ["mcp"], "env": {"COEVON_HOME": "/data"}}}}).to_string(),
    )
    .unwrap();
    let (now, step) = claude::plan_with(
        claude::Cli::Runs(program.clone()),
        Some(settings.clone()),
        Some(&wanted),
        false,
        false,
    );
    assert_eq!(now, Now::Present("/old/coevon".into(), vec!["mcp".into()]));
    let Step::Run {
        commands, unsure, ..
    } = step
    else {
        panic!()
    };
    assert!(!unsure);
    assert_eq!(commands[0], claude::remove());
    assert_eq!(
        commands[0],
        ["claude", "mcp", "remove", "coevon", "--scope", "user"]
    );
    let server: Value = serde_json::from_str(&commands[1][4]).unwrap();
    assert_eq!(server["env"], json!({"COEVON_HOME": "/data"}));
    // Only a script (npm's claude.cmd on Windows): the person runs the same commands, in PowerShell without JSON.
    let (_, step) = claude::plan_with(
        claude::Cli::Script,
        Some(settings.clone()),
        Some(&wanted),
        false,
        false,
    );
    let Step::Manual { commands: manual } = step else {
        panic!()
    };
    assert_eq!(manual, commands);
    let (_, step) = claude::plan_with(
        claude::Cli::Script,
        Some(settings.clone()),
        Some(&wanted),
        false,
        true,
    );
    let Step::Manual { commands: manual } = step else {
        panic!()
    };
    assert_eq!(manual[0], claude::remove());
    assert_eq!(
        manual[1],
        [
            "claude",
            "mcp",
            "add",
            "coevon",
            "--scope",
            "user",
            "-e",
            "COEVON_HOME=/data",
            "--",
            "/opt/coevon/bin/coevon",
            "mcp",
            "--agent",
            "Claude Code"
        ]
    );
    // A program is still given add-json's argument list, which reaches it whole.
    let (_, step) = claude::plan_with(
        claude::Cli::Runs(program.clone()),
        Some(settings.clone()),
        Some(&wanted),
        false,
        true,
    );
    assert!(matches!(&step, Step::Run { commands: run, .. } if *run == commands));
    // Removing: only an entry that is there, or might be.
    let (_, step) = claude::plan_with(
        claude::Cli::Runs(program.clone()),
        Some(settings.clone()),
        None,
        false,
        false,
    );
    assert!(
        matches!(&step, Step::Run { commands, unsure: false, .. } if *commands == [claude::remove()])
    );
    fs::write(&settings, "{not json").unwrap();
    let (now, step) = claude::plan_with(
        claude::Cli::Runs(program.clone()),
        Some(settings.clone()),
        None,
        false,
        false,
    );
    assert_eq!(now, Now::Unknown);
    assert!(matches!(step, Step::Run { unsure: true, .. }));
    fs::write(&settings, "{}").unwrap();
    let (_, step) = claude::plan_with(
        claude::Cli::Runs(program),
        Some(settings),
        None,
        false,
        false,
    );
    assert!(matches!(step, Step::Same));
}

/// A file PATH lookups take as a program: on macOS and Linux it has to be executable.
fn program_file(path: &Path) {
    fs::write(path, "").unwrap();
    #[cfg(unix)]
    fs::set_permissions(path, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
}

#[test]
fn claude_codes_command_is_run_only_when_it_is_a_program() {
    let machine = Machine::new();
    let path = Some(machine.bin.as_os_str());
    assert_eq!(claude::cli(path, true), claude::Cli::Missing);
    assert_eq!(claude::cli(path, false), claude::Cli::Missing);
    // Windows: npm's scripts are for the person to run; only claude.exe is run.
    program_file(&machine.bin.join("claude.cmd"));
    program_file(&machine.bin.join("claude.ps1"));
    assert_eq!(claude::cli(path, true), claude::Cli::Script);
    let exe = machine.bin.join("claude.exe");
    program_file(&exe);
    assert_eq!(claude::cli(path, true), claude::Cli::Runs(exe));
    let plain = machine.bin.join("claude");
    fs::write(&plain, "#!/bin/sh\n").unwrap();
    #[cfg(unix)]
    assert_eq!(
        claude::cli(path, false),
        claude::Cli::Missing,
        "not runnable"
    );
    program_file(&plain);
    assert_eq!(claude::cli(path, false), claude::Cli::Runs(plain));
}

/// A stand-in `claude` that records its arguments, one per line, and fails a removal of an entry that isn't there.
#[cfg(unix)]
#[test]
fn claude_codes_commands_run_with_an_argument_list() {
    use std::os::unix::fs::PermissionsExt;
    let machine = Machine::new();
    let log = machine.home.join("log");
    let program = machine.bin.join("claude");
    fs::write(
        &program,
        format!(
            "#!/bin/sh\nfor a in \"$@\"; do printf '%s\\n' \"$a\" >>'{}'; done\necho --- >>'{}'\n[ \"$2\" = remove ] && {{ echo 'No MCP server found with name: coevon' >&2; exit 1; }}\nexit 0\n",
            log.display(),
            log.display()
        ),
    )
    .unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    let wanted = entry(Client::Claude, "/opt/it's coevon", None, false);
    let commands = vec![claude::remove(), claude::add(&wanted, None)];
    assert_eq!(claude::run(&program, &commands, false), Ok(true));
    let logged = fs::read_to_string(&log).unwrap();
    let expected = format!(
        "mcp\nremove\ncoevon\n--scope\nuser\n---\nmcp\nadd-json\ncoevon\n{}\n--scope\nuser\n---\n",
        commands[1][4]
    );
    assert_eq!(logged, expected);
    // A removal that finds nothing, when it might not have been there, changed nothing.
    assert_eq!(claude::run(&program, &[claude::remove()], true), Ok(false));
    let error = claude::run(&program, &[claude::remove()], false).unwrap_err();
    assert!(error.contains("No MCP server found"), "{error}");
}

const CODEX_FILE: &str = r#"# My Codex settings
model = "gpt-5" # the one I like

[mcp_servers.docs]
command = "docs-server"
args = ["--port", "1"]

# Profiles below
[profiles.fast]
model = "small"
"#;

#[test]
fn codex_gets_its_table_and_keeps_everything_else() {
    let wanted = entry_for(Client::Codex);
    let new = codex::set(CODEX_FILE, &wanted).unwrap().unwrap();
    assert!(
        new.starts_with(CODEX_FILE.split("# Profiles").next().unwrap()),
        "{new}"
    );
    for kept in [
        "# My Codex settings",
        "# the one I like",
        "# Profiles below",
        "[profiles.fast]",
        "[mcp_servers.docs]",
    ] {
        assert!(new.contains(kept), "{kept}: {new}");
    }
    let doc: toml_edit::DocumentMut = new.parse().unwrap();
    let coevon = &doc["mcp_servers"]["coevon"];
    assert_eq!(coevon["command"].as_str(), Some("/opt/coevon/bin/coevon"));
    let list = |key: &str| -> Vec<String> {
        coevon[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(list("args"), ["mcp", "--agent", "Codex"]);
    assert_eq!(list("env_vars"), codex::FORWARD);
    assert_eq!(coevon["startup_timeout_sec"].as_integer(), Some(20));
    assert_eq!(coevon["tool_timeout_sec"].as_integer(), Some(600));
    assert_eq!(
        doc["mcp_servers"]["docs"]["command"].as_str(),
        Some("docs-server")
    );
    // Again: nothing to change.
    assert_eq!(codex::set(&new, &wanted), Ok(None));
    // A changed program keeps the comment beside it and the keys someone added.
    let edited = new
        .replace(
            "command = \"/opt/coevon/bin/coevon\"",
            "command = \"/old/coevon\" # pinned",
        )
        .replace(
            "tool_timeout_sec = 600",
            "tool_timeout_sec = 600\nenabled = true",
        );
    let again = codex::set(&edited, &wanted).unwrap().unwrap();
    assert!(
        again.contains("command = \"/opt/coevon/bin/coevon\" # pinned"),
        "{again}"
    );
    assert!(again.contains("enabled = true"), "{again}");
    assert_eq!(
        codex::current(&edited),
        Ok(Now::Present("/old/coevon".into(), wanted.args.clone()))
    );
    // Removed: only Coevon's table goes.
    let removed = codex::remove(&again).unwrap().unwrap();
    assert!(!removed.contains("coevon"), "{removed}");
    assert!(removed.contains("[mcp_servers.docs]") && removed.contains("# Profiles below"));
    assert_eq!(codex::remove(&removed), Ok(None));
    assert_eq!(codex::current(&removed), Ok(Now::Absent));
}

#[test]
fn codex_files_of_any_shape_or_none() {
    let wanted = entry_for(Client::Codex);
    // An empty file gets just the table.
    let snippet = codex::snippet(&wanted);
    assert!(
        snippet.starts_with("[mcp_servers.coevon]\ncommand = "),
        "{snippet}"
    );
    assert_eq!(
        codex::set("", &wanted).unwrap().unwrap().trim_end(),
        snippet
    );
    // Servers written inline or with dotted keys stay that way.
    let inline = "mcp_servers = { docs = { command = \"d\" } }\n";
    let new = codex::set(inline, &wanted).unwrap().unwrap();
    let doc: toml_edit::DocumentMut = new.parse().unwrap();
    assert_eq!(
        doc["mcp_servers"]["coevon"]["command"].as_str(),
        Some("/opt/coevon/bin/coevon")
    );
    assert_eq!(doc["mcp_servers"]["docs"]["command"].as_str(), Some("d"));
    let dotted = "mcp_servers.docs.command = \"d\"\n";
    let new = codex::set(dotted, &wanted).unwrap().unwrap();
    let doc: toml_edit::DocumentMut = new.parse().unwrap();
    assert_eq!(
        doc["mcp_servers"]["coevon"]["tool_timeout_sec"].as_integer(),
        Some(600)
    );
    assert_eq!(codex::set(&new, &wanted), Ok(None));
    // What is not TOML, or not tables where tables belong, is left alone.
    for bad in [
        "[mcp_servers\ncommand = ",
        "mcp_servers = 3\n",
        "[mcp_servers]\ncoevon = \"x\"\n",
    ] {
        assert_eq!(codex::set(bad, &wanted), Err(()), "{bad}");
    }
    assert_eq!(codex::remove("[oops"), Err(()));
}

const CURSOR_FILE: &str = r#"{
    "theme": "dark",
    "mcpServers": {
        "zeta": {"command": "z"},
        "alpha": {"url": "https://example.invalid/mcp"}
    },
    "after": [1, 2]
}"#;

#[test]
fn cursor_gets_its_entry_and_keeps_every_other_key_in_place() {
    let wanted = entry_for(Client::Cursor);
    let new = cursor::set(CURSOR_FILE, &wanted).unwrap().unwrap();
    assert!(new.ends_with("}\n"));
    assert!(
        new.contains("\n  \"theme\": \"dark\",\n"),
        "two-space indent: {new}"
    );
    let value: Value = serde_json::from_str(&new).unwrap();
    let keys: Vec<&String> = value.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["theme", "mcpServers", "after"]);
    let servers: Vec<&String> = value["mcpServers"].as_object().unwrap().keys().collect();
    assert_eq!(servers, ["zeta", "alpha", "coevon"]);
    assert_eq!(
        value["mcpServers"]["coevon"],
        json!({"command": "/opt/coevon/bin/coevon", "args": ["mcp", "--agent", "Cursor", "--repo", "${workspaceFolder}"]})
    );
    assert_eq!(
        value["mcpServers"]["alpha"],
        json!({"url": "https://example.invalid/mcp"})
    );
    assert_eq!(cursor::set(&new, &wanted), Ok(None), "again");
    // An entry with other keys keeps them.
    let mut changed: Value = serde_json::from_str(&new).unwrap();
    changed["mcpServers"]["coevon"] = json!({"command": "/old", "env": {"A": "1"}, "args": []});
    let fixed = cursor::set(&changed.to_string(), &wanted).unwrap().unwrap();
    let fixed: Value = serde_json::from_str(&fixed).unwrap();
    let keys: Vec<&String> = fixed["mcpServers"]["coevon"]
        .as_object()
        .unwrap()
        .keys()
        .collect();
    assert_eq!(keys, ["command", "env", "args"]);
    // Removed: only Coevon's entry, the others in their places.
    let removed = cursor::remove(&new).unwrap().unwrap();
    let value: Value = serde_json::from_str(&removed).unwrap();
    let servers: Vec<&String> = value["mcpServers"].as_object().unwrap().keys().collect();
    assert_eq!(servers, ["zeta", "alpha"]);
    assert_eq!(cursor::remove(&removed), Ok(None));
    // An empty or missing file gets the entry alone.
    let fresh: Value =
        serde_json::from_str(&cursor::set("  \n", &wanted).unwrap().unwrap()).unwrap();
    assert_eq!(
        fresh,
        serde_json::from_str::<Value>(&cursor::snippet(&wanted)).unwrap()
    );
}

#[test]
fn cursor_files_that_are_not_plain_json_are_left_alone() {
    let wanted = entry_for(Client::Cursor);
    let commented = "{\n  // my servers\n  \"mcpServers\": {}\n}\n";
    assert_eq!(
        cursor::set(commented, &wanted),
        Err(cursor::Problem::NotJson)
    );
    assert_eq!(cursor::remove(commented), Err(cursor::Problem::NotJson));
    assert_eq!(cursor::set("[1]", &wanted), Err(cursor::Problem::NotObject));
    assert_eq!(
        cursor::set("{\"mcpServers\": []}", &wanted),
        Err(cursor::Problem::NotObject)
    );
}

#[test]
fn the_printed_cursor_entry_has_exactly_the_keys_agents_read() {
    let machine = Machine::new();
    let mut printed = request(&[Choice::Cursor]);
    printed.print = true;
    let (result, text) = machine.run(&printed, false, "");
    result.unwrap();
    let value: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(
        value,
        json!({"mcpServers": {"coevon": {"command": machine.program.to_str().unwrap(), "args": ["mcp", "--agent", "Cursor", "--repo", "${workspaceFolder}"]}}})
    );
    let mut codex_only = request(&[Choice::Codex]);
    codex_only.print = true;
    let (_, text) = machine.run(&codex_only, false, "");
    assert!(text.starts_with("[mcp_servers.coevon]\n"), "{text}");
    let mut claude_only = request(&[Choice::Claude]);
    claude_only.print = true;
    let (_, text) = machine.run(&claude_only, false, "");
    if cfg!(windows) {
        // For PowerShell, without JSON (see `claude::add_typed`).
        let program = command_line(&[machine.program.to_str().unwrap().to_owned()], true);
        assert_eq!(
            text,
            format!(
                "claude mcp add coevon --scope user '--' {program} mcp --agent 'Claude Code'\n"
            )
        );
    } else {
        assert!(
            text.starts_with("claude mcp add-json coevon '{\"type\":\"stdio\""),
            "{text}"
        );
        assert!(text.trim_end().ends_with("' --scope user"), "{text}");
    }
    // All three, each under its name; nothing was written anywhere.
    let mut all = request(&[]);
    all.print = true;
    let (_, text) = machine.run(&all, false, "");
    for heading in ["# Claude Code\n", "\n# Codex\n", "\n# Cursor\n"] {
        assert!(text.contains(heading), "{text}");
    }
    assert_eq!(fs::read_dir(&machine.home).unwrap().count(), 0);
}

#[test]
fn without_a_terminal_the_plan_is_shown_and_nothing_changes() {
    let machine = Machine::new();
    let codex = machine.codex();
    let cursor = machine.cursor();
    fs::write(&cursor, CURSOR_FILE).unwrap();
    let (result, text) = machine.run(&request(&[]), false, "");
    result.unwrap();
    assert!(text.contains(&say("mcp-config-plan-set", &[])), "{text}");
    assert!(text.contains(&say("mcp-config-file", &[("path", &codex.display())])));
    assert!(
        text.contains(&say("mcp-config-not-terminal", &[])),
        "{text}"
    );
    assert!(
        text.contains("[mcp_servers.coevon]"),
        "the snippet to add by hand: {text}"
    );
    assert!(!codex.exists());
    assert_eq!(fs::read_to_string(&cursor).unwrap(), CURSOR_FILE);
    assert!(machine.backups(&cursor).is_empty());
}

#[test]
fn a_person_at_a_terminal_is_asked_first() {
    let machine = Machine::new();
    let codex = machine.codex();
    let (result, text) = machine.run(&request(&[Choice::Codex]), true, "n\n");
    result.unwrap();
    assert!(
        text.contains(&say("mcp-config-nothing-changed", &[])),
        "{text}"
    );
    assert!(!codex.exists());
    let (result, text) = machine.run(&request(&[Choice::Codex]), true, "\n");
    result.unwrap();
    assert!(
        text.contains(&say("mcp-config-done", &[("client", &"Codex")])),
        "{text}"
    );
    assert!(codex.is_file());
    // Nothing left to change: no question.
    let (result, text) = machine.run(&request(&[Choice::Codex]), true, "n\n");
    result.unwrap();
    assert!(
        text.contains(&say("mcp-config-done-same", &[("client", &"Codex")])),
        "{text}"
    );
}

/// Ending the input at the question (Ctrl-D, Ctrl-Z) or an input that can't be read is no answer, so not a yes.
#[test]
fn no_answer_at_the_question_changes_nothing() {
    let machine = Machine::new();
    let codex = machine.codex();
    let cursor = machine.cursor();
    let mut remove = request(&[]);
    remove.remove = true;
    let set_up = r#"{"mcpServers": {"coevon": {"command": "/old/coevon", "args": ["mcp"]}}}"#;
    for (request, before) in [(request(&[]), CURSOR_FILE), (remove, set_up)] {
        fs::write(&cursor, before).unwrap();
        let replies: [fn() -> io::Result<Option<String>>; 2] =
            [|| Ok(None), || Err(io::Error::other("closed"))];
        for reply in replies {
            let (result, text) = machine.run_answering(&machine.env(), &request, true, reply);
            result.unwrap();
            assert!(
                text.ends_with(&format!("\n{}\n", say("mcp-config-nothing-changed", &[]))),
                "{text}"
            );
            assert!(!codex.exists());
            assert_eq!(fs::read_to_string(&cursor).unwrap(), before);
            assert!(machine.backups(&cursor).is_empty());
        }
    }
    // A last line without its end is still an answer.
    let (result, _) =
        machine.run_answering(&machine.env(), &request(&[Choice::Codex]), true, || {
            Ok(Some("y".into()))
        });
    result.unwrap();
    assert!(codex.is_file());
}

#[test]
fn yes_sets_up_what_is_installed_backs_up_and_is_idempotent() {
    let machine = Machine::new();
    let codex = machine.codex();
    let cursor = machine.cursor();
    fs::write(&codex, CODEX_FILE).unwrap();
    fs::write(&cursor, CURSOR_FILE).unwrap();
    let mut yes = request(&[]);
    yes.yes = true;
    let (result, text) = machine.run(&yes, false, "");
    result.unwrap();
    assert!(
        text.contains(&say("mcp-config-skipped", &[("client", &"Claude Code")])),
        "{text}"
    );
    for client in ["Codex", "Cursor"] {
        assert!(
            text.contains(&say("mcp-config-done", &[("client", &client)])),
            "{text}"
        );
    }
    assert!(text.contains(&say("mcp-config-restart", &[])));
    for (file, before) in [(&codex, CODEX_FILE), (&cursor, CURSOR_FILE)] {
        let backups = machine.backups(file);
        assert_eq!(backups.len(), 1, "{backups:?}");
        assert_eq!(fs::read_to_string(&backups[0]).unwrap(), before);
        let name = backups[0]
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let stamp = name.rsplit("coevon-backup-").next().unwrap();
        assert!(
            stamp.len() == 16 && stamp.as_bytes()[8] == b'T' && stamp.ends_with('Z'),
            "{stamp}"
        );
    }
    let written = fs::read_to_string(&cursor).unwrap();
    // Again: already set up, no write, no new backup.
    let (result, text) = machine.run(&yes, false, "");
    result.unwrap();
    for client in ["Codex", "Cursor"] {
        assert!(
            text.contains(&say("mcp-config-done-same", &[("client", &client)])),
            "{text}"
        );
    }
    assert_eq!(fs::read_to_string(&cursor).unwrap(), written);
    assert_eq!(machine.backups(&cursor).len(), 1);
    assert_eq!(machine.backups(&codex).len(), 1);
}

#[test]
fn removing_takes_out_only_coevon_and_is_fine_with_nothing_there() {
    let machine = Machine::new();
    let mut remove = request(&[]);
    remove.remove = true;
    remove.yes = true;
    // Nothing installed at all.
    let (result, _) = machine.run(&remove, false, "");
    result.unwrap();
    let codex = machine.codex();
    let cursor = machine.cursor();
    fs::write(&codex, CODEX_FILE).unwrap();
    fs::write(&cursor, CURSOR_FILE).unwrap();
    let mut yes = request(&[]);
    yes.yes = true;
    machine.run(&yes, false, "").0.unwrap();
    let (result, text) = machine.run(&remove, false, "");
    result.unwrap();
    for client in ["Codex", "Cursor"] {
        assert!(
            text.contains(&say("mcp-config-removed", &[("client", &client)])),
            "{text}"
        );
    }
    let removed: Value = serde_json::from_str(&fs::read_to_string(&cursor).unwrap()).unwrap();
    assert_eq!(removed, serde_json::from_str::<Value>(CURSOR_FILE).unwrap());
    let toml = fs::read_to_string(&codex).unwrap();
    assert!(
        !toml.contains("coevon") && toml.contains("# the one I like"),
        "{toml}"
    );
    // Again: nothing to remove.
    let (result, text) = machine.run(&remove, false, "");
    result.unwrap();
    for client in ["Codex", "Cursor"] {
        assert!(
            text.contains(&say("mcp-config-removed-none", &[("client", &client)])),
            "{text}"
        );
    }
    // Shown, not done, without --yes and a terminal.
    machine.run(&yes, false, "").0.unwrap();
    remove.yes = false;
    let (result, text) = machine.run(&remove, false, "");
    result.unwrap();
    assert!(text.contains(&say("mcp-config-plan-remove", &[])), "{text}");
    assert!(fs::read_to_string(&cursor).unwrap().contains("coevon"));
}

#[test]
fn codex_without_its_folder_and_cursor_with_comments_are_left_alone() {
    let machine = Machine::new();
    let mut env = machine.env();
    let codex_name = if cfg!(windows) { "codex.cmd" } else { "codex" };
    program_file(&machine.bin.join(codex_name));
    env.codex_home = Some(machine.home.join("codex-home"));
    let cursor = machine.cursor();
    let commented = "{\n  // keep me\n  \"mcpServers\": {}\n}\n";
    fs::write(&cursor, commented).unwrap();
    let mut yes = request(&[]);
    yes.yes = true;
    let (result, text) = machine.run_in(&env, &yes, false, "");
    assert_eq!(result.unwrap_err(), say("mcp-config-some-failed", &[]));
    let folder = machine.home.join("codex-home");
    assert!(
        text.contains(&say(
            "mcp-config-codex-no-folder",
            &[("path", &folder.display())]
        )),
        "{text}"
    );
    assert!(!folder.exists(), "Codex's folder is Codex's to make");
    assert!(
        text.contains(&say("mcp-config-not-json", &[("path", &cursor.display())])),
        "{text}"
    );
    assert!(
        text.contains("\"mcpServers\""),
        "what to add by hand: {text}"
    );
    assert_eq!(fs::read_to_string(&cursor).unwrap(), commented);
    assert!(machine.backups(&cursor).is_empty());
}

#[test]
fn cursor_on_path_gets_its_folder() {
    let machine = Machine::new();
    let name = if cfg!(windows) {
        "cursor.cmd"
    } else {
        "cursor"
    };
    program_file(&machine.bin.join(name));
    let mut yes = request(&[Choice::Cursor]);
    yes.yes = true;
    machine.run(&yes, false, "").0.unwrap();
    let written: Value =
        serde_json::from_str(&fs::read_to_string(machine.home.join(".cursor/mcp.json")).unwrap())
            .unwrap();
    assert_eq!(written["mcpServers"]["coevon"]["args"][2], "Cursor");
}

#[test]
fn nothing_found_says_how_to_add_it_by_hand_and_other_scopes_are_refused() {
    let machine = Machine::new();
    let (result, text) = machine.run(&request(&[]), true, "");
    result.unwrap();
    assert_eq!(text.trim_end(), say("mcp-config-none-found", &[]));
    let mut project = request(&[]);
    project.scope = Some("project".into());
    let (result, _) = machine.run(&project, false, "");
    assert_eq!(
        result.unwrap_err(),
        say("mcp-config-scope-unsupported", &[("scope", &"project")])
    );
    project.scope = Some("user".into());
    project.print = true;
    machine.run(&project, false, "").0.unwrap();
}

#[test]
fn a_written_file_is_backed_up_replaced_whole_and_keeps_its_permissions() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("mcp.json");
    fs::write(&path, "old").unwrap();
    #[cfg(unix)]
    fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o640)).unwrap();
    let backup = file::write(&path, true, "new", "20261214T010203Z")
        .unwrap()
        .unwrap();
    assert_eq!(
        backup,
        temp.path().join("mcp.json.coevon-backup-20261214T010203Z")
    );
    assert_eq!(fs::read_to_string(&backup).unwrap(), "old");
    assert_eq!(fs::read_to_string(&path).unwrap(), "new");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o640
        );
    }
    // The same second again: another name, the first backup kept.
    let second = file::write(&path, true, "newer", "20261214T010203Z")
        .unwrap()
        .unwrap();
    assert_eq!(
        second,
        temp.path()
            .join("mcp.json.coevon-backup-20261214T010203Z-2")
    );
    assert_eq!(fs::read_to_string(&backup).unwrap(), "old");
    // A new file has no backup; its folder is made.
    let fresh = temp.path().join("dir/config.toml");
    assert_eq!(file::write(&fresh, false, "x", "s"), Ok(None));
    assert_eq!(fs::read_to_string(&fresh).unwrap(), "x");
    assert_eq!(file::read(&temp.path().join("none.json")), Ok(None));
    fs::write(temp.path().join("bom.json"), "\u{feff}{}").unwrap();
    assert_eq!(
        file::read(&temp.path().join("bom.json")),
        Ok(Some("{}".into()))
    );
}

/// A settings file kept elsewhere (dotfiles) and linked in: the target changes, the link stays, the backup is beside
/// the link.
#[test]
fn a_linked_file_is_written_through_and_stays_linked() {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce::canonicalize(temp.path()).unwrap();
    let target = root.join("dotfiles/mcp.json");
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(&target, "{}").unwrap();
    let link = root.join(".cursor/mcp.json");
    fs::create_dir_all(link.parent().unwrap()).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&target, &link).unwrap();
    #[cfg(windows)]
    if std::os::windows::fs::symlink_file(&target, &link).is_err() {
        eprintln!("skipped: this account may not make links");
        return;
    }
    let wanted = entry_for(Client::Cursor);
    let new = cursor::set(&file::read(&link).unwrap().unwrap(), &wanted)
        .unwrap()
        .unwrap();
    let backup = file::write(&link, true, &new, "20261214T000000Z")
        .unwrap()
        .unwrap();
    assert!(fs::symlink_metadata(&link)
        .unwrap()
        .file_type()
        .is_symlink());
    assert_eq!(fs::read_to_string(&target).unwrap(), new);
    assert_eq!(backup.parent().unwrap(), link.parent().unwrap());
    assert_eq!(fs::read_to_string(&backup).unwrap(), "{}");
    // A link to nothing is left alone.
    fs::remove_file(&target).unwrap();
    assert_eq!(
        file::read(&link),
        Err(say("mcp-config-broken-link", &[("path", &link.display())]))
    );
}
