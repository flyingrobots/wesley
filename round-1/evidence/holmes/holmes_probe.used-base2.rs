//! Holmes probes for PR #1106. Prints observed behavior; asserts nothing.
use wesley_core::{
    compile_operation_artifact, list_schema_operations_sdl,
    resolve_operation_selections_with_schema_input,
};

fn show(label: &str, schema: &str, ops: &[(&str, Option<&str>)]) {
    println!("=== {label}");
    match list_schema_operations_sdl(schema) {
        Ok(list) => {
            let v: Vec<String> = list
                .iter()
                .map(|o| format!("{:?}:{}.{}", o.operation_type, o.root_type_name, o.field_name))
                .collect();
            println!("list: Ok({v:?})");
        }
        Err(e) => println!("list: Err({e:?})"),
    }
    for (op, name) in ops {
        match compile_operation_artifact(schema, op, *name) {
            Ok(a) => println!("compile {op:?}: Ok(kind={:?})", a.operation.kind),
            Err(e) => println!("compile {op:?}: Err({e:?})"),
        }
        match resolve_operation_selections_with_schema_input(schema, op) {
            Ok(s) => println!("select {op:?}: Ok({s:?})"),
            Err(e) => println!("select {op:?}: Err(input={:?}, {:?})", e.input, e.error),
        }
    }
}

#[test]
fn holmes_probes() {
    // P1: issue #1040 literal shape: explicit query root named Query, ordinary Mutation.
    show(
        "P1 schema{query:Query} + type Mutation",
        "schema { query: Query } type Query { ping: String! } type Mutation { createThing: String! }",
        &[("mutation CreateThing { createThing }", Some("CreateThing"))],
    );
    // P2: extension appears before the schema definition in document order.
    show(
        "P2 extend schema before schema definition",
        "extend schema { mutation: M } schema { query: Q } type Q { ping: String! } type M { doThing: String! } type Subscription { onThing: String! }",
        &[
            ("mutation D { doThing }", Some("D")),
            ("subscription S { onThing }", Some("S")),
        ],
    );
    // P3: implicit schema whose Mutation is an interface, not an object.
    show(
        "P3 implicit with interface Mutation",
        "type Query { ping: String! } interface Mutation { createThing: String! }",
        &[("mutation C { createThing }", Some("C"))],
    );
    // P4: explicit mutation-only schema (spec requires a query root), shorthand query selection.
    show(
        "P4 schema{mutation:RootMutation} + type Query",
        "schema { mutation: RootMutation } type RootMutation { doThing: String! } type Query { ping: String! }",
        &[("{ ping }", None)],
    );
    // P5: implicit schema with no Query type at all.
    show(
        "P5 implicit with only type Mutation",
        "type Mutation { createThing: String! }",
        &[("{ ping }", None), ("mutation C { createThing }", Some("C"))],
    );
    // P6: extension rebinds an explicit slot already bound (spec-invalid).
    show(
        "P6 schema{query:A} extend schema{query:B}",
        "schema { query: A } extend schema { query: B } type A { a: String! } type B { b: String! }",
        &[("{ b }", None), ("{ a }", None)],
    );
    // P7: explicit root bound to an undefined type, ordinary Mutation present.
    show(
        "P7 schema{query:Missing} + type Mutation",
        "schema { query: Missing } type Mutation { createThing: String! }",
        &[("mutation C { createThing }", Some("C")), ("{ x }", None)],
    );
    // P8: same type bound to two kinds (spec: root types must be different).
    show(
        "P8 schema{query:R mutation:R}",
        "schema { query: R mutation: R } type R { f: String! }",
        &[("mutation M { f }", Some("M"))],
    );
    // P9: implicit; Mutation exists only via extend type.
    show(
        "P9 implicit; extend type Mutation only",
        "type Query { ping: String! } extend type Mutation { createThing: String! }",
        &[("mutation C { createThing }", Some("C"))],
    );
    // P10: #1115 shape (excluded; checking 'not worse'): implicit Mutation + extend schema{mutation:Other}.
    show(
        "P10 implicit Mutation + extend schema{mutation:Other}",
        "type Query { ping: String! } type Mutation { a: String! } type Other { b: String! } extend schema { mutation: Other }",
        &[("mutation X { b }", Some("X")), ("mutation Y { a }", Some("Y"))],
    );
}
