//! Explicit one-shot final review of a frozen plain-text release dossier.
use archmap_infra::agents::{review_gemini_materials, AgentEvent};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{env, fs, io::Write, path::Path, sync::atomic::AtomicBool, time::Duration};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [packet, expected, output] = args.as_slice() else {
        return Err("Usage: release_review DOSSIER EXPECTED_SHA256 NEW_RECEIPT.json".into());
    };
    let bytes = fs::read(packet)?;
    let actual = format!("{:x}", Sha256::digest(&bytes));
    if expected.to_str() != Some(actual.as_str()) {
        return Err("Release dossier digest mismatch".into());
    }
    let dir = Path::new(output)
        .parent()
        .ok_or("Missing receipt directory")?;
    if Path::new(output).exists() {
        return Err("Choose a new receipt path".into());
    }
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    let text = std::str::from_utf8(&bytes)?;
    let mut reported = String::new();
    let answer = review_gemini_materials(
        "claude-opus-5-5-high",
        Some("high"),
        text,
        &AtomicBool::new(false),
        Duration::from_secs(1800),
        |e| {
            if let AgentEvent::Model(m) = e {
                reported = m;
            }
        },
    )?;
    if reported != "claude-opus-5-5-high" || answer.model != reported {
        return Err("Release reviewer identity mismatch".into());
    }
    let record = json!({"dossier_sha256":actual,"model":reported,"conversation_id":answer.session_id,
        "denied_tools":answer.denied_tools,"reply":answer.text});
    serde_json::to_writer_pretty(&mut file, &record)?;
    file.write_all(b"\n")?;
    file.as_file().sync_all()?;
    file.persist_noclobber(output)?;
    let parsed = serde_json::from_str::<Value>(&answer.text).ok();
    println!(
        "{}",
        json!({"receipt":Path::new(output).to_string_lossy(),"model":reported,"conversation_id":answer.session_id,"verdict":parsed,"raw_if_unstructured":parsed.is_none().then_some(answer.text)})
    );
    Ok(())
}
