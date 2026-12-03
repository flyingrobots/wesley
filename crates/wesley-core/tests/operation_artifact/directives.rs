use super::{WORKSPACE_SCHEMA, assert_contains_directive};
use wesley_core::compile_operation_artifact;

#[test]
fn operation_artifact_preserves_operation_nested_and_fragment_directives() {
    let schema = WORKSPACE_SCHEMA;
    let operation = r#"
        mutation RenameSymbol($input: RenameSymbolInput!)
          @audit(id: "operation.audit.v1") {
          renameSymbol(input: $input)
            @audit(id: "example.change.v1") {
            receipt {
              ...ReceiptWitness @audit(id: "fragment.spread.v1")
            }
          }
        }

        fragment ReceiptWitness on ChangeReceipt
          @audit(id: "fragment.definition.v1") {
          witnessDigest @audit(id: "payload.witness.v1")
        }
    "#;

    let artifact = compile_operation_artifact(schema, operation, Some("RenameSymbol"))
        .expect("operation artifact with scattered directives should compile");

    assert_contains_directive(
        &artifact.operation.directives,
        "Operation.RenameSymbol",
        "audit",
        serde_json::json!({ "id": "operation.audit.v1" }),
    );
    assert_contains_directive(
        &artifact.operation.directives,
        "RenameSymbolResult.receipt...ReceiptWitness",
        "audit",
        serde_json::json!({ "id": "fragment.spread.v1" }),
    );
    assert_contains_directive(
        &artifact.operation.directives,
        "Fragment.ReceiptWitness",
        "audit",
        serde_json::json!({ "id": "fragment.definition.v1" }),
    );
    assert_contains_directive(
        &artifact.operation.directives,
        "ChangeReceipt.witnessDigest",
        "audit",
        serde_json::json!({ "id": "payload.witness.v1" }),
    );
}

#[test]
fn operation_artifact_preserves_variable_backed_executable_directives() {
    let schema = WORKSPACE_SCHEMA;
    let operation = r#"
        mutation RenameSymbol($input: RenameSymbolInput!, $includeDigest: Boolean!) {
          renameSymbol(input: $input) {
            receipt {
              witnessDigest @include(if: $includeDigest)
            }
          }
        }
    "#;

    let artifact = compile_operation_artifact(schema, operation, Some("RenameSymbol"))
        .expect("operation artifact should preserve variable-backed executable directive");

    assert_contains_directive(
        &artifact.operation.directives,
        "ChangeReceipt.witnessDigest",
        "include",
        serde_json::json!({ "if": { "$variable": "includeDigest" } }),
    );
}

/// `@wes_footprint` is Echo vocabulary, not Wesley's (flyingrobots/wesley#891): core keeps it as a
/// directive record like any other and derives nothing from it. Each of these was refused while
/// core interpreted it; now each lowers, with no permissions and no footprint in the artifact.
#[test]
fn wes_footprint_is_an_uninterpreted_directive() {
    let schema = r#"
        directive @wes_footprint(reads: [String!], writes: [String!], forbids: [String!]) repeatable on FIELD
        type Query { ping: Int }
        type Mutation { touch(id: ID!): Receipt! }
        type Receipt { ok: Boolean! inner: Receipt }
    "#;
    let cases = [
        (
            "writes only",
            r#"mutation M { touch(id: "a") @wes_footprint(writes: ["x"]) { ok } }"#,
        ),
        (
            "duplicate labels",
            r#"mutation M { touch(id: "a") @wes_footprint(reads: ["x", "x"], writes: [], forbids: ["z"]) { ok } }"#,
        ),
        (
            "off the root field",
            r#"mutation M { touch(id: "a") { inner @wes_footprint(reads: ["x"], writes: []) { ok } } }"#,
        ),
        (
            "twice",
            r#"mutation M { touch(id: "a") @wes_footprint(reads: ["x"]) @wes_footprint(writes: ["y"]) { ok } }"#,
        ),
    ];
    for (case, operation) in cases {
        let artifact = compile_operation_artifact(schema, operation, Some("M"))
            .unwrap_or_else(|err| panic!("{case}: should lower as a plain directive: {err:?}"));
        assert!(
            artifact.requirements.required_permissions.is_empty(),
            "{case}: no permissions derived"
        );
        assert!(
            artifact.requirements.forbidden_resources.is_empty(),
            "{case}: no forbidden resources derived"
        );
        assert!(
            artifact
                .operation
                .directives
                .iter()
                .any(|d| d.name == "wes_footprint"),
            "{case}: the directive record is kept"
        );
        let json = serde_json::to_string(&artifact).expect("artifact serializes");
        assert!(
            !json.contains("declaredFootprint"),
            "{case}: no declaredFootprint: {json}"
        );
        let bytes = std::str::from_utf8(&artifact.requirements_artifact.bytes).expect("utf-8");
        assert!(
            !bytes.contains("declaredFootprint"),
            "{case}: requirements bytes: {bytes}"
        );
    }
}
