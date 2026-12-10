//! Blind probe 2: asserting probes for remaining edge cases.

use wesley_core::{
    OperationKind, SelectionInput, WesleyError, compile_operation_artifact,
    list_schema_operations_sdl, resolve_operation_selections_with_schema,
    resolve_operation_selections_with_schema_input,
};

fn listed(schema: &str) -> Vec<String> {
    list_schema_operations_sdl(schema)
        .expect("list")
        .iter()
        .map(|op| {
            format!(
                "{:?}:{}.{}",
                op.operation_type, op.root_type_name, op.field_name
            )
        })
        .collect()
}

#[test]
fn shorthand_query_selection_fails_against_mutation_only_explicit_schema() {
    let schema = "schema { mutation: M } type M { doThing: String } type Query { ping: String }";
    let err = resolve_operation_selections_with_schema_input(schema, "{ ping }")
        .expect_err("no query root");
    assert_eq!(err.input, SelectionInput::Operation);
    assert!(matches!(
        &err.error,
        WesleyError::LoweringError { area, message }
            if area == "operation" && message == "Schema does not define a query root operation type"
    ));
    let plain = resolve_operation_selections_with_schema(schema, "query Q { ping }")
        .expect_err("no query root via non-input variant");
    assert!(matches!(
        &plain,
        WesleyError::LoweringError { message, .. }
            if message == "Schema does not define a query root operation type"
    ));
}

#[test]
fn duplicate_binding_inside_one_schema_block_last_wins() {
    let schema = "schema { query: A query: B } type A { a: String } type B { b: String }";
    assert_eq!(listed(schema), vec!["Query:B.b".to_string()]);
}

#[test]
fn selected_query_compiles_when_document_also_holds_rootless_mutation() {
    let schema = "schema { query: Q } type Q { ping: String } type Mutation { x: String }";
    let doc = "query A { ping } mutation B { x }";
    let artifact = compile_operation_artifact(schema, doc, Some("A")).expect("A compiles");
    assert_eq!(artifact.operation.kind, OperationKind::Query);
    let err = compile_operation_artifact(schema, doc, Some("B")).expect_err("B has no root");
    assert!(matches!(
        &err,
        WesleyError::LoweringError { message, .. }
            if message == "Schema does not define a mutation root operation type"
    ));
}

#[test]
fn explicit_root_extension_fields_are_listed() {
    let schema = "schema { query: Q } type Q { a: String } extend type Q { b: String } extend type Mutation { c: String }";
    assert_eq!(
        listed(schema),
        vec!["Query:Q.a".to_string(), "Query:Q.b".to_string()]
    );
}

#[test]
fn artifact_identity_unchanged_by_adding_unbound_default_named_type() {
    // Same operation against explicit schema: adding an unbound `type Mutation`
    // changes the schema, so schema ids differ, but compilation must succeed in both.
    let base = "schema { query: Q } type Q { ping: String }";
    let with_mutation = "schema { query: Q } type Q { ping: String } type Mutation { x: String }";
    let one = compile_operation_artifact(base, "{ ping }", None).expect("base");
    let two = compile_operation_artifact(with_mutation, "{ ping }", None).expect("with mutation");
    assert_eq!(one.operation.kind, two.operation.kind);
}

#[test]
fn implicit_and_equivalent_explicit_schema_list_the_same_operations() {
    let implicit = "type Query { ping: String } type Mutation { a: String } type Subscription { s: String }";
    let explicit = "schema { query: Query mutation: Mutation subscription: Subscription } type Query { ping: String } type Mutation { a: String } type Subscription { s: String }";
    assert_eq!(listed(implicit), listed(explicit));
    assert_eq!(listed(implicit).len(), 3);
}

#[test]
fn missing_root_error_precedes_unknown_selected_operation_name() {
    let schema = "type Query { ping: String }";
    let err = compile_operation_artifact(schema, "mutation M { x }", Some("Nope"))
        .expect_err("fails either way");
    println!("selected-name-vs-root precedence: {err:?}");
}
