use super::{RENAME_SYMBOL_OPERATION, WORKSPACE_SCHEMA};
use wesley_core::compile_operation_artifact;

#[test]
fn artifact_hashes_are_stable_and_sensitive_to_shape_and_directives() {
    let schema = WORKSPACE_SCHEMA;
    let operation = RENAME_SYMBOL_OPERATION;

    let baseline = compile_operation_artifact(schema, operation, Some("RenameSymbol"))
        .expect("baseline operation artifact should compile");
    let repeated = compile_operation_artifact(schema, operation, Some("RenameSymbol"))
        .expect("repeated operation artifact should compile");

    assert_eq!(baseline.artifact_hash, repeated.artifact_hash);
    assert_eq!(baseline.requirements_digest, repeated.requirements_digest);

    let reformatted = operation
        .replace("mutation RenameSymbol", "\nmutation   RenameSymbol")
        .replace("receipt {", "receipt   {");
    let reformatted_artifact =
        compile_operation_artifact(schema, &reformatted, Some("RenameSymbol"))
            .expect("reformatted operation artifact should compile");
    assert_eq!(baseline.artifact_hash, reformatted_artifact.artifact_hash);
    assert_eq!(
        baseline.requirements_digest,
        reformatted_artifact.requirements_digest
    );

    let directive_changed = operation.replace("\"symbol.index\"", "\"diagnostics\"");
    let directive_artifact =
        compile_operation_artifact(schema, &directive_changed, Some("RenameSymbol"))
            .expect("directive-changed operation artifact should compile");
    assert_ne!(
        baseline.artifact_hash, directive_artifact.artifact_hash,
        "changing a directive's arguments must change artifact hash"
    );
    assert_eq!(
        baseline.requirements_digest, directive_artifact.requirements_digest,
        "core derives no requirements from directives"
    );

    let payload_changed = operation.replace("      resultRef\n", "");
    let payload_artifact =
        compile_operation_artifact(schema, &payload_changed, Some("RenameSymbol"))
            .expect("payload-changed operation artifact should compile");
    assert_ne!(
        baseline.artifact_hash, payload_artifact.artifact_hash,
        "changing selected payload shape must change artifact hash"
    );
}

#[test]
fn root_argument_bindings_are_preserved_and_affect_operation_identity() {
    let schema = r#"
        type Mutation {
          combine(left: String!, right: String!): CombineResult!
        }

        type CombineResult {
          receipt: ChangeReceipt!
        }

        type ChangeReceipt {
          witnessDigest: String!
        }
    "#;
    let left_right = r#"
        mutation Combine($left: String!, $right: String!) {
          combine(left: $left, right: $right) {
            receipt {
              witnessDigest
            }
          }
        }
    "#;
    let right_left = r#"
        mutation Combine($left: String!, $right: String!) {
          combine(left: $right, right: $left) {
            receipt {
              witnessDigest
            }
          }
        }
    "#;

    let left_right_artifact = compile_operation_artifact(schema, left_right, Some("Combine"))
        .expect("left-right operation artifact should compile");
    let right_left_artifact = compile_operation_artifact(schema, right_left, Some("Combine"))
        .expect("right-left operation artifact should compile");

    assert_eq!(left_right_artifact.operation.root_arguments.len(), 2);
    assert_eq!(left_right_artifact.operation.root_arguments[0].name, "left");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(
            &left_right_artifact.operation.root_arguments[0].value_canonical_json,
        )
        .expect("root argument value should be JSON"),
        serde_json::json!({ "$variable": "left" })
    );
    assert_ne!(
        left_right_artifact.operation.operation_id, right_left_artifact.operation.operation_id,
        "different root argument bindings must produce different operation identities"
    );
}

#[test]
fn selection_field_arguments_affect_operation_identity() {
    let schema = r#"
        type Query {
          library: Library!
        }

        type Library {
          item(id: ID!): Item!
        }

        type Item {
          name: String!
        }
    "#;
    let alpha = r#"
        query LibraryItem {
          library {
            item(id: "alpha") {
              name
            }
          }
        }
    "#;
    let beta = r#"
        query LibraryItem {
          library {
            item(id: "beta") {
              name
            }
          }
        }
    "#;

    let alpha_artifact = compile_operation_artifact(schema, alpha, Some("LibraryItem"))
        .expect("alpha item operation artifact should compile");
    let beta_artifact = compile_operation_artifact(schema, beta, Some("LibraryItem"))
        .expect("beta item operation artifact should compile");
    let argument_binding = alpha_artifact
        .operation
        .selection_arguments
        .first()
        .expect("selected field argument should be preserved");

    assert_eq!(argument_binding.path, "item");
    assert_eq!(argument_binding.name, "id");
    assert_eq!(argument_binding.type_ref.base, "ID");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&argument_binding.value_canonical_json)
            .expect("selection argument value should be JSON"),
        serde_json::json!("alpha")
    );
    assert_ne!(
        alpha_artifact.operation.operation_id, beta_artifact.operation.operation_id,
        "field argument values must contribute to operation identity"
    );
    assert_ne!(
        alpha_artifact.artifact_hash, beta_artifact.artifact_hash,
        "field argument values must contribute to artifact identity"
    );
}
