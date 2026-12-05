//! Explicit paid synthetic integration probe. The caller prepares the disposable task and fixture.
use archmap_runtime::run_host::{TaskHost, TestCommand};
use serde_json::{json, Value};
use std::{env, fs, path::PathBuf, sync::atomic::AtomicBool};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [folder, truth, output] = args.as_slice() else {
        return Err("Usage: live_team_probe TEMP_TASK_FOLDER EXPECTED.json NEW_REPORT.json".into());
    };
    let folder = PathBuf::from(folder);
    let output = PathBuf::from(output);
    if output.exists() {
        return Err("Choose a new report".into());
    }
    let h = TaskHost::open(&folder)?;
    let state = h.state()?;
    let assignment = &state.plan().assignments["build"];
    if state.plan().branch != "fixture/live-agents"
        || assignment.provider != "codex"
        || assignment.model != "gpt-6.2-astra"
        || assignment
            .files
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            != ["symbol-receipt.json"]
        || assignment
            .required_tests
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            != ["symbol-projection"]
    {
        return Err("Only the approved synthetic probe is supported".into());
    }
    let stop = AtomicBool::new(false);
    let first = fs::read(folder.join("work/billing.py"))?;
    let expected: Value = serde_json::from_slice(&fs::read(truth)?)?;
    let shell = PathBuf::from(env::var_os("SystemRoot").ok_or("SystemRoot missing")?)
        .join("System32/WindowsPowerShell/v1.0/powershell.exe");
    let script=format!("$ErrorActionPreference='Stop'\n$x=Get-Content -Raw -Encoding UTF8 -LiteralPath 'symbol-receipt.json' | ConvertFrom-Json\n$e=ConvertFrom-Json -InputObject '{}'\nforeach ($f in @('file','qualified_name','signature_hash','body_hash')) {{if($x.$f -cne $e.$f){{exit 2}}}}\nWrite-Output 'All four fields matched an independent native CBM lookup'",serde_json::to_string(&expected)?.replace('\'', "''"));
    h.configure_test(
        "build",
        "symbol-projection",
        TestCommand {
            program: shell,
            args: vec![
                "-NoProfile".into(),
                "-NonInteractive".into(),
                "-Command".into(),
                script,
            ],
            timeout_seconds: 90,
        },
    )?;
    println!("Starting frozen implementation");
    h.implement("build", &stop)?;
    println!("Verifying actual output");
    h.run_required_test("build", "symbol-projection", &stop)?;
    let rows = h.persisted_tests("build")?;
    let observation: Value =
        serde_json::from_slice(&fs::read(folder.join("work/symbol-receipt.json"))?)?;
    for field in ["file", "qualified_name", "signature_hash", "body_hash"] {
        if expected[field] != observation[field] {
            return Err(format!("Independent field mismatch: {field}").into());
        }
    }
    if first != fs::read(folder.join("work/billing.py"))? {
        return Err("Source changed".into());
    }
    println!("Starting independent Gemini material review");
    h.review("build", &rows, &stop)?;
    let receipt = h.accept()?;
    let state = h.state()?;
    let sanitized = json!({"task":state.plan().task,"attempt":state.attempt(),"snapshot":receipt.snapshot,
        "implementation_requested":assignment.model,"implementation_effort":assignment.effort,"review_requested":"gemini-4-neon-xhigh",
        "validated_symbol":observation,"required_tests":h.required_tests("build")?,"review":state.reviews()["build"],
        "actual_files":state.deliveries()["build"].files,"target_merged":false});
    fs::write(&output, serde_json::to_vec_pretty(&sanitized)?)?;
    println!("Signed receipt: {}", receipt.snapshot);
    Ok(())
}
