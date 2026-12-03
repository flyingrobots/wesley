use super::{assert_success, fixture, temp_dir, wesley};

#[test]
fn emit_typescript_writes_ast_generated_declarations() {
    let dir = temp_dir("emit-typescript");
    let schema = dir.path().join("schema.graphql");
    let out = dir.path().join("generated").join("types.ts");

    std::fs::write(
        &schema,
        r#"
        scalar DateTime

        type User {
          id: ID!
          name: String
          createdAt: DateTime!
        }

        enum Role {
          ADMIN
          MEMBER
        }
        "#,
    )
    .expect("schema should write");

    let output = wesley()
        .args(["emit", "typescript", "--schema"])
        .arg(&schema)
        .arg("--out")
        .arg(&out)
        .output()
        .expect("wesley should run");

    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");
    let generated = std::fs::read_to_string(&out).expect("output should read");

    assert!(stdout.is_empty());
    assert!(stderr.is_empty());
    assert!(generated.contains("export type DateTime = unknown;"));
    assert!(generated.contains("export type Role = \"ADMIN\" | \"MEMBER\";"));
    assert!(generated.contains("export interface User {"));
    assert!(generated.contains("  id: string;"));
    assert!(generated.contains("  name: string | null;"));
    assert!(generated.contains("  createdAt: DateTime;"));
}

#[test]
fn emit_rust_writes_ast_generated_models() {
    let dir = temp_dir("emit-rust");
    let schema = dir.path().join("schema.graphql");
    let out = dir.path().join("generated").join("model.rs");

    std::fs::write(
        &schema,
        r#"
        enum Role {
          ADMIN
          READ_ONLY
        }

        type User {
          id: ID!
          displayName: String
          roles: [Role!]!
        }
        "#,
    )
    .expect("schema should write");

    let output = wesley()
        .args(["emit", "rust", "--schema"])
        .arg(&schema)
        .arg("--out")
        .arg(&out)
        .output()
        .expect("wesley should run");

    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");
    let generated = std::fs::read_to_string(&out).expect("output should read");

    assert!(stdout.is_empty());
    assert!(stderr.is_empty());
    assert!(generated.contains("pub enum Role {"));
    assert!(generated.contains("#[serde(rename = \"READ_ONLY\")]"));
    assert!(generated.contains("ReadOnly,"));
    assert!(generated.contains("pub struct User {"));
    assert!(generated.contains("#[serde(rename = \"displayName\")]"));
    assert!(generated.contains("pub display_name: Option<String>,"));
    assert!(generated.contains("pub roles: Vec<Role>,"));
}

#[test]
fn emit_commands_write_deterministic_metadata_sidecars() {
    let dir = temp_dir("emit-metadata");
    let schema = dir.path().join("schema.graphql");
    let rust_out = dir.path().join("generated").join("model.rs");
    let typescript_out = dir.path().join("generated").join("types.ts");
    let rust_metadata = dir.path().join("generated").join("model.metadata.json");
    let typescript_metadata = dir.path().join("generated").join("types.metadata.json");

    std::fs::write(
        &schema,
        r#"
        type Query {
          viewer: Viewer
        }

        type Viewer {
          id: ID!
        }
        "#,
    )
    .expect("schema should write");

    let rust_output = wesley()
        .args(["emit", "rust", "--schema"])
        .arg(&schema)
        .arg("--out")
        .arg(&rust_out)
        .arg("--metadata-out")
        .arg(&rust_metadata)
        .output()
        .expect("wesley should run");
    assert_success(&rust_output);

    let typescript_output = wesley()
        .args(["emit", "typescript", "--schema"])
        .arg(&schema)
        .arg("--out")
        .arg(&typescript_out)
        .arg("--metadata-out")
        .arg(&typescript_metadata)
        .output()
        .expect("wesley should run");
    assert_success(&typescript_output);

    let rust_json: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(&rust_metadata).expect("Rust metadata should read"),
    )
    .expect("Rust metadata should be JSON");
    let typescript_json: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(&typescript_metadata).expect("TypeScript metadata should read"),
    )
    .expect("TypeScript metadata should be JSON");

    assert_eq!(rust_json["schemaHash"], typescript_json["schemaHash"]);
    assert_eq!(
        rust_json["schemaHash"]
            .as_str()
            .expect("schema hash should be a string")
            .len(),
        64
    );
    assert_eq!(
        rust_json["schemaHashQualified"],
        format!(
            "sha256:{}",
            rust_json["schemaHash"]
                .as_str()
                .expect("schema hash should be a string")
        )
    );
    assert_eq!(
        typescript_json["schemaHashQualified"],
        rust_json["schemaHashQualified"]
    );
    assert_eq!(rust_json["generator"], "wesley-emit-rust");
    assert_eq!(typescript_json["generator"], "wesley-emit-typescript");
    assert_eq!(
        rust_json["generatorVersion"],
        wesley_emit_rust::GENERATOR_VERSION
    );
    assert_eq!(
        typescript_json["generatorVersion"],
        wesley_emit_typescript::GENERATOR_VERSION
    );
    assert_eq!(rust_json["executionMode"], "rust-native");
    assert_eq!(typescript_json["executionMode"], "rust-native");
}

#[test]
fn emit_commands_include_collection_operation_bindings() {
    let dir = temp_dir("emit-collection-operation-bindings");
    let rust_out = dir.path().join("generated").join("model.rs");
    let typescript_out = dir.path().join("generated").join("types.ts");
    let schema = fixture("test/fixtures/consumer-models/collections.graphql");

    let rust_output = wesley()
        .args(["emit", "rust", "--schema"])
        .arg(&schema)
        .arg("--out")
        .arg(&rust_out)
        .output()
        .expect("wesley should run");
    assert_success(&rust_output);

    let typescript_output = wesley()
        .args(["emit", "typescript", "--schema"])
        .arg(&schema)
        .arg("--out")
        .arg(&typescript_out)
        .output()
        .expect("wesley should run");
    assert_success(&typescript_output);

    let generated_rust = std::fs::read_to_string(&rust_out).expect("Rust output should read");
    let generated_typescript =
        std::fs::read_to_string(&typescript_out).expect("TypeScript output should read");

    assert!(generated_rust.contains("pub struct MutationCreateCollectionRequest {"));
    assert!(generated_rust.contains("pub input: CreateCollectionInput,"));
    assert!(
        generated_rust
            .contains("pub type MutationCreateCollectionResponse = CreateCollectionResult;")
    );
    assert!(generated_rust.contains("pub const OPERATION_TYPE: &'static str = \"MUTATION\";"));
    assert!(generated_rust.contains("pub const FIELD_NAME: &'static str = \"createCollection\";"));
    assert!(!generated_rust.contains("pub struct Mutation {"));

    assert!(generated_typescript.contains("export interface MutationCreateCollectionRequest {"));
    assert!(generated_typescript.contains("  input: CreateCollectionInput;"));
    assert!(
        generated_typescript
            .contains("export type MutationCreateCollectionResponse = CreateCollectionResult;")
    );
    assert!(generated_typescript.contains("export const mutationCreateCollectionOperation = {"));
    assert!(generated_typescript.contains("  operationType: \"MUTATION\","));
    assert!(generated_typescript.contains("  fieldName: \"createCollection\","));
    assert!(!generated_typescript.contains("export interface Mutation {"));
}
