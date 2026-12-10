//! Blind probe: prints observed root-resolution behavior for edge cases.

use wesley_core::{
    compile_operation_artifact, list_schema_operations_sdl,
    resolve_operation_selections_with_schema_input,
};

fn show(label: &str, schema: &str, operation: &str) {
    println!("=== {label}");
    match list_schema_operations_sdl(schema) {
        Ok(ops) => {
            let listed: Vec<String> = ops
                .iter()
                .map(|op| {
                    format!(
                        "{:?}:{}.{}",
                        op.operation_type, op.root_type_name, op.field_name
                    )
                })
                .collect();
            println!("  list    = Ok({listed:?})");
        }
        Err(err) => println!("  list    = Err({err:?})"),
    }
    match compile_operation_artifact(schema, operation, None) {
        Ok(artifact) => println!("  compile = Ok(kind={:?})", artifact.operation.kind),
        Err(err) => println!("  compile = Err({err:?})"),
    }
    match resolve_operation_selections_with_schema_input(schema, operation) {
        Ok(sel) => println!("  select  = Ok({sel:?})"),
        Err(err) => println!("  select  = Err({:?}, {:?})", err.input, err.error),
    }
}

#[test]
fn probe_matrix() {
    show(
        "A interface Query (implicit), shorthand query",
        "interface Query { ping: String } type Impl implements Query { ping: String }",
        "{ ping }",
    );
    show(
        "B input Mutation (implicit), mutation op",
        "type Query { ping: String } input Mutation { a: String }",
        "mutation { a }",
    );
    show(
        "C scalar Subscription (implicit), subscription op",
        "type Query { ping: String } scalar Subscription",
        "subscription { a }",
    );
    show(
        "D no Query type at all (implicit), shorthand query",
        "type Foo { x: String }",
        "{ x }",
    );
    show(
        "E explicit schema binds same type to query and mutation",
        "schema { query: Root mutation: Root } type Root { a: String }",
        "mutation { a }",
    );
    show(
        "F implicit; extend schema { query: Other } AFTER type Query",
        "type Query { ping: String } type Other { pong: String } extend schema { query: Other }",
        "{ ping }",
    );
    show(
        "F2 same, operation selects pong",
        "type Query { ping: String } type Other { pong: String } extend schema { query: Other }",
        "{ pong }",
    );
    show(
        "G implicit; extend schema { query: Other } BEFORE type Query",
        "extend schema { query: Other } type Query { ping: String } type Other { pong: String }",
        "{ pong }",
    );
    show(
        "H two extend schema bind mutation; last wins?",
        "type Query { ping: String } type M1 { a: String } type M2 { b: String } extend schema { mutation: M1 } extend schema { mutation: M2 }",
        "mutation { b }",
    );
    show(
        "H2 same, select a",
        "type Query { ping: String } type M1 { a: String } type M2 { b: String } extend schema { mutation: M1 } extend schema { mutation: M2 }",
        "mutation { a }",
    );
    show(
        "I explicit schema binds undefined query type",
        "schema { query: Missing } type Query { ping: String }",
        "{ ping }",
    );
    show(
        "J implicit; only `extend type Query` in document",
        "extend type Query { ping: String }",
        "{ ping }",
    );
    show(
        "K schema definition placed AFTER the types, with description",
        "type Query { ping: String } type Mutation { a: String } \"\"\"d\"\"\" schema { query: Query }",
        "mutation { a }",
    );
    show(
        "L implicit; directive-only extend schema keeps defaults",
        "directive @tag on SCHEMA type Query { ping: String } type Mutation { a: String } extend schema @tag",
        "mutation { a }",
    );
    show(
        "M explicit schema with directive",
        "directive @tag on SCHEMA schema @tag { query: Q } type Q { ping: String } type Mutation { a: String }",
        "mutation { a }",
    );
    show(
        "N explicit schema { query: Mutation }; mutation op",
        "schema { query: Mutation } type Mutation { a: String }",
        "mutation { a }",
    );
    show(
        "N2 explicit schema { query: Mutation }; query op",
        "schema { query: Mutation } type Mutation { a: String }",
        "{ a }",
    );
    show(
        "O explicit + extend schema rebinding query",
        "schema { query: Q1 } extend schema { query: Q2 } type Q1 { a: String } type Q2 { b: String }",
        "{ b }",
    );
    show(
        "P implicit; extend schema binds undefined mutation type",
        "type Query { ping: String } extend schema { mutation: Nope }",
        "mutation { a }",
    );
    show(
        "Q implicit; extend schema { mutation: Mutation } with type Mutation defined",
        "type Query { ping: String } type Mutation { a: String } extend schema { mutation: Mutation }",
        "mutation { a }",
    );
    show(
        "R implicit; extend type Mutation with directive only, no definition",
        "directive @tag on OBJECT type Query { ping: String } extend type Mutation @tag",
        "mutation { a }",
    );
    show(
        "S two schema definitions",
        "schema { query: Q1 } schema { mutation: M } type Q1 { a: String } type M { b: String }",
        "mutation { b }",
    );
    show(
        "T implicit baseline: field unknown on existing Mutation",
        "type Query { ping: String } type Mutation { a: String }",
        "mutation { nope }",
    );
    show(
        "U explicit query-only; unknown field on query root",
        "schema { query: Q } type Q { a: String }",
        "{ nope }",
    );
    show(
        "V explicit; schema with empty braces",
        "schema { } type Query { ping: String }",
        "{ ping }",
    );
    show(
        "W implicit; subscription against Query-only schema",
        "type Query { ping: String }",
        "subscription { ping }",
    );
    show(
        "X explicit all three; fragment on root",
        "schema { query: Q mutation: M } type Q { a: String } type M { b: String }",
        "query { ...F } fragment F on Q { a }",
    );
    show(
        "Y implicit; fragment typed on Mutation used in query when Mutation absent",
        "type Query { ping: String }",
        "query { ... on Mutation { a } }",
    );
    show(
        "Z case-sensitivity: type query (lowercase) implicit",
        "type query { ping: String }",
        "{ ping }",
    );
}
