//! Exercise the real benchmark command and lowerer from an owned working directory.
use std::{fs, path::Path, process::Command};

#[test]
fn benchmark_preserves_sibling_and_writes_the_requested_report() {
    // Cargo finds the actual workspace above the scratch directory; all fixtures,
    // receipts, and the saved report belong to this test.
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let directory = tempfile::tempdir_in(workspace).unwrap();
    let root = directory.path();
    let sibling = root.join("wesley-bench-ir-existing");
    fs::create_dir(&sibling).unwrap();
    let marker = sibling.join("keep");
    fs::write(&marker, b"foreign").unwrap();
    let report = root.join("reports/benchmark.json");
    let result = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(root)
        .env("TMPDIR", root)
        .env("TMP", root)
        .env("TEMP", root)
        .env("XDG_STATE_HOME", root.join("state"))
        .env("CARGO_NET_OFFLINE", "true")
        .args([
            "bench-ir",
            "--iterations=3",
            "--warmups=0",
            "--json",
            "--output",
        ])
        .arg(&report)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(fs::read(marker).unwrap(), b"foreign");
    let mut saved = fs::read(report).expect("the benchmark must write the requested report");
    let parsed: serde_json::Value = serde_json::from_slice(&saved).unwrap();
    let fixtures = parsed["fixtures"].as_array().unwrap();
    assert_eq!(fixtures.len(), 5);
    // Relational oracle: the reported median must be the middle recorded sample.
    for fixture in fixtures {
        let mut samples: Vec<f64> = serde_json::from_value(fixture["samplesMs"].clone())
            .expect("fixture must report numeric samples");
        samples.sort_by(f64::total_cmp);
        let median = fixture["medianMs"]
            .as_f64()
            .expect("fixture must report medianMs");
        let [_, middle, _] = samples.as_slice() else {
            panic!("{} must report three samples", fixture["name"]);
        };
        assert_eq!(median.to_bits(), middle.to_bits(), "{}", fixture["name"]);
    }
    saved.push(b'\n');
    assert_eq!(result.stdout, saved);
}
