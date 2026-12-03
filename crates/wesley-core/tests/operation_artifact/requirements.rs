use super::{RENAME_SYMBOL_OPERATION, WORKSPACE_SCHEMA};
use sha2::{Digest, Sha256};
use wesley_core::{OPERATION_REQUIREMENTS_ARTIFACT_CODEC, compile_operation_artifact};

#[test]
fn canonical_requirements_bytes_are_deterministic() {
    let schema = WORKSPACE_SCHEMA;
    let operation = RENAME_SYMBOL_OPERATION;

    let artifact = compile_operation_artifact(schema, operation, Some("RenameSymbol"))
        .expect("operation artifact should compile");
    let expected = wesley_core::to_canonical_json(&serde_json::json!({
        "requirements": &artifact.requirements,
    }))
    .expect("expected requirements body should canonicalize")
    .into_bytes();

    assert!(!artifact.requirements_artifact.bytes.is_empty());
    assert_eq!(
        artifact.requirements_artifact.bytes, expected,
        "compiled artifact should expose Wesley's canonical requirements byte buffer"
    );
}

#[test]
fn canonical_requirements_digest_matches_bytes() {
    let schema = WORKSPACE_SCHEMA;
    let operation = RENAME_SYMBOL_OPERATION;

    let artifact = compile_operation_artifact(schema, operation, Some("RenameSymbol"))
        .expect("operation artifact should compile");
    let actual_digest = sha256_hex(&artifact.requirements_artifact.bytes);

    assert_eq!(artifact.requirements_artifact.digest, actual_digest);
    assert_eq!(
        artifact.requirements_digest,
        artifact.requirements_artifact.digest
    );
}

#[test]
fn canonical_requirements_codec_is_explicit() {
    let schema = WORKSPACE_SCHEMA;
    let operation = RENAME_SYMBOL_OPERATION;

    let artifact = compile_operation_artifact(schema, operation, Some("RenameSymbol"))
        .expect("operation artifact should compile");

    assert_eq!(
        artifact.requirements_artifact.codec,
        OPERATION_REQUIREMENTS_ARTIFACT_CODEC
    );
}

#[test]
fn canonical_requirements_bytes_are_stable_across_repeated_compile() {
    let schema = WORKSPACE_SCHEMA;
    let operation = RENAME_SYMBOL_OPERATION;

    let first = compile_operation_artifact(schema, operation, Some("RenameSymbol"))
        .expect("operation artifact should compile");
    let second = compile_operation_artifact(schema, operation, Some("RenameSymbol"))
        .expect("operation artifact should compile repeatedly");

    assert_eq!(
        first.requirements_artifact.bytes,
        second.requirements_artifact.bytes
    );
    assert_eq!(
        first.requirements_artifact.digest,
        second.requirements_artifact.digest
    );
}

#[test]
fn canonical_requirements_json_keys_are_ordered_if_json_codec_is_used() {
    let schema = WORKSPACE_SCHEMA;
    let operation = RENAME_SYMBOL_OPERATION;

    let artifact = compile_operation_artifact(schema, operation, Some("RenameSymbol"))
        .expect("operation artifact should compile");
    assert_eq!(
        artifact.requirements_artifact.codec,
        OPERATION_REQUIREMENTS_ARTIFACT_CODEC
    );

    let canonical = std::str::from_utf8(&artifact.requirements_artifact.bytes)
        .expect("canonical requirements bytes should be UTF-8 JSON");
    serde_json::from_str::<serde_json::Value>(canonical)
        .expect("canonical requirements bytes should parse as JSON");

    assert!(
        canonical.starts_with("{\"requirements\":"),
        "the requirements body has one top-level key: {canonical}"
    );
    assert!(
        canonical
            .find("\"forbiddenResources\"")
            .expect("forbiddenResources key")
            < canonical.find("\"identity\"").expect("identity key"),
        "nested requirements keys should stay lexicographically ordered: {canonical}"
    );
}

#[test]
fn operation_artifact_exposes_requirements_artifact() {
    let schema = WORKSPACE_SCHEMA;
    let operation = RENAME_SYMBOL_OPERATION;

    let artifact = compile_operation_artifact(schema, operation, Some("RenameSymbol"))
        .expect("operation artifact should compile");

    assert_eq!(
        artifact.requirements_artifact.digest,
        artifact.requirements_digest
    );
    assert_eq!(
        artifact.requirements_artifact.codec,
        OPERATION_REQUIREMENTS_ARTIFACT_CODEC
    );
    assert!(!artifact.requirements_artifact.bytes.is_empty());
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}
