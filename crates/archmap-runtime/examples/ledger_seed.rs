//! Offline window-test ledger fixture.
//! Build: `cargo build -p archmap-runtime --example ledger_seed`.
//! Run: `ledger_seed <empty directory> [--lifecycle]`.
//! Stdout is one JSON line with absolute project, map and tasks paths and
//! six fixtures (case and id). The opt-in flag also seeds an orphaned task
//! and an independently returned task. Errors go to stderr.
//! Used by v33_revert.py and c19-scripts/{behave,more,halo,halo_cycles}.py.
//! The repositories and their commits are disposable; no model is contacted.

#[path = "ledger_seed/seed.rs"]
mod seed;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let usage = "Usage: ledger_seed <empty directory> [--lifecycle]";
    let root = args.next().ok_or(usage)?;
    if root == "--lifecycle" {
        return Err(usage.into());
    }
    let lifecycle = match args.next() {
        None => false,
        Some(flag) if flag == "--lifecycle" => true,
        Some(_) => return Err(usage.into()),
    };
    if args.next().is_some() {
        return Err(usage.into());
    }
    println!(
        "{}",
        seed::generate(std::path::Path::new(&root), lifecycle)?
    );
    Ok(())
}
