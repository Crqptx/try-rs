//! Shared helpers for the integration test crates.
//!
//! Test scratch lives under `~/work/testing` (override: `TRY_RS_TEST_DIR`)
//! so test artifacts never land in the real tries directory, and the
//! maintained `tempfile` crate removes read-only git fixtures reliably.

pub fn test_tempdir(prefix: &str) -> tempfile::TempDir {
    let root = std::env::var_os("TRY_RS_TEST_DIR")
        .filter(|v| !v.is_empty())
        .map(std::path::PathBuf::from)
        .or_else(|| dirs::home_dir().map(|h| h.join("work").join("testing")))
        .unwrap_or_else(std::env::temp_dir);
    std::fs::create_dir_all(&root).expect("create test root");
    tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(root)
        .expect("create test tempdir")
}
