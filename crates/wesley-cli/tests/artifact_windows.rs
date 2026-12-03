//! Exercise NTFS replacement through the real emitter on a Windows volume.
#![cfg(windows)]

#[path = "support/receipt_paths.rs"]
mod receipt_paths;

use std::fs::{self, File, OpenOptions};
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn emit(fixture: &tempfile::TempDir, out: &Path) -> io::Result<Output> {
    let schema = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../test/fixtures/consumer-models/collections.graphql");
    let mut command = Command::new(env!("CARGO_BIN_EXE_wesley"));
    receipt_paths::use_fixture(&mut command, fixture.path());
    command
        .args(["emit", "rust", "--schema"])
        .arg(schema)
        .arg("--out")
        .arg(out)
        .output()
}

fn assert_receipt_under(output: &Output, expected: &Path) -> io::Result<()> {
    let bootstrap: serde_json::Value = serde_json::from_slice(
        output
            .stdout
            .split(|byte| *byte == b'\n')
            .next()
            .expect("bootstrap record"),
    )?;
    let receipt = Path::new(
        bootstrap["paths"]["receipt"]
            .as_str()
            .expect("receipt path"),
    );
    assert!(
        receipt
            .canonicalize()?
            .starts_with(expected.canonicalize()?),
        "emitter wrote a receipt outside the test fixture: {receipt:?}"
    );
    Ok(())
}

#[test]
fn failed_install_retains_original_path_and_every_stream() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("models.rs");
    let stream = dir.path().join("models.rs:Zone.Identifier");
    let first = emit(&dir, &path)?;
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert_receipt_under(&first, &dir.path().join(".parley-vous/receipts"))?;
    let generated = fs::read(&path)?;
    assert!(!generated.is_empty());
    fs::write(&path, b"old generation")?;
    fs::write(&stream, b"[ZoneTransfer]\r\nZoneId=3\r\n")?;
    // Permit reads and writes, but deny renames while the handle is held.
    let guard: File = OpenOptions::new()
        .read(true)
        .share_mode(1 | 2)
        .open(&path)?;
    assert!(!emit(&dir, &path)?.status.success());
    assert_eq!(fs::read(&path)?, b"old generation");
    assert_eq!(fs::read(&stream)?, b"[ZoneTransfer]\r\nZoneId=3\r\n");
    drop(guard);
    let next = emit(&dir, &path)?;
    assert!(
        next.status.success(),
        "{}",
        String::from_utf8_lossy(&next.stderr)
    );
    assert_eq!(fs::read(path)?, generated);
    assert_eq!(fs::read(stream)?, b"[ZoneTransfer]\r\nZoneId=3\r\n");
    Ok(())
}

#[test]
fn a_custom_windows_acl_survives_generation() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("secured.rs");
    fs::write(&path, b"previous")?;
    let acl = |args: &[&str]| Command::new("icacls").arg(&path).args(args).output();
    // S-1-5-7 is Anonymous Logon regardless of the installed display language.
    assert!(acl(&["/deny", "*S-1-5-7:(R)"])?.status.success());
    let before = acl(&[])?;
    assert!(before.status.success());
    let local = dir.path().join(".parley-vous");
    fs::write(&local, b"keep")?;
    let result = emit(&dir, &path)?;
    assert_receipt_under(&result, &dir.path().join("state/parley-vous"))?;
    assert_eq!(fs::read(local)?, b"keep");
    let after = acl(&[])?;
    assert!(after.status.success());
    assert_eq!(before.stdout, after.stdout);
    assert!(!result.status.success());
    assert_eq!(fs::read(path)?, b"previous");
    Ok(())
}
