//! Medium tests of the opt-in report. Oracle: RFC 0003 §2 and the independently
//! reviewed WS01 spans, inventories and labels, not the parser under test.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test fixture failures are fatal"
)]

#[path = "../examples/domain_collisions/cli.rs"]
mod cli;
#[path = "../examples/domain_collisions/scan.rs"]
mod scan;

use scan::{Ownership, report};
use serde_json::{Value, json};
use std::{fs, path::Path};
use tempfile::TempDir;

const SCHEMA: &str = "corpus/domain.graphql";
const GENERATED: &str = "corpus/generated.rs";
const REVISION: &str = "405883dd547d590aa1d47f06719a97831f7cc664";
const SUMS: &str = include_str!("../../docs/rfc/collision-corpus/SHA256SUMS");
const BINDINGS: &str = include_str!("../../docs/rfc/collision-corpus/fixtures/generated.rs.txt");

fn write(root: &Path, name: &str, source: &str) {
    fs::write(root.join(name), source).unwrap();
}

fn fixture() -> TempDir {
    let temp = tempfile::tempdir().unwrap();
    fs::create_dir(temp.path().join("corpus")).unwrap();
    write(
        temp.path(),
        SCHEMA,
        include_str!("../../docs/rfc/collision-corpus/fixtures/domain.graphql"),
    );
    temp
}

fn observe(root: &Path, policy: Ownership) -> Value {
    report(root, SCHEMA, REVISION, &[], policy).unwrap()
}

#[test]
fn verified_witness_excludes_only_the_frozen_generated_destination() {
    let temp = fixture();
    let root = temp.path();
    write(root, GENERATED, BINDINGS);
    write(root, "SHA256SUMS", SUMS);
    write(root, "copy.rs", BINDINGS);
    let result = observe(root, Ownership::Ws01);
    let files = &result["files"];
    assert_eq!(
        json!([
            files[0]["path"],
            files[0]["coverage"],
            files[1]["path"],
            files[1]["coverage"],
            files[1]["ownership"],
            result["counts"]["findings"]
        ]),
        json!(["copy.rs", "parsed", GENERATED, "excluded", "verified", 2])
    );
}

#[test]
fn missing_manifest_keeps_generated_code_in_scope() {
    let temp = fixture();
    write(temp.path(), GENERATED, BINDINGS);
    let result = observe(temp.path(), Ownership::Ws01);
    let file = &result["files"][0];
    assert_eq!(
        json!([
            file["ownership"],
            file["coverage"],
            file["reason"],
            result["counts"]["findings"]
        ]),
        json!(["unknown", "parsed", "manifest_missing", 2])
    );
}

#[test]
fn coordinated_output_and_manifest_edit_loses_the_exclusion() {
    let temp = fixture();
    let changed = "pub struct Plan;";
    write(temp.path(), GENERATED, changed);
    let forged = SUMS.replace(
        "143116101486198ec6f932ff9ab041b47523b54b2fe27f5e16378e148523469e",
        "4e09a1221c4a08cdbce6156b4ef0a8341e359ffd56313f414ad5dadc2feca429",
    );
    write(temp.path(), "SHA256SUMS", &forged);
    let result = observe(temp.path(), Ownership::Ws01);
    let file = &result["files"][0];
    assert_eq!(
        json!([
            file["ownership"],
            file["coverage"],
            result["counts"]["findings"]
        ]),
        json!(["unknown", "parsed", 1])
    );
}

#[test]
fn edited_disk_bytes_stay_visible_even_with_a_trusted_manifest() {
    let temp = fixture();
    write(temp.path(), GENERATED, "pub enum Stage { Done }");
    write(temp.path(), "SHA256SUMS", SUMS);
    let result = observe(temp.path(), Ownership::Ws01);
    let file = &result["files"][0];
    assert_eq!(
        json!([
            file["ownership"],
            file["coverage"],
            file["reason"],
            result["counts"]["findings"]
        ]),
        json!(["unknown", "parsed", "output_changed", 1])
    );
}

#[test]
fn emitted_cli_records_obey_the_declared_schema() {
    use std::process::ExitCode;
    let schema: Value = serde_json::from_str(include_str!(
        "../examples/domain_collisions/report.schema.json"
    ))
    .unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    let temp = fixture();
    write(temp.path(), "valid.rs", "struct Plan;");
    let root = temp.path().to_str().unwrap();
    for (args, event) in [
        (vec![root, SCHEMA, REVISION], "coverage"),
        (vec!["--help"], "schema"),
        (vec!["--schema"], "schema"),
        (vec![root, SCHEMA, REVISION, "--bad"], "error"),
    ] {
        let args = args.into_iter().map(str::to_owned).collect::<Vec<_>>();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let status = cli::emit(&args, &mut out, &mut err);
        let bytes = if event == "error" {
            assert_eq!(status, ExitCode::from(2));
            assert!(out.is_empty());
            err
        } else {
            assert_eq!(status, ExitCode::SUCCESS);
            assert!(err.is_empty());
            out
        };
        assert_eq!(bytes.iter().filter(|&&b| b == b'\n').count(), 1);
        let mut line: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(line["event"], event);
        if event == "schema" {
            assert_eq!(line, schema);
        }
        validator.validate(&line).unwrap();
        line.as_object_mut().unwrap().remove("_schema");
        assert!(!validator.is_valid(&line));
    }
}

#[test]
fn a_failed_whole_file_parse_cannot_claim_complete_syntax_coverage() {
    let temp = fixture();
    write(temp.path(), "broken.rs", "struct Plan; pub enum Stage {");
    write(temp.path(), "valid.rs", "struct Other;");
    let result = observe(temp.path(), Ownership::Unknown);
    let file = &result["files"][0];
    assert_eq!(
        json!([
            result["syntax_complete"],
            file["coverage"],
            file["diagnostic"]
                .as_str()
                .is_some_and(|message| !message.is_empty()),
            result["counts"]["failed"],
            result["counts"]["declarations"],
            result["counts"]["findings"]
        ]),
        json!([false, "failed", true, 1, 1, 0])
    );
}

#[test]
#[ignore = "WS02 attribute traversal checkpoint"]
fn doc_attribute_distinguishes_a_macro_from_literal_text() {
    let temp = fixture();
    for (value, limits) in [
        (
            r#"include_str!("intro.md")"#,
            json!(["unevaluated_attributes", "unexpanded_macro"]),
        ),
        (
            r#""include_str!(intro)""#,
            json!(["unevaluated_attributes"]),
        ),
    ] {
        let source = format!("#[doc = {value}] struct Holder;");
        write(temp.path(), "sample.rs", &source);
        let result = observe(temp.path(), Ownership::Unknown);
        assert_eq!(result["counts"]["declarations"], 1);
        assert_eq!(result["counts"]["findings"], 0);
        assert_eq!(result["files"][0]["limits"], limits, "{source}");
    }
}

#[test]
fn coverage_limits_include_syntax_outside_top_level_declarations() {
    let temp = fixture();
    let cases = [
        ("const _: () = { struct Plan; };", json!(["nested_scope"])),
        ("type Alias = model!();", json!(["unexpanded_macro"])),
        (
            "#[cfg(test)] use crate::Plan;",
            json!(["unevaluated_attributes"]),
        ),
        ("#![cfg(test)]", json!(["unevaluated_attributes"])),
        (
            "struct Holder { field: model!() }",
            json!(["unexpanded_macro"]),
        ),
        ("const TEXT: &str = \"{ model!() }\";", json!([])),
    ];
    let mut missed = Vec::new();
    for (source, expected) in cases {
        write(temp.path(), "sample.rs", source);
        let result = observe(temp.path(), Ownership::Unknown);
        let file = &result["files"][0];
        assert_eq!(file["coverage"], "parsed");
        assert_eq!(result["counts"]["findings"], 0);
        if file["limits"] != expected {
            missed.push((source, expected, file["limits"].clone()));
        }
    }
    assert!(missed.is_empty(), "source, expected, seen: {missed:?}");
}

#[test]
fn unresolved_scopes_are_limits_in_a_parsed_file() {
    let temp = fixture();
    write(
        temp.path(),
        "boundary.rs",
        include_str!("../../docs/rfc/collision-corpus/fixtures/boundary.rs.txt"),
    );
    let result = observe(temp.path(), Ownership::Unknown);
    let file = &result["files"][0];
    assert_eq!(
        json!([
            file["coverage"],
            file["limits"],
            result["counts"]["declarations"],
            result["counts"]["findings"]
        ]),
        json!(["parsed", ["nested_scope", "unexpanded_macro"], 0, 0])
    );
}

#[test]
fn exact_names_use_utf8_token_ranges_in_both_sources() {
    let temp = fixture();
    write(
        temp.path(),
        SCHEMA,
        "# é\ntype Plan { title: String! }\nenum Stage { DONE }\n",
    );
    write(
        temp.path(),
        "match.rs",
        "/*é*/ pub struct Plan<T>(T); pub type Stage = u8;",
    );
    let result = observe(temp.path(), Ownership::Unknown);
    let declarations = &result["files"][0]["declarations"];
    assert_eq!(
        json!([
            declarations[0]["symbol"],
            declarations[0]["kind"],
            declarations[0]["span"],
            declarations[0]["canonical"]["span"],
            declarations[1]["kind"],
            declarations[1]["span"],
            declarations[1]["canonical"]["span"]
        ]),
        json!([
            "Plan",
            "struct",
            [18, 22],
            [10, 14],
            "alias",
            [39, 44],
            [39, 44]
        ])
    );
}

#[test]
fn decoys_and_renames_are_not_collisions() {
    let temp = fixture();
    write(
        temp.path(),
        "decoys.rs",
        r#"// struct Plan;
const EXAMPLE: &str = "enum Stage {}";
struct Blueprint; enum STAGE {}"#,
    );
    let result = observe(temp.path(), Ownership::Unknown);
    assert_eq!(
        json!([
            result["counts"]["parsed"],
            result["counts"]["declarations"],
            result["counts"]["findings"]
        ]),
        json!([1, 2, 0])
    );
}

#[test]
fn input_and_interface_names_are_eligible_but_scalar_names_are_not() {
    let temp = fixture();
    write(
        temp.path(),
        SCHEMA,
        "input Filter { id: ID } interface Node { id: ID! } scalar Date",
    );
    write(
        temp.path(),
        "kinds.rs",
        "enum Node {} struct Filter; type Date = i64;",
    );
    let result = observe(temp.path(), Ownership::Unknown);
    let declarations = &result["files"][0]["declarations"];
    assert_eq!(
        json!([
            declarations[0]["disposition"],
            declarations[1]["disposition"],
            declarations[2]["disposition"]
        ]),
        json!(["collision", "collision", "no_match"])
    );
}

#[test]
fn frozen_explicit_ignores_have_a_disposition_without_parsing() {
    let temp = fixture();
    write(temp.path(), "ignored.rs", "struct Bad {");
    let result = report(
        temp.path(),
        SCHEMA,
        REVISION,
        &["ignored.rs".into()],
        Ownership::Unknown,
    )
    .unwrap();
    let file = &result["files"][0];
    assert_eq!(
        json!([
            file["coverage"],
            file["reason"],
            result["counts"]["candidates"],
            result["counts"]["skipped"],
            result["counts"]["failed"]
        ]),
        json!(["excluded", "ignored", 1, 1, 0])
    );
}

#[cfg(unix)]
#[test]
fn links_do_not_extend_the_candidate_root() {
    let temp = fixture();
    write(temp.path(), "valid.rs", "struct Other;");
    let outside = tempfile::tempdir().unwrap();
    write(outside.path(), "copy.rs", "struct Plan;");
    std::os::unix::fs::symlink(outside.path(), temp.path().join("escape")).unwrap();
    let result = observe(temp.path(), Ownership::Unknown);
    assert_eq!(
        json!([
            result["skipped_subtrees"],
            result["counts"]["candidates"],
            result["syntax_complete"]
        ]),
        json!([[{"path":"escape","reason":"link"}],1,false])
    );
}

#[test]
fn separate_roots_and_directory_order_do_not_change_the_report() {
    let first = fixture();
    let second = fixture();
    write(first.path(), "z.rs", "struct Plan;");
    write(first.path(), "a.rs", "struct View;");
    write(second.path(), "a.rs", "struct View;");
    write(second.path(), "z.rs", "struct Plan;");
    let result = observe(first.path(), Ownership::Unknown);
    assert_eq!(
        json!([
            result["files"][0]["path"],
            result["files"][1]["path"],
            result["revision"],
            result["syntax_complete"],
            result == observe(second.path(), Ownership::Unknown)
        ]),
        json!(["a.rs", "z.rs", REVISION, true, true])
    );
}
