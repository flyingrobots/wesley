use super::{RENAME_SYMBOL_OPERATION, WORKSPACE_SCHEMA};
use wesley_core::OperationArtifactResolver;
use wesley_core::{
    InMemoryOperationArtifactRegistry, PermissionAction, ResolveError, compile_operation_artifact,
    compile_operation_artifact_registration, compile_runtime_optic,
    compile_runtime_optic_registration,
};

#[test]
#[allow(deprecated)]
fn runtime_optic_public_aliases_preserve_v0_1_api() {
    let schema = WORKSPACE_SCHEMA;
    let operation = RENAME_SYMBOL_OPERATION;

    let renamed = compile_operation_artifact(schema, operation, Some("RenameSymbol"))
        .expect("operation artifact should compile");
    let compatibility = compile_runtime_optic(schema, operation, Some("RenameSymbol"))
        .expect("compatibility alias should compile");
    let renamed_registration =
        compile_operation_artifact_registration(schema, operation, Some("RenameSymbol"))
            .expect("operation artifact registration should compile");
    let compatibility_registration =
        compile_runtime_optic_registration(schema, operation, Some("RenameSymbol"))
            .expect("compatibility registration alias should compile");

    assert_eq!(compatibility, renamed);
    assert_eq!(compatibility_registration, renamed_registration);
}

#[test]
fn resolves_artifact_by_registration_descriptor_and_rejects_tampering() {
    let schema = WORKSPACE_SCHEMA;
    let operation = RENAME_SYMBOL_OPERATION;
    let artifact = compile_operation_artifact(schema, operation, Some("RenameSymbol"))
        .expect("operation artifact should compile");
    let registration = artifact.registration.clone();

    let mut registry = InMemoryOperationArtifactRegistry::new();
    assert!(registry.is_empty());
    let stored_registration = registry.insert(artifact.clone());
    assert_eq!(registry.len(), 1);
    assert_eq!(stored_registration, registration);

    let resolved = registry
        .resolve_operation_artifact(&registration)
        .expect("registration descriptor should resolve");
    assert_eq!(resolved, artifact);

    let mut tampered_schema = registration.clone();
    tampered_schema.schema_id = "tampered-schema".to_string();
    assert!(matches!(
        registry.resolve_operation_artifact(&tampered_schema),
        Err(ResolveError::SchemaIdMismatch { .. })
    ));

    let mut tampered_artifact_hash = registration.clone();
    tampered_artifact_hash.artifact_hash = "tampered-artifact-hash".to_string();
    assert!(matches!(
        registry.resolve_operation_artifact(&tampered_artifact_hash),
        Err(ResolveError::ArtifactHashMismatch { .. })
    ));

    let mut tampered_operation = registration.clone();
    tampered_operation.operation_id = "tampered-operation-id".to_string();
    assert!(matches!(
        registry.resolve_operation_artifact(&tampered_operation),
        Err(ResolveError::OperationIdMismatch { .. })
    ));

    let mut tampered_requirements = registration.clone();
    tampered_requirements.requirements_digest = "tampered-requirements".to_string();
    assert!(matches!(
        registry.resolve_operation_artifact(&tampered_requirements),
        Err(ResolveError::RequirementsDigestMismatch { .. })
    ));

    let mut missing = registration;
    missing.artifact_id = "missing-artifact".to_string();
    assert!(matches!(
        registry.resolve_operation_artifact(&missing),
        Err(ResolveError::ArtifactNotFound { .. })
    ));
}

#[test]
fn registry_insert_normalizes_embedded_registration_descriptor() {
    let schema = WORKSPACE_SCHEMA;
    let operation = RENAME_SYMBOL_OPERATION;
    let mut artifact = compile_operation_artifact(schema, operation, Some("RenameSymbol"))
        .expect("operation artifact should compile");
    artifact.registration.schema_id = "tampered-embedded-schema".to_string();
    artifact.registration.requirements_digest = "tampered-embedded-requirements".to_string();

    let mut registry = InMemoryOperationArtifactRegistry::new();
    let stored_registration = registry.insert(artifact.clone());
    let resolved = registry
        .resolve_operation_artifact(&stored_registration)
        .expect("normalized registration should resolve");

    assert_eq!(stored_registration.schema_id, artifact.schema_id);
    assert_eq!(
        stored_registration.requirements_digest,
        artifact.requirements_digest
    );
    assert_eq!(resolved.registration, stored_registration);
}

#[test]
fn operation_artifact_wire_shapes_serialize_with_stable_field_names() {
    let schema = WORKSPACE_SCHEMA;
    let operation = RENAME_SYMBOL_OPERATION;
    let artifact = compile_operation_artifact(schema, operation, Some("RenameSymbol"))
        .expect("operation artifact should compile");
    assert_eq!(
        serde_json::to_value(&artifact.registration).expect("registration should serialize"),
        serde_json::json!({
            "artifactId": artifact.artifact_id,
            "artifactHash": artifact.artifact_hash,
            "schemaId": artifact.schema_id,
            "operationId": artifact.operation.operation_id,
            "requirementsDigest": artifact.requirements_digest,
        })
    );
    assert_eq!(
        serde_json::to_value(PermissionAction::Read).expect("permission action should serialize"),
        serde_json::json!("READ")
    );
}
