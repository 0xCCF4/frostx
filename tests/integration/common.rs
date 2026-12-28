//! Helpers shared by all integration test modules.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Path to the `frostx` binary built by Cargo for this test run.
fn frostx_bin() -> PathBuf {
    env!("CARGO_BIN_EXE_frostx").into()
}

/// Run `frostx` with `args` and `dir` as the working directory, capturing its output.
///
/// The child inherits the test process environment unchanged.
pub fn run(args: &[&str], dir: &Path) -> Output {
    Command::new(frostx_bin())
        .args(args)
        .current_dir(dir)
        .output()
        .expect("failed to run frostx")
}

/// Write `contents` to `dir/frostx.toml`.
pub fn write_frostx_toml(dir: &Path, contents: impl AsRef<[u8]>) {
    std::fs::write(dir.join("frostx.toml"), contents).unwrap();
}

/// Set the mtime of `path` to 48 hours ago.
pub fn touch_old(path: &Path) {
    Command::new("touch")
        .args(["-d", "48 hours ago", path.to_str().unwrap()])
        .output()
        .unwrap();
}

/// Create `dir/old_file.txt` with an mtime 48 hours in the past.
pub fn make_old_file(dir: &Path) {
    let path = dir.join("old_file.txt");
    std::fs::write(&path, "old content").unwrap();
    touch_old(&path);
}
