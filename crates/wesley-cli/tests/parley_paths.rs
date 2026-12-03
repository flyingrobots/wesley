//! OS paths must be representable on the wire before a receipt is created.
#![cfg(unix)]

use std::{ffi::OsStr, fs, os::unix::ffi::OsStrExt, process::Command};

fn verify_startup(command: &mut Command, reason: &str) {
    let output = command.output().expect("invoke Wesley");
    assert_eq!(output.status.code(), Some(3));
    assert!(output.stdout.is_empty());
    let record: serde_json::Value = serde_json::from_slice(&output.stderr).expect("one diagnostic");
    assert_eq!(record["event"], "startup.failed");
    assert_eq!(record["seq"], 0);
    assert_eq!(record["problem"], reason);
    let human = command.arg("--human").output().expect("invoke Wesley");
    assert_eq!(human.status.code(), Some(3));
    assert!(human.stdout.is_empty());
    assert_eq!(human.stderr, format!("{reason}\n").as_bytes());
}

#[test]
fn invalid_fallback_receipt_path_reports_startup_failure() {
    let work = tempfile::tempdir().expect("scratch directory");
    fs::write(work.path().join(".parley-vous"), "file").unwrap();
    let state = work.path().join(OsStr::from_bytes(b"invalid\xff"));
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_wesley"));
    cmd.arg("version")
        .current_dir(work.path())
        .env("XDG_STATE_HOME", &state);
    verify_startup(&mut cmd, "cannot create receipt: receipt path is not UTF-8");
    assert!(!state.exists());
}

// Linux accepts these directory names. APFS rejects them at mkdir.
#[cfg(target_os = "linux")]
#[test]
fn invalid_working_directory_fails_before_receipt_reservation() {
    let work = tempfile::tempdir().expect("scratch directory");
    let cwd = work.path().join(OsStr::from_bytes(b"invalid\xff"));
    fs::create_dir(&cwd).unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_wesley"));
    cmd.arg("version").current_dir(&cwd);
    verify_startup(&mut cmd, "working directory is not UTF-8");
    assert!(!cwd.join(".parley-vous").exists());
}
