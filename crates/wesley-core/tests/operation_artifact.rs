//! Contracts for compiling, registering and resolving operation artifacts.

#[path = "operation_artifact/argument_validation.rs"]
mod argument_validation;
#[path = "operation_artifact/directives.rs"]
mod directives;
#[path = "operation_artifact/identity.rs"]
mod identity;
#[path = "operation_artifact/payload.rs"]
mod payload;
#[path = "operation_artifact/registration.rs"]
mod registration;
#[path = "operation_artifact/requirements.rs"]
mod requirements;
#[path = "operation_artifact/selection_validation.rs"]
mod selection_validation;

use wesley_core::{
    CodecField, DirectiveRecord, OperationKind, compile_operation_artifact,
    compile_operation_artifact_registration,
};

const WORKSPACE_SCHEMA: &str =
    include_str!("../../../test/fixtures/operation-artifacts/workspace_schema.graphql");

const RENAME_SYMBOL_OPERATION: &str =
    include_str!("../../../test/fixtures/operation-artifacts/rename_symbol.graphql");

#[test]
fn compiles_runtime_operation_into_domain_empty_operation_artifact() {
    let schema = WORKSPACE_SCHEMA;
    let operation = RENAME_SYMBOL_OPERATION;

    let artifact = compile_operation_artifact(schema, operation, Some("RenameSymbol"))
        .expect("operation artifact should compile");
    let repeated = compile_operation_artifact(schema, operation, Some("RenameSymbol"))
        .expect("operation artifact should compile repeatedly");
    let registration =
        compile_operation_artifact_registration(schema, operation, Some("RenameSymbol"))
            .expect("operation artifact registration should compile");

    assert_eq!(artifact.schema_id.len(), 64);
    assert_eq!(artifact.artifact_id.len(), 64);
    assert_eq!(artifact.artifact_hash.len(), 64);
    assert_eq!(artifact.requirements_digest.len(), 64);
    assert_eq!(artifact.operation.operation_id.len(), 64);
    assert_eq!(
        artifact.operation.operation_id,
        repeated.operation.operation_id
    );
    assert_eq!(artifact.artifact_id, repeated.artifact_id);
    assert_eq!(artifact.artifact_hash, repeated.artifact_hash);
    assert_eq!(artifact.requirements_digest, repeated.requirements_digest);
    assert_eq!(artifact.registration, registration);
    assert_eq!(artifact.registration.artifact_id, artifact.artifact_id);
    assert_eq!(artifact.registration.artifact_hash, artifact.artifact_hash);
    assert_eq!(artifact.registration.schema_id, artifact.schema_id);
    assert_eq!(
        artifact.registration.operation_id,
        artifact.operation.operation_id
    );
    assert_eq!(
        artifact.registration.requirements_digest,
        artifact.requirements_digest
    );

    assert_eq!(artifact.operation.name.as_deref(), Some("RenameSymbol"));
    assert_eq!(artifact.operation.kind, OperationKind::Mutation);
    assert_eq!(artifact.operation.root_field, "renameSymbol");

    assert_contains_directive(
        &artifact.operation.directives,
        "Mutation.renameSymbol",
        "example_access",
        serde_json::json!({
            "reads": ["workspace.files", "symbol.index"],
            "writes": ["workspace.files"],
            "forbids": ["secrets", "git.refs"],
        }),
    );

    let requirements = &artifact.requirements;
    assert!(requirements.identity.required);
    assert!(requirements.identity.accepted_principal_kinds.is_empty());
    assert!(requirements.required_permissions.is_empty());
    assert!(requirements.forbidden_resources.is_empty());

    let input = find_codec_field(&artifact.operation.variable_shape.fields, "input");
    assert_eq!(
        artifact.operation.variable_shape.type_name,
        "RenameSymbolVariables"
    );
    assert_eq!(input.type_ref.base, "RenameSymbolInput");
    assert!(input.required);
    assert!(!input.list);

    assert_eq!(
        artifact.operation.payload_shape.type_name,
        "RenameSymbolResult"
    );
    let witness_digest = find_codec_field(
        &artifact.operation.payload_shape.fields,
        "receipt.witnessDigest",
    );
    assert_eq!(witness_digest.type_ref.base, "String");
    assert!(witness_digest.required);
}

fn assert_contains_directive(
    directives: &[DirectiveRecord],
    coordinate: &str,
    name: &str,
    arguments: serde_json::Value,
) {
    let directive = directives
        .iter()
        .find(|directive| directive.coordinate == coordinate && directive.name == name)
        .unwrap_or_else(|| panic!("directive {coordinate} @{name} should be preserved"));
    let actual: serde_json::Value = serde_json::from_str(&directive.arguments_canonical_json)
        .expect("directive arguments should be JSON");
    assert_eq!(actual, arguments);
}

fn find_codec_field<'a>(fields: &'a [CodecField], name: &str) -> &'a CodecField {
    fields
        .iter()
        .find(|field| field.name == name)
        .unwrap_or_else(|| panic!("codec field {name} should exist"))
}

fn assert_operation_lowering_error(
    result: Result<wesley_core::OperationArtifact, wesley_core::WesleyError>,
) {
    match result {
        Err(wesley_core::WesleyError::LoweringError { area, .. }) => {
            assert_eq!(area, "operation");
        }
        Err(error) => panic!("expected operation lowering error, got {error:?}"),
        Ok(_) => panic!("operation artifact should reject invalid operation"),
    }
}
