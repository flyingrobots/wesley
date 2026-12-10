//! Moriarty probes, case wesley-pr1104-r6. Untracked; not part of the subject.

use wesley_core::{list_schema_operations_sdl, lower_schema_sdl, normalize_schema_sdl};

fn ops(sdl: &str) -> Vec<String> {
    let mut lines = list_schema_operations_sdl(sdl)
        .unwrap_or_else(|error| panic!("ops: {error:?}\n{sdl}"))
        .into_iter()
        .map(|o| format!("{:?} {}.{}", o.operation_type, o.root_type_name, o.field_name))
        .collect::<Vec<_>>();
    lines.sort();
    lines
}

fn show(label: &str, sdl: &str) -> Result<String, String> {
    let result = normalize_schema_sdl(sdl).map_err(|e| format!("{e:?}"));
    eprintln!("=== {label}\n--- source\n{sdl}\n--- result\n{result:#?}");
    result
}

/// Normal form is a fixed point and keeps the root operations.
fn fixed_point(label: &str, sdl: &str) -> String {
    let once = show(label, sdl).expect("normalizes");
    let twice = normalize_schema_sdl(&once).expect("renormalizes");
    assert_eq!(twice, once, "{label}: not a fixed point");
    assert_eq!(ops(&once), ops(sdl), "{label}: operations changed");
    assert_eq!(
        lower_schema_sdl(&once).expect("lower once"),
        lower_schema_sdl(sdl).expect("lower src"),
        "{label}: IR changed"
    );
    once
}

#[test]
fn m_a_1_readme_listing_3_gives_listing_4() {
    let listing_3 = "schema { query: Storefront }\nextend schema { mutation: Checkout }\ntype Storefront { product(id: ID!): String }\ntype Checkout { pay(order: ID!): Boolean! }\ntype Mutation { legacy: Boolean }\n";
    let listing_4 = "schema {\n  query: Storefront\n  mutation: Checkout\n}\n\ntype Checkout {\n  pay(order: ID!): Boolean!\n}\n\ntype Mutation {\n  legacy: Boolean\n}\n\ntype Storefront {\n  product(id: ID!): String\n}";
    let out = fixed_point("readme", listing_3);
    assert_eq!(out.trim_end(), listing_4);
}

#[test]
fn m_a_2_empty_description_is_distinct_from_none() {
    let none = fixed_point("no description", "schema { query: Query }\ntype Query { a: Int }");
    let empty = fixed_point("empty description", "\"\" schema { query: Query }\ntype Query { a: Int }");
    let blank_block = fixed_point(
        "blank block description",
        "\"\"\"   \n   \"\"\" schema { query: Query }\ntype Query { a: Int }",
    );
    eprintln!("none={none:?}\nempty={empty:?}\nblank_block={blank_block:?}");
    assert_ne!(none, empty, "empty description erased");
    assert_eq!(empty, blank_block, "two spellings of the empty description differ");
}

#[test]
fn m_a_3_orphan_root_type_extension() {
    // An object type known only through an extension still counts as a default root name.
    fixed_point(
        "orphan subscription extension, explicit query only",
        "schema { query: Query }\ntype Query { a: Int }\nextend type Subscription { s: Int }",
    );
    fixed_point(
        "orphan mutation extension, implicit",
        "type Query { a: Int }\nextend type Mutation { m: Int }",
    );
}

#[test]
fn m_a_4_extension_before_definition_and_non_object_default_names() {
    fixed_point(
        "extension first",
        "extend schema { mutation: M }\nschema { query: Q }\ntype Q { q: Int }\ntype M { m: Int }\ntype Mutation { x: Int }",
    );
    let scalar_named = fixed_point(
        "scalar named Mutation",
        "schema { query: Query }\ntype Query { a: Mutation }\nscalar Mutation",
    );
    assert!(!scalar_named.contains("schema {"), "{scalar_named}");
}

#[test]
fn m_a_5_directive_literal_spellings() {
    let decl = "directive @wes_x(v: String) on SCHEMA\n";
    let block = fixed_point(
        "block string arg",
        &format!("{decl}schema @wes_x(v: \"\"\"a\n  b\"\"\") {{ query: Query }}\ntype Query {{ a: Int }}"),
    );
    let quoted = fixed_point(
        "quoted string arg",
        &format!("{decl}schema @wes_x(v: \"a\\nb\") {{ query: Query }}\ntype Query {{ a: Int }}"),
    );
    assert_eq!(block, quoted, "one string value, two normal forms");
    // Undeclared wes_ directive: enum vs string vs number kinds, comments, commas.
    let a = fixed_point(
        "undeclared, mixed kinds",
        "extend schema @wes_y(b: [1, # c\n 2.50, X, \"X\", null, true], a: { z: 1, y: [] })\ntype Query { a: Int }",
    );
    assert!(a.contains("@wes_y(a: { y: [], z: 1 }, b: [1, 2.5, X, \"X\", null, true])"), "{a}");
    let floats = fixed_point(
        "floats",
        "extend schema @wes_y(a: 1e2, b: -0, c: 0.1, d: 1.0)\ntype Query { a: Int }",
    );
    eprintln!("floats: {floats}");
}

fn nested(depth: usize) -> String {
    format!(
        "extend schema @wes_deep(v: {}1{})\ntype Query {{ a: Int }}",
        "[".repeat(depth),
        "]".repeat(depth)
    )
}

#[test]
fn m_a_6_depth_far_past_the_bound_is_an_error_not_a_crash() {
    for depth in [65, 300, 490, 499, 500, 501, 2000] {
        let r = normalize_schema_sdl(&nested(depth));
        eprintln!("depth {depth}: {:?}", r.as_ref().map(|_| "ok").map_err(|e| format!("{e:?}")));
        assert!(r.is_err(), "depth {depth} accepted");
    }
}

#[test]
fn m_a_8_repeats_reach_the_speller_past_lowering() {
    // Declared directive, custom scalar argument: lowering keeps the last value.
    let scalar = "scalar JSON\ndirective @d(v: JSON) on SCHEMA\ntype Query { a: Int }\n";
    let nested_dup = format!("{scalar}extend schema @d(v: [{{ k: [{{ a: 1, a: 2 }}] }}])");
    assert!(lower_schema_sdl(&nested_dup).is_ok(), "lowering refused nested repeat");
    let r = show("nested repeat in custom scalar literal", &nested_dup);
    assert!(r.is_err(), "nested repeated field accepted");
    // Brace-less schema definition: lowering accepts, normalizer refuses.
    let braceless = "schema @wes_a\ntype Query { a: Int }";
    assert!(lower_schema_sdl(braceless).is_ok());
    assert!(show("brace-less", braceless).is_err());
    // Brace-less plus an extension binding is accepted.
    fixed_point(
        "brace-less with extension binding",
        "schema @wes_a\nextend schema { query: Query }\ntype Query { a: Int }\ntype Mutation { m: Int }",
    );
}

#[test]
fn m_a_7_described_implicit_root_schema_keeps_extension_directives() {
    let out = fixed_point(
        "description, implicit roots, directives on extension",
        "\"d\" schema { query: Query mutation: Mutation }\nextend schema @wes_a\ntype Query { a: Int }\ntype Mutation { m: Int }",
    );
    assert!(out.starts_with("\"\"\"d\"\"\"\nschema @wes_a {"), "{out}");
}
