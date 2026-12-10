//! Holmes exactness cross-check (case wesley-pr1101-r2). Reads HOLMES_EXACT,
//! lines "<integer> <ACCEPT|INEXACT|NONFINITE>" from an independent Python
//! oracle, lowers each as a Float directive default and compares outcomes.
use wesley_core::{WesleyError, lower_schema_sdl};

#[test]
#[ignore = "needs the HOLMES_EXACT oracle file; run with --ignored"]
fn holmes_r2_exact() {
    let path = std::env::var("HOLMES_EXACT").expect("HOLMES_EXACT");
    let text = std::fs::read_to_string(path).unwrap();
    let (mut checked, mut mismatches) = (0, 0);
    for line in text.lines() {
        let (lit, want) = line.split_once(' ').unwrap();
        let sdl = format!(
            "directive @f(x: Float = {lit}) on FIELD_DEFINITION type Query {{ ok: Boolean }}"
        );
        let got = match lower_schema_sdl(&sdl) {
            Ok(ir) => {
                let v = ir.directive_definitions[0].arguments[0]
                    .default_value
                    .clone()
                    .unwrap();
                let f = v.as_f64().unwrap();
                // Check the accepted value equals the literal's nearest f64.
                if Some(f) != lit.parse::<f64>().ok() {
                    "WRONGVALUE"
                } else {
                    "ACCEPT"
                }
            }
            Err(WesleyError::LoweringError { message, .. }) if message.contains("exactly") => {
                "INEXACT"
            }
            Err(WesleyError::LoweringError { message, .. }) if message.contains("not finite") => {
                "NONFINITE"
            }
            Err(e) => panic!("unexpected error for {lit}: {e:?}"),
        };
        checked += 1;
        if got != want {
            mismatches += 1;
            println!("MISMATCH {lit} want={want} got={got}");
        }
    }
    println!("EXACT checked={checked} mismatches={mismatches}");
    assert_eq!(mismatches, 0);
}
