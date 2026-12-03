use super::{WORKSPACE_SCHEMA, assert_operation_lowering_error};
use wesley_core::compile_operation_artifact;

#[test]
fn operation_artifact_rejects_invalid_root_argument_bindings() {
    let schema = WORKSPACE_SCHEMA;
    let missing_required = r#"
        mutation RenameSymbol($input: RenameSymbolInput!) {
          renameSymbol {
            receipt {
              witnessDigest
            }
          }
        }
    "#;
    let unknown_argument = r#"
        mutation RenameSymbol($input: RenameSymbolInput!) {
          renameSymbol(input: $input, unexpected: "nope") {
            receipt {
              witnessDigest
            }
          }
        }
    "#;
    let wrong_variable_type = r#"
        mutation RenameSymbol($input: String!) {
          renameSymbol(input: $input) {
            receipt {
              witnessDigest
            }
          }
        }
    "#;

    assert_operation_lowering_error(compile_operation_artifact(
        schema,
        missing_required,
        Some("RenameSymbol"),
    ));
    assert_operation_lowering_error(compile_operation_artifact(
        schema,
        unknown_argument,
        Some("RenameSymbol"),
    ));
    assert_operation_lowering_error(compile_operation_artifact(
        schema,
        wrong_variable_type,
        Some("RenameSymbol"),
    ));
}

#[test]
fn operation_artifact_rejects_invalid_input_object_literals() {
    let schema = r#"
        type Mutation {
          configure(input: ConfigureInput!): ConfigureResult!
        }

        input ConfigureInput {
          path: String!
          mode: Mode!
          nested: NestedInput!
        }

        input NestedInput {
          label: String!
        }

        enum Mode {
          READ
          WRITE
        }

        type ConfigureResult {
          ok: Boolean!
        }
    "#;
    let valid = r#"
        mutation Configure {
          configure(input: {
            path: "src/lib.rs"
            mode: READ
            nested: { label: "core" }
          }) {
            ok
          }
        }
    "#;
    let missing_required = r#"
        mutation Configure {
          configure(input: {
            path: "src/lib.rs"
            mode: READ
          }) {
            ok
          }
        }
    "#;
    let unknown_field = r#"
        mutation Configure {
          configure(input: {
            path: "src/lib.rs"
            mode: READ
            nested: { label: "core" }
            surprise: "nope"
          }) {
            ok
          }
        }
    "#;
    let wrong_scalar = r#"
        mutation Configure {
          configure(input: {
            path: 1
            mode: READ
            nested: { label: "core" }
          }) {
            ok
          }
        }
    "#;
    let invalid_enum_value = r#"
        mutation Configure {
          configure(input: {
            path: "src/lib.rs"
            mode: EXECUTE
            nested: { label: "core" }
          }) {
            ok
          }
        }
    "#;
    let enum_for_input_object = r#"
        mutation Configure {
          configure(input: READ) {
            ok
          }
        }
    "#;

    compile_operation_artifact(schema, valid, Some("Configure"))
        .expect("valid input object literal should compile");
    assert_operation_lowering_error(compile_operation_artifact(
        schema,
        missing_required,
        Some("Configure"),
    ));
    assert_operation_lowering_error(compile_operation_artifact(
        schema,
        unknown_field,
        Some("Configure"),
    ));
    assert_operation_lowering_error(compile_operation_artifact(
        schema,
        wrong_scalar,
        Some("Configure"),
    ));
    assert_operation_lowering_error(compile_operation_artifact(
        schema,
        invalid_enum_value,
        Some("Configure"),
    ));
    assert_operation_lowering_error(compile_operation_artifact(
        schema,
        enum_for_input_object,
        Some("Configure"),
    ));
}

#[test]
fn operation_artifact_rejects_flat_literals_for_nested_list_arguments() {
    let schema = r#"
        type Mutation {
          configure(input: MatrixInput!): ConfigureResult!
        }

        input MatrixInput {
          matrix: [[Int!]!]!
        }

        type ConfigureResult {
          ok: Boolean!
        }
    "#;
    let valid = r#"
        mutation Configure {
          configure(input: {
            matrix: [[1, 2], [3]]
          }) {
            ok
          }
        }
    "#;
    let flat_matrix = r#"
        mutation Configure {
          configure(input: {
            matrix: [1, 2, 3]
          }) {
            ok
          }
        }
    "#;

    compile_operation_artifact(schema, valid, Some("Configure"))
        .expect("nested list literal should compile");
    assert_operation_lowering_error(compile_operation_artifact(
        schema,
        flat_matrix,
        Some("Configure"),
    ));
}

#[test]
fn operation_artifact_rejects_nullable_leaf_nested_list_variables() {
    let schema = r#"
        type Mutation {
          configure(matrix: [[Int!]!]!): ConfigureResult!
        }

        type ConfigureResult {
          ok: Boolean!
        }
    "#;
    let valid = r#"
        mutation Configure($matrix: [[Int!]!]!) {
          configure(matrix: $matrix) {
            ok
          }
        }
    "#;
    let nullable_leaf = r#"
        mutation Configure($matrix: [[Int]!]!) {
          configure(matrix: $matrix) {
            ok
          }
        }
    "#;

    compile_operation_artifact(schema, valid, Some("Configure"))
        .expect("matching nested list variable should compile");
    assert_operation_lowering_error(compile_operation_artifact(
        schema,
        nullable_leaf,
        Some("Configure"),
    ));
}

#[test]
fn operation_artifact_rejects_duplicate_directive_arguments() {
    let schema = WORKSPACE_SCHEMA;
    let duplicate_directive_argument = r#"
        mutation RenameSymbol($input: RenameSymbolInput!) {
          renameSymbol(input: $input)
            @example_access(
              reads: ["workspace.files"]
              reads: ["secrets"]
              writes: ["workspace.files"]
            ) {
            receipt {
              witnessDigest
            }
          }
        }
    "#;

    assert_operation_lowering_error(compile_operation_artifact(
        schema,
        duplicate_directive_argument,
        Some("RenameSymbol"),
    ));
}
