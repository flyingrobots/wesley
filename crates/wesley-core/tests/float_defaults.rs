//! Float defaults are coerced by their declared type (#1031).
//!
//! Oracle: the GraphQL specification (October 2021 and later), section 3.13
//! "Float" input coercion for what counts as one Float value, and IEEE 754
//! binary64 for which integers are exactly representable.

use serde_json::json;
use wesley_core::{
    WesleyError, WesleyIR, compute_registry_hash, lower_schema_sdl, to_canonical_json,
};

fn lower(sdl: &str) -> WesleyIR {
    match lower_schema_sdl(sdl) {
        Ok(ir) => ir,
        Err(error) => panic!("schema should lower, got {error:?}"),
    }
}

fn lowering_refusal(sdl: &str) -> String {
    match lower_schema_sdl(sdl) {
        Err(WesleyError::LoweringError { message, area }) => {
            assert_eq!(
                area, "directive",
                "refusal came from the wrong area: {message}"
            );
            message
        }
        other => panic!("expected a directive lowering error, got {other:?}"),
    }
}

fn float_directive_sdl(default: &str) -> String {
    format!("directive @f(x: Float = {default}) on FIELD_DEFINITION type Query {{ ok: Boolean }}")
}

fn float_directive_ir(default: &str) -> WesleyIR {
    lower(&float_directive_sdl(default))
}

fn directive_default_json(default: &str) -> serde_json::Value {
    float_directive_ir(default).directive_definitions[0].arguments[0]
        .default_value
        .clone()
        .unwrap_or(serde_json::Value::Null)
}

#[test]
fn integer_decimal_and_exponent_forms_of_a_float_default_share_bytes_and_digest() {
    // Oracle: GraphQL specification section 3.13 Float input coercion: the literals
    // 1, 1.0 and 1e0 are one Float value.
    let int_ir = float_directive_ir("1");
    let decimal_ir = float_directive_ir("1.0");
    let exponent_ir = float_directive_ir("1e0");

    let canonical = to_canonical_json(&int_ir.directive_definitions);
    assert_eq!(
        canonical.as_ref().ok(),
        to_canonical_json(&decimal_ir.directive_definitions)
            .as_ref()
            .ok()
    );
    assert_eq!(
        canonical.as_ref().ok(),
        to_canonical_json(&exponent_ir.directive_definitions)
            .as_ref()
            .ok()
    );
    assert_eq!(
        canonical.ok().as_deref(),
        Some(
            r#"[{"arguments":[{"defaultValue":1.0,"directives":{},"name":"x","type":{"base":"Float","isList":false,"nullable":true}}],"locations":["FIELD_DEFINITION"],"name":"f","repeatable":false}]"#
        )
    );

    let digest = compute_registry_hash(&int_ir).ok();
    assert_eq!(digest, compute_registry_hash(&decimal_ir).ok());
    assert_eq!(digest, compute_registry_hash(&exponent_ir).ok());
    assert_eq!(
        digest.as_deref(),
        Some("e15d7ee2d7e2f6b8b56b1b4dd09a54d3ef8aa017d468e293eefcfb46bfc75a05")
    );
}

#[test]
fn different_float_defaults_have_different_digests() {
    let one = compute_registry_hash(&float_directive_ir("1.0")).ok();
    let one_and_half = compute_registry_hash(&float_directive_ir("1.5")).ok();
    assert!(one.is_some() && one_and_half.is_some());
    assert_ne!(one, one_and_half);
}

#[test]
fn integer_float_defaults_that_are_exactly_representable_are_accepted() {
    // 2^53 is exact; 2^64 and 2^64 + 2^12 are exact beyond i64; 2^1000 is exact.
    for (literal, expected) in [
        ("9007199254740992", json!(9007199254740992.0_f64)),
        ("-9007199254740992", json!(-9007199254740992.0_f64)),
        ("18446744073709551616", json!(18446744073709551616.0_f64)),
        ("18446744073709555712", json!(18446744073709555712.0_f64)),
    ] {
        assert_eq!(
            directive_default_json(literal),
            expected,
            "literal {literal}"
        );
    }
}

#[test]
fn integer_float_defaults_that_are_not_exactly_representable_are_rejected() {
    // 2^53 + 1 and 2^64 + 1 have no exact f64; lowering must not round silently.
    for literal in [
        "9007199254740993",
        "-9007199254740993",
        "18446744073709551617",
        "18446744073709555713",
    ] {
        let message = lowering_refusal(&float_directive_sdl(literal));
        assert!(
            message.contains(literal) && message.contains("exactly"),
            "expected an exactness error naming {literal}, got: {message}"
        );
    }
}

#[test]
fn inexact_integer_in_a_float_list_default_is_rejected_and_exact_ones_are_kept() {
    let ok = lower(
        "directive @f(x: [Float!] = [1, 9007199254740992]) on FIELD_DEFINITION type Query { ok: Boolean }",
    );
    assert_eq!(
        ok.directive_definitions[0].arguments[0].default_value,
        Some(json!([1.0, 9007199254740992.0_f64]))
    );
    let message = lowering_refusal(
        "directive @f(x: [Float!] = [1, 9007199254740993]) on FIELD_DEFINITION type Query { ok: Boolean }",
    );
    assert!(message.contains("9007199254740993"), "{message}");
}

#[test]
fn overflowing_float_defaults_are_rejected_in_every_form() {
    let huge_int = format!("1{}", "0".repeat(400));
    for literal in [huge_int.as_str(), "1e999", "-1e999"] {
        let message = lowering_refusal(&float_directive_sdl(literal));
        assert!(message.contains("finite"), "literal {literal}: {message}");
    }
}

#[test]
fn float_default_errors_name_the_position_they_came_from() {
    let huge = format!("1{}", "0".repeat(400));
    let cases = [
        (
            format!("type Query {{ f(x: Float = {huge}): Boolean }}"),
            "field argument",
        ),
        (
            format!("input I {{ x: Float = {huge} }} type Query {{ ok: Boolean }}"),
            "field",
        ),
        (float_directive_sdl(&huge), "directive"),
    ];
    for (sdl, area_expected) in cases {
        match lower_schema_sdl(&sdl) {
            Err(WesleyError::LoweringError { message, area }) => {
                assert_eq!(area, area_expected, "{message}");
                let phrase = match area_expected {
                    "field argument" => "field argument",
                    "field" => "input field",
                    _ => "directive argument",
                };
                assert!(
                    message.contains(phrase),
                    "expected '{phrase}' in: {message}"
                );
            }
            other => panic!("expected a lowering error, got {other:?}"),
        }
    }
}

#[test]
fn signed_zero_is_preserved_in_float_defaults() {
    for literal in ["-0", "-0.0", "-0e0"] {
        let value = directive_default_json(literal);
        assert_eq!(
            value.as_f64().map(f64::is_sign_negative),
            Some(true),
            "{literal}"
        );
        assert_eq!(
            to_canonical_json(&value).ok().as_deref(),
            Some("-0.0"),
            "{literal}"
        );
    }
    for literal in ["0", "0.0"] {
        let value = directive_default_json(literal);
        assert_eq!(
            to_canonical_json(&value).ok().as_deref(),
            Some("0.0"),
            "{literal}"
        );
    }
    assert_ne!(
        compute_registry_hash(&float_directive_ir("-0")).ok(),
        compute_registry_hash(&float_directive_ir("0")).ok()
    );
}

#[test]
fn int_and_custom_scalar_defaults_are_unaffected() {
    let ir = lower(
        r#"
        scalar Big
        input I { n: Int = 7  big: Big = 99999999999999999999  wide: Big = 9223372036854775808 }
        type Query { f(n: Int = -3, b: Big = 123456789012345678901234567890): Boolean }
        "#,
    );
    let json = to_canonical_json(&ir).unwrap_or_default();
    assert!(json.contains("\"defaultValue\":7"), "{json}");
    assert!(json.contains("\"defaultValue\":-3"), "{json}");
    assert!(
        json.contains("\"defaultValue\":\"99999999999999999999\""),
        "{json}"
    );
    assert!(
        json.contains("\"defaultValue\":9223372036854775808"),
        "{json}"
    );
    assert!(
        json.contains("\"defaultValue\":\"123456789012345678901234567890\""),
        "{json}"
    );
}
