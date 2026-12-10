//! Holmes probe for case bs-wesley-pr1106-r3-retro: prints observed root behavior.
//! Not a maintained test. It asserts nothing; the report reads its stdout.

use std::path::{Path, PathBuf};
use wesley_core::{
    compile_operation_artifact, list_schema_operations_sdl,
    resolve_operation_selections_with_schema_input,
};

fn listing(schema: &str) -> String {
    match list_schema_operations_sdl(schema) {
        Ok(operations) => {
            let rows: Vec<String> = operations
                .iter()
                .map(|operation| {
                    format!(
                        "{:?}:{}.{}",
                        operation.operation_type, operation.root_type_name, operation.field_name
                    )
                })
                .collect();
            format!("OK [{}]", rows.join(", "))
        }
        Err(error) => format!("ERR {error:?}"),
    }
}

fn compile(schema: &str, operation: &str) -> String {
    match compile_operation_artifact(schema, operation, None) {
        Ok(artifact) => format!(
            "OK kind={:?} root_field={}",
            artifact.operation.kind, artifact.operation.root_field
        ),
        Err(error) => format!("ERR {error:?}"),
    }
}

fn select(schema: &str, operation: &str) -> String {
    match resolve_operation_selections_with_schema_input(schema, operation) {
        Ok(selections) => format!("OK {selections:?}"),
        Err(failure) => format!("ERR input={:?} {:?}", failure.input, failure.error),
    }
}

fn case(id: &str, schema: &str, operations: &[&str]) {
    println!("CASE {id}");
    println!("  list    : {}", listing(schema));
    for operation in operations {
        println!("  compile : {operation} => {}", compile(schema, operation));
        println!("  select  : {operation} => {}", select(schema, operation));
    }
}

#[test]
fn probe_root_cases() {
    case(
        "P01 implicit + extend schema rebinding mutation (known gap #1115)",
        "type Query { q: String } type Mutation { a: String } type Other { b: String } \
         extend schema { mutation: Other }",
        &["mutation { a }", "mutation { b }"],
    );
    case(
        "P02 explicit + extend schema rebinding query",
        "schema { query: A } extend schema { query: B } type A { a: String } type B { b: String }",
        &["{ a }", "{ b }"],
    );
    case(
        "P03 extension before definition, same kind",
        "extend schema { query: B } schema { query: A } type A { a: String } type B { b: String }",
        &["{ a }", "{ b }"],
    );
    case(
        "P04 implicit, Mutation is an interface",
        "type Query { q: String } interface Mutation { a: String }",
        &["mutation { a }"],
    );
    case(
        "P05 implicit, no Query type at all",
        "type Thing { q: String }",
        &["{ q }", "query Q { q }"],
    );
    case(
        "P06 explicit root naming an undefined type",
        "schema { query: Missing } type Query { ok: String }",
        &["{ ok }"],
    );
    case(
        "P07 implicit + directive-only extend schema",
        "directive @mark on SCHEMA extend schema @mark type Query { q: String } \
         type Mutation { a: String }",
        &["{ q }", "mutation { a }"],
    );
    case(
        "P08 explicit schema with directive, mutation omitted",
        "directive @mark on SCHEMA schema @mark { query: Query } type Query { q: String } \
         type Mutation { a: String }",
        &["{ q }", "mutation { a }"],
    );
    case(
        "P09 one type bound to two kinds",
        "schema { query: Root mutation: Root } type Root { a: String }",
        &["{ a }", "mutation { a }"],
    );
    case(
        "P10 explicit mutation-only, shorthand query (selection path, not in PR tests)",
        "schema { mutation: RootMutation } type RootMutation { doThing: String! } \
         type Query { ping: String! }",
        &["{ ping }", "query Ping { ping }", "mutation { doThing }"],
    );
    case(
        "P11 implicit without Mutation: mutation selecting only __typename",
        "type Query { q: String }",
        &["mutation { __typename }", "subscription { __typename }"],
    );
    case(
        "P12 explicit query-only: mutation selecting only __typename; ordinary Mutation exists",
        "schema { query: Query } type Query { q: String } type Mutation { a: String }",
        &["mutation { __typename }"],
    );
    case(
        "P13 schema definition without root operations (grammar-invalid)",
        "directive @mark on SCHEMA schema @mark type Query { q: String }",
        &["{ q }"],
    );
    case(
        "P14 schema definition with empty braces",
        "schema { } type Query { q: String }",
        &["{ q }"],
    );
    case(
        "P15 two schema definitions",
        "schema { query: A } schema { mutation: M } type A { a: String } type M { m: String }",
        &["{ a }", "mutation { m }"],
    );
    case(
        "P16 implicit: extension-only Query, nothing else",
        "extend type Query { q: String }",
        &["{ q }"],
    );
    case(
        "P17 explicit binds a kind to an interface",
        "schema { query: Q } interface Q { a: String }",
        &["{ a }"],
    );
    case(
        "P18 implicit + extend schema binds mutation to same default name",
        "type Query { q: String } type Mutation { a: String } extend schema { mutation: Mutation }",
        &["mutation { a }"],
    );
}

fn collect_graphql(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if path.is_dir() {
            if name == "target" || name == "node_modules" || name == ".git" {
                continue;
            }
            collect_graphql(&path, found);
        } else if name.ends_with(".graphql") || name.ends_with(".gql") {
            found.push(path);
        }
    }
}

#[test]
fn probe_fixture_sweep() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    collect_graphql(&root, &mut files);
    files.sort();
    println!("SWEEP files={}", files.len());
    for file in files {
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        let relative = file
            .strip_prefix(&root)
            .map_or_else(|_| file.display().to_string(), |p| p.display().to_string());
        println!("SWEEP {relative} => {}", listing(&text));
    }
}
