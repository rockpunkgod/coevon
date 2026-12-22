use super::*;
use std::{path::PathBuf, sync::atomic::Ordering, thread, time::Instant};

const SCHEMA: &str = include_str!("../../../../../assets/schemas/team-handoff-v1.json");

fn fixture(provider: Provider) {
    let temp = tempfile::tempdir().unwrap();
    let root = dunce::canonicalize(temp.path()).unwrap();
    let script =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/team/client.py");
    for scenario in [
        "first", "resume", "bad", "mismatch", "timeout", "cancel", "tools",
    ] {
        if scenario == "tools" && provider != Provider::Claude {
            continue;
        }
        let cwd = root.join(scenario);
        std::fs::create_dir(&cwd).unwrap();
        let resume = matches!(scenario, "resume" | "mismatch").then_some("thread-1");
        let model = match provider {
            Provider::Codex => "fixture-model",
            Provider::Claude => "claude-sonnet-5-5",
            Provider::Gemini => "gemini-4-neon-high",
        };
        let t = Turn {
            provider,
            access: if provider == Provider::Codex && scenario == "first" {
                Access::WorkspaceWrite
            } else {
                Access::ReadOnly
            },
            model,
            effort: Some("high"),
            cwd: &cwd,
            resume,
            schema: SCHEMA,
            prompt: "host material",
            timeout: if scenario == "timeout" {
                Duration::from_millis(300)
            } else {
                Duration::from_secs(12)
            },
        };
        let mut cmd = if provider == Provider::Gemini {
            super::super::agy_command(Path::new("python"))
        } else {
            Command::new("python")
        };
        cmd.arg("-X")
            .arg("utf8")
            .arg(&script)
            .arg(format!("{provider:?}"))
            .arg(scenario)
            .arg(&cwd)
            .arg(t.access.sandbox_mode());
        let schema_file;
        match provider {
            Provider::Codex => {
                schema_file = codex_schema_file(t.schema).unwrap();
                codex_args(&mut cmd, &t, schema_file.path());
            }
            Provider::Claude => {
                cmd.args(
                    claude_materials::arguments::material_arguments(
                        model,
                        t.effort,
                        Some(SCHEMA),
                        &cwd.join("settings"),
                        &cwd.join("mcp"),
                    )
                    .unwrap(),
                );
                material_args(&mut cmd, &t).unwrap();
            }
            Provider::Gemini => {
                cmd = materials::material_command(cmd, &cwd, model);
                material_args(&mut cmd, &t).unwrap();
            }
        }
        let cancel = AtomicBool::new(false);
        let mut meter = super::super::RunMeter::default();
        let start = Instant::now();
        let result = thread::scope(|s| {
            if scenario == "cancel" {
                s.spawn(|| {
                    thread::sleep(Duration::from_millis(300));
                    cancel.store(true, Ordering::Release);
                });
            }
            exchange(cmd, &t, model, &cancel, |e| meter.observe(&e))
        });
        match scenario {
            "first" | "resume" => {
                let (id, text) = result.unwrap();
                assert_eq!(id, "thread-1");
                assert_eq!(
                    serde_json::from_str::<Value>(&text).unwrap()["status"],
                    "done"
                );
                assert_eq!(meter.finish().counts.input_tokens, Some(8));
                assert_eq!(meter.finish().counts.output_tokens, Some(3));
            }
            "mismatch" => assert_eq!(result.unwrap_err(), SESSION),
            "tools" => assert_eq!(result.unwrap_err(), ISOLATION),
            "timeout" | "cancel" => {
                assert!(result.is_err());
                assert!(start.elapsed() < Duration::from_secs(8));
            }
            _ => assert!(result.is_err()),
        }
    }
}

#[test]
fn client_schema_preserves_nested_dialect_declarations() {
    let nested = json!({"$schema":"nested", "type":"object"});
    let contract = json!({"$schema":"root", "properties":{"child":nested}});
    let actual: Value =
        serde_json::from_str(&client_schema(&contract.to_string()).unwrap()).unwrap();
    assert_eq!(actual, json!({"properties":{"child":nested}}));
}
#[test]
fn unavailable_accounts_are_rejected_before_dispatch() {
    let script =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/team/client.py");
    for provider in [Provider::Claude, Provider::Codex, Provider::Gemini] {
        for login in ["yes", "no"] {
            let mut cmd = Command::new("python");
            cmd.arg(&script)
                .args(["account", &format!("{provider:?}"), login]);
            let result = account(cmd, provider, "gemini-4-neon-high", &AtomicBool::new(false));
            if login == "yes" {
                result.unwrap();
            } else {
                assert_eq!(result.unwrap_err(), UNAVAILABLE);
            }
        }
    }
}
#[test]
fn codex_protocol() {
    fixture(Provider::Codex);
}
#[test]
fn claude_protocol() {
    fixture(Provider::Claude);
}
#[test]
fn antigravity_protocol() {
    fixture(Provider::Gemini);
}
