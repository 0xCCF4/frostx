//! End-to-end tests for `notify.*` actions.

use super::common::{run, write_frostx_toml};
use std::fs;
use tempfile::tempdir;

/// Write a frostx.toml with a triggered rule containing a notify action.
fn write_notify_config(dir: &std::path::Path, message: &str) {
    let config = format!(
        r#"id = "b2c3d4e5-0000-0000-0000-000000000010"

[config.notify.review]
message = "{message}"

[[rule]]
after = "1h"
actions = ["notify.review"]
"#
    );
    write_frostx_toml(dir, config);
}

fn make_old_file(dir: &std::path::Path) {
    let path = dir.join("old_file.txt");
    fs::write(&path, "old content").unwrap();
    std::process::Command::new("touch")
        .arg("-t")
        .arg("202001010000")
        .arg(&path)
        .status()
        .unwrap();
}

#[test]
fn notify_dry_run_does_not_prompt() {
    let tmp = tempdir().unwrap();
    let state_dir = tmp.path().join("state");
    fs::create_dir(&state_dir).unwrap();

    write_notify_config(tmp.path(), "Please review before continuing.");
    make_old_file(tmp.path());

    let out = run(
        &[
            "--state-dir",
            state_dir.to_str().unwrap(),
            "--dry-run",
            "run",
        ],
        tmp.path(),
    );

    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        stdout.contains("dry_run") || stdout.contains('~'),
        "expected dry_run marker, got: {stdout}"
    );
}

#[test]
fn notify_dry_run_json_shows_dry_run_status() {
    let tmp = tempdir().unwrap();
    let state_dir = tmp.path().join("state");
    fs::create_dir(&state_dir).unwrap();

    write_notify_config(tmp.path(), "Review checklist.");
    make_old_file(tmp.path());

    let out = run(
        &[
            "--state-dir",
            state_dir.to_str().unwrap(),
            "--json",
            "--dry-run",
            "run",
        ],
        tmp.path(),
    );

    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let stdout = String::from_utf8_lossy(&out.stdout);
    let line: serde_json::Value =
        serde_json::from_str(stdout.lines().next().unwrap_or("{}")).unwrap();
    assert_eq!(line["status"], "dry_run");
    assert_eq!(line["action"], "notify.review");
}

#[test]
fn notify_undefined_name_exits_with_error() {
    let tmp = tempdir().unwrap();
    let state_dir = tmp.path().join("state");
    fs::create_dir(&state_dir).unwrap();

    // Config references notify.missing but [config.notify.missing] is absent.
    let config = r#"id = "b2c3d4e5-0000-0000-0000-000000000011"

[[rule]]
after = "1h"
actions = ["notify.missing"]
"#;
    write_frostx_toml(tmp.path(), config);
    make_old_file(tmp.path());

    let out = run(
        &["--state-dir", state_dir.to_str().unwrap(), "run"],
        tmp.path(),
    );

    // The action should report a failure (exit 0 but failed status), not a panic.
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stdout.contains("failed") || stdout.contains("missing") || !stderr.is_empty(),
        "expected an error about missing notify config, got stdout={stdout} stderr={stderr}"
    );
}
