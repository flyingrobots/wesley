//! Moriarty probes for PR #1106 (Baker Street case bs-wesley-pr1106-r1). Each probe
//! prints its observation; assertions encode the spec-derived expectation named in
//! the comment, so a failure is a reported counterexample.

use wesley_core::{
    OperationType, compile_operation_artifact, list_schema_operations_sdl, normalize_schema_sdl,
    resolve_operation_selections_with_schema_input,
};

fn listed(schema: &str) -> Result<Vec<(OperationType, String, String)>, String> {
    list_schema_operations_sdl(schema)
        .map(|ops| {
            ops.into_iter()
                .map(|o| (o.operation_type, o.root_type_name, o.field_name))
                .collect()
        })
        .map_err(|e| format!("{e:?}"))
}

// P1: implicit schema whose Query/Mutation exist only as `extend type`.
#[test]
fn p1_extension_only_root_objects() {
    let schema = r#"
        extend type Query { ping: String! }
        extend type Mutation { doThing: String! }
    "#;
    println!("P1 list: {:?}", listed(schema));
    println!(
        "P1 compile mutation: {:?}",
        compile_operation_artifact(schema, "mutation M { doThing }", Some("M")).map(|a| a.operation.kind)
    );
    println!(
        "P1 select: {:?}",
        resolve_operation_selections_with_schema_input(schema, "mutation M { doThing }")
    );
}

// P2: `extend schema` placed before the `schema` definition. Spec: the extension
// extends the schema regardless of document order; mutation root is RootMutation,
// and type Mutation (not bound) is ordinary.
#[test]
fn p2_extension_before_definition() {
    let schema = r#"
        extend schema { mutation: RootMutation }
        schema { query: RootQuery }
        type RootQuery { ping: String! }
        type RootMutation { doThing: String! }
        type Mutation { ordinary: String! }
    "#;
    let l = listed(schema);
    println!("P2 list: {l:?}");
    assert_eq!(
        l.unwrap(),
        vec![
            (OperationType::Query, "RootQuery".into(), "ping".into()),
            (OperationType::Mutation, "RootMutation".into(), "doThing".into()),
        ]
    );
}

// P3: schema identity. Explicit query-only schema beside `type Mutation` vs the
// same types with implicit roots. These schemas have different root operation
// types (spec 3.3.1); does compile_operation_artifact give them the same schema_id?
#[test]
fn p3_schema_id_does_not_see_roots() {
    let explicit = r#"
        schema { query: Query }
        type Query { ping: String! }
        type Mutation { doThing: String! }
    "#;
    let implicit = r#"
        type Query { ping: String! }
        type Mutation { doThing: String! }
    "#;
    let a = compile_operation_artifact(explicit, "query P { ping }", Some("P")).unwrap();
    let b = compile_operation_artifact(implicit, "query P { ping }", Some("P")).unwrap();
    println!("P3 explicit schema_id={} artifact_id={}", a.schema_id, a.artifact_id);
    println!("P3 implicit schema_id={} artifact_id={}", b.schema_id, b.artifact_id);
    let m_implicit = compile_operation_artifact(implicit, "mutation M { doThing }", Some("M"));
    let m_explicit = compile_operation_artifact(explicit, "mutation M { doThing }", Some("M"));
    println!(
        "P3 mutation vs implicit: schema_id={:?}",
        m_implicit.as_ref().map(|a| a.schema_id.clone())
    );
    println!("P3 mutation vs explicit: {:?}", m_explicit.as_ref().map(|a| a.schema_id.clone()).map_err(|e| format!("{e:?}")));
    println!("P3 schema_id equal across different root sets: {}", a.schema_id == b.schema_id);
}

// P4: normalize round trip. Root operation set of normalize(s) vs s.
#[test]
fn p4_normalize_round_trip_changes_roots() {
    let explicit = r#"
        schema { query: Query }
        type Query { ping: String! }
        type Mutation { doThing: String! }
    "#;
    let normalized = normalize_schema_sdl(explicit).unwrap();
    println!("P4 normalized:\n{normalized}");
    println!("P4 list(original):   {:?}", listed(explicit));
    println!("P4 list(normalized): {:?}", listed(&normalized));
}

// P5: an operation with no selection set against a missing root kind.
#[test]
fn p5_missing_selection_set_against_missing_root() {
    let schema = r#"
        schema { query: Query }
        type Query { ping: String! }
        type Mutation { doThing: String! }
    "#;
    println!(
        "P5 select (no selection set): {:?}",
        resolve_operation_selections_with_schema_input(schema, "mutation M")
    );
    println!(
        "P5 select (empty braces): {:?}",
        resolve_operation_selections_with_schema_input(schema, "mutation M { }")
    );
}

// P6: two `schema` definitions (spec: invalid, at most one).
#[test]
fn p6_two_schema_definitions() {
    let schema = r#"
        schema { query: Query }
        schema { mutation: Mutation }
        type Query { ping: String! }
        type Mutation { doThing: String! }
    "#;
    println!("P6 list: {:?}", listed(schema));
}

// P7: same type bound to two kinds (spec 3.3.1 Oct 2021: must all be different).
#[test]
fn p7_same_type_two_kinds() {
    let schema = r#"
        schema { query: Root, mutation: Root }
        type Root { ping: String! }
    "#;
    println!("P7 list: {:?}", listed(schema));
}

// P8: implicit schema with `interface Mutation` / `input Subscription`: not object
// types, so not default roots (graphql-js would bind them and then fail validation).
#[test]
fn p8_non_object_default_names() {
    let schema = r#"
        type Query { ping: String! }
        interface Mutation { doThing: String! }
    "#;
    println!("P8 list: {:?}", listed(schema));
    println!(
        "P8 compile: {:?}",
        compile_operation_artifact(schema, "mutation M { doThing }", Some("M")).map(|a| a.operation.kind).map_err(|e| format!("{e:?}"))
    );
}

// P9: implicit schema, extend schema rebinds query to another type while type
// Query exists (spec-invalid redefinition, #1115 family but for query).
#[test]
fn p9_extension_rebinds_query_on_implicit() {
    let schema = r#"
        extend schema { query: Other }
        type Query { ping: String! }
        type Other { pong: String! }
    "#;
    println!("P9 list: {:?}", listed(schema));
}

// P10: shorthand query against explicit mutation-only schema.
#[test]
fn p10_shorthand_query_on_mutation_only() {
    let schema = r#"
        schema { mutation: M }
        type M { doThing: String! }
        type Query { ping: String! }
    "#;
    println!(
        "P10 compile shorthand: {:?}",
        compile_operation_artifact(schema, "{ ping }", None).map(|a| a.operation.kind).map_err(|e| format!("{e:?}"))
    );
    println!(
        "P10 select shorthand: {:?}",
        resolve_operation_selections_with_schema_input(schema, "{ ping }")
    );
}
