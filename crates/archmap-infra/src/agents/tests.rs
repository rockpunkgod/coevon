use super::*;
use std::fs;
#[cfg(windows)]
use std::time::Instant;
#[cfg(unix)]
mod unix_stop;
#[cfg(windows)]
#[test]
fn desktop_codex_and_native_npm_installations_are_detected_without_shell_shims() {
    let temp = tempfile::tempdir().unwrap();
    let profile = temp.path();
    let redirected = profile.join("sandbox/Local");
    let roaming = profile.join("AppData/Roaming");
    let bin = profile.join("AppData/Local/OpenAI/Codex/bin");
    let active = bin.join("0123456789abcdef/codex.exe");
    let npm = roaming.join("npm/node_modules/@openai/codex/node_modules/@openai/codex-win32-x64/vendor/x86_64-pc-windows-msvc/bin/codex.exe");
    let legacy = redirected.join("Programs/OpenAI/Codex/bin/codex.exe");
    let found = || {
        super::codex_locations(&redirected, profile, Some(&roaming))
            .into_iter()
            .find(|p| p.is_file())
    };
    let put = |p: &std::path::Path| {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, b"fixture").unwrap();
    };
    put(&roaming.join("npm/codex.cmd"));
    put(&bin.join("unrelated/codex.exe"));
    std::fs::create_dir_all(bin.join("0123456789abcdee")).unwrap();
    assert_eq!(found(), None);
    put(&npm);
    assert_eq!(found(), Some(npm));
    put(&active);
    assert_eq!(found(), Some(active));
    put(&legacy);
    assert_eq!(found(), Some(legacy));
}

#[cfg(windows)]
mod usage;

#[cfg(not(windows))]
#[test]
fn unix_platform_block_precedes_provider_checks() {
    let reason = "UNIX_EXECUTION_CONFINEMENT_UNVERIFIED";
    assert_eq!(platform_execution_block(), Some(reason));
    let cancelled = AtomicBool::new(false);
    let scratch = tempfile::tempdir().unwrap();
    for provider in [Provider::Codex, Provider::Claude, Provider::Gemini] {
        for access in [Access::ReadOnly, Access::WorkspaceWrite] {
            let result = preflight(provider, "frozen-model", access, scratch.path(), &cancelled);
            assert!(!result.available && !result.containment_verified && !result.guard_verified);
            assert!(result.version.is_none());
            assert_eq!(result.detail, reason);
        }
        assert_eq!(
            material_preflight(provider, "frozen-model", None, &cancelled).unwrap_err(),
            reason
        );
    }
}

#[test]
fn proxy_parser_requires_exact_guard_endpoint() {
    assert_eq!(
        valid_proxy("http://127.0.0.1:12450\r\n"),
        Ok("http://127.0.0.1:12450")
    );
    for invalid in [
        "http://localhost:1234",
        "https://127.0.0.1:12450",
        "http://127.0.0.1:01",
        "http://127.0.0.1:1",
        "http://127.0.0.1:65535",
        "http://127.0.0.1:8080/path",
        "extra\nhttp://127.0.0.1:2",
    ] {
        assert!(valid_proxy(invalid).is_err());
    }
}
#[test]
fn dispatch_flags_freeze_actual_provider_and_permissions() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path();
    let path = repo.join("map.json");
    fs::write(&path, "{}").unwrap();
    for provider in [Provider::Codex, Provider::Claude, Provider::Gemini] {
        let t = Turn {
            provider,
            model: "frozen",
            effort: Some("high"),
            repo,
            map: &path,
            access: Access::ReadOnly,
            mcp: Some(Mcp {
                executable: &std::env::current_exe().unwrap(),
                activity_root: repo,
                host_events: true,
            }),
            timeout: Duration::from_secs(2),
        };
        let mut cmd = Command::new("dummy");
        let result = arguments(&mut cmd, &t);
        if provider == Provider::Gemini {
            assert!(result.is_err());
            continue;
        }
        result.unwrap();
        let args: Vec<_> = cmd.get_args().map(|a| a.to_str().unwrap()).collect();
        assert!(args.contains(&"frozen"));
        assert!(args.iter().any(|a| a.contains("--read-only")));
        assert!(!args.iter().any(|a| a.contains("--host-events")));
        if provider == Provider::Claude {
            assert!(args.contains(&"--strict-mcp-config"));
            assert!(args.contains(&"Read,Glob,Grep"));
            assert!(args.contains(&"mcp__coevon__where"));
            assert!(!args.contains(&"mcp__coevon__proposal"));
        } else {
            assert!(args.contains(&"never"));
            assert!(args.contains(&"windows.sandbox=\"mxc\""));
            assert!(args.contains(&"read-only"));
        }
    }
}
/// Claude names a server's tools `mcp__<server>__<tool>`, after the key the server has in --mcp-config. Allowing
/// another name would leave the dispatched agent without Coevon's tools.
#[test]
fn claude_is_allowed_the_tools_of_the_server_it_is_given() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path();
    let path = repo.join("map.json");
    fs::write(&path, "{}").unwrap();
    let exe = std::env::current_exe().unwrap();
    for access in [Access::ReadOnly, Access::WorkspaceWrite] {
        let t = Turn {
            provider: Provider::Claude,
            model: "frozen",
            effort: None,
            repo,
            map: &path,
            access,
            mcp: Some(Mcp {
                executable: &exe,
                activity_root: repo,
                host_events: false,
            }),
            timeout: Duration::from_secs(2),
        };
        let mut cmd = Command::new("dummy");
        arguments(&mut cmd, &t).unwrap();
        let args: Vec<_> = cmd.get_args().map(|a| a.to_str().unwrap()).collect();
        let config = args[args.iter().position(|a| *a == "--mcp-config").unwrap() + 1];
        let config: Value = serde_json::from_str(config).unwrap();
        let servers: Vec<&String> = config["mcpServers"].as_object().unwrap().keys().collect();
        assert_eq!(servers, ["coevon"]);
        let allowed: Vec<&str> = args
            .iter()
            .filter_map(|a| a.strip_prefix("mcp__"))
            .collect();
        assert!(allowed.contains(&"coevon__where"), "{allowed:?}");
        assert!(
            allowed.iter().all(|a| a.starts_with("coevon__")),
            "{allowed:?}"
        );
        assert_eq!(
            allowed.contains(&"coevon__proposal"),
            access == Access::WorkspaceWrite
        );
    }
}
#[test]
fn codex_terminal_receipt_required_and_self_report_is_typed() {
    let mut events = vec![];
    let mut sink = |e| events.push(e);
    let mut r = protocol::Reply::default();
    r.line(
        Provider::Codex,
        r#"{"type":"item.completed","item":{"type":"agent_message","text":"delivery"}}"#,
        &mut sink,
    )
    .unwrap();
    r.line(Provider::Codex,r#"{"type":"item.completed","item":{"type":"mcp_tool_call","server":"archmap","tool":"claim","result":{"content":[{"type":"text","text":"{\"archmap_event\":1,\"kind\":\"claim\",\"data\":{}}"}]}}}"#,&mut sink).unwrap();
    r.line(Provider::Codex, r#"{"type":"turn.completed"}"#, &mut sink)
        .unwrap();
    assert_eq!(r.finish().unwrap(), "delivery");
    assert!(events
        .iter()
        .any(|e| matches!(e, AgentEvent::SelfReport(_))));
    let mut r = protocol::Reply::default();
    r.line(
        Provider::Claude,
        r#"{"type":"assistant","message":{"model":"actual"}}"#,
        &mut |_| {},
    )
    .unwrap();
    assert!(r.finish().is_err());
}

#[cfg(windows)]
fn powershell() -> Command {
    let mut cmd = Command::new(
        known(known_folders::KnownFolder::System)
            .unwrap()
            .join("WindowsPowerShell/v1.0/powershell.exe"),
    );
    cmd.args(["-NoProfile", "-NonInteractive", "-Command"]);
    cmd
}
#[cfg(windows)]
#[test]
fn fake_cli_observes_input_and_emits_real_delivery_protocol() {
    let mut cmd = powershell();
    cmd.arg(r#"$msg=[Console]::In.ReadToEnd(); [Console]::WriteLine((@{type='result';result=$msg;is_error=$false}|ConvertTo-Json -Compress))"#);
    let mut r = protocol::Reply::default();
    let cancel = AtomicBool::new(false);
    assert!(process::stream(
        cmd,
        b"bounded turn".to_vec(),
        &cancel,
        Duration::from_secs(10),
        |line| r.line(Provider::Claude, line, &mut |_| {})
    )
    .unwrap()
    .success());
    assert_eq!(r.finish().unwrap(), "bounded turn");
}

#[cfg(windows)]
#[test]
fn cancel_kills_descendant_with_inherited_handles() {
    let tmp = tempfile::tempdir().unwrap();
    let output = tmp.path().join("orphan.txt");
    let mut cmd = powershell();
    cmd.env("ARCHMAP_ORPHAN_TEST", &output);
    cmd.arg(r#"$child='Start-Sleep -Seconds 2; [IO.File]::WriteAllText($env:ARCHMAP_ORPHAN_TEST,"orphan")'; $b=[Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($child)); Start-Process -NoNewWindow powershell.exe -ArgumentList "-NoProfile -EncodedCommand $b"; [Console]::WriteLine('spawned'); Start-Sleep -Seconds 25"#);
    let cancel = AtomicBool::new(false);
    let mut spawned = false;
    let start = Instant::now();
    let err = process::stream(cmd, vec![], &cancel, Duration::from_secs(8), |line| {
        spawned |= line.trim() == "spawned";
        if spawned {
            cancel.store(true, std::sync::atomic::Ordering::Release);
        }
        Ok(())
    })
    .unwrap_err();
    assert!(err.contains("cancelled"));
    assert!(spawned);
    assert!(start.elapsed() < Duration::from_secs(8));
    std::thread::sleep(Duration::from_secs(3));
    assert!(!output.exists());
}

/// A program that answers and ends at once, and leaves a helper running. The helper keeps the same output open and writes
/// a file after `seconds`, so the file shows whether the helper was allowed to finish.
#[cfg(windows)]
fn answers_and_leaves_a_helper(output: &Path, seconds: u32) -> Command {
    let mut cmd = powershell();
    cmd.env("ARCHMAP_HELPER_TEST", output);
    cmd.arg(format!(
        r#"$child='Start-Sleep -Seconds {seconds}; [IO.File]::WriteAllText($env:ARCHMAP_HELPER_TEST,"finished")'; $b=[Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($child)); Start-Process -NoNewWindow powershell.exe -ArgumentList "-NoProfile -EncodedCommand $b"; [Console]::WriteLine('first'); [Console]::WriteLine('last')"#
    ));
    cmd
}

#[cfg(windows)]
#[test]
fn a_query_ends_with_its_program_and_stops_the_helper_it_left() {
    let tmp = tempfile::tempdir().unwrap();
    let output = tmp.path().join("helper.txt");
    let cancel = AtomicBool::new(false);
    let mut lines = vec![];
    // The helper waits longer than the query may take, so a query that returned in time cannot have waited for it.
    // The margin covers cold PowerShell starts on busy CI runners.
    const HELPER_SECONDS: u32 = 25;
    let start = Instant::now();
    let status = process::query(
        answers_and_leaves_a_helper(&output, HELPER_SECONDS),
        vec![],
        &cancel,
        Duration::from_secs(60),
        |line| {
            lines.push(line.trim().to_owned());
            Ok(())
        },
    )
    .unwrap();
    assert!(status.success());
    assert_eq!(lines, ["first", "last"]);
    assert!(
        start.elapsed() < Duration::from_secs(20),
        "{:?}",
        start.elapsed()
    );
    // The helper started before the query returned, so it would have written by now had it been left running.
    std::thread::sleep(Duration::from_secs(u64::from(HELPER_SECONDS) + 2));
    assert!(!output.exists());
}

#[cfg(windows)]
#[test]
fn a_query_reports_the_programs_own_failure() {
    let mut cmd = powershell();
    cmd.arg("[Console]::WriteLine('only line'); exit 7");
    let cancel = AtomicBool::new(false);
    let mut lines = 0;
    let status = process::query(cmd, vec![], &cancel, Duration::from_secs(20), |_| {
        lines += 1;
        Ok(())
    })
    .unwrap();
    assert_eq!((status.code(), lines), (Some(7), 1));
}

#[cfg(windows)]
#[test]
fn a_turn_still_waits_for_everything_it_started() {
    let tmp = tempfile::tempdir().unwrap();
    let output = tmp.path().join("helper.txt");
    let cancel = AtomicBool::new(false);
    let status = process::stream(
        answers_and_leaves_a_helper(&output, 3),
        vec![],
        &cancel,
        Duration::from_secs(30),
        |_| Ok(()),
    )
    .unwrap();
    assert!(status.success());
    assert!(output.exists(), "the turn ended before its helper");
}

#[test]
fn agy_never_updates_itself_when_archmap_starts_it() {
    let cmd = agy_command(Path::new("agy.exe"));
    let value = cmd
        .get_envs()
        .find(|(name, _)| *name == "AGY_CLI_DISABLE_AUTO_UPDATE")
        .and_then(|(_, value)| value);
    assert_eq!(value, Some(std::ffi::OsStr::new("true")));
}

#[cfg(windows)]
#[test]
fn agy_is_found_from_the_icon_of_a_linked_install() {
    let tmp = tempfile::tempdir().unwrap();
    // mklink reads a forward slash as the start of an option.
    let real = tmp.path().join("other-drive").join("Antigravity");
    let agy = real.join("CLI/agy.exe");
    for file in [real.join("Program/Antigravity.exe"), agy.clone()] {
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, b"").unwrap();
    }
    let link = tmp.path().join("Programs").join("antigravity");
    std::fs::create_dir_all(link.parent().unwrap()).unwrap();
    assert!(Command::new("cmd")
        .args(["/d", "/c", "mklink", "/J"])
        .arg(&link)
        .arg(real.join("Program"))
        .output()
        .unwrap()
        .status
        .success());
    let wanted = dunce::canonicalize(&agy).unwrap();
    let icon = link.join("Antigravity.exe");
    for text in [
        format!("{},0", icon.display()),
        format!("\"{}\",0", icon.display()),
        format!("{}", icon.display()),
    ] {
        let found: Vec<_> = agy_near(&icon_folder(&text).unwrap())
            .into_iter()
            .filter(|p| p.is_file())
            .map(|p| dunce::canonicalize(p).unwrap())
            .collect();
        assert_eq!(found, std::slice::from_ref(&wanted), "{text}");
    }
    // The recorded folder itself still works, and neither an empty one nor one without the program is used.
    assert!(agy_near(&real.join("Program")).iter().any(|p| p.is_file()));
    assert!(agy_near(Path::new("")).is_empty());
    assert!(agy_near(tmp.path()).is_empty());
    std::fs::remove_dir(&link).unwrap();
}

#[test]
fn antigravity_route_is_independent_of_claude_code_guard() {
    let model = "claude-opus-5-5-high";
    assert!(preflight::model_route(Provider::Gemini, model).is_ok());
    assert!(preflight::model_route(Provider::Claude, model).is_ok());
    assert!(preflight::model_route(Provider::Codex, model).is_err());
    assert!(preflight::model_route(Provider::Gemini, "").is_err());
}

#[test]
fn another_tools_claude_settings_are_never_passed_on() {
    let removed = [
        "ANTHROPIC_BASE_URL",
        "ANTHROPIC_AUTH_TOKEN",
        "ANTHROPIC_MODEL",
        "anthropic_default_opus_model",
        "ANTHROPIC_DEFAULT_HAIKU_MODEL_NAME",
        "CLAUDE_CODE_USE_BEDROCK",
        "CLAUDE_CODE_SUBAGENT_MODEL",
        "CLAUDECODE",
        "CLAUDECODE_FUTURE",
        "CLAUDE_CODE_ENTRYPOINT",
        "CLAUDE_CODE_SESSION_ID",
        "CLAUDE_CODE_CHILD_SESSION",
        "CLAUDE_CODE_HOST_NAME",
        "CLAUDE_CODE_MESSAGING_SOCKET",
        "CLAUDE_CODE_MESSAGING_TOKEN",
        "CLAUDE_CODE_SDK_HAS_HOST_AUTH_REFRESH",
        "CLAUDE_AGENT_SDK_VERSION",
        "CLAUDE_CODE_ACCOUNT_UUID",
        "CLAUDE_CODE_ORGANIZATION_UUID",
        "CLAUDE_CODE_USER_EMAIL",
        "CLAUDE_CODE_SESSION_ATTENDED",
        "CLAUDE_PID",
    ];
    let kept = [
        "CLAUDE_CODE_GIT_BASH_PATH",
        "CLAUDE_CONFIG_DIR",
        "ARCHMAP_UNRELATED",
    ];
    // Set up a private parent environment without changing parallel tests.
    let stage = "ARCHMAP_TEST_CLAUDE_ENV_STAGE";
    let mut child = Command::new(env::current_exe().unwrap());
    child.args([
        "--exact",
        "agents::tests::another_tools_claude_settings_are_never_passed_on",
    ]);
    match env::var(stage).as_deref() {
        Ok("check") => {
            for name in removed {
                assert!(env::var_os(name).is_none(), "{name}");
            }
            for name in kept {
                assert_eq!(env::var(name).as_deref(), Ok("fixture"), "{name}");
            }
            return;
        }
        Ok("parent") => {
            remove_claude_overrides(&mut child);
            child.env(stage, "check");
        }
        _ => {
            child.envs(
                removed
                    .into_iter()
                    .chain(kept)
                    .map(|name| (name, "fixture")),
            );
            child.env(stage, "parent");
        }
    }
    let result = child.output().unwrap();
    let stdout = String::from_utf8_lossy(&result.stdout);
    assert!(
        result.status.success() && stdout.contains("1 passed"),
        "{stdout}\n{}",
        String::from_utf8_lossy(&result.stderr)
    );
}
