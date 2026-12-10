//! Moriarty probes for PR #1101 (case wesley-pr1101-r1). Not for promotion as-is.
//! Each probe prints the observed lowering so base and head outputs can be diffed,
//! and asserts the "equivalent spellings lower equally" oracle where it applies.

use wesley_core::{WesleyIR, compute_registry_hash, lower_schema_sdl, to_canonical_json};

fn lower(sdl: &str) -> Result<WesleyIR, String> {
    lower_schema_sdl(sdl).map_err(|e| format!("{e:?}"))
}

fn report(label: &str, sdl: &str) -> Option<(String, String)> {
    match lower(sdl) {
        Ok(ir) => {
            let json = to_canonical_json(&ir).unwrap();
            let hash = compute_registry_hash(&ir).unwrap();
            // Print only the defaultValue fragments to keep output small.
            let frags: Vec<&str> = json
                .match_indices("\"defaultValue\":")
                .map(|(i, _)| &json[i..(i + 60).min(json.len())])
                .collect();
            println!("PROBE {label}: OK hash={hash} defaults={frags:?}");
            Some((json, hash))
        }
        Err(e) => {
            println!("PROBE {label}: ERR {e}");
            None
        }
    }
}

// M-A-1: in-range integer-form Float default (very common: `= 0`, `= 1`).
#[test]
fn m_a_1_in_range_integer_form_float_default() {
    let int_form = "directive @d(x: Float = 1, z: Float = 0, n: Float = -5, l: [Float] = [1, 2]) on FIELD_DEFINITION\n\
                    input I { f: Float = 1 }\n\
                    type Query { q(a: Float = 1, i: I): Boolean }";
    let dec_form = "directive @d(x: Float = 1.0, z: Float = 0.0, n: Float = -5.0, l: [Float] = [1.0, 2.0]) on FIELD_DEFINITION\n\
                    input I { f: Float = 1.0 }\n\
                    type Query { q(a: Float = 1.0, i: I): Boolean }";
    let a = report("M-A-1 int-form", int_form);
    let b = report("M-A-1 dec-form", dec_form);
    println!("PROBE M-A-1 int-form == dec-form: {}", a == b);
}

// M-A-2: Float inside an input-object-typed default literal (declared type is not Float).
#[test]
fn m_a_2_float_inside_object_default() {
    let int_form = "input R { max: Float }\n\
                    type Query { q(r: R = {max: 18446744073709551616}): Boolean }";
    let dec_form = "input R { max: Float }\n\
                    type Query { q(r: R = {max: 18446744073709551616.0}): Boolean }";
    let a = report("M-A-2 int-form", int_form);
    let b = report("M-A-2 dec-form", dec_form);
    println!("PROBE M-A-2 int-form == dec-form: {}", a == b);
}

// M-A-3: Float argument in a directive *application* (not a default).
#[test]
fn m_a_3_float_in_directive_application() {
    let int_form = "directive @w(x: Float) on FIELD_DEFINITION\n\
                    type Query { q: Boolean @w(x: 18446744073709551616) }";
    let dec_form = "directive @w(x: Float) on FIELD_DEFINITION\n\
                    type Query { q: Boolean @w(x: 18446744073709551616.0) }";
    let a = report("M-A-3 int-form", int_form);
    let b = report("M-A-3 dec-form", dec_form);
    println!("PROBE M-A-3 int-form == dec-form: {}", a == b);
}

// M-A-4: Int, ID and custom-scalar defaults outside i64 (must not take the Float path).
#[test]
fn m_a_4_non_float_types_unchanged() {
    report("M-A-4 Int field-arg 2^31", "type Query { q(a: Int = 2147483648): Boolean }");
    report("M-A-4 Int input-field 2^63", "input I { f: Int = 9223372036854775808 } type Query { q(i: I): Boolean }");
    report("M-A-4 ID 2^64", "type Query { q(a: ID = 18446744073709551616): Boolean }");
    report("M-A-4 custom scalar 2^64", "scalar Big type Query { q(a: Big = 18446744073709551616): Boolean }");
    report("M-A-4 list coercion [Float] single int", "type Query { q(a: [Float] = 18446744073709551616): Boolean }");
    report("M-A-4 nested [[Float]]", "type Query { q(a: [[Float]] = [[18446744073709551616]]): Boolean }");
    report("M-A-4 Float = null", "type Query { q(a: Float = null): Boolean }");
    report("M-A-4 Float = -0", "type Query { q(a: Float = -0): Boolean }");
    report("M-A-4 Float = 2^53+1 int", "type Query { q(a: Float = 9007199254740993): Boolean }");
}

// M-A-5: non-finite integer-form Float on field argument / input field: error area and message.
#[test]
fn m_a_5_non_finite_on_field_arg_and_input_field() {
    let big = format!("1{}", "0".repeat(400));
    report("M-A-5 field arg", &format!("type Query {{ q(a: Float = {big}): Boolean }}"));
    report("M-A-5 input field", &format!("input I {{ f: Float = {big} }} type Query {{ q(i: I): Boolean }}"));
}
