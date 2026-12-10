//! The numerical ruling for GraphQL `Float` literals (flyingrobots/wesley#1031).
//!
//! Oracle: the owner's literal table in the delegation contract, which names the
//! accepted and refused spellings of a `Float` (finite binary64). Each `#[test]`
//! checks one row group of that table through the public lowering entry point.

use wesley_core::{
    WesleyError, WesleyIR, lower_schema_sdl, normalize_schema_sdl, to_canonical_json,
};

fn sdl_with_directive_default(default: &str) -> String {
    format!("directive @f(x: Float = {default}) on FIELD_DEFINITION type Query {{ ok: Boolean }}")
}

fn lower(sdl: &str) -> WesleyIR {
    match lower_schema_sdl(sdl) {
        Ok(ir) => ir,
        Err(error) => panic!("schema should lower, got {error:?}"),
    }
}

fn directive_default(default: &str) -> serde_json::Value {
    lower(&sdl_with_directive_default(default)).directive_definitions[0].arguments[0]
        .default_value
        .clone()
        .unwrap_or(serde_json::Value::Null)
}

/// The message of a refusal raised by the directive-definition default path.
fn refusal_message(default: &str) -> String {
    match lower_schema_sdl(&sdl_with_directive_default(default)) {
        Err(WesleyError::LoweringError { message, .. }) => message,
        other => panic!("expected `{default}` to be refused, got {other:?}"),
    }
}

#[test]
fn integral_spellings_that_lose_precision_are_refused() {
    // Oracle: the ruling row "9007199254740993, 9007199254740993.0, 9007199254740993e0:
    // refuse: precision loss". Also 1e300: integral, and not exactly an f64.
    for default in [
        "9007199254740993",
        "9007199254740993.0",
        "9007199254740993e0",
        "1e300",
    ] {
        let message = refusal_message(default);
        assert!(
            message.contains("exactly"),
            "`{default}` refused for the wrong reason: {message}"
        );
    }
}

#[test]
fn integral_spellings_of_an_exact_f64_are_accepted_identically() {
    // Oracle: the ruling row "9007199254740992.0: accept exactly", and "1, 1.0, 1e0:
    // identical canonical value".
    let expected = serde_json::Value::from(9_007_199_254_740_992.0_f64);
    for default in [
        "9007199254740992",
        "9007199254740992.0",
        "9007199254740992e0",
    ] {
        assert_eq!(directive_default(default), expected, "`{default}`");
    }
}

#[test]
fn ordinary_fractions_are_correctly_rounded() {
    // Oracle: the ruling row "0.1: correctly rounded binary64". The expected value is
    // the binary64 nearest to 0.1, which Rust's parser produces by IEEE rounding.
    assert_eq!(directive_default("0.1").as_f64(), Some(0.1_f64));
    assert_eq!(directive_default("1.5").as_f64(), Some(1.5_f64));
}

#[test]
fn nonzero_values_that_underflow_to_zero_are_refused() {
    // Oracle: the ruling row "1e-400: refuse: nonzero-to-zero underflow".
    for default in ["1e-400", "-1e-400", "0.0000001e-400"] {
        let _ = refusal_message(default);
    }
}

#[test]
fn values_that_overflow_are_refused() {
    // Oracle: the ruling row "1e400: refuse: overflow".
    for default in ["1e400", "-1e400", "1.5e400"] {
        let _ = refusal_message(default);
    }
}

#[test]
fn subnormal_literals_are_accepted_and_correctly_rounded() {
    // Oracle: the ruling row "5e-324: accept: correctly rounded subnormal". The
    // smallest positive subnormal binary64 is the bit pattern 1.
    let smallest = f64::from_bits(1);
    assert_eq!(directive_default("5e-324").as_f64(), Some(smallest));
    assert_eq!(directive_default("2.5e-324").as_f64(), Some(smallest));
}

#[test]
fn signed_zero_is_preserved() {
    // Oracle: the ruling row "-0.0: preserve signed zero".
    let negative = directive_default("-0.0").as_f64().expect("a number");
    assert!(negative.is_sign_negative() && negative == 0.0);
}

#[test]
fn non_finite_names_are_refused_as_float_defaults() {
    // Oracle: the ruling row "NaN, Infinity: refuse". GraphQL has no such literal, so
    // a Float default written as a name must be refused rather than stored as text.
    for default in ["NaN", "Infinity"] {
        let _ = refusal_message(default);
    }
}

#[test]
fn float_defaults_round_trip_through_normalized_sdl() {
    // Oracle: the ruling requirement that canonical serialization round-trips through
    // the accepted literal domain. Normalize, then lower the normalized text again: the
    // canonical bytes must be unchanged. The inputs are accepted literals whose
    // shortest decimal spelling is not exact, so the formatter must not emit it.
    for default in [
        "1152921504606846976",
        "18446744073709551616",
        "0.1",
        "5e-324",
        "-0.0",
    ] {
        let original = sdl_with_directive_default(default);
        let normalized = normalize_schema_sdl(&original)
            .unwrap_or_else(|error| panic!("`{default}` should normalize: {error:?}"));
        let relowered = lower(&normalized);
        assert_eq!(
            to_canonical_json(&lower(&original).directive_definitions).ok(),
            to_canonical_json(&relowered.directive_definitions).ok(),
            "`{default}` changed meaning through normalized text:\n{normalized}"
        );
    }
}
