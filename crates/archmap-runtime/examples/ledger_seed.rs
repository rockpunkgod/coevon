//! Offline window-test ledger fixture.
//! Build: `cargo build -p archmap-runtime --example ledger_seed`.
//! Run: `ledger_seed <empty directory>` (the directory may already exist).
//! Stdout is exactly one JSON line with absolute project, map and tasks paths
//! and six fixtures (case and id). Errors go to stderr with a nonzero exit.
//! Used by v33_revert.py and c19-scripts/{behave,more,halo,halo_cycles}.py.
//! The repositories and their commits are disposable; no model is contacted.

#[path = "ledger_seed/seed.rs"]
mod seed;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let root = args.next().ok_or("Usage: ledger_seed <directory>")?;
    if args.next().is_some() {
        return Err("Usage: ledger_seed <directory>".into());
    }
    println!("{}", seed::generate(std::path::Path::new(&root))?);
    Ok(())
}
