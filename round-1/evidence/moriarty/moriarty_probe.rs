//! Moriarty scratch probe for case wesley-pr1104-r1. Not for merging.
//!
//! Prints, for each input: the first normal form, whether a second
//! normalization is byte-identical, whether root operations and the lowered IR
//! survive reading the normal form back, and the content hash.
//!
//! Run: cargo test --locked -p wesley-core --test moriarty_probe -- --nocapture --test-threads=1
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]

use wesley_core::{
    compute_content_hash, list_schema_operations_sdl, lower_schema_sdl, normalize_schema_sdl,
};

fn ops(sdl: &str) -> String {
    match list_schema_operations_sdl(sdl) {
        Ok(list) => {
            let mut lines = list
                .into_iter()
                .map(|o| format!("{:?} {}.{}", o.operation_type, o.root_type_name, o.field_name))
                .collect::<Vec<_>>();
            lines.sort();
            format!("{lines:?}")
        }
        Err(error) => format!("ERR {error:?}"),
    }
}

fn report(label: &str, sdl: &str) -> Option<String> {
    println!("=== {label}");
    println!("--- source\n{sdl}");
    let first = match normalize_schema_sdl(sdl) {
        Ok(text) => text,
        Err(error) => {
            println!("--- normalize(source): ERR {error:?}\n");
            return None;
        }
    };
    println!("--- N1 = normalize(source)\n{first}");
    println!("--- hash(N1) {}", compute_content_hash(&first));
    match normalize_schema_sdl(&first) {
        Ok(second) => {
            println!("--- idempotent: {}", second == first);
            if second != first {
                println!("--- N2 = normalize(N1)\n{second}");
                match normalize_schema_sdl(&second) {
                    Ok(third) => println!("--- N3 == N2: {}", third == second),
                    Err(error) => println!("--- normalize(N2): ERR {error:?}"),
                }
            }
        }
        Err(error) => println!("--- normalize(N1): ERR {error:?}"),
    }
    println!("--- ops(source) {}", ops(sdl));
    println!("--- ops(N1)     {}", ops(&first));
    match (lower_schema_sdl(sdl), lower_schema_sdl(&first)) {
        (Ok(a), Ok(b)) => println!("--- IR(source) == IR(N1): {}", a == b),
        (a, b) => println!(
            "--- lower: source ok={} N1 ok={} {:?}",
            a.is_ok(),
            b.is_ok(),
            b.err()
        ),
    }
    println!();
    Some(first)
}

fn same(label: &str, a: &str, b: &str) {
    let na = normalize_schema_sdl(a);
    let nb = normalize_schema_sdl(b);
    println!("=== PAIR {label}");
    println!("--- A\n{a}\n--- B\n{b}");
    match (na, nb) {
        (Ok(na), Ok(nb)) => {
            println!("--- same normalized bytes: {}", na == nb);
            println!("--- N(A)\n{na}\n--- N(B)\n{nb}");
        }
        (na, nb) => println!("--- A: {na:?}\n--- B: {nb:?}"),
    }
    println!();
}

const Q: &str = "type Query { a: Int }\n";

#[test]
fn a_schema_descriptions() {
    // Block description whose second line is indented further than nothing else.
    report(
        "desc-block-indented-continuation",
        "\"\"\"\nStorefront API\n  - indented note\n\"\"\"\nschema { query: Query }\ntype Query { a: Int }\n",
    );
    // Control: same description on a type (pre-existing path).
    report(
        "control-type-desc-block-indented-continuation",
        "\"\"\"\nStorefront API\n  - indented note\n\"\"\"\ntype Query { a: Int }\n",
    );
    report(
        "desc-all-lines-after-first-indented",
        "\"Title\\n  one\\n  two\" schema { query: Query }\ntype Query { a: Int }\n",
    );
    report(
        "desc-ends-with-quote",
        "\"say \\\"hi\\\"\" schema { query: Query }\ntype Query { a: Int }\n",
    );
    report(
        "desc-ends-with-backslash",
        "\"path C:\\\\\" schema { query: Query }\ntype Query { a: Int }\n",
    );
    report(
        "desc-leading-spaces",
        "\"  two leading spaces\" schema { query: Query }\ntype Query { a: Int }\n",
    );
    report(
        "desc-trailing-newline",
        "\"trailing newline\\n\" schema { query: Query }\ntype Query { a: Int }\n",
    );
    report(
        "desc-leading-blank-line",
        "\"\\n\\nafter blank lines\" schema { query: Query }\ntype Query { a: Int }\n",
    );
    report(
        "desc-empty",
        "\"\" schema { query: Query }\ntype Query { a: Int }\n",
    );
    report(
        "desc-triple-quote",
        "\"a\\\"\\\"\\\"b\" schema { query: Query }\ntype Query { a: Int }\n",
    );
    report(
        "desc-carriage-return",
        "\"a\\rb\" schema { query: Query }\ntype Query { a: Int }\n",
    );
    same(
        "desc-triple-quote-vs-literal-backslashes",
        "\"a\\\"\\\"\\\"b\" schema { query: Query }\ntype Query { a: Int }\n",
        "\"a\\\\\\\"\\\\\\\"\\\\\\\"b\" schema { query: Query }\ntype Query { a: Int }\n",
    );
    same(
        "desc-indented-vs-flush",
        "\"T\\n  x\" schema { query: Query }\ntype Query { a: Int }\n",
        "\"T\\nx\" schema { query: Query }\ntype Query { a: Int }\n",
    );
    same(
        "desc-empty-vs-none",
        "\"\" schema { query: Query }\ntype Query { a: Int }\n",
        "schema { query: Query }\ntype Query { a: Int }\n",
    );
}

#[test]
fn b_root_shapes() {
    report("extend-type-query-only", "extend type Query { a: Int }\n");
    report(
        "schema-binds-extension-only-query",
        "schema { query: Query }\nextend type Query { a: Int }\n",
    );
    report(
        "root-bound-to-missing-type",
        "schema { query: Missing }\ntype A { a: Int }\n",
    );
    report(
        "root-bound-to-interface-named-query",
        "schema { query: Query }\ninterface Query { a: Int }\ntype T implements Query { a: Int }\n",
    );
    report(
        "interface-named-query-implicit",
        "interface Query { a: Int }\ntype T implements Query { a: Int }\n",
    );
    report(
        "extension-binds-default-without-definition",
        "extend schema { query: Query }\ntype Query { a: Int }\n",
    );
    report(
        "definition-plus-extension-equal-defaults",
        "schema { query: Query }\nextend schema { mutation: Mutation }\ntype Query { a: Int }\ntype Mutation { b: Int }\n",
    );
    report(
        "duplicate-kind-in-definition",
        "schema { query: A query: B }\ntype A { a: Int }\ntype B { b: Int }\n",
    );
    report(
        "same-type-two-kinds",
        "schema { query: R mutation: R }\ntype R { a: Int }\n",
    );
    report(
        "swapped-defaults",
        "schema { query: Mutation mutation: Query }\ntype Query { a: Int }\ntype Mutation { b: Int }\n",
    );
    report("empty-braces", "schema { }\ntype Query { a: Int }\n");
    report(
        "braceless-definition-with-extension-binding",
        "directive @f on SCHEMA\nschema @f\nextend schema { query: Query }\ntype Query { a: Int }\n",
    );
    report(
        "extension-empty-braces",
        "extend schema { }\ntype Query { a: Int }\n",
    );
    report("no-types-directive-only", "extend schema @wes_package(name: \"x\")\n");
    report(
        "type-named-schema",
        "schema { query: schema }\ntype schema { a: Int }\n",
    );
    report(
        "default-type-declared-only-as-scalar",
        "schema { query: Q }\ntype Q { a: Int }\nscalar Mutation\n",
    );
    report(
        "subscription-only",
        "schema { subscription: S }\ntype S { a: Int }\ntype Query { q: Int }\n",
    );
    let _ = Q;
}

#[test]
fn c_schema_directives() {
    report(
        "directive-order-b-then-a",
        "directive @a on SCHEMA\ndirective @b on SCHEMA\nschema @b @a { query: R }\ntype R { a: Int }\n",
    );
    same(
        "directive-order",
        "directive @a on SCHEMA\ndirective @b on SCHEMA\nschema @b @a { query: R }\ntype R { a: Int }\n",
        "directive @a on SCHEMA\ndirective @b on SCHEMA\nschema @a @b { query: R }\ntype R { a: Int }\n",
    );
    report(
        "directive-string-escapes",
        "directive @c(team: String) on SCHEMA\nextend schema @c(team: \"a\\\"b\\\\c\\nd\")\ntype Query { a: Int }\n",
    );
    report(
        "directive-block-string-arg",
        "directive @c(team: String) on SCHEMA\nextend schema @c(team: \"\"\"\n  two\n    lines\n  \"\"\")\ntype Query { a: Int }\n",
    );
    report(
        "directive-rich-args",
        "enum E { X Y }\ninput I { e: E, n: [Int], f: Float, s: String }\ndirective @c(i: I, e: E, l: [String!], b: Boolean, z: ID) on SCHEMA\nextend schema @c(i: { e: X, n: [1, 2], f: 1.5e3, s: \"X\" }, e: Y, l: [\"X\", \"Y\"], b: false, z: null)\ntype Query { a: Int }\n",
    );
    report(
        "undeclared-wes-directive-with-enum-like-string",
        "enum E { X }\nextend schema @wes_cfg(mode: X, name: \"X\")\ntype Query { a: Int }\n",
    );
    same(
        "wes-directive-enum-vs-string",
        "enum E { X }\nextend schema @wes_cfg(mode: X)\ntype Query { a: Int }\n",
        "enum E { X }\nextend schema @wes_cfg(mode: \"X\")\ntype Query { a: Int }\n",
    );
    report(
        "directive-on-definition-and-extension-default-roots",
        "directive @t(n: String) repeatable on SCHEMA\nextend schema @t(n: \"z\")\nschema @t(n: \"a\") { query: Query }\ntype Query { a: Int }\n",
    );
    same(
        "repeat-order-across-definition-and-extension",
        "directive @t(n: String) repeatable on SCHEMA\nextend schema @t(n: \"z\")\nschema @t(n: \"a\") { query: Query }\ntype Query { a: Int }\n",
        "directive @t(n: String) repeatable on SCHEMA\nschema @t(n: \"a\") { query: Query }\nextend schema @t(n: \"z\")\ntype Query { a: Int }\n",
    );
}

#[test]
fn d_controls_and_narrowing() {
    // Control: the same nested enum literal on a type-level directive (path the
    // change did not touch).
    report(
        "control-type-directive-nested-enum",
        "enum E { X Y }\ninput I { e: E }\ndirective @c(i: I) on OBJECT\ntype Query @c(i: { e: X }) { a: Int }\n",
    );
    // Narrowing: which schema-directive argument shapes fail to read back.
    report(
        "schema-directive-nested-enum-minimal",
        "enum E { X Y }\ninput I { e: E }\ndirective @c(i: I) on SCHEMA\nextend schema @c(i: { e: X })\ntype Query { a: Int }\n",
    );
    report(
        "schema-directive-enum-list",
        "enum E { X Y }\ndirective @c(l: [E!]) on SCHEMA\nextend schema @c(l: [X, Y])\ntype Query { a: Int }\n",
    );
    report(
        "schema-directive-top-level-enum",
        "enum E { X Y }\ndirective @c(e: E) on SCHEMA\nextend schema @c(e: X)\ntype Query { a: Int }\n",
    );
    report(
        "schema-directive-nested-enum-with-custom-roots",
        "enum E { X Y }\ninput I { e: E }\ndirective @c(i: I) on SCHEMA\nschema @c(i: { e: X }) { query: Root }\ntype Root { a: Int }\n",
    );
    // Control: a type description that ends with a quote (pre-existing path).
    report(
        "control-type-desc-ends-with-quote",
        "\"say \\\"hi\\\"\" type Query { a: Int }\n",
    );
    // A block description ending in a quoted word, as a person would write it.
    report(
        "desc-block-ends-with-quoted-word",
        "\"\"\"\nThe API we call \"storefront\"\n\"\"\"\nschema { query: Query }\ntype Query { a: Int }\n",
    );
}

// Joint check of root resolution (pull request 1106) and normalization through
// the operation entry points, for every document of a 7^3 root-binding family
// equivalent to the one in generated_contracts.rs.
#[test]
fn e_operation_entry_points_agree_before_and_after_normalizing() {
    use wesley_core::{compile_operation_artifact, resolve_operation_selections_with_schema};
    let kinds = [("query", "Query"), ("mutation", "Mutation"), ("subscription", "Subscription")];
    let mut compared = 0_usize;
    let mut disagreements = Vec::new();
    for seed in 0..343_usize {
        let mut types = Vec::new();
        let mut defs = Vec::new();
        let mut exts = Vec::new();
        let mut rest = seed;
        for (kind, default_name) in kinds {
            let state = rest % 7;
            rest /= 7;
            let custom = format!("Custom{default_name}");
            types.push(format!("type {custom} {{ in{custom}: Int shared: Int }}"));
            if state <= 3 {
                types.push(format!("type {default_name} {{ in{default_name}: Int shared: Int }}"));
            }
            match state {
                1 => defs.push(format!("{kind}: {default_name}")),
                2 | 5 => defs.push(format!("{kind}: {custom}")),
                3 | 6 => exts.push(format!("{kind}: {custom}")),
                _ => {}
            }
        }
        let mut source = types.join("\n");
        if !defs.is_empty() {
            source = format!("schema {{ {} }}\n{source}", defs.join(" "));
        }
        if !exts.is_empty() {
            source = format!("{source}\nextend schema {{ {} }}", exts.join(" "));
        }
        let normal = normalize_schema_sdl(&source).unwrap();
        for operation in [
            "{ shared }",
            "query Q { shared }",
            "mutation M { shared }",
            "subscription S { shared }",
            "query Q { inQuery }",
            "query Q { inCustomQuery }",
            "mutation M { inMutation }",
            "mutation M { inCustomMutation }",
            "subscription S { inSubscription }",
            "subscription S { inCustomSubscription }",
        ] {
            let before = format!("{:?}", resolve_operation_selections_with_schema(&source, operation));
            let after = format!("{:?}", resolve_operation_selections_with_schema(&normal, operation));
            let compiled_before = compile_operation_artifact(&source, operation, None)
                .map(|artifact| format!("{:?}", artifact.registration))
                .map_err(|error| format!("{error:?}"));
            let compiled_after = compile_operation_artifact(&normal, operation, None)
                .map(|artifact| format!("{:?}", artifact.registration))
                .map_err(|error| format!("{error:?}"));
            compared += 1;
            if before != after || compiled_before != compiled_after {
                disagreements.push(format!(
                    "seed {seed} op {operation}\n{source}\n--\n{normal}\nselections {before} vs {after}\ncompile {compiled_before:?} vs {compiled_after:?}"
                ));
            }
        }
    }
    println!("compared {compared} (schema, operation) pairs; disagreements: {}", disagreements.len());
    for line in disagreements.iter().take(5) {
        println!("{line}\n");
    }
}
