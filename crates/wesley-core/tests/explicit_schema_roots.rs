//! Contracts for implicit, explicit, and extension-declared schema root bindings.

use wesley_core::{
    OperationKind, OperationType, SelectionInput, WesleyError, compile_operation_artifact,
    list_schema_operations_sdl, lower_schema_sdl, normalize_schema_sdl,
    resolve_operation_selections_with_schema_input,
};

#[test]
fn explicit_query_only_schema_omits_ordinary_mutation_object() {
    let schema = r#"
        schema {
          query: RootQuery
        }

        type RootQuery {
          ping: String!
        }

        type Mutation {
          createThing: String!
        }
    "#;
    let operation = "mutation CreateThing { createThing }";

    let operations = list_schema_operations_sdl(schema).expect("schema operations should list");
    assert_eq!(operations.len(), 1);
    assert_eq!(operations[0].operation_type, OperationType::Query);
    assert_eq!(operations[0].root_type_name, "RootQuery");
    assert_eq!(operations[0].field_name, "ping");

    let compile_err = compile_operation_artifact(schema, operation, Some("CreateThing"))
        .expect_err("omitted mutation root must fail compilation");
    assert!(
        matches!(
            &compile_err,
            WesleyError::LoweringError { area, message }
                if area == "operation"
                    && message == "Schema does not define a mutation root operation type"
        ),
        "unexpected compile error: {compile_err:?}"
    );

    let selection_err = resolve_operation_selections_with_schema_input(schema, operation)
        .expect_err("omitted mutation root must fail selection resolution");
    assert_eq!(selection_err.input, SelectionInput::Operation);
    assert!(
        matches!(
            &selection_err.error,
            WesleyError::LoweringError { area, message }
                if area == "operation"
                    && message == "Schema does not define a mutation root operation type"
        ),
        "unexpected selection error: {selection_err:?}"
    );
}

#[test]
fn explicit_query_only_schema_omits_ordinary_subscription_object() {
    let schema = r#"
        schema {
          query: RootQuery
        }

        type RootQuery {
          ping: String!
        }

        type Subscription {
          onThing: String!
        }
    "#;
    let operation = "subscription OnThing { onThing }";

    let operations = list_schema_operations_sdl(schema).expect("schema operations should list");
    assert_eq!(operations.len(), 1);
    assert_eq!(operations[0].operation_type, OperationType::Query);
    assert_eq!(operations[0].root_type_name, "RootQuery");
    assert_eq!(operations[0].field_name, "ping");

    let compile_err = compile_operation_artifact(schema, operation, Some("OnThing"))
        .expect_err("omitted subscription root must fail compilation");
    assert!(
        matches!(
            &compile_err,
            WesleyError::LoweringError { area, message }
                if area == "operation"
                    && message == "Schema does not define a subscription root operation type"
        ),
        "unexpected compile error: {compile_err:?}"
    );

    let selection_err = resolve_operation_selections_with_schema_input(schema, operation)
        .expect_err("omitted subscription root must fail selection resolution");
    assert_eq!(selection_err.input, SelectionInput::Operation);
    assert!(
        matches!(
            &selection_err.error,
            WesleyError::LoweringError { area, message }
                if area == "operation"
                    && message == "Schema does not define a subscription root operation type"
        ),
        "unexpected selection error: {selection_err:?}"
    );
}

#[test]
fn explicit_mutation_only_schema_omits_ordinary_query_object() {
    let schema = r#"
        schema {
          mutation: RootMutation
        }

        type RootMutation {
          doThing: String!
        }

        type Query {
          ping: String!
        }
    "#;
    let shorthand_query = "{ ping }";

    let operations = list_schema_operations_sdl(schema).expect("schema operations should list");
    assert_eq!(operations.len(), 1);
    assert_eq!(operations[0].operation_type, OperationType::Mutation);
    assert_eq!(operations[0].root_type_name, "RootMutation");
    assert_eq!(operations[0].field_name, "doThing");

    let compile_err = compile_operation_artifact(schema, shorthand_query, None)
        .expect_err("omitted query root must fail shorthand query compilation");
    assert!(
        matches!(
            &compile_err,
            WesleyError::LoweringError { area, message }
                if area == "operation"
                    && message == "Schema does not define a query root operation type"
        ),
        "unexpected compile error: {compile_err:?}"
    );
}

#[test]
fn implicit_root_schema_control_lists_and_compiles_all_three_operation_kinds() {
    let schema = r#"
        type Query {
          ping: String!
        }

        type Mutation {
          createThing: String!
        }

        type Subscription {
          onThing: String!
        }
    "#;

    let operations = list_schema_operations_sdl(schema).expect("implicit operations should list");
    assert_eq!(operations.len(), 3);
    assert_eq!(operations[0].operation_type, OperationType::Query);
    assert_eq!(operations[1].operation_type, OperationType::Mutation);
    assert_eq!(operations[2].operation_type, OperationType::Subscription);

    let query_artifact = compile_operation_artifact(schema, "query Ping { ping }", Some("Ping"))
        .expect("implicit query should compile");
    assert_eq!(query_artifact.operation.kind, OperationKind::Query);

    let mutation_artifact = compile_operation_artifact(
        schema,
        "mutation CreateThing { createThing }",
        Some("CreateThing"),
    )
    .expect("implicit mutation should compile");
    assert_eq!(mutation_artifact.operation.kind, OperationKind::Mutation);

    let subscription_artifact =
        compile_operation_artifact(schema, "subscription OnThing { onThing }", Some("OnThing"))
            .expect("implicit subscription should compile");
    assert_eq!(
        subscription_artifact.operation.kind,
        OperationKind::Subscription
    );

    assert_eq!(
        resolve_operation_selections_with_schema_input(
            schema,
            "mutation CreateThing { createThing }"
        )
        .expect("implicit mutation selection should resolve"),
        vec!["Mutation.createThing".to_string()]
    );
}

#[test]
fn explicit_schema_with_all_declared_roots_lists_and_compiles_custom_names() {
    let schema = r#"
        schema {
          query: CustomQuery
          mutation: CustomMutation
          subscription: CustomSubscription
        }

        type CustomQuery {
          ping: String!
        }

        type CustomMutation {
          createThing: String!
        }

        type CustomSubscription {
          onThing: String!
        }
    "#;

    let operations = list_schema_operations_sdl(schema).expect("explicit operations should list");
    assert_eq!(operations.len(), 3);
    assert_eq!(operations[0].root_type_name, "CustomQuery");
    assert_eq!(operations[1].root_type_name, "CustomMutation");
    assert_eq!(operations[2].root_type_name, "CustomSubscription");

    let mutation_artifact = compile_operation_artifact(
        schema,
        "mutation CreateThing { createThing }",
        Some("CreateThing"),
    )
    .expect("explicit mutation should compile");
    assert_eq!(mutation_artifact.operation.kind, OperationKind::Mutation);

    assert_eq!(
        resolve_operation_selections_with_schema_input(schema, "subscription OnThing { onThing }")
            .expect("explicit subscription selection should resolve"),
        vec!["CustomSubscription.onThing".to_string()]
    );
}

#[test]
fn schema_extension_fills_omitted_slot_without_populating_other_omitted_slots() {
    let schema = r#"
        schema {
          query: RootQuery
        }

        extend schema {
          mutation: RootMutation
        }

        type RootQuery {
          ping: String!
        }

        type RootMutation {
          doThing: String!
        }

        type Subscription {
          onThing: String!
        }
    "#;

    let operations = list_schema_operations_sdl(schema).expect("extended operations should list");
    assert_eq!(operations.len(), 2);
    assert_eq!(operations[0].operation_type, OperationType::Query);
    assert_eq!(operations[0].root_type_name, "RootQuery");
    assert_eq!(operations[1].operation_type, OperationType::Mutation);
    assert_eq!(operations[1].root_type_name, "RootMutation");

    let mutation_artifact =
        compile_operation_artifact(schema, "mutation DoThing { doThing }", Some("DoThing"))
            .expect("extension-declared mutation should compile");
    assert_eq!(mutation_artifact.operation.kind, OperationKind::Mutation);

    assert_eq!(
        resolve_operation_selections_with_schema_input(schema, "mutation DoThing { doThing }")
            .expect("extension-declared mutation selection should resolve"),
        vec!["RootMutation.doThing".to_string()]
    );

    let subscription_err =
        compile_operation_artifact(schema, "subscription OnThing { onThing }", Some("OnThing"))
            .expect_err("unextended subscription slot must remain unavailable");
    assert!(
        matches!(
            &subscription_err,
            WesleyError::LoweringError { area, message }
                if area == "operation"
                    && message == "Schema does not define a subscription root operation type"
        ),
        "unexpected subscription error: {subscription_err:?}"
    );
}

#[test]
fn implicit_root_schema_without_mutation_type_has_no_mutation_root() {
    // Oracle: GraphQL specification, October 2021, §3.3.1 Root Operation Types
    // (Default Root Operation Type Names): without a schema definition, a type
    // named "Mutation" is presumed to be the mutation root. With no such type,
    // the schema has no mutation root, so a mutation names an absent root.
    let schema = r#"
        type Query {
          ping: String!
        }
    "#;
    let operation = "mutation CreateThing { createThing }";

    let compile_err = compile_operation_artifact(schema, operation, Some("CreateThing"))
        .expect_err("absent implicit mutation root must fail compilation");
    assert!(
        matches!(
            &compile_err,
            WesleyError::LoweringError { area, message }
                if area == "operation"
                    && message == "Schema does not define a mutation root operation type"
        ),
        "unexpected compile error: {compile_err:?}"
    );

    let selection_err = resolve_operation_selections_with_schema_input(schema, operation)
        .expect_err("absent implicit mutation root must fail selection resolution");
    assert_eq!(selection_err.input, SelectionInput::Operation);
    assert!(
        matches!(
            &selection_err.error,
            WesleyError::LoweringError { area, message }
                if area == "operation"
                    && message == "Schema does not define a mutation root operation type"
        ),
        "unexpected selection error: {selection_err:?}"
    );
}

#[test]
fn schema_extension_adds_mutation_root_to_implicit_root_schema_and_keeps_default_roots() {
    // Oracle: GraphQL specification, October 2021. §3.3.1 Root Operation Types
    // (Default Root Operation Type Names): with no schema definition, the types
    // named "Query" and "Subscription" are the query and subscription roots.
    // §3.3.2 Schema Extension: an extension represents "a schema which has been
    // extended from an original schema", for example one that "adds additional
    // operation types". The extension adds a mutation root; it does not remove
    // the original schema's default roots.
    let schema = r#"
        extend schema {
          mutation: RootMutation
        }

        type Query {
          ping: String!
        }

        type RootMutation {
          doThing: String!
        }

        type Subscription {
          onThing: String!
        }
    "#;

    let operations = list_schema_operations_sdl(schema).expect("extended operations should list");
    let listed: Vec<(OperationType, &str, &str)> = operations
        .iter()
        .map(|operation| {
            (
                operation.operation_type,
                operation.root_type_name.as_str(),
                operation.field_name.as_str(),
            )
        })
        .collect();
    assert_eq!(
        listed,
        vec![
            (OperationType::Query, "Query", "ping"),
            (OperationType::Mutation, "RootMutation", "doThing"),
            (OperationType::Subscription, "Subscription", "onThing"),
        ]
    );

    let mutation_artifact =
        compile_operation_artifact(schema, "mutation DoThing { doThing }", Some("DoThing"))
            .expect("extension-declared mutation should compile");
    assert_eq!(mutation_artifact.operation.kind, OperationKind::Mutation);

    assert_eq!(
        resolve_operation_selections_with_schema_input(schema, "query Ping { ping }")
            .expect("implicit query selection should resolve"),
        vec!["Query.ping".to_string()]
    );
}

#[test]
fn implicit_root_schema_counts_extension_only_mutation_type_as_root() {
    // Oracle: Wesley's documented root rule (crates/wesley-core/README.md and
    // the #1040 CHANGELOG entry): without a schema definition, the roots are
    // the object types named Query, Mutation and Subscription that the document
    // defines or extends. graphql-js would reject extending an undefined type,
    // so this pins Wesley's rule, not GraphQL's.
    let schema = r#"
        type Query {
          ping: String!
        }

        extend type Mutation {
          createThing: String!
        }
    "#;
    let operation = "mutation CreateThing { createThing }";

    let operations = list_schema_operations_sdl(schema).expect("schema operations should list");
    let listed: Vec<(OperationType, &str, &str)> = operations
        .iter()
        .map(|operation| {
            (
                operation.operation_type,
                operation.root_type_name.as_str(),
                operation.field_name.as_str(),
            )
        })
        .collect();
    assert_eq!(
        listed,
        vec![
            (OperationType::Query, "Query", "ping"),
            (OperationType::Mutation, "Mutation", "createThing"),
        ]
    );

    let artifact = compile_operation_artifact(schema, operation, Some("CreateThing"))
        .expect("extension-only mutation root should compile");
    assert_eq!(artifact.operation.kind, OperationKind::Mutation);

    assert_eq!(
        resolve_operation_selections_with_schema_input(schema, operation)
            .expect("extension-only mutation selection should resolve"),
        vec!["Mutation.createThing".to_string()]
    );
}

#[test]
fn multiple_schema_definitions_are_rejected_when_lowering() {
    // Oracle: GraphQL specification, October 2021, §3.3 Schema: a document
    // contains at most one schema definition.
    let two_defs = "schema { query: Query }\n\
                    schema { mutation: Q2 }\n\
                    type Query { a: Int }\n\
                    type Q2 { b: Int }\n";
    let expected_two = WesleyError::LoweringError {
        message: "document has 2 schema definitions, expected at most one".to_owned(),
        area: "schema".to_owned(),
    };

    assert_eq!(lower_schema_sdl(two_defs), Err(expected_two.clone()));
    assert_eq!(
        list_schema_operations_sdl(two_defs),
        Err(expected_two.clone())
    );
    assert_eq!(normalize_schema_sdl(two_defs), Err(expected_two.clone()));
    assert_eq!(
        compile_operation_artifact(two_defs, "query A { a }", Some("A")),
        Err(expected_two.clone())
    );
    let selection_err = resolve_operation_selections_with_schema_input(two_defs, "query A { a }")
        .err()
        .unwrap_or_else(|| panic!("expected schema error for two schema definitions"));
    assert_eq!(selection_err.input, SelectionInput::Schema);
    assert_eq!(selection_err.error, expected_two);

    let three_defs = "schema { query: Query }\n\
                      schema { mutation: Q2 }\n\
                      schema { subscription: Q3 }\n\
                      type Query { a: Int }\n\
                      type Q2 { b: Int }\n\
                      type Q3 { c: Int }\n";
    let expected_three = WesleyError::LoweringError {
        message: "document has 3 schema definitions, expected at most one".to_owned(),
        area: "schema".to_owned(),
    };
    assert_eq!(lower_schema_sdl(three_defs), Err(expected_three.clone()));
    assert_eq!(list_schema_operations_sdl(three_defs), Err(expected_three));

    let repeated_directive_defs = "directive @tag on SCHEMA\n\
                                   schema @tag { query: Query }\n\
                                   schema @tag { mutation: Q2 }\n\
                                   type Query { a: Int }\n\
                                   type Q2 { b: Int }\n";
    let expected_two_again = WesleyError::LoweringError {
        message: "document has 2 schema definitions, expected at most one".to_owned(),
        area: "schema".to_owned(),
    };
    assert_eq!(
        lower_schema_sdl(repeated_directive_defs),
        Err(expected_two_again.clone())
    );
    assert_eq!(
        list_schema_operations_sdl(repeated_directive_defs),
        Err(expected_two_again)
    );
}

#[test]
fn braceless_schema_definition_is_rejected_when_lowering() {
    // Oracle: GraphQL specification, October 2021, §3.3 Schema grammar:
    // `SchemaDefinition : Description? schema Directives? { RootOperationTypeDefinition+ }`.
    // A schema definition must list at least one root operation type.
    let sdl = "directive @tag on SCHEMA\n\
               schema @tag\n\
               type Query { a: Int }\n";
    let expected = WesleyError::LoweringError {
        message: "schema definition binds no root operation type".to_owned(),
        area: "schema".to_owned(),
    };

    assert_eq!(lower_schema_sdl(sdl), Err(expected.clone()));
    assert_eq!(list_schema_operations_sdl(sdl), Err(expected.clone()));
    assert_eq!(normalize_schema_sdl(sdl), Err(expected.clone()));
    assert_eq!(
        compile_operation_artifact(sdl, "query A { a }", Some("A")),
        Err(expected.clone())
    );
    let selection_err = resolve_operation_selections_with_schema_input(sdl, "query A { a }")
        .err()
        .unwrap_or_else(|| panic!("expected schema error for braceless schema definition"));
    assert_eq!(selection_err.input, SelectionInput::Schema);
    assert_eq!(selection_err.error, expected);

    for bare_form in [
        "schema\ntype Query { a: Int }\n",
        "\"Storefront\" schema\ntype Query { a: Int }\n",
    ] {
        assert_eq!(lower_schema_sdl(bare_form), Err(expected.clone()));
        assert_eq!(list_schema_operations_sdl(bare_form), Err(expected.clone()));
    }
}

#[test]
fn braceless_schema_definition_with_schema_extension_is_rejected() {
    // Oracle: GraphQL specification, October 2021, §3.3 Schema grammar: the
    // `schema` definition itself requires `{ RootOperationTypeDefinition+ }`;
    // a separate `extend schema` binding does not make `schema @tag` valid.
    let sdl = "directive @tag on SCHEMA\n\
               schema @tag\n\
               extend schema { query: Query }\n\
               type Query { a: Int }\n";
    let expected = WesleyError::LoweringError {
        message: "schema definition binds no root operation type".to_owned(),
        area: "schema".to_owned(),
    };

    assert_eq!(lower_schema_sdl(sdl), Err(expected.clone()));
    assert_eq!(list_schema_operations_sdl(sdl), Err(expected.clone()));
    assert_eq!(normalize_schema_sdl(sdl), Err(expected));
}

#[test]
fn directive_only_schema_extension_keeps_implicit_roots() {
    // Oracle: GraphQL specification, October 2021, §3.3.2 Schema Extension:
    // `extend schema Directives` is valid without a `{ ... }` block and leaves
    // implicit default roots intact.
    let sdl = "directive @tag on SCHEMA\n\
               extend schema @tag\n\
               type Query { a: Int }\n";

    let ir = lower_schema_sdl(sdl).unwrap_or_else(|error| panic!("SDL should lower: {error:?}"));
    assert_eq!(
        ir.operation_roots
            .as_ref()
            .and_then(|roots| roots.query.as_deref()),
        Some("Query")
    );
    let operations = list_schema_operations_sdl(sdl)
        .unwrap_or_else(|error| panic!("SDL should list operations: {error:?}"));
    assert_eq!(operations.len(), 1);
    assert_eq!(operations[0].operation_type, OperationType::Query);
    assert_eq!(operations[0].root_type_name, "Query");
    assert_eq!(operations[0].field_name, "a");
}
