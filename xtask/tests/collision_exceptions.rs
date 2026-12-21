//! Medium. Oracle: RFC 0003 §3 and the WS01 S15 wrapper beside a second Plan.
//! Only the synthetic WS03 approval covers the wrapper at the frozen revision.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "fixture or report setup failures must fail the test"
)]

#[path = "../examples/domain_collisions/cli.rs"]
mod cli;
#[path = "../examples/domain_collisions/scan.rs"]
mod scan;

use serde_json::{Value, json};
use std::{fs, process::ExitCode};

const REVISION: &str = "405883dd547d590aa1d47f06719a97831f7cc664";
const WRAPPER: &str = include_str!("../../docs/rfc/collision-corpus/fixtures/wrapper.rs.txt");
const SCHEMA: &str = include_str!("../../docs/rfc/collision-corpus/fixtures/domain.graphql");
const ALLOW: &str = r#"[[allow]]
path = "corpus/wrapper.rs"
symbol = "Plan"
reason = "Delegates storage to generated Plan"
approval_ref = "ws03/S15"
"#;

fn observe(source: &str, allow: &str, revision: &str) -> Value {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let corpus = root.join("corpus");
    fs::create_dir(&corpus).unwrap();
    fs::write(corpus.join("domain.graphql"), SCHEMA).unwrap();
    fs::write(corpus.join("copy.rs"), "struct Plan;").unwrap();
    fs::write(corpus.join("wrapper.rs"), source).unwrap();
    fs::write(root.join(".wesley-allowlist.toml"), allow).unwrap();
    let args = [root.to_str().unwrap(), "corpus/domain.graphql", revision];
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let mut args = args.map(str::to_owned).to_vec();
    args.push("--ws03".to_owned());
    let status = cli::emit(&args, &mut out, &mut err);
    let record: Value = serde_json::from_slice(if out.is_empty() { &err } else { &out }).unwrap();
    assert_eq!(status, ExitCode::SUCCESS, "{record}");
    assert!(err.is_empty());
    record
}

fn projection(record: &Value) -> Value {
    let findings = record["files"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|file| {
            file["declarations"]
                .as_array()
                .unwrap()
                .iter()
                .map(|d| json!([file["path"], d["disposition"], d["exception"]]))
        })
        .collect::<Vec<_>>();
    let outcomes = record["exceptions"]["entries"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|entry| &entry["status"])
        .collect::<Vec<_>>();
    json!([
        outcomes,
        findings,
        record["counts"]["findings"],
        record["exceptions"]["visible"]
    ])
}

fn visible(outcomes: &[&str]) -> Value {
    json!([
        outcomes,
        [
            ["corpus/copy.rs", "collision", null],
            ["corpus/wrapper.rs", "collision", null]
        ],
        2,
        2
    ])
}

#[test]
#[ignore = "WS03 red checkpoint for #1183"]
fn current_approval_retains_the_suppressed_wrapper_beside_an_unrelated_collision() {
    let result = observe(WRAPPER, ALLOW, REVISION);
    assert_eq!(
        projection(&result),
        json!([
            ["applied"],
            [
                ["corpus/copy.rs", "collision", null],
                ["corpus/wrapper.rs", "suppressed", "ws03/S15"]
            ],
            2,
            1
        ])
    );
    assert_eq!(result, observe(WRAPPER, ALLOW, REVISION));
    let schema: Value = serde_json::from_str(include_str!(
        "../examples/domain_collisions/report.schema.json"
    ))
    .unwrap();
    jsonschema::validator_for(&schema)
        .unwrap()
        .validate(&result)
        .unwrap();
}

#[test]
#[ignore = "WS03 red checkpoint for #1183"]
fn a_changed_field_invalidates_the_declaration_digest() {
    let edit = WRAPPER.replace("view: T", "view: Option<T>");
    assert_eq!(
        projection(&observe(&edit, ALLOW, REVISION)),
        visible(&["stale"])
    );
}

#[test]
#[ignore = "WS03 red checkpoint for #1183"]
fn an_invented_reviewer_cannot_grant_approval() {
    let forged = format!("{ALLOW}reviewer = 'candidate'\n");
    assert_eq!(
        projection(&observe(WRAPPER, &forged, REVISION)),
        visible(&["invalid"])
    );
}

#[test]
#[ignore = "WS03 red checkpoint for #1183"]
fn an_unavailable_approval_cannot_suppress_a_finding() {
    let missing = ALLOW.replace("ws03/S15", "candidate/S15");
    assert_eq!(
        projection(&observe(WRAPPER, &missing, REVISION)),
        visible(&["invalid"])
    );
}

#[test]
#[ignore = "WS03 red checkpoint for #1183"]
fn changing_the_reason_invalidates_the_approval() {
    let edited = ALLOW.replace("Delegates storage", "Copies data");
    assert_eq!(
        projection(&observe(WRAPPER, &edited, REVISION)),
        visible(&["invalid"])
    );
}

#[test]
#[ignore = "WS03 red checkpoint for #1183"]
fn an_approval_cannot_move_to_another_path() {
    let moved = ALLOW.replace("wrapper.rs", "copy.rs");
    assert_eq!(
        projection(&observe(WRAPPER, &moved, REVISION)),
        visible(&["invalid"])
    );
}

#[test]
#[ignore = "WS03 red checkpoint for #1183"]
fn duplicate_requests_leave_the_matching_declaration_visible() {
    let duplicate = ALLOW.repeat(2);
    assert_eq!(
        projection(&observe(WRAPPER, &duplicate, REVISION)),
        visible(&["invalid", "invalid"])
    );
}

#[test]
#[ignore = "WS03 red checkpoint for #1183"]
fn ambiguity_leaves_both_declarations_visible() {
    let duplicate = WRAPPER.repeat(2);
    assert_eq!(
        projection(&observe(&duplicate, ALLOW, REVISION)),
        json!([
            ["invalid"],
            [
                ["corpus/copy.rs", "collision", null],
                ["corpus/wrapper.rs", "collision", null],
                ["corpus/wrapper.rs", "collision", null]
            ],
            3,
            3
        ])
    );
}

#[test]
#[ignore = "WS03 red checkpoint for #1183"]
fn an_approval_expires_outside_the_reviewed_revision() {
    assert_eq!(
        projection(&observe(WRAPPER, ALLOW, "another")),
        visible(&["expired"])
    );
}

#[test]
#[ignore = "WS03 red checkpoint for #1183"]
fn a_missing_target_leaves_an_unused_entry() {
    assert_eq!(
        projection(&observe("", ALLOW, REVISION)),
        json!([["unused"], [["corpus/copy.rs", "collision", null]], 1, 1])
    );
}

#[test]
#[ignore = "WS03 red checkpoint for #1183"]
fn an_approval_cannot_move_to_another_symbol() {
    let edited = ALLOW.replace("symbol = \"Plan\"", "symbol = \"Stage\"");
    assert_eq!(
        projection(&observe(WRAPPER, &edited, REVISION)),
        visible(&["invalid"])
    );
}

#[test]
#[ignore = "WS03 red checkpoint for #1183"]
fn new_outer_attributes_invalidate_the_reviewed_declaration() {
    let edited = format!("#[repr(C)]\n{WRAPPER}");
    assert_eq!(
        projection(&observe(&edited, ALLOW, REVISION)),
        visible(&["stale"])
    );
}

#[test]
#[ignore = "WS03 red checkpoint for #1183"]
fn moving_the_unchanged_declaration_within_its_file_preserves_approval() {
    let moved = format!("// same wrapper\n{WRAPPER}");
    assert_eq!(
        projection(&observe(&moved, ALLOW, REVISION)),
        json!([
            ["applied"],
            [
                ["corpus/copy.rs", "collision", null],
                ["corpus/wrapper.rs", "suppressed", "ws03/S15"]
            ],
            2,
            1
        ])
    );
}
