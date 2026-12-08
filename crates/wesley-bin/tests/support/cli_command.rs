//! Child process isolation for the CLI integration suite.

#[path = "receipt_paths.rs"]
mod receipt_paths;

use std::io::Write;
use std::ops::{Deref, DerefMut};
use std::process::{Command, Output, Stdio};

pub(super) struct WesleyCommand {
    command: Command,
    _scratch: tempfile::TempDir,
}

pub(super) fn wesley() -> WesleyCommand {
    let scratch = crate::temp_dir("wesley-bin");
    let mut command = Command::new(env!("CARGO_BIN_EXE_wesley"));
    command.arg("--human");
    receipt_paths::use_fixture(&mut command, scratch.path());
    crate::clear_git_repository_environment(&mut command);
    WesleyCommand {
        command,
        _scratch: scratch,
    }
}

pub(super) fn run_with_stdin(args: &[&str], stdin_bytes: &[u8]) -> Output {
    let mut child = wesley();
    child
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut spawned = child.spawn().expect("wesley should spawn");
    {
        let mut stdin = spawned.stdin.take().expect("stdin should be piped");
        stdin
            .write_all(stdin_bytes)
            .expect("stdin bytes should write");
    }
    spawned.wait_with_output().expect("wesley should wait")
}

impl Deref for WesleyCommand {
    type Target = Command;

    fn deref(&self) -> &Command {
        &self.command
    }
}

impl DerefMut for WesleyCommand {
    fn deref_mut(&mut self) -> &mut Command {
        &mut self.command
    }
}

#[test]
fn receipt_storage_lives_with_the_command() {
    let mut child = crate::wesley();
    let owned = child
        .get_current_dir()
        .expect("owned working directory")
        .to_owned();
    let local = child
        .arg("version")
        .output()
        .expect("execute in owned directory");
    assert!(local.status.success());
    assert_eq!(
        std::fs::read_dir(owned.join(".parley-vous/receipts"))
            .expect("local receipts")
            .count(),
        1
    );

    let explicit = crate::temp_dir("receipt-project");
    std::fs::write(explicit.path().join(".parley-vous"), "keep").expect("block local receipts");
    let state = child
        .get_envs()
        .find(|(key, _)| *key == "XDG_STATE_HOME")
        .and_then(|(_, value)| value.map(std::path::PathBuf::from))
        .expect("owned fallback state");
    assert!(state.starts_with(&owned));
    let output = child
        .current_dir(explicit.path())
        .output()
        .expect("execute");
    assert!(output.status.success());
    assert!(state.join("parley-vous").is_dir());
    assert_eq!(
        std::fs::read(explicit.path().join(".parley-vous")).unwrap(),
        b"keep"
    );
    drop(child);
    assert!(!owned.exists());
}
