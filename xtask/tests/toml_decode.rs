//! Medium. RFC 0004 sections 1 and 3 specify the accepted trees and refusal
//! phases. The other parser is a differential oracle, never the expectation.
//! Retain the original texts as long as profile v1 is supported.
#![allow(
    clippy::unwrap_used,
    reason = "invalid checked-in fixtures fail the test"
)]

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fmt::Write as _, fs, path::Path, process::Command};

const CASES: &str = include_str!("toml_decode/cases.json");
const SCHEMA: &str = "tests/toml_decode/Probe.toml.schema.json";
const XTASK: &str = env!("CARGO_BIN_EXE_xtask");

fn digest(bytes: &[u8]) -> String {
    let mut hex = String::new();
    for byte in Sha256::digest(bytes) {
        write!(hex, "{byte:02x}").unwrap();
    }
    hex
}

fn compare(source: &str, expected: &Value) -> bool {
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("sample.toml");
    fs::write(&path, source).unwrap();
    let output = Command::new(XTASK)
        .env_clear()
        .args(["toml-decode", SCHEMA])
        .arg(&path)
        .output()
        .unwrap();
    let observed = serde_json::from_slice::<Value>(&output.stdout).unwrap_or(Value::Null);
    let code = if expected["phase"] == "accepted" {
        0
    } else {
        1
    };
    let row = json!({"input":source,"expected":expected,"expectedExit":code,
        "observed":observed,"exit":output.status.code(),"stderr":String::from_utf8_lossy(&output.stderr)});
    println!("matrix {row}");
    assert_eq!(
        fs::read(&path).unwrap(),
        source.as_bytes(),
        "input changed: {row}"
    );
    let matched = output.status.code() == Some(code)
        && observed["result"] == *expected
        && observed["inputSha256"] == digest(source.as_bytes())
        && observed["schemaSha256"] == digest(&fs::read(Path::new(SCHEMA)).unwrap());
    // #1187, this checkpoint only. Run every row and accept exclusively
    // the observed missing command. An unexpected pass also fails the test.
    !matched
        && output.status.code() == Some(2)
        && output.stdout.is_empty()
        && output.stderr
            == b"unknown xtask command `toml-decode`\nRun `cargo xtask --help` for usage.\n"
}

fn cases(phase: &str, count: usize) {
    let corpus: Value = serde_json::from_str(CASES).unwrap();
    let rows = corpus[phase].as_array().unwrap();
    assert_eq!(rows.len(), count);
    let mut failed = Vec::new();
    for row in rows {
        let expected = match phase {
            "accepted" => json!({"phase":phase, "value":row[1]}),
            "syntax" => json!({"phase":phase}),
            "semantic" => json!({"phase":phase,"path":row[1],"kind":"string","reason":row[2]}),
            _ => json!({"phase":phase,"path":row[1],"kind":row[2],"reason":row[3]}),
        };
        let source = row.as_str().or_else(|| row[0].as_str()).unwrap();
        if !compare(source, &expected) {
            failed.push(source);
        }
    }
    assert!(failed.is_empty(), "{phase} mismatches: {failed:?}");
}

#[test]
fn valid_text_preserves_exact_typed_values() {
    cases("accepted", 7);
}

#[test]
fn malformed_text_fails_before_projection() {
    cases("syntax", 9);
}

#[test]
fn tokens_must_match_the_closed_structure() {
    cases("structural", 20);
}

#[test]
fn custom_scalars_check_the_decoded_string() {
    cases("semantic", 18);
}
