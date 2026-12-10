//! M-A-6: normalized SDL output for integer-form Float defaults, base vs head.
use wesley_core::{lower_schema_sdl, normalize_schema_sdl};

#[test]
fn m_a_6_normalize_integer_form_float_defaults() {
    for sdl in [
        "type Query { q(a: Float = 1): Boolean }",
        "type Query { q(a: Float = 18446744073709551616): Boolean }",
    ] {
        match normalize_schema_sdl(sdl) {
            Ok(out) => {
                let line = out.lines().find(|l| l.contains("q(")).unwrap_or("").to_string();
                let relower = lower_schema_sdl(&out).map(|_| "relowers").unwrap_or_else(|_| "RELOWER-FAILS");
                println!("PROBE M-A-6 {sdl:?} -> {line:?} ({relower})");
            }
            Err(e) => println!("PROBE M-A-6 {sdl:?} -> ERR {e:?}"),
        }
    }
}
