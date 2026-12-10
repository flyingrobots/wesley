//! Checker probes for bs-wesley-pr1106-r1. Prints observations; asserts nothing.
//! Oracle for each case is stated in DECISION_CHECK.md.

use wesley_core::{compile_operation_artifact, list_schema_operations_sdl};

fn list(schema: &str) -> String {
    match list_schema_operations_sdl(schema) {
        Ok(ops) => format!(
            "{:?}",
            ops.iter()
                .map(|o| (o.operation_type, o.root_type_name.clone(), o.field_name.clone()))
                .collect::<Vec<_>>()
        ),
        Err(e) => format!("ERR {e:?}"),
    }
}

fn compile(schema: &str, op: &str, name: Option<&str>) -> String {
    match compile_operation_artifact(schema, op, name) {
        Ok(a) => format!("Ok schema_id={}", a.schema_id),
        Err(e) => format!("ERR {e:?}"),
    }
}

#[test]
fn c1_extension_before_default_named_type() {
    // Implicit schema; the extend schema binding precedes `type Mutation` in document order.
    let schema = r#"
        extend schema { mutation: Other }
        type Query { ping: String! }
        type Mutation { doThing: String! }
        type Other { otherThing: String! }
    "#;
    println!("C1 list: {}", list(schema));
    println!("C1 compile doThing: {}", compile(schema, "mutation M { doThing }", Some("M")));
    println!("C1 compile otherThing: {}", compile(schema, "mutation M { otherThing }", Some("M")));
}

#[test]
fn c2_extension_only_mutation_type() {
    let schema = r#"
        type Query { ping: String! }
        extend type Mutation { createThing: String! }
    "#;
    println!("C2 list: {}", list(schema));
    println!(
        "C2 compile: {}",
        compile(schema, "mutation CreateThing { createThing }", Some("CreateThing"))
    );
}

#[test]
fn c3_shorthand_query_without_query_binding() {
    let schema = r#"
        schema { mutation: M }
        type M { doThing: String! }
        type Query { ping: String! }
    "#;
    println!("C3 list: {}", list(schema));
    println!("C3 compile shorthand: {}", compile(schema, "{ ping }", None));
}

#[test]
fn c4_explicit_rebinding_order() {
    let schema = r#"
        extend schema { query: B }
        schema { query: A }
        type A { a: String! }
        type B { b: String! }
    "#;
    println!("C4 list: {}", list(schema));
}
