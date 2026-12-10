//! Decision-checker probe, wesley-pr1101-r1. Assertions encode claims made in
//! proposed repair wording (W-R-2b, W-R-3a, W-R-3b, W-R-4) so each is checked
//! by execution at head 3e3f045c.

use wesley_core::{WesleyError, compute_registry_hash, lower_schema_sdl, normalize_schema_sdl};

fn dd(sdl_default: &str) -> String {
    format!("directive @d(a: Float = {sdl_default}) on FIELD_DEFINITION type Query {{ ok: Boolean }}")
}

fn same(int_form: &str, dec_form: &str) -> bool {
    let a = lower_schema_sdl(&dd(int_form)).expect("int form lowers");
    let b = lower_schema_sdl(&dd(dec_form)).expect("dec form lowers");
    println!(
        "CHECK {int_form} vs {dec_form}: int={:?} dec={:?}",
        a.directive_definitions[0].arguments[0].default_value,
        b.directive_definitions[0].arguments[0].default_value
    );
    a == b && compute_registry_hash(&a).ok() == compute_registry_hash(&b).ok()
}

#[test]
fn w_r_3b_neg_zero_matches_decimal_form() {
    assert!(same("-0", "-0.0"));
}

#[test]
fn w_r_3b_above_2_pow_53_matches_decimal_form() {
    assert!(same("9007199254740993", "9007199254740993.0"));
}

#[test]
fn w_r_3a_outside_i64_matches_decimal_form() {
    assert!(same("9223372036854775808", "9223372036854775808.0"));
    assert!(same("-9223372036854775809", "-9223372036854775809.0"));
    assert!(same("18446744073709551616", "18446744073709551616.0"));
}

#[test]
fn w_r_2b_normalized_sdl_changes_for_in_range_integer_form() {
    let n = normalize_schema_sdl("type Query { q(a: Float = 1): Boolean }").expect("normalizes");
    println!("CHECK normalized: {n}");
    assert!(n.contains("Float = 1.0"));
}

#[test]
fn w_r_4_int_range_checked_only_on_directive_definitions() {
    let dir = lower_schema_sdl("directive @d(a: Int = 2147483648) on FIELD_DEFINITION type Query { ok: Boolean }");
    println!("CHECK directive Int 2^31: {dir:?}");
    assert!(matches!(dir, Err(WesleyError::LoweringError { .. })));
    let arg = lower_schema_sdl("type Query { q(a: Int = 2147483648): Boolean }");
    assert!(arg.is_ok(), "field-arg Int 2^31: {arg:?}");
    let input = lower_schema_sdl("input I { f: Int = 9223372036854775808 } type Query { q(i: I): Boolean }");
    assert!(input.is_ok(), "input-field Int 2^63: {input:?}");
    let root = lower_schema_sdl("schema { query: Q } type Q { q(a: Int = 2147483648): Boolean }");
    println!("CHECK root-op Int 2^31 ok={}", root.is_ok());
}

#[test]
fn w_r_3a_non_finite_refused_on_all_three_positions() {
    let big = format!("1{}", "0".repeat(400));
    for sdl in [
        dd(&big),
        format!("type Query {{ q(a: Float = {big}): Boolean }}"),
        format!("input I {{ f: Float = {big} }} type Query {{ q(i: I): Boolean }}"),
    ] {
        let r = lower_schema_sdl(&sdl);
        assert!(matches!(r, Err(WesleyError::LoweringError { .. })), "{r:?}");
    }
}
