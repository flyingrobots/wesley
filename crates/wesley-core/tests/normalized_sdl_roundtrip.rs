//! Regression tests for `flyingrobots/wesley#1133`:
//! - Descriptions on types, fields, and directive definitions round-trip through
//!   `normalize_schema_sdl` as a fixed point without collisions or unparseable syntax.
//! - Nested enum values inside input-object directive arguments preserve their enum
//!   spelling instead of being quoted as strings.

use wesley_core::{lower_schema_sdl, normalize_schema_sdl};

#[test]
fn descriptions_below_schema_level_roundtrip_as_fixed_point() {
    let cases = [
        ("trailing_quote", "The API we call \"storefront\""),
        ("trailing_backslash", "ends with \\"),
        ("indented_later_line", "Heading\n  - item one\n  - item two"),
        ("leading_blank_line", "\nbody line"),
        ("trailing_blank_line", "body line\n"),
        ("carriage_return", "first\rsecond"),
        ("triple_quotes", "contains \"\"\" inside"),
        ("escaped_triple_quotes", r#"contains \"\"\" inside"#),
    ];

    let mut normalized_outputs = std::collections::BTreeSet::new();
    for (name, desc) in cases {
        let quoted = serde_json::Value::from(desc).to_string();
        let sdl = format!(
            "{quoted}\ndirective @meta on OBJECT\n\n{quoted}\ntype Query {{\n  {quoted}\n  ok: Boolean\n}}\n"
        );
        let once = normalize_schema_sdl(&sdl)
            .unwrap_or_else(|err| panic!("{name}: first normalize failed: {err}\nsdl:\n{sdl}"));
        let twice = normalize_schema_sdl(&once)
            .unwrap_or_else(|err| panic!("{name}: second normalize failed: {err}\nonce:\n{once}"));
        assert_eq!(once, twice, "{name}: normalized SDL is not a fixed point");
        assert!(
            normalized_outputs.insert(once.clone()),
            "{name}: distinct description collided in normalized SDL"
        );
        // Must remain lowerable.
        lower_schema_sdl(&once)
            .unwrap_or_else(|err| panic!("{name}: normalized SDL failed lowering: {err}\n{once}"));
    }
}

#[test]
fn nested_enum_in_input_object_directive_arg_preserves_enum_token() {
    let sdl = r#"
enum E {
  X
  Y
}

input I {
  e: E!
}

directive @c(i: I!) on OBJECT

type Query @c(i: { e: X }) {
  ok: Boolean
}
"#;
    let ir_before = lower_schema_sdl(sdl).expect("initial lower");
    let normalized = normalize_schema_sdl(sdl).expect("normalize");
    assert!(
        normalized.contains("@c(i: { e: X })"),
        "expected unquoted enum token X in normalized SDL, got:\n{normalized}"
    );
    let ir_after = lower_schema_sdl(&normalized).expect("lower normalized SDL");
    assert_eq!(ir_before, ir_after);
}
