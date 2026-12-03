//! Exercise NTFS replacement through the real emitter on a Windows volume.
#![cfg(windows)]

use std::fs::{self, File, OpenOptions};
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn emit(out: &Path) -> io::Result<Output> {
    let schema = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../test/fixtures/consumer-models/collections.graphql");
    Command::new(env!("CARGO_BIN_EXE_wesley"))
        .args(["emit", "rust", "--schema"])
        .arg(schema)
        .arg("--out")
        .arg(out)
        .output()
}

#[test]
fn failed_install_retains_original_path_and_every_stream() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("models.rs");
    let stream = dir.path().join("models.rs:Zone.Identifier");
    let first = emit(&path)?;
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let bootstrap: serde_json::Value = serde_json::from_slice(
        first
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
            .starts_with(dir.path().canonicalize()?),
        "emitter wrote a receipt outside the test fixture: {receipt:?}"
    );
    let generated = fs::read(&path)?;
    assert!(!generated.is_empty());
    fs::write(&path, b"old generation")?;
    fs::write(&stream, b"[ZoneTransfer]\r\nZoneId=3\r\n")?;
    // Permit reads and writes, but deny renames while the handle is held.
    let guard: File = OpenOptions::new()
        .read(true)
        .share_mode(1 | 2)
        .open(&path)?;
    assert!(!emit(&path)?.status.success());
    assert_eq!(fs::read(&path)?, b"old generation");
    assert_eq!(fs::read(&stream)?, b"[ZoneTransfer]\r\nZoneId=3\r\n");
    drop(guard);
    let next = emit(&path)?;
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
    let result = emit(&path)?;
    let after = acl(&[])?;
    assert!(after.status.success());
    assert_eq!(before.stdout, after.stdout);
    assert!(!result.status.success());
    assert_eq!(fs::read(path)?, b"previous");
    Ok(())
}
