//! Blind-pass scratch probes for case wesley-pr1104-r1. Observational: each
//! test prints what the public functions return; the reviewer reads the output.
#![allow(clippy::all, clippy::pedantic, clippy::restriction, missing_docs)]

use std::path::{Path, PathBuf};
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

/// Normalizes twice and reports the fixed-point and round-trip facts.
fn report(label: &str, sdl: &str) {
    println!("=== {label}");
    println!("source: {sdl:?}");
    let first = match normalize_schema_sdl(sdl) {
        Ok(text) => text,
        Err(error) => {
            println!("normalize(source): ERR {error:?}\n");
            return;
        }
    };
    println!("n1: {first:?}");
    println!("n1 hash: {}", compute_content_hash(&first));
    println!("ops(source): {}", ops(sdl));
    println!("ops(n1):     {}", ops(&first));
    let ir_same = match (lower_schema_sdl(sdl), lower_schema_sdl(&first)) {
        (Ok(a), Ok(b)) => format!("{}", a == b),
        (a, b) => format!("lower source ok={} n1 ok={}", a.is_ok(), b.is_ok()),
    };
    println!("ir(source)==ir(n1): {ir_same}");
    match normalize_schema_sdl(&first) {
        Ok(second) if second == first => println!("n2 == n1: true"),
        Ok(second) => println!("n2 == n1: FALSE\nn2: {second:?}"),
        Err(error) => println!("normalize(n1): ERR {error:?}"),
    }
    println!();
}

#[test]
fn probe_schema_description_fidelity() {
    let body = "schema { query: Root }\ntype Root { a: Int }\n";
    let cases = [
        ("desc-plain", r#""hello""#),
        ("desc-indented-continuation", r#""a\n  b""#),
        ("desc-flat-continuation", r#""a\nb""#),
        ("desc-ends-with-quote", r#""say \"hi\"""#),
        ("desc-leading-newline", r#""\nlead""#),
        ("desc-trailing-newline", r#""trail\n""#),
        ("desc-leading-spaces", r#""  lead""#),
        ("desc-empty", r#""""#),
        ("desc-backslash", r#""back\\slash""#),
        ("desc-triple-quote-inside", r#""x \"\"\" y""#),
        ("desc-backslash-then-triple", r#""x \\\"\"\" y""#),
        ("desc-only-quote", r#""\"""#),
        ("desc-carriage-return", r#""a\rb""#),
        ("desc-tab-indent", r#""a\n\tb""#),
    ];
    for (label, description) in cases {
        report(label, &format!("{description}\n{body}"));
    }
}

#[test]
fn probe_type_description_control() {
    // Control: the same description shapes on a type, which the normalizer
    // rendered before this change.
    let cases = [
        ("type-desc-indented-continuation", r#""a\n  b""#),
        ("type-desc-ends-with-quote", r#""say \"hi\"""#),
        ("type-desc-trailing-newline", r#""trail\n""#),
    ];
    for (label, description) in cases {
        report(label, &format!("{description}\ntype Query {{ a: Int }}\n"));
    }
}

#[test]
fn probe_root_edge_cases() {
    report(
        "empty-description-on-default-roots",
        "\"\" schema { query: Query }\ntype Query { a: Int }\n",
    );
    report("implicit-control", "type Query { a: Int }\n");
    report(
        "one-type-two-kinds",
        "schema { query: Query mutation: Query }\ntype Query { a: Int }\n",
    );
    report(
        "braceless-definition-plus-extension-binding",
        "directive @frozen on SCHEMA\nschema @frozen\nextend schema { query: Query }\n\
         type Query { a: Int }\ntype Mutation { b: Int }\n",
    );
    report(
        "extension-replaces-implicit-query",
        "type Query { a: Int }\ntype Other { o: Int }\ntype Mutation { b: Int }\n\
         extend schema { query: Other }\n",
    );
    report(
        "duplicate-kind-in-definition",
        "schema { query: A query: B }\ntype A { a: Int }\ntype B { b: Int }\n",
    );
    report(
        "root-bound-to-undefined-type",
        "schema { query: Missing }\ntype Query { a: Int }\n",
    );
    report(
        "root-bound-to-default-name-not-defined",
        "schema { query: Query subscription: Subscription }\ntype Query { a: Int }\n",
    );
    report(
        "default-named-interface",
        "schema { query: Query }\ntype Query { a: Int }\ninterface Mutation { b: Int }\n",
    );
    report(
        "default-named-interface-implicit",
        "type Query { a: Int }\ninterface Mutation { b: Int }\n",
    );
    report(
        "query-only-extended",
        "schema { query: Query }\ntype Query { a: Int }\nextend type Query { c: Int }\n",
    );
    report(
        "description-directive-default-roots",
        "directive @frozen on SCHEMA\n\"d\" schema @frozen { query: Query }\ntype Query { a: Int }\n",
    );
    report(
        "directive-order-b-a",
        "directive @a on SCHEMA\ndirective @b on SCHEMA\nschema @b @a { query: Root }\ntype Root { a: Int }\n",
    );
    report(
        "directive-order-a-b",
        "directive @a on SCHEMA\ndirective @b on SCHEMA\nschema @a @b { query: Root }\ntype Root { a: Int }\n",
    );
    report(
        "extension-only-directive-no-root-types",
        "directive @frozen on SCHEMA\nextend schema @frozen\ntype Thing { a: Int }\n",
    );
    report(
        "definition-binds-nothing-via-empty-extension",
        "extend schema { mutation: M }\ntype M { m: Int }\n",
    );
    report(
        "three-definitions",
        "schema { query: Q }\nschema { query: Q }\nschema { query: Q }\ntype Q { a: Int }\n",
    );
    report(
        "readme-listing-3",
        "schema { query: Storefront }\nextend schema { mutation: Checkout }\n\
         type Storefront { product(id: ID!): String }\ntype Checkout { pay(order: ID!): Boolean! }\n\
         type Mutation { legacy: Boolean }\n",
    );
}

fn collect_graphql(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            if matches!(name.as_str(), "target" | "node_modules" | ".git") {
                continue;
            }
            collect_graphql(&path, found);
        } else if name.ends_with(".graphql") {
            found.push(path);
        }
    }
}

#[test]
fn probe_repository_fixture_sweep() {
    // Which repository `.graphql` files now normalize with a schema line, and
    // which are refused in the `schema` area.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = root.canonicalize().expect("repository root");
    let mut files = Vec::new();
    collect_graphql(&root, &mut files);
    files.sort();
    let (mut total, mut with_schema_line, mut errors) = (0_usize, 0_usize, 0_usize);
    for file in &files {
        let Ok(sdl) = std::fs::read_to_string(file) else {
            continue;
        };
        total += 1;
        let relative = file.strip_prefix(&root).unwrap_or(file).display().to_string();
        match normalize_schema_sdl(&sdl) {
            Ok(text) => {
                let schema_lines = text
                    .lines()
                    .filter(|line| line.starts_with("schema") || line.starts_with("extend schema"))
                    .collect::<Vec<_>>();
                let described = text.starts_with("\"\"\"")
                    && text.lines().nth(1).is_some_and(|l| l.starts_with("schema"));
                if !schema_lines.is_empty() {
                    with_schema_line += 1;
                    println!("SCHEMA-LINE {relative}: {schema_lines:?} described={described}");
                }
            }
            Err(error) => {
                errors += 1;
                let text = format!("{error:?}");
                if text.contains("area: \"schema\"") {
                    println!("SCHEMA-REFUSAL {relative}: {text}");
                }
            }
        }
    }
    println!("swept {total} files: {with_schema_line} with a schema line, {errors} errors of any kind");
}

#[test]
fn probe_realistic_block_descriptions() {
    // Block-string descriptions as an author would write them.
    report(
        "block-desc-markdown-list",
        "\"\"\"\nStorefront API\n  - products\n  - checkout\n\"\"\"\nschema { query: Root }\ntype Root { a: Int }\n",
    );
    report(
        "block-desc-ends-with-quoted-word",
        "\"\"\"\nThe API we call \"storefront\"\n\"\"\"\nschema { query: Root }\ntype Root { a: Int }\n",
    );
    report(
        "block-desc-two-paragraphs",
        "\"\"\"\nStorefront API\n\nSecond paragraph.\n\"\"\"\nschema { query: Root }\ntype Root { a: Int }\n",
    );
}
