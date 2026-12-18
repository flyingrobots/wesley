//! Strict rejection, edge-case, and seeded fuzz tests for `wesley.cli.canon/v1`.
//!
//! Oracle (Testing Standard rule 6): Specified by RFC 0001 §3, §5, and §6.1.

use proptest::prelude::*;
use serde_json::{Value, json};
use wesley_cli_canon::{CanonError, canonicalize_value_jcs, decode_strict_json};

const QW_CANON_JSON: &str = include_str!("fixtures/qw.canon.json");

fn qw_value() -> Value {
    serde_json::from_str(QW_CANON_JSON).expect("qw.canon.json must parse as Value")
}

#[test]
fn duplicate_json_keys_are_rejected_before_map_conversion() {
    let dup_top = r#"{
      "format": "wesley.cli.canon/v1",
      "format": "wesley.cli.canon/v1",
      "profile": "cli/v1",
      "tool": { "name": "qw", "version": "1.0.0", "intent": "Manage" },
      "commands": [],
      "results": [],
      "types": []
    }"#;
    let err = decode_strict_json(dup_top).expect_err("duplicate top-level key must fail");
    assert!(
        matches!(err, CanonError::DuplicateJsonKey { ref key, .. } if key == "format"),
        "unexpected error: {err:?}"
    );

    let dup_nested = r#"{
      "format": "wesley.cli.canon/v1",
      "profile": "cli/v1",
      "tool": { "name": "qw", "name": "other", "version": "1.0.0", "intent": "Manage" },
      "commands": [],
      "results": [],
      "types": []
    }"#;
    let err = decode_strict_json(dup_nested).expect_err("duplicate nested key must fail");
    assert!(
        matches!(err, CanonError::DuplicateJsonKey { ref key, .. } if key == "name"),
        "unexpected error: {err:?}"
    );
}

#[test]
fn unknown_fields_are_rejected_fail_closed() {
    let mut val = qw_value();
    val["extraField"] = json!("nope");
    let raw = serde_json::to_string(&val).expect("serialize");
    let err = decode_strict_json(&raw).expect_err("unknown top-level field must fail");
    assert!(
        matches!(err, CanonError::UnknownField { ref field, .. } if field == "extraField"),
        "unexpected error: {err:?}"
    );
}

#[test]
fn unsupported_format_and_profile_are_rejected() {
    let mut bad_format = qw_value();
    bad_format["format"] = json!("wesley.cli.canon/v2");
    let err = decode_strict_json(&serde_json::to_string(&bad_format).expect("ser"))
        .expect_err("unsupported format must fail");
    assert!(
        matches!(err, CanonError::UnsupportedFormat { ref found } if found == "wesley.cli.canon/v2"),
        "unexpected error: {err:?}"
    );

    let mut bad_profile = qw_value();
    bad_profile["profile"] = json!("cli/v2");
    let err = decode_strict_json(&serde_json::to_string(&bad_profile).expect("ser"))
        .expect_err("unsupported profile must fail");
    assert!(
        matches!(err, CanonError::UnsupportedProfile { ref found } if found == "cli/v2"),
        "unexpected error: {err:?}"
    );
}

#[test]
fn nonfinite_and_unsupported_numbers_are_rejected() {
    let raw_nan = r#"{"format":"wesley.cli.canon/v1","x":NaN}"#;
    let err = decode_strict_json(raw_nan).expect_err("NaN must fail");
    assert!(
        matches!(
            err,
            CanonError::InvalidJson { .. } | CanonError::InvalidNumber { .. }
        ),
        "unexpected error: {err:?}"
    );

    let mut float_val = qw_value();
    float_val["commands"][0]["positionals"][0]["index"] = json!(1.5);
    let err = decode_strict_json(&serde_json::to_string(&float_val).expect("ser"))
        .expect_err("fractional number must fail");
    assert!(
        matches!(err, CanonError::InvalidNumber { .. }),
        "unexpected error: {err:?}"
    );
}

#[test]
fn nul_characters_in_strings_are_rejected() {
    let mut val = qw_value();
    val["tool"]["intent"] = json!("Manage\u{0000}WARP");
    let err = decode_strict_json(&serde_json::to_string(&val).expect("ser"))
        .expect_err("NUL in string must fail");
    assert!(
        matches!(err, CanonError::InvalidString { .. }),
        "unexpected error: {err:?}"
    );

    let jcs_err =
        canonicalize_value_jcs(&json!({ "k": "a\0b" })).expect_err("NUL in JCS value must fail");
    assert!(
        matches!(jcs_err, CanonError::InvalidString { .. }),
        "unexpected error: {jcs_err:?}"
    );
}

#[test]
fn unresolved_result_and_type_references_are_rejected() {
    let mut bad_result_ref = qw_value();
    bad_result_ref["commands"][0]["emits"] =
        json!([{ "id": "missing.result", "version": "1.0.0" }]);
    let err = decode_strict_json(&serde_json::to_string(&bad_result_ref).expect("ser"))
        .expect_err("unresolved result ref must fail");
    assert!(
        matches!(err, CanonError::UnresolvedReference { ref kind, .. } if kind == "result"),
        "unexpected error: {err:?}"
    );

    let mut bad_enum_ref = qw_value();
    bad_enum_ref["commands"][1]["flags"][0]["type"]["name"] = json!("MissingEnum");
    let err = decode_strict_json(&serde_json::to_string(&bad_enum_ref).expect("ser"))
        .expect_err("unresolved enum ref must fail");
    assert!(
        matches!(err, CanonError::UnresolvedReference { ref kind, .. } if kind == "enum"),
        "unexpected error: {err:?}"
    );

    let mut bad_object_ref = qw_value();
    bad_object_ref["results"][0]["rootType"] = json!("MissingObject");
    let err = decode_strict_json(&serde_json::to_string(&bad_object_ref).expect("ser"))
        .expect_err("unresolved object ref must fail");
    assert!(
        matches!(err, CanonError::UnresolvedReference { ref kind, .. } if kind == "object"),
        "unexpected error: {err:?}"
    );
}

#[test]
fn recursive_object_graph_and_unreferenced_results_are_rejected() {
    let mut recursive = qw_value();
    recursive["types"][0]["fields"][0]["type"] = json!({
        "kind": "OBJECT",
        "name": "InstallResult",
        "nullable": true
    });
    let err = decode_strict_json(&serde_json::to_string(&recursive).expect("ser"))
        .expect_err("recursive object cycle must fail");
    assert!(
        matches!(err, CanonError::InvalidContract { ref subject, .. } if subject == "types"),
        "unexpected error: {err:?}"
    );

    let mut unreferenced = qw_value();
    unreferenced["commands"][0]["emits"] = json!([]);
    let err = decode_strict_json(&serde_json::to_string(&unreferenced).expect("ser"))
        .expect_err("unreferenced result must fail");
    assert!(
        matches!(err, CanonError::InvalidContract { ref subject, .. } if subject == "results"),
        "unexpected error: {err:?}"
    );
}

#[test]
fn command_prefix_collision_and_reserved_flags_are_rejected() {
    let mut collision = qw_value();
    collision["commands"][0]["id"] = json!("warpspace");
    collision["commands"][0]["path"] = json!(["warpspace"]);
    let err = decode_strict_json(&serde_json::to_string(&collision).expect("ser"))
        .expect_err("prefix collision must fail");
    assert!(
        matches!(err, CanonError::InvalidContract { ref subject, .. } if subject == "commands"),
        "unexpected error: {err:?}"
    );

    let mut reserved_long = qw_value();
    reserved_long["commands"][0]["flags"][1]["long"] = json!("--help");
    let err = decode_strict_json(&serde_json::to_string(&reserved_long).expect("ser"))
        .expect_err("reserved --help flag must fail");
    assert!(
        matches!(err, CanonError::InvalidContract { ref subject, .. } if subject == "flag"),
        "unexpected error: {err:?}"
    );
}

#[test]
fn unknown_fields_in_type_ref_variants_are_rejected() {
    let cases = [
        (
            "SCALAR",
            json!({ "kind": "SCALAR", "name": "String", "nullable": false, "extra": 1 }),
        ),
        (
            "ENUM",
            json!({ "kind": "ENUM", "name": "Status", "nullable": false, "extra": 1 }),
        ),
        (
            "OBJECT",
            json!({ "kind": "OBJECT", "name": "InstallResult", "nullable": true, "extra": 1 }),
        ),
        (
            "LIST",
            json!({
                "kind": "LIST",
                "element": { "kind": "SCALAR", "name": "String", "nullable": false },
                "nullable": false,
                "extra": 1
            }),
        ),
    ];

    for (label, bad_type_ref) in cases {
        let mut doc = qw_value();
        doc["types"][0]["fields"][0]["type"] = bad_type_ref;
        let err = decode_strict_json(&serde_json::to_string(&doc).expect("ser"))
            .expect_err(&format!("{label} TypeRef with unknown field must fail"));
        assert!(
            matches!(err, CanonError::UnknownField { .. }),
            "{label}: unexpected error: {err:?}"
        );
    }
}

#[test]
fn explicit_null_on_optional_fields_is_rejected() {
    let mut tool_desc = qw_value();
    tool_desc["tool"]["description"] = serde_json::Value::Null;
    assert!(
        decode_strict_json(&serde_json::to_string(&tool_desc).expect("ser")).is_err(),
        "null tool.description must be rejected"
    );

    let mut flag_short = qw_value();
    flag_short["commands"][0]["flags"][0]["short"] = serde_json::Value::Null;
    assert!(
        decode_strict_json(&serde_json::to_string(&flag_short).expect("ser")).is_err(),
        "null flag.short must be rejected"
    );

    let mut flag_default = qw_value();
    flag_default["commands"][0]["flags"][0]["default"] = serde_json::Value::Null;
    assert!(
        decode_strict_json(&serde_json::to_string(&flag_default).expect("ser")).is_err(),
        "null flag.default must be rejected"
    );
}

#[test]
fn literal_serde_number_sentinel_object_is_not_coerced_to_integer() {
    for raw in ["0", "+00", "42"] {
        let mut doc = qw_value();
        doc["commands"][0]["positionals"][0]["index"] = json!({
            "$serde_json::private::Number": raw
        });
        let encoded = serde_json::to_string(&doc).expect("ser");
        assert!(
            matches!(
                decode_strict_json(&encoded),
                Err(CanonError::InvalidJson { .. })
            ),
            "literal object containing $serde_json::private::Number ({raw}) must fail as InvalidJson"
        );
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn seeded_arbitrary_json_like_strings_fail_closed_without_panic(s in ".*") {
        // Must never panic; arbitrary strings are overwhelmingly invalid Canon.
        let _ = decode_strict_json(&s);
    }

    #[test]
    fn seeded_mutated_qw_json_never_panics(
        idx in 0usize..2000usize,
        byte in any::<u8>(),
    ) {
        let mut bytes = QW_CANON_JSON.as_bytes().to_vec();
        if !bytes.is_empty() {
            let pos = idx % bytes.len();
            bytes[pos] = byte;
        }
        if let Ok(mutated) = std::str::from_utf8(&bytes) {
            let _ = decode_strict_json(mutated);
        }
    }
}
