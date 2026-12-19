//! Offline window-test ledger fixture.
//! Build: `cargo build -p archmap-runtime --example ledger_seed`.
//! Run: `ledger_seed <empty directory> [--lifecycle] [--stage-evidence]`.
//! Stdout is one JSON line with absolute project, map and tasks paths and
//! six fixtures (case and id). The opt-in flags add orphan/return cases and
//! two independently reviewed two-stage tasks with saved test reports.
//! Errors go to stderr.
//! Used by v33_revert.py and c19-scripts/{behave,more,halo,halo_cycles}.py.
//! The repositories and their commits are disposable; no model is contacted.

#[path = "ledger_seed/seed.rs"]
mod seed;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let usage = "Usage: ledger_seed <empty directory> [--lifecycle] [--stage-evidence]";
    let root = args.next().ok_or(usage)?;
    if root == "--lifecycle" || root == "--stage-evidence" {
        return Err(usage.into());
    }
    let mut lifecycle = false;
    let mut stage_evidence = false;
    for flag in args {
        if flag == "--lifecycle" && !lifecycle {
            lifecycle = true;
        } else if flag == "--stage-evidence" && !stage_evidence {
            stage_evidence = true;
        } else {
            return Err(usage.into());
        }
    }
    println!(
        "{}",
        seed::generate(std::path::Path::new(&root), lifecycle, stage_evidence)?
    );
    Ok(())
}
