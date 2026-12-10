//! Contract tests for preserving GraphQL operation root bindings in normalized SDL.

use wesley_core::{
    OperationType, compute_content_hash, compute_registry_hash, list_schema_operations_sdl,
    lower_schema_sdl, normalize_schema_sdl,
};

#[test]
fn normalizing_custom_query_and_extended_mutation_roots_preserves_operations_and_is_idempotent() {
    // Oracle: GraphQL specification (Schema definition & Schema extension) and
    // Wesley's idempotency and operation-resolution contracts.
    let sdl = r#"
        schema {
          query: CustomQuery
        }

        extend schema {
          mutation: CustomMutation
        }

        type CustomQuery {
          viewer(id: ID!): String
        }

        type CustomMutation {
          renameViewer(name: String!): Boolean!
        }
    "#;

    let mut before_ops = list_schema_operations_sdl(sdl)
        .unwrap_or_else(|error| panic!("original SDL should list operations, got {error:?}"));
    assert_eq!(before_ops.len(), 2);
    assert_eq!(before_ops[0].operation_type, OperationType::Query);
    assert_eq!(before_ops[0].root_type_name, "CustomQuery");
    assert_eq!(before_ops[0].field_name, "viewer");
    assert_eq!(before_ops[1].operation_type, OperationType::Mutation);
    assert_eq!(before_ops[1].root_type_name, "CustomMutation");
    assert_eq!(before_ops[1].field_name, "renameViewer");

    let original_ir = lower_schema_sdl(sdl)
        .unwrap_or_else(|error| panic!("original SDL should lower, got {error:?}"));
    let normalized = normalize_schema_sdl(sdl)
        .unwrap_or_else(|error| panic!("original SDL should normalize, got {error:?}"));

    let mut after_ops = list_schema_operations_sdl(&normalized).unwrap_or_else(|error| {
        panic!("normalized SDL should list operations, got {error:?}\n{normalized}")
    });
    before_ops.sort_by(|left, right| {
        (&left.root_type_name, &left.field_name).cmp(&(&right.root_type_name, &right.field_name))
    });
    after_ops.sort_by(|left, right| {
        (&left.root_type_name, &left.field_name).cmp(&(&right.root_type_name, &right.field_name))
    });
    assert_eq!(
        after_ops, before_ops,
        "normalized SDL dropped or altered operation root bindings:\n{normalized}"
    );

    let re_lowered = lower_schema_sdl(&normalized).unwrap_or_else(|error| {
        panic!("normalized SDL should re-lower, got {error:?}\n{normalized}")
    });
    assert_eq!(re_lowered, original_ir);

    let re_normalized = normalize_schema_sdl(&normalized).unwrap_or_else(|error| {
        panic!("normalized SDL should re-normalize, got {error:?}\n{normalized}")
    });
    assert_eq!(re_normalized, normalized);

    assert_eq!(
        compute_content_hash(&re_normalized),
        compute_content_hash(&normalized)
    );
    assert_eq!(
        compute_registry_hash(&re_lowered)
            .unwrap_or_else(|error| panic!("re-lowered IR should hash, got {error:?}")),
        compute_registry_hash(&original_ir)
            .unwrap_or_else(|error| panic!("original IR should hash, got {error:?}"))
    );
}

#[test]
fn normalizing_implicit_root_schema_omits_schema_block_and_preserves_hashes() {
    // Oracle: GraphQL implicit root type defaults (Query/Mutation/Subscription)
    // and Wesley's backward-compatible hash stability for implicit-root schemas.
    let implicit_sdl = r#"
        type Query {
          health: String!
        }
    "#;
    let explicit_sdl = r#"
        schema {
          query: Query
        }

        type Query {
          health: String!
        }
    "#;

    let implicit_normalized = normalize_schema_sdl(implicit_sdl)
        .unwrap_or_else(|error| panic!("implicit SDL should normalize, got {error:?}"));
    assert!(
        !implicit_normalized.contains("schema {"),
        "implicit-root schema must not synthesize a schema block:\n{implicit_normalized}"
    );
    assert_eq!(
        normalize_schema_sdl(&implicit_normalized).unwrap_or_else(|error| panic!(
            "implicit normalized SDL should re-normalize: {error:?}"
        )),
        implicit_normalized
    );

    let implicit_ops = list_schema_operations_sdl(&implicit_normalized)
        .unwrap_or_else(|error| panic!("implicit normalized SDL should list ops: {error:?}"));
    assert_eq!(implicit_ops.len(), 1);
    assert_eq!(implicit_ops[0].operation_type, OperationType::Query);
    assert_eq!(implicit_ops[0].root_type_name, "Query");

    let implicit_ir = lower_schema_sdl(implicit_sdl)
        .unwrap_or_else(|error| panic!("implicit SDL should lower: {error:?}"));
    let explicit_normalized = normalize_schema_sdl(explicit_sdl)
        .unwrap_or_else(|error| panic!("explicit SDL should normalize: {error:?}"));
    let explicit_ir = lower_schema_sdl(explicit_sdl)
        .unwrap_or_else(|error| panic!("explicit SDL should lower: {error:?}"));

    assert_ne!(
        compute_content_hash(&explicit_normalized),
        compute_content_hash(&implicit_normalized),
        "explicit schema block must be reflected in normalized SDL content hash"
    );
    assert_eq!(
        compute_registry_hash(&explicit_ir)
            .unwrap_or_else(|error| panic!("explicit IR should hash: {error:?}")),
        compute_registry_hash(&implicit_ir)
            .unwrap_or_else(|error| panic!("implicit IR should hash: {error:?}")),
        "WesleyIR registry hash remains unchanged when schemaRoots is not part of L1 IR"
    );
}
