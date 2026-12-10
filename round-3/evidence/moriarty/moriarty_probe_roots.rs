//! Moriarty characterization probe (case bs-wesley-pr1106-r3-retro). Not a
//! maintained test: it prints observed behavior and asserts nothing, so the
//! same file can run against the head source and against the base source.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use wesley_core::{
    compile_operation_artifact, list_schema_operations_sdl, lower_schema_sdl,
    resolve_operation_selections_with_schema_input,
};

fn listing(schema: &str) -> String {
    match list_schema_operations_sdl(schema) {
        Ok(ops) => {
            let mut out = String::from("OK [");
            for op in &ops {
                let _ = write!(
                    out,
                    "{:?}:{}.{} ",
                    op.operation_type, op.root_type_name, op.field_name
                );
            }
            out.push(']');
            out
        }
        Err(err) => format!("ERR {err:?}"),
    }
}

fn report(label: &str, schema: &str, operations: &[&str]) {
    println!("=== {label}");
    println!(
        "  lower: {}",
        match lower_schema_sdl(schema) {
            Ok(ir) => format!(
                "OK types={:?}",
                ir.types
                    .iter()
                    .map(|ty| format!("{}:{:?}", ty.name, ty.kind))
                    .collect::<Vec<_>>()
            ),
            Err(err) => format!("ERR {err:?}"),
        }
    );
    println!("  list: {}", listing(schema));
    for operation in operations {
        let compiled = match compile_operation_artifact(schema, operation, None) {
            Ok(artifact) => format!("OK kind={:?}", artifact.operation.kind),
            Err(err) => format!("ERR {err:?}"),
        };
        println!("  compile `{operation}`: {compiled}");
        let selected = match resolve_operation_selections_with_schema_input(schema, operation) {
            Ok(selections) => format!("OK {selections:?}"),
            Err(err) => format!("ERR input={:?} {:?}", err.input, err.error),
        };
        println!("  select  `{operation}`: {selected}");
    }
}

#[test]
fn moriarty_probe_root_cases() {
    let all = &["{ a }", "query { a }", "mutation { m }", "subscription { s }"][..];

    report(
        "01 implicit, all three",
        "type Query { a: Int } type Mutation { m: Int } type Subscription { s: Int }",
        all,
    );
    report("02 implicit, query only", "type Query { a: Int }", all);
    report(
        "03 implicit, no Query type at all",
        "type Thing { a: Int } type Mutation { m: Int }",
        all,
    );
    report(
        "04 explicit query only + ordinary Mutation/Subscription",
        "schema { query: Query } type Query { a: Int } type Mutation { m: Int } type Subscription { s: Int }",
        all,
    );
    report(
        "05 explicit mutation only (no query root) + type Query",
        "schema { mutation: Mutation } type Query { a: Int } type Mutation { m: Int }",
        all,
    );
    report(
        "06 two schema definitions",
        "schema { query: A } schema { mutation: B } type A { a: Int } type B { m: Int } type Query { a: Int }",
        all,
    );
    report(
        "07 two schema definitions binding the same kind",
        "schema { query: A } schema { query: B } type A { a: Int } type B { a: Int b: Int }",
        all,
    );
    report(
        "08 one type bound to two kinds (explicit)",
        "schema { query: Root mutation: Root } type Root { a: Int m: Int }",
        all,
    );
    report(
        "09 implicit + extend schema binds mutation to Query",
        "extend schema { mutation: Query } type Query { a: Int m: Int }",
        all,
    );
    report(
        "10 explicit root bound to interface",
        "schema { query: Node } interface Node { a: Int } type Impl implements Node { a: Int }",
        all,
    );
    report(
        "11 explicit root bound to undefined type",
        "schema { query: Missing } type Other { a: Int }",
        all,
    );
    report(
        "12 implicit: Query is an interface, not an object",
        "interface Query { a: Int } type Impl implements Query { a: Int }",
        all,
    );
    report(
        "13 implicit: Mutation is an input object",
        "type Query { a: Int } input Mutation { m: Int }",
        all,
    );
    report(
        "14 implicit: Mutation is a scalar/enum/union",
        "type Query { a: Int } enum Mutation { m } union Subscription = Query",
        all,
    );
    report(
        "15 extension-only Query (no definition anywhere)",
        "extend type Query { a: Int }",
        all,
    );
    report(
        "16 extend schema with directives only, implicit roots",
        "directive @link(url: String) repeatable on SCHEMA extend schema @link(url: \"x\") type Query { a: Int } type Mutation { m: Int }",
        all,
    );
    report(
        "17 schema definition with directive + query only, type Mutation present",
        "directive @link(url: String) repeatable on SCHEMA schema @link(url: \"x\") { query: Query } type Query { a: Int } type Mutation { m: Int }",
        all,
    );
    report(
        "18 extension before definition",
        "extend schema { mutation: M } schema { query: Q } type Q { a: Int } type M { m: Int }",
        all,
    );
    report(
        "19 extension before definition, same kind (definition last)",
        "extend schema { query: E } schema { query: Q } type Q { a: Int } type E { a: Int e: Int }",
        all,
    );
    report(
        "20 implicit + extend schema rebinding mutation away from type Mutation",
        "extend schema { mutation: Other } type Query { a: Int } type Mutation { m: Int } type Other { m: Int o: Int }",
        all,
    );
    report(
        "21 implicit + extend schema rebinding query away from type Query",
        "extend schema { query: Other } type Query { a: Int } type Other { a: Int o: Int }",
        all,
    );
    report("22 schema definition with empty braces", "schema { } type Query { a: Int }", all);
    report(
        "23 schema definition with directives and no root block",
        "directive @d on SCHEMA schema @d type Query { a: Int }",
        all,
    );
    report(
        "24 implicit root type defined with no fields, fields in extension",
        "type Query extend type Query { a: Int } type Mutation extend type Mutation { m: Int }",
        all,
    );
    report(
        "25 explicit query root named Mutation",
        "schema { query: Mutation } type Mutation { a: Int m: Int }",
        all,
    );
    report(
        "26 explicit roots swapped onto default names",
        "schema { query: Mutation mutation: Query } type Query { m: Int } type Mutation { a: Int }",
        all,
    );
    report(
        "27 implicit, anonymous op with no selection set / multiple ops",
        "type Query { a: Int }",
        &["query A { a } mutation B { m }", "fragment F on Query { a }"],
    );
    report(
        "28 explicit, extend schema with subscription",
        "schema { query: Q } extend schema { subscription: S } type Q { a: Int } type S { s: Int } type Mutation { m: Int }",
        all,
    );
    report(
        "29 interface named Query plus object extension named Query",
        "interface Query { a: Int } extend type Query { a: Int }",
        all,
    );
    report(
        "30 implicit root via lowercase / near names",
        "type query { a: Int } type Queries { a: Int }",
        all,
    );
}

fn collect_graphql(dir: &Path, out: &mut Vec<PathBuf>) {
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
            collect_graphql(&path, out);
        } else if name.ends_with(".graphql") || name.ends_with(".gql") {
            out.push(path);
        }
    }
}

#[test]
fn moriarty_probe_repository_fixture_listing() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = root.canonicalize().unwrap_or(root);
    let mut files = Vec::new();
    collect_graphql(&root, &mut files);
    files.sort();
    println!("FIXTURES {}", files.len());
    for file in files {
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        let relative = file.strip_prefix(&root).unwrap_or(&file);
        println!("FILE {} => {}", relative.display(), listing(&text));
    }
}
