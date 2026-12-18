//! Test helpers shared by the `snipesound-cli` integration test binaries.

use std::ffi::OsString;

/// Nextest archives relocate binaries; plain Cargo keeps the compile-time path valid.
pub fn snipesound_cli_binary() -> OsString {
    std::env::var_os("NEXTEST_BIN_EXE_snipesound_cli")
        .or_else(|| std::env::var_os("NEXTEST_BIN_EXE_snipesound-cli"))
        .unwrap_or_else(|| env!("CARGO_BIN_EXE_snipesound-cli").into())
}
