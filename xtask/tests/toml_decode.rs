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
    compare_retry(source, expected, group, false)
}

fn compare_retry(source: &str, expected: &Value, group: &str, python_retry: bool) -> bool {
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
        let retry = decoder == "tomllib" && python_retry;
        let row = json!({
            "decoder": decoder, "group": group, "input": source,
            "expectedCategory": category, "expectedParser": parser,
            "expectedIntegerLimitRetry": retry,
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
            && observed.get("integerLimitRetry").is_some() == retry
            && observed["result"] == *expected
            && observed["inputSha256"] == digest(source.as_bytes())
            && observed["schemaSha256"] == digest(&original_schema);
    }
    assert_eq!(fs::read(SCHEMA).unwrap(), original_schema, "schema changed");
    matched
}

// Exercise only the six groups this runner dispatches. Check the entire
// inventory before either reader runs, even when filtering tests by name.
fn check_groups(corpus: &Value) -> Result<(), String> {
    const GROUPS: [&str; 6] = [
        "accepted",
        "syntax",
        "structural",
        "semantic",
        "extensions",
        "native",
    ];
    let groups = corpus.as_object().ok_or("expected a corpus object")?;
    for group in groups.keys() {
        if !GROUPS.contains(&group.as_str()) {
            return Err(format!("unexpected corpus group: {group}"));
        }
    }
    for group in GROUPS {
        if !groups.contains_key(group) {
            return Err(format!("missing corpus group: {group}"));
        }
    }
    Ok(())
}

#[test]
fn an_extra_corpus_group_cannot_disappear_from_the_matrix() {
    let mut corpus: Value = serde_json::from_str(CASES).unwrap();
    check_groups(&corpus).unwrap();
    corpus["unexpected_wt03"] = json!(["count=13"]);
    assert_eq!(
        check_groups(&corpus).unwrap_err(),
        "unexpected corpus group: unexpected_wt03"
    );
}

fn cases(phase: &str, count: usize) {
    let corpus: Value = serde_json::from_str(CASES).unwrap();
    check_groups(&corpus).unwrap();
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

// Generated to keep multi-kilobyte decimal literals out of the reviewed JSON.
// CPython's default integer conversion boundary is not a profile boundary.
#[test]
fn large_decimals_preserve_the_token_and_the_full_document() {
    check_groups(&serde_json::from_str(CASES).unwrap()).unwrap();
    let nines = "9".repeat(4301);
    let range = json!({"phase":"structural","kind":"integer","path":"/count","reason":"range"});
    let syntax = json!({"phase":"syntax"});
    let mut ok = compare(
        "count = 9\n",
        &json!({"phase":"accepted","value":{"count":9}}),
        "accepted",
    );
    for digits in [4300, 4301] {
        ok &= compare_retry(
            &format!("count = {}\n", "9".repeat(digits)),
            &range,
            "structural",
            digits > 4300,
        );
    }
    let limited =
        |text: &str, expected: &Value, group: &str| compare_retry(text, expected, group, true);
    ok &= limited(
        &format!("counts = [0,\n# note\n-1_{nines}]"),
        &json!({"path":"/counts/1","phase":"structural","kind":"integer","reason":"range"}),
        "structural",
    );
    ok &= limited(
        &format!("label = +{nines}"),
        &json!({"phase":"structural","kind":"integer","path":"/label","reason":"type"}),
        "structural",
    );
    ok &= limited(&format!("count = {nines}\ncount = 2"), &syntax, "syntax");
    for suffix in ["_", ".", "e+"] {
        ok &= limited(&format!("count = {nines}{suffix}"), &syntax, "syntax");
    }
    // Saturating a numeric key would hide this duplicate after the first
    // oversized value. Quoted and unquoted spellings name the same key.
    ok &= limited(
        &format!("count={nines}\n{nines}=1\n'{nines}'=2"),
        &syntax,
        "syntax",
    );
    ok &= compare(
        &format!("count={nines}.0"),
        &json!({"phase":"structural","path":"/count","kind":"float","reason":"type"}),
        "structural",
    );
    ok &= compare(
        &format!("label = '{nines}'"),
        &json!({"phase":"accepted","value":{"label":nines}}),
        "accepted",
    );
    assert!(ok);
}
