//! Holmes probes for Baker Street case wesley-pr1104-r6. Not a maintained test.
//! Each probe prints what it observed; assertions state the contract expected.

use wesley_core::{
    compute_content_hash, list_schema_operations_sdl, lower_schema_sdl, normalize_schema_sdl,
};

fn ops(sdl: &str) -> Vec<String> {
    let mut lines = list_schema_operations_sdl(sdl)
        .unwrap_or_else(|error| panic!("ops {error:?}\n{sdl}"))
        .into_iter()
        .map(|op| format!("{:?} {}.{}", op.operation_type, op.root_type_name, op.field_name))
        .collect::<Vec<_>>();
    lines.sort();
    lines
}

fn show(label: &str, sdl: &str) -> Result<String, String> {
    let result = normalize_schema_sdl(sdl).map_err(|error| format!("{error:?}"));
    println!("=== {label}\n--- source\n{sdl}\n--- result\n{result:#?}\n");
    result
}

#[test]
fn p01_readme_listing_3_gives_listing_4() {
    let listing3 = "schema { query: Storefront }\n\
extend schema { mutation: Checkout }\n\
type Storefront { product(id: ID!): String }\n\
type Checkout { pay(order: ID!): Boolean! }\n\
type Mutation { legacy: Boolean }\n";
    let listing4 = "schema {\n  query: Storefront\n  mutation: Checkout\n}\n\ntype Checkout {\n  pay(order: ID!): Boolean!\n}\n\ntype Mutation {\n  legacy: Boolean\n}\n\ntype Storefront {\n  product(id: ID!): String\n}";
    assert_eq!(show("p01", listing3), Ok(listing4.to_string()));
}

#[test]
fn p02_repeated_directive_extension_before_definition() {
    let sdl = "directive @tag(name: String) repeatable on SCHEMA\n\
extend schema @tag(name: \"b\")\n\
schema @tag(name: \"a\") { query: Query }\n\
type Query { health: String! }\n";
    let rendered = show("p02", sdl).expect("normalizes");
    let original = lower_schema_sdl(sdl).expect("lowers");
    let re = lower_schema_sdl(&rendered).expect("re-lowers");
    println!("p02 ir equal after re-lowering: {}", re == original);
    println!(
        "p02 schemaDirectives original {:?}\n re {:?}",
        serde_json::to_string(&original.schema_directives).ok(),
        serde_json::to_string(&re.schema_directives).ok()
    );
    assert_eq!(normalize_schema_sdl(&rendered), Ok(rendered));
}

#[test]
fn p03_empty_description_versus_none() {
    let none = "schema { query: Query }\ntype Query { a: Int }\n";
    let empty = "\"\" schema { query: Query }\ntype Query { a: Int }\n";
    let n = show("p03 none", none).expect("normalizes");
    let e = show("p03 empty", empty).expect("normalizes");
    assert_ne!(n, e);
    assert_eq!(normalize_schema_sdl(&e), Ok(e));
}

#[test]
fn p04_mutation_type_only_from_extension_beside_explicit_query() {
    let sdl = "schema { query: Query }\ntype Query { a: Int }\nextend type Mutation { m: Int }\n";
    let rendered = show("p04", sdl).expect("normalizes");
    assert_eq!(ops(&rendered), ops(sdl));
    assert_eq!(normalize_schema_sdl(&rendered), Ok(rendered));
}

#[test]
fn p05_numbers_and_strings_in_schema_directive_arguments() {
    let sdl = "extend schema @wes_cfg(a: 1e2, b: -0, c: -0.0, d: 0.0, e: \"\\u0001\\u007f\u{2028}\u{1F389}\", f: \"\"\"x \\\"\"\" y\"\"\", g: -99999999999999999999, h: 18446744073709551615, i: true, j: null)\ntype Query { a: Int }\n";
    let rendered = show("p05", sdl).expect("normalizes");
    assert_eq!(normalize_schema_sdl(&rendered), Ok(rendered.clone()));
    assert_eq!(lower_schema_sdl(&rendered), lower_schema_sdl(sdl));
}

#[test]
fn p06_infinite_float_and_variable() {
    let _ = show(
        "p06 inf",
        "extend schema @wes_cfg(a: 1e400)\ntype Query { a: Int }\n",
    );
    let _ = show(
        "p06 var",
        "extend schema @wes_cfg(a: $v)\ntype Query { a: Int }\n",
    );
}

#[test]
fn p07_brace_less_definition_with_extension_bindings() {
    let with_mutation = "directive @a on SCHEMA\nschema @a\nextend schema { query: Query }\ntype Query { q: Int }\ntype Mutation { m: Int }\n";
    let r1 = show("p07 decoy mutation", with_mutation).expect("normalizes");
    assert_eq!(ops(&r1), ops(with_mutation));
    assert_eq!(normalize_schema_sdl(&r1), Ok(r1));

    let plain = "directive @a on SCHEMA\nschema @a\nextend schema { query: Query }\ntype Query { q: Int }\n";
    let r2 = show("p07 plain", plain).expect("normalizes");
    assert_eq!(ops(&r2), ops(plain));
    assert_eq!(normalize_schema_sdl(&r2), Ok(r2));

    let described = "directive @a on SCHEMA\n\"d\" schema @a\nextend schema { query: Query }\ntype Query { q: Int }\n";
    let r3 = show("p07 described", described).expect("normalizes");
    assert_eq!(ops(&r3), ops(described));
    assert_eq!(normalize_schema_sdl(&r3), Ok(r3));
}

#[test]
fn p08_accepted_pairing_count() {
    const TYPES: [&str; 8] = [
        "Tier", "[Tier]", "[Tier!]!", "[[Tier]]", "Plan", "[Plan!]", "[[Plan]]", "Anything",
    ];
    const VALUES: [&str; 22] = [
        "\"PAID\"", "[\"PAID\"]", "{ tier: \"PAID\" }", "99999999999999999999",
        "\"99999999999999999999\"", "7", "PAID", "[PAID]", "[FREE, PAID]", "[[PAID]]",
        "[[FREE], [PAID]]", "null", "[]", "[null]", "{ tier: PAID }", "[{ tier: PAID }]",
        "[[{ tier: PAID }]]", "{ allowed: FREE }", "{ allowed: [FREE, PAID] }",
        "{ fallback: { allowed: PAID, tier: FREE } }", "{ others: { tier: PAID } }",
        "{ others: [{ allowed: FREE }, { tier: PAID }] }",
    ];
    let mut accepted = 0;
    for t in TYPES {
        for v in VALUES {
            let sdl = format!(
                "scalar Anything\nenum Tier {{ FREE PAID }}\ninput Plan {{ allowed: [Tier!], fallback: Plan, others: [Plan!], tier: Tier }}\ndirective @plan(value: {t}) on SCHEMA\nextend schema @plan(value: {v})\ntype Query {{ health: String! }}\n"
            );
            if lower_schema_sdl(&sdl).is_ok() {
                accepted += 1;
            }
        }
    }
    println!("p08 accepted pairings: {accepted} of {}", TYPES.len() * VALUES.len());
}

#[test]
fn p09_description_with_bom_and_unicode_space() {
    for text in ["a\u{FEFF}b", "\u{FEFF}lead", "x\u{00A0}\n\u{00A0}y", "a\n\u{3000}b"] {
        let literal = serde_json::Value::from(text).to_string();
        let sdl = format!("{literal} schema {{ query: Query }}\ntype Query {{ a: Int }}\n");
        let r = show("p09", &sdl).expect("normalizes");
        assert_eq!(normalize_schema_sdl(&r), Ok(r.clone()), "{text:?}");
    }
}

#[test]
fn p10_hash_of_implicit_equivalents() {
    let a = normalize_schema_sdl("type Query { a: Int }\ntype Subscription { s: Int }\n").expect("a");
    let b = normalize_schema_sdl(
        "type Query { a: Int }\ntype Subscription { s: Int }\nextend schema { subscription: Subscription query: Query }\n",
    )
    .expect("b");
    assert_eq!(compute_content_hash(&a), compute_content_hash(&b));
}
