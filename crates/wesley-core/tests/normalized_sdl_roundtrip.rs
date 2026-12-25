//! Regression tests for `flyingrobots/wesley#1133`:
//! - Descriptions on types, fields, arguments, and directive definitions round-trip
//!   through `normalize_schema_sdl` as a fixed point without collisions or loss.
//! - Nested enum values inside input-object directive arguments (including single-object
//!   coercion for list-typed inputs) preserve their enum spelling instead of being
//!   quoted as strings, and invalid empty-string defaults do not emit unparseable SDL.

use wesley_core::{lower_schema_sdl, normalize_schema_sdl};

const DESCRIPTION_CASES: [(&str, &str); 8] = [
    ("trailing_quote", "The API we call \"storefront\""),
    ("trailing_backslash", "ends with \\"),
    ("indented_later_line", "Heading\n  - item one\n  - item two"),
    ("leading_blank_line", "\nbody line"),
    ("trailing_blank_line", "body line\n"),
    ("carriage_return", "first\rsecond"),
    ("triple_quotes", "contains \"\"\" inside"),
    ("escaped_triple_quotes", r#"contains \"\"\" inside"#),
];

fn assert_site_roundtrips(site: &str, build_sdl: impl Fn(&str) -> String) {
    let mut normalized_outputs = std::collections::BTreeSet::new();
    for (name, desc) in DESCRIPTION_CASES {
        let quoted = serde_json::Value::from(desc).to_string();
        let sdl = build_sdl(&quoted);
        let ir_before = lower_schema_sdl(&sdl)
            .unwrap_or_else(|err| panic!("{site}/{name}: initial lower failed: {err}\n{sdl}"));
        let once = normalize_schema_sdl(&sdl)
            .unwrap_or_else(|err| panic!("{site}/{name}: first normalize failed: {err}\n{sdl}"));
        let twice = normalize_schema_sdl(&once)
            .unwrap_or_else(|err| panic!("{site}/{name}: second normalize failed: {err}\n{once}"));
        assert_eq!(
            once, twice,
            "{site}/{name}: normalized SDL is not a fixed point"
        );
        assert!(
            normalized_outputs.insert(once.clone()),
            "{site}/{name}: distinct description collided in normalized SDL"
        );
        let ir_after = lower_schema_sdl(&once).unwrap_or_else(|err| {
            panic!("{site}/{name}: normalized SDL failed lower: {err}\n{once}")
        });
        assert_eq!(
            ir_before, ir_after,
            "{site}/{name}: IR changed after normalize"
        );
    }
}

#[test]
fn descriptions_roundtrip_at_each_site_below_schema_level() {
    assert_site_roundtrips("directive_def", |q| {
        format!("{q}\ndirective @meta on OBJECT\ntype Query {{ ok: Boolean }}\n")
    });
    assert_site_roundtrips("directive_arg", |q| {
        format!("directive @meta({q} a: Int) on OBJECT\ntype Query {{ ok: Boolean }}\n")
    });
    assert_site_roundtrips("type_def", |q| {
        format!("{q}\ntype Query {{ ok: Boolean }}\n")
    });
    assert_site_roundtrips("field_def", |q| {
        format!("type Query {{\n  {q}\n  ok: Boolean\n}}\n")
    });
    assert_site_roundtrips("field_arg", |q| {
        format!("type Query {{\n  f({q} a: Int): Boolean\n}}\n")
    });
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

#[test]
fn single_object_coerced_to_list_preserves_nested_enum_token() {
    let sdl = r#"
enum E {
  X
  Y
}

input I {
  e: E!
}

directive @c(i: [I!]!) on OBJECT

type Query @c(i: { e: X }) {
  ok: Boolean
}
"#;
    let ir_before = lower_schema_sdl(sdl).expect("initial lower");
    let normalized = normalize_schema_sdl(sdl).expect("normalize");
    assert!(
        normalized.contains("@c(i: { e: X })"),
        "expected unquoted enum token X in coerced list input, got:\n{normalized}"
    );
    let ir_after = lower_schema_sdl(&normalized).expect("lower normalized SDL");
    assert_eq!(ir_before, ir_after);
}

#[test]
fn empty_string_nested_enum_default_does_not_emit_blank_token() {
    let sdl = r#"
enum E {
  X
}

input I {
  e: E
}

type Query {
  f(i: I = { e: "" }): Int
}
"#;
    let normalized = normalize_schema_sdl(sdl).expect("normalize");
    assert!(
        normalized.contains(r#"{ e: "" }"#),
        "expected quoted empty string rather than blank enum token, got:\n{normalized}"
    );
    let _ = lower_schema_sdl(&normalized).expect("re-lower normalized SDL");
}
