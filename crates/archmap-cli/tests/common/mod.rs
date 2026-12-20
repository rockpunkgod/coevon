//! What the integration tests share.
use std::path::PathBuf;

/// The code reader the tests can read code with, when this machine has one; without it a test that needs it says so
/// and stops. With `COEVON_REQUIRE_CBM=1` (CI on macOS and Linux installs the reader and sets it) a missing reader is a
/// failure instead, so a broken lookup can't pass by skipping every test that reads code.
pub fn reader() -> Option<PathBuf> {
    let reader = archmap_infra::facts::Index::installed();
    if reader.is_file() {
        return Some(reader);
    }
    if std::env::var_os("COEVON_REQUIRE_CBM").is_some_and(|v| v == "1") {
        panic!(
            "COEVON_REQUIRE_CBM=1, but there is no code reader at {}: set COEVON_CBM to the pinned reader",
            reader.display()
        );
    }
    eprintln!("skipped: the code index is not installed");
    None
}
