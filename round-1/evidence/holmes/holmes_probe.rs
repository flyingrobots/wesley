//! Holmes probe (case wesley-pr1101-r1). Prints lowered default values,
//! canonical JSON fragments and registry hashes for several Float default
//! spellings. Run with --nocapture; compare base and head output.

use wesley_core::{compute_registry_hash, lower_schema_sdl, to_canonical_json};

fn show(label: &str, sdl: &str) {
    match lower_schema_sdl(sdl) {
        Ok(ir) => {
            let mut defaults = Vec::new();
            for d in &ir.directive_definitions {
                for a in &d.arguments {
                    defaults.push(format!("@{}.{}={}", d.name, a.name, serde_json::to_string(&a.default_value).unwrap()));
                }
            }
            for t in &ir.types {
                for f in &t.fields {
                    if let Some(v) = &f.default_value {
                        defaults.push(format!("{}.{}={}", t.name, f.name, serde_json::to_string(v).unwrap()));
                    }
                    if !f.directives.is_empty() {
                        defaults.push(format!("{}.{} directives={}", t.name, f.name, serde_json::to_string(&f.directives).unwrap()));
                    }
                    for a in &f.arguments {
                        defaults.push(format!("{}.{}({})={}", t.name, f.name, a.name, serde_json::to_string(&a.default_value).unwrap()));
                    }
                }
            }
            let canon = to_canonical_json(&ir).unwrap();
            println!("PROBE {label}: defaults={defaults:?}");
            println!("PROBE {label}: canon_len={} hash={}", canon.len(), compute_registry_hash(&ir).unwrap());
        }
        Err(e) => println!("PROBE {label}: ERROR {e:?}"),
    }
}

#[test]
fn holmes_probe() {
    show("small_int_form", "directive @d(a: Float = 1, b: [Float] = [1, 2], z: Float = 0) on FIELD_DEFINITION type Query { ok(x: Float = 1): Boolean } input R { max: Float = 1 }");
    show("small_dec_form", "directive @d(a: Float = 1.0, b: [Float] = [1.0, 2.0], z: Float = 0.0) on FIELD_DEFINITION type Query { ok(x: Float = 1.0): Boolean } input R { max: Float = 1.0 }");
    show("neg_zero_int", "directive @d(a: Float = -0) on FIELD_DEFINITION type Query { ok: Boolean }");
    show("above_2_53_int", "directive @d(a: Float = 9007199254740993) on FIELD_DEFINITION type Query { ok: Boolean }");
    show("nested_obj_int", "input R { max: Float } type Query { ok(r: R = {max: 18446744073709551616}): Boolean }");
    show("nested_obj_dec", "input R { max: Float } type Query { ok(r: R = {max: 18446744073709551616.0}): Boolean }");
    show("list_obj_int", "input R { max: [Float] } type Query { ok(r: [R] = [{max: [18446744073709551616]}]): Boolean }");
    show("usage_int", "directive @d(a: Float) on FIELD_DEFINITION type Query { ok: Boolean @d(a: 18446744073709551616) }");
    show("usage_dec", "directive @d(a: Float) on FIELD_DEFINITION type Query { ok: Boolean @d(a: 18446744073709551616.0) }");
    show("single_as_list_int", "directive @d(a: [Float] = 18446744073709551616) on FIELD_DEFINITION type Query { ok: Boolean }");
    show("single_as_list_dec", "directive @d(a: [Float] = 18446744073709551616.0) on FIELD_DEFINITION type Query { ok: Boolean }");
    show("nonfinite_field_arg", &format!("type Query {{ ok(x: Float = 1{}): Boolean }}", "0".repeat(400)));
    show("int_field_arg_big", "type Query { ok(x: Int = 9223372036854775808): Boolean }");
    show("int_input_field_big", "input R { n: Int = 2147483648 } type Query { ok(r: R): Boolean }");
}
