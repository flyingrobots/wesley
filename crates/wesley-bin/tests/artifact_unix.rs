//! Exercise an interrupted artifact write through the native emitter.
#![cfg(unix)]

use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

#[test]
fn failed_emit_preserves_the_previous_artifact() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../test/fixtures/consumer-models/collections.graphql");
    fs::copy(source, dir.path().join("schema.graphql"))?;
    let outputs = dir.path().join("out");
    fs::create_dir(&outputs)?;
    let path = outputs.join("models.rs");
    fs::write(&path, b"previous complete artifact")?;

    // Limit only the child. Ignoring SIGXFSZ lets write_all report EFBIG.
    let result = Command::new("/bin/sh")
        .args(["-c", r#"trap '' XFSZ && ulimit -f 5 && exec "$@""#, "sh"])
        .arg(env!("CARGO_BIN_EXE_wesley"))
        .args([
            "--human",
            "emit",
            "rust",
            "--schema",
            "schema.graphql",
            "--out",
            "out/models.rs",
        ])
        .current_dir(dir.path())
        .env("LC_ALL", "C")
        .output()?;
    let diagnostic = String::from_utf8_lossy(&result.stderr);
    assert!(!result.status.success());
    assert!(
        diagnostic.contains("Rust output") && diagnostic.contains("File too large"),
        "{diagnostic}"
    );
    let bytes = fs::read(path)?;
    assert!(
        bytes == b"previous complete artifact",
        "failed emit left {} bytes",
        bytes.len()
    );
    assert_eq!(fs::read_dir(outputs)?.count(), 1);
    Ok(())
}
