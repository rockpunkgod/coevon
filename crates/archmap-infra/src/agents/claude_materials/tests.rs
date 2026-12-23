use super::*;

#[test]
fn init_tools_must_exactly_match_the_requested_format() {
    // Claude Code 2.1.308 offline init fields, with portable cwd and session ID.
    let mut lines =
        include_str!("../../../../../tests/fixtures/team/claude-init-2.1.308.jsonl").lines();
    let plain = lines.next().unwrap();
    let structured = lines.next().unwrap();
    let cwd = dunce::canonicalize(".").unwrap();
    let model = "claude-sonnet-5-5";
    let accept =
        |mut reply: LiveReply, line: &str| reply.line(line, &cwd, model, &mut |_| {}).is_ok();
    assert!(accept(LiveReply::default(), plain));
    assert!(accept(LiveReply::structured(), structured));
    assert!(!accept(LiveReply::default(), structured));
    assert!(!accept(LiveReply::structured(), plain));

    let mut init: Value = serde_json::from_str(structured).unwrap();
    for tools in [
        json!(["StructuredOutput", "Bash"]),
        json!(["Bash"]),
        json!(["StructuredOutput", "StructuredOutput"]),
        json!("StructuredOutput"),
        Value::Null,
    ] {
        init["tools"] = tools;
        assert!(
            !accept(LiveReply::structured(), &init.to_string()),
            "{init}"
        );
    }
    init.as_object_mut().unwrap().remove("tools");
    assert!(!accept(LiveReply::structured(), &init.to_string()));
}

fn handoff_events() -> Vec<Value> {
    include_str!("../../../../../tests/fixtures/team/claude-handoff.jsonl")
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn read_handoff(structured: bool, events: &[Value]) -> Result<String, String> {
    let init = include_str!("../../../../../tests/fixtures/team/claude-init-2.1.308.jsonl")
        .lines()
        .nth(usize::from(structured))
        .unwrap();
    let cwd = dunce::canonicalize(".").unwrap();
    let mut reply = if structured {
        LiveReply::structured()
    } else {
        LiveReply::default()
    };
    let mut line = |s: &str| reply.line(s, &cwd, "claude-sonnet-5-5", &mut |_| {});
    line(init)?;
    for event in events {
        line(&event.to_string())?;
    }
    reply.result.ok_or_else(|| "missing result".into())
}

#[test]
fn structured_result_precedes_the_last_confirmed_tool_input() {
    let mut events = handoff_events();
    let end = events.last_mut().unwrap();
    let input = end["structured_output"].clone();
    end["structured_output"]["summary"] = json!("terminal");
    let terminal = end["structured_output"].to_string();
    assert_eq!(read_handoff(true, &events).unwrap(), terminal);
    events
        .last_mut()
        .unwrap()
        .as_object_mut()
        .unwrap()
        .remove("structured_output");
    assert_eq!(read_handoff(true, &events).unwrap(), input.to_string());
    events.last_mut().unwrap()["structured_output"] = Value::Null;
    assert_eq!(read_handoff(true, &events).unwrap(), input.to_string());

    let user = events.iter().position(|e| e["type"] == "user").unwrap();
    let mut later_call = events[user - 1].clone();
    later_call["message"]["content"][0]["id"] = json!("toolu_2");
    later_call["message"]["content"][0]["input"]["summary"] = json!("last");
    let last_input = later_call["message"]["content"][0]["input"].to_string();
    events.insert(user, later_call);
    // The earlier call's receipt arrives after the later call. Only the latter can supply the fallback.
    assert_eq!(read_handoff(true, &events).unwrap(), "null");
    let mut later_result = events[user + 1].clone();
    later_result["message"]["content"][0]["tool_use_id"] = json!("toolu_2");
    later_result["message"]["content"][0]["is_error"] = json!(false);
    events.insert(user + 2, later_result);
    assert_eq!(read_handoff(true, &events).unwrap(), last_input);
    events[user + 2]["message"]["content"][0]["is_error"] = json!(true);
    assert_eq!(read_handoff(true, &events).unwrap(), "null");
}

#[test]
fn tool_blocks_require_both_structured_mode_and_the_exact_delivery_tool() {
    let events = handoff_events();
    for path in ["/event/content_block", "/message/content/0"] {
        let original = events
            .iter()
            .find(|e| e.pointer(path).is_some_and(|b| b["type"] == "tool_use"))
            .unwrap();
        for (structured, kind, name) in [
            (false, "tool_use", "StructuredOutput"),
            (true, "tool_use", "Bash"),
            (true, "server_tool_use", "StructuredOutput"),
        ] {
            let mut event = original.clone();
            let block = event.pointer_mut(path).unwrap();
            block["type"] = json!(kind);
            block["name"] = json!(name);
            assert_eq!(
                read_handoff(structured, &[event]).unwrap_err(),
                REFUSED_BLOCK
            );
        }
    }
}

#[test]
fn tool_input_deltas_belong_to_an_open_structured_block() {
    let mut events = handoff_events();
    let delta = events
        .iter()
        .position(|e| e["event"]["type"] == "content_block_delta")
        .unwrap();
    events[delta]["event"]["index"] = json!(1);
    assert_eq!(read_handoff(true, &events).unwrap_err(), REFUSED_BLOCK);
    events[delta]["event"]["index"] = json!(0);
    let stop = events
        .iter()
        .position(|e| e["event"]["type"] == "content_block_stop")
        .unwrap();
    events.insert(stop + 1, events[delta].clone());
    assert_eq!(read_handoff(true, &events).unwrap_err(), REFUSED_BLOCK);
}

#[test]
fn user_content_can_only_acknowledge_known_structured_calls() {
    for extra in [
        json!({"type":"tool_result", "tool_use_id":"unknown"}),
        json!({"type":"text", "text":"other input"}),
    ] {
        let mut events = handoff_events();
        let user = events.iter_mut().find(|e| e["type"] == "user").unwrap();
        user["message"]["content"]
            .as_array_mut()
            .unwrap()
            .push(extra);
        assert_eq!(read_handoff(true, &events).unwrap_err(), REFUSED_BLOCK);
    }
}

#[cfg(windows)]
#[test]
fn offline_start_preserves_windows_arguments_and_streams() {
    use std::{fs, path::PathBuf, process::Command};

    let dir = tempfile::tempdir().unwrap();
    let shell = PathBuf::from(std::env::var_os("SystemRoot").unwrap())
        .join("System32/WindowsPowerShell/v1.0/powershell.exe");
    let shell_args = [
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-File",
    ];
    let schema = include_str!("../../../../../assets/schemas/team-handoff-v1.json");
    let mut args = shell_args.map(str::to_owned).to_vec();
    args.push("echo-args.ps1".into());
    args.extend(
        arguments::material_arguments(
            MODEL,
            None,
            Some(schema),
            Path::new("settings.json"),
            Path::new("mcp.json"),
        )
        .unwrap(),
    );
    args.extend(
        [
            r"C:\plain\",
            r"C:\with space\\",
            r#"before\\"after"#,
            "",
            "tab\there",
            "普通参数",
        ]
        .map(str::to_owned),
    );

    // Port zero cannot host a Guard listener. The child only echoes local data.
    let launch = json!({"port":0,"proxy":"http://127.0.0.1:0","binary":shell,"args":args});
    fs::write(dir.path().join("launch.json"), launch.to_string()).unwrap();
    fs::write(
        dir.path().join("offline-start.ps1"),
        include_str!("offline-start.ps1"),
    )
    .unwrap();
    fs::write(
        dir.path().join("echo-args.ps1"),
        r#"
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
[Console]::WriteLine((ConvertTo-Json -Compress -InputObject ([Environment]::GetCommandLineArgs())))
[Console]::Error.WriteLine('stderr fixture')
[Console]::WriteLine()
[Console]::Write([Console]::In.ReadToEnd())
exit 23
"#,
    )
    .unwrap();

    let output = Command::new(&shell)
        .current_dir(dir.path())
        .args(shell_args)
        .arg("offline-start.ps1")
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(23), "{stderr}");
    assert!(stderr.is_empty(), "{stderr}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    let mut lines = stdout.lines();
    assert_eq!(lines.next(), Some(r#"{"archmap_offline":true}"#));
    let argv: Vec<String> = serde_json::from_str(lines.next().unwrap()).unwrap();
    assert_eq!(argv[1..], args);
    assert_eq!(lines.next(), Some(""));
    assert_eq!(
        lines.next(),
        Some(r#"{"type":"user","message":{"role":"user","content":"Offline startup fixture."}}"#)
    );
    assert_eq!(lines.next(), None);
}

#[test]
fn material_turn_limit_depends_on_the_requested_format() {
    let settings = Path::new("settings.json");
    let mcp = Path::new("mcp.json");
    for (schema, limit) in [(None, "1"), (Some("{}"), "2")] {
        let args = arguments::material_arguments(MODEL, None, schema, settings, mcp).unwrap();
        assert!(args.windows(2).any(|pair| pair == ["--max-turns", limit]));
    }
}

#[test]
fn structured_reply_requires_real_model_bound_to_a_tool_free_session() {
    let temp = tempfile::tempdir().unwrap();
    let cwd = dunce::canonicalize(temp.path()).unwrap();
    let model = "claude-haiku-4-5-20251001";
    let init = json!({"type":"system","subtype":"init","cwd":cwd,"session_id":"fixture",
        "model":model,"tools":[],"mcp_servers":[],"skills":[],"plugins":[],"permissionMode":"dontAsk"});
    let mut reply = LiveReply::default();
    let mut wrong = init.clone();
    wrong["tools"] = json!(["Read"]);
    assert!(reply
        .line(&wrong.to_string(), &cwd, model, &mut |_| {})
        .is_err());
    wrong = init.clone();
    wrong["mcp_servers"] = json!([{"name":"project"}]);
    assert!(reply
        .line(&wrong.to_string(), &cwd, model, &mut |_| {})
        .is_err());
    reply
        .line(&init.to_string(), &cwd, model, &mut |_| {})
        .unwrap();
    let mut message = json!({"type":"assistant","session_id":"fixture","message":{"model":"different","content":[{"type":"text","text":"42"}]}});
    assert!(reply
        .line(&message.to_string(), &cwd, model, &mut |_| {})
        .is_err());
    message["message"]["model"] = model.into();
    message["message"]["content"][0]["type"] = "tool_use".into();
    assert!(reply
        .line(&message.to_string(), &cwd, model, &mut |_| {})
        .is_err());
    message["message"]["content"][0]["type"] = "text".into();
    reply
        .line(&message.to_string(), &cwd, model, &mut |_| {})
        .unwrap();
    let mut end = json!({"type":"result","subtype":"success","session_id":"different","is_error":false,"result":"42","modelUsage":{model:{}}});
    assert!(reply
        .line(&end.to_string(), &cwd, model, &mut |_| {})
        .is_err());
    end["session_id"] = "fixture".into();
    end["modelUsage"] = json!({(model):{}});
    reply
        .line(&end.to_string(), &cwd, model, &mut |_| {})
        .unwrap();
    assert_eq!(reply.result.as_deref(), Some("42"));
}

const MODEL: &str = "claude-opus-5-5";

/// A reply whose session was started and verified.
fn started(cwd: &Path) -> LiveReply {
    let mut reply = LiveReply::default();
    let init = json!({"type":"system","subtype":"init","cwd":cwd,"session_id":"fixture","model":MODEL,
        "tools":[],"mcp_servers":[],"skills":[],"plugins":[],"permissionMode":"dontAsk"});
    reply
        .line(&init.to_string(), cwd, MODEL, &mut |_| {})
        .unwrap();
    reply
}

fn said(model: &str, text: &str) -> Value {
    json!({"type":"assistant","session_id":"fixture","message":{"model":model,"content":[{"type":"text","text":text}]}})
}

#[test]
fn material_usage_survives_a_failure_and_rejects_a_foreign_receipt() {
    let temp = tempfile::tempdir().unwrap();
    let cwd = dunce::canonicalize(temp.path()).unwrap();
    let mut reply = started(&cwd);
    let mut meter = super::super::RunMeter::default();
    let mut message = said(MODEL, "answer");
    message["message"]["id"] = "m".into();
    message["message"]["usage"] = json!({"input_tokens":12});
    for _ in 0..2 {
        reply
            .line(&message.to_string(), &cwd, MODEL, &mut |e| {
                meter.observe(&e)
            })
            .unwrap();
    }
    let mut failed = json!({"type":"result","subtype":"error","session_id":"foreign","is_error":true,"num_turns":2,"duration_ms":3200,"usage":{"input_tokens":17}});
    assert!(reply
        .line(&failed.to_string(), &cwd, MODEL, &mut |e| meter.observe(&e))
        .is_err());
    assert_eq!(meter.finish().counts.calls, Some(1));
    failed["session_id"] = "fixture".into();
    assert!(reply
        .line(&failed.to_string(), &cwd, MODEL, &mut |e| meter.observe(&e))
        .is_err());
    assert_eq!(
        json!(meter.finish()),
        json!({"actions":0,"seconds":3,"calls":2,"input_tokens":17})
    );
    assert!(reply.result.is_none());
}

#[test]
fn claude_codes_own_notice_says_why_and_is_never_a_reply() {
    let temp = tempfile::tempdir().unwrap();
    let cwd = dunce::canonicalize(temp.path()).unwrap();
    let limit = "You've hit your 5-hour limit · resets 12:10am (Asia/Tokyo)";
    let mut reply = started(&cwd);
    let mut shown = 0;
    let error = reply
        .line(
            &said("<synthetic>", limit).to_string(),
            &cwd,
            MODEL,
            &mut |_| shown += 1,
        )
        .unwrap_err();
    assert!(error.contains(limit), "{error}");
    assert!(!error.contains("不符"), "{error}");
    assert_eq!(shown, 0, "a notice is not shown as part of a reply");
    assert!(!reply.model_reported && reply.result.is_none());
    // Even a result that claims success cannot turn it into a reply.
    let end = json!({"type":"result","subtype":"success","session_id":"fixture","is_error":false,
        "result":limit,"modelUsage":{MODEL:{}}});
    assert!(reply
        .line(&end.to_string(), &cwd, MODEL, &mut |_| {})
        .is_err());
    assert!(reply.result.is_none());

    // Another session's notice is not believed.
    let mut other = said("<synthetic>", limit);
    other["session_id"] = "different".into();
    let error = started(&cwd)
        .line(&other.to_string(), &cwd, MODEL, &mut |_| {})
        .unwrap_err();
    assert!(!error.contains(limit), "{error}");
}

#[test]
fn a_notice_hides_credentials_stays_short_and_always_says_something() {
    let temp = tempfile::tempdir().unwrap();
    let cwd = dunce::canonicalize(temp.path()).unwrap();
    let error = |text: &str| {
        started(&cwd)
            .line(
                &said("<synthetic>", text).to_string(),
                &cwd,
                MODEL,
                &mut |_| {},
            )
            .unwrap_err()
    };
    let secret = format!("sk-ant-{}", "a1b2".repeat(8));
    let hidden = error(&format!("API Error: 401\nkey {secret}\nPlease run /login"));
    assert!(
        !hidden.contains(&secret) && hidden.contains("凭据已隐去"),
        "{hidden}"
    );
    assert!(
        hidden.contains("API Error: 401") && hidden.contains("Please run /login"),
        "{hidden}"
    );
    assert!(!hidden.contains('\n'), "{hidden}");
    let plain = error("\u{1b}[31mred\u{7}");
    assert!(!plain.chars().any(char::is_control), "{plain:?}");
    let long = error(&"word ".repeat(400));
    assert!(long.chars().count() < 400 && long.ends_with('…'), "{long}");
    for empty in ["", " \n "] {
        assert!(error(empty).contains("没有说明原因"));
    }
}

#[test]
fn a_different_model_is_still_refused_and_is_named() {
    let temp = tempfile::tempdir().unwrap();
    let cwd = dunce::canonicalize(temp.path()).unwrap();
    for other in [
        "claude-opus-5-5-20261115",
        "claude-sonnet-5-5",
        "synthetic",
        "",
    ] {
        let mut reply = started(&cwd);
        let error = reply
            .line(&said(other, "42").to_string(), &cwd, MODEL, &mut |_| {})
            .unwrap_err();
        assert!(error.contains("不符") && error.contains(MODEL), "{error}");
        assert!(
            error.contains(if other.is_empty() {
                "没有提供"
            } else {
                other
            }),
            "{error}"
        );
        assert!(!reply.model_reported);
    }
    let start = json!({"type":"stream_event","session_id":"fixture",
        "event":{"type":"message_start","message":{"model":"claude-sonnet-5-5"}}});
    let error = started(&cwd)
        .line(&start.to_string(), &cwd, MODEL, &mut |_| {})
        .unwrap_err();
    assert!(
        error.contains("另一型号") && error.contains("claude-sonnet-5-5"),
        "{error}"
    );
}

#[test]
fn an_unfinished_result_says_why_and_every_old_refusal_remains() {
    let temp = tempfile::tempdir().unwrap();
    let cwd = dunce::canonicalize(temp.path()).unwrap();
    let good = json!({"type":"result","subtype":"success","session_id":"fixture","is_error":false,
        "result":"42","modelUsage":{MODEL:{}}});
    let end = |answered: bool, change: &dyn Fn(&mut Value)| {
        let mut reply = started(&cwd);
        if answered {
            reply
                .line(&said(MODEL, "42").to_string(), &cwd, MODEL, &mut |_| {})
                .unwrap();
        }
        let mut result = good.clone();
        change(&mut result);
        let outcome = reply.line(&result.to_string(), &cwd, MODEL, &mut |_| {});
        assert_eq!(outcome.is_ok(), reply.result.is_some());
        outcome
    };
    assert!(end(true, &|_| {}).is_ok());
    let error = end(true, &|r| {
        r["is_error"] = true.into();
        r["result"] = "API Error: Connection error.".into();
    })
    .unwrap_err();
    assert!(error.contains("API Error: Connection error."), "{error}");
    let error = end(true, &|r| {
        r["subtype"] = "error_max_turns".into();
        r["result"] = Value::Null;
    })
    .unwrap_err();
    assert!(error.contains("error_max_turns"), "{error}");
    let error = end(true, &|r| r["modelUsage"]["claude-haiku-5-5"] = json!({})).unwrap_err();
    assert!(error.contains("claude-haiku-5-5"), "{error}");
    // A name with nothing to show is still another model.
    for blank in ["", " ", "\u{7}"] {
        let error = end(true, &|r| r["modelUsage"][blank] = json!({})).unwrap_err();
        assert!(error.contains("没有提供型号"), "{error}");
    }
    assert!(end(false, &|_| {}).is_err());
    assert!(end(true, &|r| r["is_error"] = Value::Null).is_err());
    assert!(end(true, &|r| r["result"] = " ".into()).is_err());
}

#[test]
fn only_exact_models_are_accepted_and_the_error_names_the_ones_available_now() {
    for exact in [
        "claude-sonnet-5-5",
        "claude-haiku-4-5-20251001",
        "claude-opus-5.5",
    ] {
        assert!(claude_model_is_exact(exact), "{exact}");
    }
    for alias in [
        "",
        "default",
        "haiku",
        "opus[1m]",
        "claude-sonnet-4-6[1m]",
        "claude sonnet",
    ] {
        assert!(!claude_model_is_exact(alias), "{alias}");
        assert!(selection(alias, None, &AtomicBool::new(false))
            .unwrap_err()
            .contains("别名"));
    }
    let listed = [
        "default",
        "opus[1m]",
        "claude-sonnet-5-5",
        "claude-sonnet-4-6[1m]",
    ]
    .map(|id| ModelInfo {
        id: id.into(),
        label: id.into(),
        efforts: vec![],
    });
    let message = not_listed("claude-opus-5-5", &listed);
    assert!(
        message.contains("claude-opus-5-5") && message.ends_with("可以改用：claude-sonnet-5-5")
    );
    assert!(not_listed("claude-opus-5-5", &listed[..2]).contains("没有其他精确型号"));
}

#[test]
#[ignore = "Installed Claude Code and Codex sandbox (on Windows also Guard) required. No provider-side model request is made."]
fn guarded_installed_claude_reports_only_structured_output_while_disconnected() {
    let cancel = AtomicBool::new(false);
    let model = "claude-sonnet-5-5";
    let schema = include_str!("../../../../../assets/schemas/team-handoff-v1.json");
    let session = Session::open_with_schema(model, None, &cancel, Some(schema)).unwrap();
    let (init, result) = session.attest(model, &cancel).unwrap();
    assert_eq!(init["tools"], json!(["StructuredOutput"]));
    assert_eq!(result["is_error"], true);
    assert_eq!(result["total_cost_usd"].as_f64(), Some(0.0));
}

#[test]
#[ignore = "Installed Claude Code and Codex sandbox (on Windows also Guard) required. No provider-side model request is made."]
fn guarded_installed_claude_reports_zero_tools_while_disconnected() {
    let cancel = AtomicBool::new(false);
    // The official list changes over time. The program's default is checked while it is listed, otherwise any
    // exact ID, which goes through the same checks.
    let listed = models(Provider::Claude, &cancel).unwrap();
    let mut exact = listed
        .iter()
        .map(|m| m.id.as_str())
        .filter(|id| claude_model_is_exact(id));
    let model = exact
        .clone()
        .find(|id| *id == "claude-opus-5-5")
        .or_else(|| exact.next())
        .expect("the official list has no exact model");
    let actual = claude_material_preflight(model, None, &cancel).unwrap();
    assert_eq!(actual, model);
    if let Some(path) = std::env::var_os("ARCHMAP_CLAUDE_MATERIAL_EVIDENCE") {
        let cli = super::super::guarded_command(Provider::Claude, &cancel).unwrap();
        let hash = crate::git::digest_file(Path::new(cli.get_program())).unwrap();
        let result = json!({"provider":"Claude Code","model":actual,"version":super::super::probe(Provider::Claude,&cancel).unwrap().version,
            "client_sha256":hash,"guard_verified":cfg!(windows),"model_generation_requests":0,"provider_response_tested":false,
            "sandbox":"Codex :minimal, only disposable workspace writable, no network, empty credential directory",
            "listener_unreachable_inside":true,"observed_init":{"permissionMode":"dontAsk","tools":[],"mcp_servers":[],"skills":[]},
            "offline_result":{"is_error":true,"total_cost_usd":0},"checks":["official directory exact ID","offline init before any real turn","empty checkout","guarded runtime"]});
        std::fs::write(path, serde_json::to_vec_pretty(&result).unwrap()).unwrap();
    }
}

#[test]
fn progress_reports_pass_and_any_other_event_is_refused_by_name() {
    let temp = tempfile::tempdir().unwrap();
    let cwd = dunce::canonicalize(temp.path()).unwrap();
    let mut reply = started(&cwd);
    for subtype in ["thinking_tokens", "session_state_changed", "turn_duration"] {
        let event = json!({"type":"system","subtype":subtype,"session_id":"fixture"});
        reply
            .line(&event.to_string(), &cwd, MODEL, &mut |_| {})
            .unwrap();
    }
    for (event, named) in [
        (
            json!({"type":"system","subtype":"local_command","session_id":"fixture"}),
            "system/local_command",
        ),
        (
            json!({"type":"system","subtype":"permission_denied","session_id":"fixture"}),
            "system/permission_denied",
        ),
        (json!({"type":"user","session_id":"fixture"}), "user"),
        (
            json!({"type":"tool_progress","session_id":"fixture"}),
            "tool_progress",
        ),
    ] {
        let refused = started(&cwd)
            .line(&event.to_string(), &cwd, MODEL, &mut |_| {})
            .unwrap_err();
        assert!(
            refused.starts_with("Claude 想用工具") && refused.contains("再试一次"),
            "{refused}"
        );
        assert!(
            refused.ends_with(&format!("（收到的是 {named}）")),
            "{refused}"
        );
    }
    reply
        .line(&said(MODEL, "42").to_string(), &cwd, MODEL, &mut |_| {})
        .unwrap();
}
