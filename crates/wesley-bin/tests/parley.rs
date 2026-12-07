//! The native binary exposes the same protocol to a pipe and an interactive caller.
use serde_json::Value;
use std::process::Command;

#[test]
fn version_bootstraps_a_real_receipt_and_records_its_result() {
    let work = tempfile::tempdir().expect("create isolated working directory");
    let output = Command::new(env!("CARGO_BIN_EXE_wesley"))
        .arg("version")
        .current_dir(work.path())
        .output()
        .expect("execute Wesley");
    assert!(output.status.success());
    let lines: Vec<Value> = String::from_utf8(output.stdout)
        .expect("UTF-8 stdout")
        .lines()
        .map(|line| serde_json::from_str(line).expect("version emits JSON Lines"))
        .collect();
    let [bootstrap, result, end] = lines.as_slice() else {
        panic!("expected bootstrap, version result and end, got {lines:?}");
    };
    assert_eq!(bootstrap["event"], "run");
    assert_eq!(result["value"], env!("CARGO_PKG_VERSION"));
    assert_eq!(end["status"], 0);
    let receipt = std::fs::read_to_string(bootstrap["paths"]["receipt"].as_str().expect("path"))
        .expect("read the recorded receipt");
    let records: Vec<Value> = receipt
        .lines()
        .map(|line| serde_json::from_str(line).expect("receipt record"))
        .collect();
    assert_eq!(records[0]["event"], "receipt.head");
    assert!(records.contains(result));
    assert_eq!(records.last(), Some(end));
}
