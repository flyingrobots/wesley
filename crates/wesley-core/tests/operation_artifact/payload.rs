use super::{WORKSPACE_SCHEMA, find_codec_field};
use wesley_core::compile_operation_artifact;

#[test]
fn payload_shape_uses_response_aliases() {
    let schema = WORKSPACE_SCHEMA;
    let operation = r#"
        mutation RenameSymbol($input: RenameSymbolInput!) {
          renameSymbol(input: $input) {
            receipt {
              digest: witnessDigest
            }
          }
        }
    "#;
    let unaliased_operation = r#"
        mutation RenameSymbol($input: RenameSymbolInput!) {
          renameSymbol(input: $input) {
            receipt {
              witnessDigest
            }
          }
        }
    "#;

    let artifact = compile_operation_artifact(schema, operation, Some("RenameSymbol"))
        .expect("aliased operation artifact should compile");
    let unaliased_artifact =
        compile_operation_artifact(schema, unaliased_operation, Some("RenameSymbol"))
            .expect("unaliased operation artifact should compile");

    let digest = find_codec_field(&artifact.operation.payload_shape.fields, "receipt.digest");
    assert_eq!(digest.type_ref.base, "String");
    assert!(
        !artifact
            .operation
            .payload_shape
            .fields
            .iter()
            .any(|field| field.name == "receipt.witnessDigest"),
        "aliased payload shape should use response names, not schema field names"
    );
    assert_ne!(
        artifact.artifact_hash, unaliased_artifact.artifact_hash,
        "changing response aliases must change artifact hash"
    );
}

#[test]
fn payload_shape_preserves_duplicate_schema_fields_with_distinct_aliases() {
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
    let operation = r#"
        query LibraryItems {
          library {
            alpha: item(id: "alpha") {
              name
            }
            beta: item(id: "beta") {
              name
            }
          }
        }
    "#;

    let artifact = compile_operation_artifact(schema, operation, Some("LibraryItems"))
        .expect("multi-alias operation artifact should compile");

    let alpha_name = find_codec_field(&artifact.operation.payload_shape.fields, "alpha.name");
    let beta_name = find_codec_field(&artifact.operation.payload_shape.fields, "beta.name");
    let argument_paths = artifact
        .operation
        .selection_arguments
        .iter()
        .map(|argument| argument.path.as_str())
        .collect::<Vec<_>>();

    assert_eq!(alpha_name.type_ref.base, "String");
    assert_eq!(beta_name.type_ref.base, "String");
    assert_eq!(argument_paths, vec!["alpha", "beta"]);
    assert!(
        !artifact
            .operation
            .payload_shape
            .fields
            .iter()
            .any(|field| field.name == "item.name"),
        "duplicate aliased selections should not collapse to schema field paths"
    );
}

#[test]
fn nested_payload_requiredness_respects_nullable_ancestors() {
    let schema = r#"
        type Query {
          maybeResult: MaybeResult!
        }

        type MaybeResult {
          receipt: ChangeReceipt
        }

        type ChangeReceipt {
          witnessDigest: String!
        }
    "#;
    let operation = r#"
        query MaybeResult {
          maybeResult {
            receipt {
              witnessDigest
            }
          }
        }
    "#;

    let artifact = compile_operation_artifact(schema, operation, Some("MaybeResult"))
        .expect("nullable-parent operation artifact should compile");
    let receipt = find_codec_field(&artifact.operation.payload_shape.fields, "receipt");
    let witness_digest = find_codec_field(
        &artifact.operation.payload_shape.fields,
        "receipt.witnessDigest",
    );

    assert!(
        !receipt.required,
        "nullable parent field should not be marked required"
    );
    assert!(
        !witness_digest.required,
        "child path under nullable parent should not be marked required"
    );
}
