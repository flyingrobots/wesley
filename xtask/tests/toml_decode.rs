//! Medium. RFC 0004 sections 1 and 3 specify the accepted trees and refusal
//! phases. The other parser is a differential oracle, never the expectation.
//! Retain the original texts as long as profile v1 is supported.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "invalid checked-in fixtures fail the test"
)]

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::OnceLock,
};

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

fn python() -> &'static Path {
    static INTERPRETER: OnceLock<PathBuf> = OnceLock::new();
    INTERPRETER.get_or_init(|| {
        let check =
            "import tomllib,sys; print(sys.executable); print(sys.version.split()[0],file=sys.stderr); sys.exit(not (3,11)<=sys.version_info<(3,15))";
        ["python3", "python3.13", "python3.14", "python3.12", "python3.11", "python"]
            .into_iter()
            .filter_map(|name| Command::new(name).args(["-IB", "-c", check]).output().ok())
            .filter(|out| out.status.success())
            .map(|out| { println!("tomllib Python {}", String::from_utf8_lossy(&out.stderr).trim_end()); PathBuf::from(String::from_utf8(out.stdout).unwrap().trim_end()) })
            .find(|path| path.is_absolute() && path.is_file())
            .expect("the differential suite requires Python 3.11–3.14 with tomllib")
    })
}

fn valid_report(observed: &Value, source: &str) -> bool {
    static FORMAT: OnceLock<jsonschema::Validator> = OnceLock::new();
    let validator = FORMAT.get_or_init(|| {
        let spec = include_str!("../../schemas/xtask-toml-decode-v1.schema.json");
        jsonschema::draft202012::new(&serde_json::from_str(spec).unwrap()).unwrap()
    });
    if !validator.is_valid(observed) {
        return false;
    }
    match serde_json::from_value::<Option<[usize; 2]>>(observed["span"].clone()).unwrap() {
        Some([start, end]) => source.get(start..end).is_some(),
        None => observed["result"]["phase"] != "syntax",
    }
}

fn compare(source: &str, expected: &Value, group: &str) -> bool {
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("sample.toml");
    fs::write(&path, source).unwrap();
    let mut rust = Command::new(XTASK);
    rust.env_clear().arg("toml-decode");
    let mut stdlib = Command::new(python());
    stdlib
        .env_clear()
        .args(["-IB", "tests/toml_decode/decode.py"]);
    let original_schema = fs::read(SCHEMA).unwrap();
    let mut matched = true;
    for (decoder, mut command) in [("rust", rust), ("tomllib", stdlib)] {
        let output = command.arg(SCHEMA).arg(&path).output().unwrap();
        let observed = serde_json::from_slice::<Value>(&output.stdout).unwrap_or(Value::Null);
        let syntax = json!({"phase":"syntax"});
        let expected = if group == "native" && decoder == "tomllib" {
            &syntax
        } else {
            expected
        };
        let parser = match (group, decoder) {
            ("syntax", _) | ("native" | "extensions", "tomllib") => "syntax",
            _ => "parsed",
        };
        let code = if expected["phase"] == "accepted" {
            0
        } else {
            1
        };
        // Map only the two declared native-time controls. The full raw
        // decisions and their parser phases must still match exactly below.
        let category = if group == "native" {
            json!("native-time-refused")
        } else {
            expected["phase"].clone()
        };
        let row = json!({
            "decoder": decoder, "group": group, "input": source,
            "expectedCategory": category, "expectedParser": parser,
            "expected": expected, "expectedExit": code,
            "observed": observed, "exit": output.status.code(),
            "stderr": String::from_utf8_lossy(&output.stderr)
        });
        println!("matrix {row}");
        assert_eq!(
            fs::read(&path).unwrap(),
            source.as_bytes(),
            "input changed: {row}"
        );
        matched &= output.status.code() == Some(code)
            && output.stderr.is_empty()
            && valid_report(&observed, source)
            && observed["decoder"] == decoder
            && observed["parserPhase"] == parser
            && observed["result"] == *expected
            && observed["inputSha256"] == digest(source.as_bytes())
            && observed["schemaSha256"] == digest(&original_schema);
    }
    assert_eq!(fs::read(SCHEMA).unwrap(), original_schema, "schema changed");
    matched
}

fn cases(phase: &str, count: usize) {
    let corpus: Value = serde_json::from_str(CASES).unwrap();
    let rows = corpus[phase].as_array().unwrap();
    assert_eq!(rows.len(), count);
    let mut failed = Vec::new();
    for row in rows {
        let expected = match phase {
            "accepted" => json!({"phase":phase, "value":row[1]}),
            "syntax" | "extensions" => json!({"phase":"syntax"}),
            "native" => {
                json!({"phase":"structural","path":row[1],"kind":"datetime","reason":"type"})
            }
            "semantic" => json!({"phase":phase,"path":row[1],"kind":"string","reason":row[2]}),
            _ => json!({"phase":phase,"path":row[1],"kind":row[2],"reason":row[3]}),
        };
        let source = row.as_str().or_else(|| row[0].as_str()).unwrap();
        if !compare(source, &expected, phase) {
            failed.push(source);
        }
    }
    assert!(failed.is_empty(), "{phase} mismatches: {failed:?}");
}

#[test]
fn valid_text_preserves_exact_typed_values() {
    cases("accepted", 14);
}

#[test]
fn malformed_text_fails_before_projection() {
    cases("syntax", 9);
}

#[test]
fn tokens_must_match_the_closed_structure() {
    cases("structural", 21);
}

#[test]
fn custom_scalars_check_the_decoded_string() {
    cases("semantic", 18);
}

// Class 5. Only change this small schema after reviewing fresh Wesley output
// against the probe declarations and the v1 mapping, never by snapshot update.
#[test]
fn wesley_reproduces_the_reviewed_decoder_schema() {
    let scratch = tempfile::tempdir().unwrap();
    let built = Command::new(XTASK)
        .env("CARGO_NET_OFFLINE", "true")
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap())
        .arg("built-cli")
        .output()
        .unwrap();
    assert!(built.status.success(), "{built:?}");
    let out = scratch.path().join("bundle");
    let generated = Command::new(String::from_utf8(built.stdout).unwrap().trim_end())
        .env_clear()
        .current_dir(scratch.path())
        .args([
            "emit",
            "toml",
            "--schema",
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/toml_decode/probe.graphql"
            ),
            "--root",
            "Probe",
            "--out",
        ])
        .arg(&out)
        .output()
        .unwrap();
    assert!(generated.status.success(), "{generated:?}");
    assert_eq!(
        fs::read_to_string(out.join("Probe.toml.schema.json")).unwrap(),
        fs::read_to_string(SCHEMA).unwrap()
    );
}

#[test]
fn newer_spelling_is_refused_without_rewriting_strings() {
    cases("extensions", 7);
}

#[test]
fn native_time_refusals_keep_different_parser_phases() {
    cases("native", 2);
}

// Temporary active checkpoint for #1187 F-1. Reuse all six original dispatch
// paths. A newly detected group, a new observation or any other failure must
// break this checkpoint. The seventh group is only a calibration marker.
#[test]
fn checkpoint_silently_omits_only_the_seventh_group() {
    let corpus: Value = serde_json::from_str(CASES).unwrap();
    assert_eq!(corpus.as_object().unwrap().len(), 7);
    assert_eq!(corpus["unexpected_wt03"], json!(["count=13"]));
    let child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "valid_text_preserves_exact_typed_values",
            "malformed_text_fails_before_projection",
            "tokens_must_match_the_closed_structure",
            "custom_scalars_check_the_decoded_string",
            "newer_spelling_is_refused_without_rewriting_strings",
            "native_time_refusals_keep_different_parser_phases",
            "--show-output",
            "--test-threads=1",
        ])
        .output()
        .unwrap();
    assert!(child.status.success(), "{child:?}");
    assert!(child.stderr.is_empty());
    let stdout = String::from_utf8(child.stdout).unwrap();
    let rows = stdout
        .lines()
        .filter_map(|line| line.strip_prefix("matrix "));
    let mut count = 0;
    for row in rows {
        let observed: Value = serde_json::from_str(row).unwrap();
        assert_ne!(observed["input"], "count=13");
        assert_ne!(observed["group"], "unexpected_wt03");
        count += 1;
    }
    assert_eq!(count, 142);
}

// Temporary active checkpoint for F-2. Only the exact operational error on
// the first digit beyond the CPython default can satisfy this expectation.
#[test]
fn checkpoint_python_loses_the_range_refusal_above_4300_digits() {
    assert!(compare(
        "count = 9\n",
        &json!({"phase":"accepted","value":{"count":9}}),
        "accepted"
    ));
    let range = json!({"phase":"structural","kind":"integer","path":"/count","reason":"range"});
    assert!(compare(
        &format!("count = {}\n", "9".repeat(4300)),
        &range,
        "structural"
    ));
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("sample.toml");
    let text = format!("count = {}\n", "9".repeat(4301));
    fs::write(&path, &text).unwrap();
    let rust = Command::new(XTASK)
        .env_clear()
        .args(["toml-decode", SCHEMA])
        .arg(&path)
        .output()
        .unwrap();
    let value: Value = serde_json::from_slice(&rust.stdout).unwrap();
    assert_eq!(rust.status.code(), Some(1));
    assert!(rust.stderr.is_empty());
    assert!(valid_report(&value, &text));
    assert_eq!(value["result"], range);
    assert_eq!(value["inputSha256"], digest(text.as_bytes()));
    assert_eq!(value["schemaSha256"], digest(&fs::read(SCHEMA).unwrap()));
    let python = Command::new(python())
        .env_clear()
        .args(["-IB", "tests/toml_decode/decode.py", SCHEMA])
        .arg(&path)
        .output()
        .unwrap();
    assert_eq!(python.status.code(), Some(2));
    assert!(python.stdout.is_empty());
    assert_eq!(python.stderr, b"cannot evaluate fixture (ValueError)\n");
    assert_eq!(fs::read(path).unwrap(), text.as_bytes());
}
