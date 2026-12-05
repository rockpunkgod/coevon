use super::*;
use std::sync::atomic::Ordering;

// The existing local PowerShell fixture reads stdin and emits provider NDJSON on stdout.
fn replay(provider: Provider, lines: &[Value]) -> (RunUsage, Vec<RunUsage>) {
    let mut cmd = powershell();
    cmd.arg("[Console]::WriteLine([Console]::In.ReadToEnd())");
    let input = lines
        .iter()
        .map(Value::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    let mut reply = protocol::Reply::default();
    let mut meter = RunMeter::default();
    let mut reports = Vec::new();
    let status = process::agent_stream(
        cmd,
        input.into_bytes(),
        &AtomicBool::new(false),
        Duration::from_secs(15),
        false,
        &mut |event| {
            meter.observe(&event);
            if matches!(event, AgentEvent::Usage { .. }) {
                reports.push(meter.finish());
            }
        },
        |line, sink| reply.line(provider, line, sink),
    )
    .unwrap();
    assert!(status.success());
    assert_eq!(reply.finish().unwrap(), "ok");
    (meter.finish(), reports)
}

#[test]
fn claude_deduplicates_and_updates_assistant_ids_then_uses_result_totals() {
    let message = json!({"type":"assistant","message":{"id":"one","usage":{"input_tokens":5,"output_tokens":1}}});
    let mut updated = message.clone();
    updated["message"]["usage"] = json!({"output_tokens":4});
    let (usage, reports) = replay(
        Provider::Claude,
        &[
            message.clone(),
            message,
            updated,
            json!({"type":"assistant","message":{"model":"<synthetic>","usage":{"input_tokens":999}}}),
            json!({"type":"assistant","message":{"id":"two","usage":{"input_tokens":2,"cache_read_input_tokens":0}}}),
            json!({"type":"result","result":"ok","num_turns":8,"duration_ms":192999,"usage":{"input_tokens":120000,"output_tokens":3400}}),
        ],
    );
    assert_eq!(reports.len(), 4);
    assert_eq!(
        json!(reports[2].counts),
        json!({"calls":2,"input_tokens":7,"output_tokens":4,"cached_tokens":0})
    );
    assert_eq!(
        json!(usage),
        json!({"actions":0,"seconds":192,"calls":8,"input_tokens":120000,"output_tokens":3400,"cached_tokens":0})
    );
}

#[test]
fn claude_input_counts_what_was_written_to_and_read_from_the_cache() {
    // From a real reply: two new tokens, the rest of the prompt written to the cache on the first call.
    let first = json!({"type":"assistant","message":{"id":"one","usage":{"input_tokens":2,"cache_creation_input_tokens":5120,"cache_read_input_tokens":0,"output_tokens":18}}});
    let (usage, _) = replay(
        Provider::Claude,
        &[
            first,
            json!({"type":"result","result":"ok","num_turns":1,"usage":{"input_tokens":3,"cache_creation_input_tokens":40,"cache_read_input_tokens":5120,"output_tokens":9}}),
        ],
    );
    assert_eq!(
        json!(usage.counts),
        json!({"calls":1,"input_tokens":5163,"output_tokens":9,"cached_tokens":5120})
    );
}

#[test]
fn codex_and_gemini_emit_only_reported_counters() {
    let codex = json!({"type":"item.completed","item":{"type":"agent_message","text":"ok"}});
    let (_, reports) = replay(
        Provider::Codex,
        &[
            codex.clone(),
            json!({"type":"turn.completed","usage":{"input_tokens":31,"cached_input_tokens":0,"output_tokens":7}}),
        ],
    );
    assert_eq!(reports.len(), 1);
    assert_eq!(
        json!(reports[0].counts),
        json!({"input_tokens":31,"output_tokens":7,"cached_tokens":0})
    );
    let gemini = json!({"event":"result","result":{"status":"SUCCESS","response":"ok"}});
    let mut used = gemini.clone();
    used["result"]["usage"] = json!({"input_tokens":100,"output_tokens":8,"cache_read_tokens":63});
    used["result"]["num_turns"] = 3.into();
    let (_, reports) = replay(Provider::Gemini, &[used]);
    assert_eq!(
        json!(reports[0].counts),
        json!({"calls":3,"input_tokens":100,"output_tokens":8,"cached_tokens":63})
    );
    for (provider, lines) in [
        (
            Provider::Codex,
            vec![codex, json!({"type":"turn.completed"})],
        ),
        (Provider::Gemini, vec![gemini]),
        (
            Provider::Claude,
            vec![json!({"type":"result","result":"ok"})],
        ),
    ] {
        let (usage, reports) = replay(provider, &lines);
        assert!(reports.is_empty());
        assert_eq!(json!(usage.counts), json!({}));
    }
}

#[test]
fn a_silent_agent_reports_elapsed_time_and_stops_through_the_process_group() {
    let mut cmd = powershell();
    cmd.arg("Start-Sleep -Seconds 25");
    let cancel = AtomicBool::new(false);
    let mut meter = RunMeter::default();
    let err = process::agent_stream(
        cmd,
        vec![],
        &cancel,
        Duration::from_secs(15),
        false,
        &mut |e| {
            meter.observe(&e);
            if meter.elapsed >= Duration::from_millis(150) {
                cancel.store(true, Ordering::Release);
            }
        },
        |_, _| panic!("silent process"),
    )
    .unwrap_err();
    assert!(err.contains("cancelled"));
    assert!(meter.elapsed >= Duration::from_millis(150) && meter.elapsed < Duration::from_secs(15));
    assert_eq!(meter.actions, 0);
}
