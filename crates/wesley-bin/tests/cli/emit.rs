use super::cli_command::run_with_stdin;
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

fn emit_metadata_command(
    dir: &std::path::Path,
    emitter: &str,
    artifact: &std::path::Path,
    metadata: &std::path::Path,
) -> std::process::Command {
    std::fs::write(
        dir.join("schema.graphql"),
        "type Query { greeting: String }\n",
    )
    .expect("schema should write");
    let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_wesley"));
    super::clear_git_repository_environment(&mut command);
    command
        .current_dir(dir)
        .env("XDG_STATE_HOME", dir.join("state"))
        .args(["emit", emitter, "--schema", "schema.graphql", "--out"])
        .arg(artifact)
        .arg("--metadata-out")
        .arg(metadata);
    command
}

fn assert_destination_collision(
    dir: &std::path::Path,
    emitter: &str,
    artifact: &std::path::Path,
    metadata: &std::path::Path,
) {
    let before = std::fs::read(dir.join(artifact)).expect("existing artifact should read");
    let output = emit_metadata_command(dir, emitter, artifact, metadata)
        .output()
        .expect("wesley should run");
    let after = std::fs::read(dir.join(artifact)).expect("artifact should still read");
    let contains_json = serde_json::from_slice::<serde_json::Value>(&after).is_ok();
    let stderr = String::from_utf8(output.stderr).expect("stderr should be UTF-8");
    assert_eq!(
        output.status.code(),
        Some(2),
        "{emitter} must refuse colliding destinations (artifact now parses as JSON: {contains_json}): {stderr}"
    );
    assert!(
        stderr.lines().any(|line| {
            let event: serde_json::Value = serde_json::from_str(line).expect("diagnostic JSON");
            event["event"] == "error"
                && event["code"] == "command.usage"
                && event["problem"].as_str().is_some_and(|problem| {
                    problem.contains("--out") && problem.contains("--metadata-out")
                })
        }),
        "the collision diagnostic should identify both flags: {stderr}"
    );
    assert_eq!(
        after, before,
        "a known collision must retain the prior artifact"
    );
}

fn emit_destination_collision_for(emitter: &str) {
    let dir = temp_dir("emit-collision");
    let artifact = std::path::Path::new("generated.out");
    std::fs::write(dir.path().join(artifact), "prior generated output\n")
        .expect("existing artifact should write");
    assert_destination_collision(dir.path(), emitter, artifact, artifact);
}

#[test]
fn emit_destination_collision_is_refused_for_rust() {
    emit_destination_collision_for("rust");
}

#[test]
fn emit_destination_collision_is_refused_for_typescript() {
    emit_destination_collision_for("typescript");
}

#[test]
fn emit_destination_collision_is_refused_for_le_binary_rust() {
    emit_destination_collision_for("le-binary-rust");
}

#[test]
fn emit_destination_collision_is_refused_for_le_binary_typescript() {
    emit_destination_collision_for("le-binary-typescript");
}

#[test]
fn emit_destination_collision_is_refused_for_relative_dot_segments() {
    let dir = temp_dir("emit-collision-dot-segments");
    std::fs::create_dir(dir.path().join("generated")).expect("output directory should exist");
    let artifact = std::path::Path::new("generated/model.rs");
    std::fs::write(dir.path().join(artifact), "prior generated output\n")
        .expect("existing artifact should write");
    let metadata = dir.path().join("generated/../generated/model.rs");
    assert_destination_collision(dir.path(), "rust", artifact, &metadata);
}

#[cfg(unix)]
#[test]
fn emit_destination_collision_is_refused_for_a_symbolic_link() {
    let dir = temp_dir("emit-collision-symlink");
    let artifact = std::path::Path::new("model.rs");
    let metadata = std::path::Path::new("metadata.json");
    std::fs::write(dir.path().join(artifact), "prior generated output\n")
        .expect("existing artifact should write");
    std::os::unix::fs::symlink(artifact, dir.path().join(metadata))
        .expect("metadata link should be created");
    assert_destination_collision(dir.path(), "rust", artifact, metadata);
}

#[cfg(unix)]
#[test]
fn emit_destination_collision_is_refused_for_a_symbolic_parent() {
    let dir = temp_dir("emit-collision-symlink-parent");
    std::fs::create_dir(dir.path().join("generated")).expect("output directory should exist");
    std::os::unix::fs::symlink("generated", dir.path().join("linked"))
        .expect("directory link should be created");
    let artifact = std::path::Path::new("generated/model.rs");
    let metadata = std::path::Path::new("linked/model.rs");
    std::fs::write(dir.path().join(artifact), "prior generated output\n")
        .expect("existing artifact should write");
    assert_destination_collision(dir.path(), "rust", artifact, metadata);
}

#[test]
fn emit_destination_allows_distinct_hard_link_names() {
    let dir = temp_dir("emit-hardlink-destinations");
    let artifact = std::path::Path::new("model.rs");
    let metadata = std::path::Path::new("metadata.json");
    std::fs::write(dir.path().join(artifact), "prior generated output\n")
        .expect("existing artifact should write");
    std::fs::hard_link(dir.path().join(artifact), dir.path().join(metadata))
        .expect("metadata hard link should be created");
    let output = emit_metadata_command(dir.path(), "rust", artifact, metadata)
        .output()
        .expect("wesley should run");
    assert_success(&output);

    let generated =
        std::fs::read_to_string(dir.path().join(artifact)).expect("artifact should read");
    assert!(generated.contains("pub struct Query"), "{generated}");
    let sidecar: serde_json::Value = serde_json::from_slice(
        &std::fs::read(dir.path().join(metadata)).expect("metadata should read"),
    )
    .expect("metadata should be JSON");
    assert_eq!(sidecar["generator"], "wesley-emit-rust");
}

#[test]
fn emit_destination_collision_is_refused_for_missing_relative_and_absolute_paths() {
    let dir = temp_dir("emit-collision-relative-absolute");
    let artifact = std::path::Path::new("generated/model.rs");
    let metadata = dir.path().join(artifact);
    let output = emit_metadata_command(dir.path(), "rust", artifact, &metadata)
        .arg("--human")
        .output()
        .expect("wesley should run");

    let stderr = String::from_utf8(output.stderr).expect("stderr should be UTF-8");
    assert_eq!(output.status.code(), Some(2), "{stderr}");
    assert!(
        stderr.starts_with("--out") && stderr.contains("--metadata-out"),
        "{stderr}"
    );
    assert!(
        !metadata.exists(),
        "a known collision must not create the artifact"
    );
}

#[cfg(unix)]
#[test]
fn emit_destination_collision_is_refused_once_a_dangling_symlink_resolves() {
    let dir = temp_dir("emit-collision-dangling-link");
    let artifact = std::path::Path::new("model.rs");
    let metadata = std::path::Path::new("metadata.json");
    std::os::unix::fs::symlink(artifact, dir.path().join(metadata))
        .expect("metadata link should be created");

    let output = emit_metadata_command(dir.path(), "rust", artifact, metadata)
        .output()
        .expect("wesley should run");
    let generated =
        std::fs::read_to_string(dir.path().join(artifact)).expect("artifact should read");
    assert_eq!(output.status.code(), Some(2), "{generated}");
    assert!(generated.contains("pub struct Query"), "{generated}");
}

#[test]
fn emit_destination_respects_volume_case_sensitivity() {
    let dir = temp_dir("emit-collision-case");
    let artifact = std::path::Path::new("Model.rs");
    let metadata = std::path::Path::new("model.rs");
    std::fs::write(dir.path().join(artifact), "prior generated output")
        .expect("existing artifact should write");

    if dir.path().join(metadata).exists() {
        let backup = dir.path().join("backup.rs");
        std::fs::hard_link(dir.path().join(artifact), &backup)
            .expect("backup hard link should be created");
        assert_destination_collision(dir.path(), "rust", artifact, metadata);
        assert_eq!(
            std::fs::read_to_string(backup).expect("backup should read"),
            "prior generated output"
        );
        std::fs::remove_file(dir.path().join(artifact)).expect("artifact should be removed");
        let output = emit_metadata_command(dir.path(), "rust", artifact, metadata)
            .output()
            .expect("wesley should run");
        assert_eq!(output.status.code(), Some(2));
    } else {
        let output = emit_metadata_command(dir.path(), "rust", artifact, metadata)
            .output()
            .expect("wesley should run");
        assert_success(&output);
        let sidecar: serde_json::Value = serde_json::from_slice(
            &std::fs::read(dir.path().join(metadata)).expect("metadata should read"),
        )
        .expect("metadata should be JSON");
        assert_eq!(sidecar["generator"], "wesley-emit-rust");
    }
    let generated =
        std::fs::read_to_string(dir.path().join(artifact)).expect("artifact should read");
    assert!(generated.contains("pub struct Query"), "{generated}");
}

#[cfg(unix)]
#[test]
fn emit_destination_collision_is_refused_after_metadata_parent_creation() {
    let dir = temp_dir("emit-collision-parent-creation");
    let artifact = std::path::Path::new("model.rs");
    let metadata = std::path::Path::new("missing/../model.rs");

    let output = emit_metadata_command(dir.path(), "rust", artifact, metadata)
        .arg("--human")
        .output()
        .expect("wesley should run");
    let generated =
        std::fs::read_to_string(dir.path().join(artifact)).expect("artifact should read");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be UTF-8");
    assert_eq!(output.status.code(), Some(2), "{generated}\n{stderr}");
    assert!(stderr.starts_with("--out") && stderr.contains("--metadata-out"));
    assert!(generated.contains("pub struct Query"), "{generated}");
}

#[cfg(unix)]
#[test]
fn emit_destination_keeps_directory_requirements_for_metadata_paths() {
    let dir = temp_dir("emit-metadata-directory-path");
    let artifact = std::path::Path::new("model.rs");
    let metadata = std::path::Path::new("model.rs/.");

    let output = emit_metadata_command(dir.path(), "rust", artifact, metadata)
        .output()
        .expect("wesley should run");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be UTF-8");
    assert_eq!(output.status.code(), Some(2), "{stderr}");
    assert!(
        stderr.lines().any(|line| {
            let event: serde_json::Value = serde_json::from_str(line).expect("diagnostic JSON");
            event["event"] == "error" && event["code"] == "file.access"
        }),
        "{stderr}"
    );
    let generated =
        std::fs::read_to_string(dir.path().join(artifact)).expect("artifact should read");
    assert!(generated.contains("pub struct Query"), "{generated}");
}

#[cfg(windows)]
#[test]
fn emit_destination_collision_is_refused_for_an_ntfs_junction() {
    let dir = temp_dir("emit-collision-junction");
    let actual = dir.path().join("actual");
    std::fs::create_dir(&actual).expect("output directory should exist");
    let junction = std::process::Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "New-Item -ItemType Junction -Path $env:WESLEY_TEST_JUNCTION -Target $env:WESLEY_TEST_TARGET -ErrorAction Stop",
        ])
        .env("WESLEY_TEST_JUNCTION", dir.path().join("linked"))
        .env("WESLEY_TEST_TARGET", actual)
        .output()
        .expect("PowerShell should run");
    assert_success(&junction);

    let artifact = std::path::Path::new("actual/model.rs");
    let metadata = std::path::Path::new("linked/model.rs");
    std::fs::write(dir.path().join(artifact), "prior generated output")
        .expect("existing artifact should write");
    assert_destination_collision(dir.path(), "rust", artifact, metadata);
}

#[cfg(unix)]
#[test]
fn emit_destination_preserves_an_existing_artifact_after_its_parent_is_created() {
    let dir = temp_dir("emit-stdout-parent-creation");
    let artifact = std::path::Path::new("missing/../model.rs");
    let metadata = std::path::Path::new("model.rs");
    let existing = dir.path().join(metadata);
    std::fs::write(&existing, "prior generated output").expect("existing artifact should write");

    let output = emit_metadata_command(dir.path(), "rust", artifact, metadata)
        .arg("--human")
        .output()
        .expect("wesley should run");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be UTF-8");
    assert_eq!(output.status.code(), Some(2), "{stderr}");
    assert!(stderr.starts_with("--out") && stderr.contains("--metadata-out"));
    assert_eq!(
        std::fs::read_to_string(existing).expect("artifact should read"),
        "prior generated output"
    );
}

#[test]
fn emit_commands_accept_stdin_via_dash() {
    let dir = temp_dir("emit-stdin");
    let sdl = std::fs::read(fixture("test/fixtures/ir-parity/small-schema.graphql"))
        .expect("fixture should read");
    let schema_path = fixture("test/fixtures/ir-parity/small-schema.graphql");
    let schema_path_str = schema_path.to_str().expect("fixture path should be utf8");

    for (subcommand, ext) in [
        ("rust", "rs"),
        ("typescript", "ts"),
        ("le-binary-rust", "le.rs"),
        ("le-binary-typescript", "le.ts"),
    ] {
        let file_out = dir.path().join(format!("file.{ext}"));
        let stdin_out = dir.path().join(format!("stdin.{ext}"));
        let file_out_str = file_out.to_str().expect("out path should be utf8");
        let stdin_out_str = stdin_out.to_str().expect("out path should be utf8");

        let expected = wesley()
            .args([
                "emit",
                subcommand,
                "--schema",
                schema_path_str,
                "--out",
                file_out_str,
            ])
            .output()
            .expect("wesley file run should succeed");
        assert_success(&expected);

        let actual = run_with_stdin(
            &["emit", subcommand, "--schema", "-", "--out", stdin_out_str],
            &sdl,
        );
        assert_success(&actual);
        assert!(actual.stdout.is_empty());
        assert!(actual.stderr.is_empty());
        assert_eq!(
            std::fs::read(&stdin_out).expect("stdin emitted file should read"),
            std::fs::read(&file_out).expect("file emitted file should read"),
            "mismatch for `emit {subcommand}`"
        );
    }
}
