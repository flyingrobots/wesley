use super::{assert_success, temp_dir, wesley};
use std::path::Path;

fn write_descriptor(path: &Path, name: &str, program: &str) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("descriptor parent dir should create");
    }
    let body = serde_json::json!({
        "apiVersion": "wesley.target-descriptor/v1",
        "name": name,
        "protocol": {
            "kind": "external-process",
            "version": "wesley.target-process/v1"
        },
        "command": {
            "program": program,
            "args": ["--request-stdin"]
        },
        "execution": {
            "timeoutMs": 30000
        },
        "capabilities": {
            "inputs": ["wesley.l1-ir/v1"],
            "outputs": ["wesley.target-artifact-manifest/v1"],
            "requiresNetwork": false,
            "requiresAmbientFilesystem": false
        },
        "outputs": {
            "defaultOutDir": format!("generated/{name}")
        }
    });
    std::fs::write(path, body.to_string()).expect("descriptor should write");
}

#[test]
fn config_validate_and_inspect_resolve_manifest_relative_descriptors_and_bindings_in_json() {
    let dir = temp_dir("config-bindings-json");
    let project = dir.path().join("project");
    std::fs::create_dir_all(project.join("schema")).expect("schema dir should create");
    std::fs::write(
        project.join("schema/db.graphql"),
        "type Query { db: String }\n",
    )
    .expect("db schema should write");
    std::fs::write(
        project.join("schema/messages.graphql"),
        "type Query { msg: String }\n",
    )
    .expect("messages schema should write");
    std::fs::write(
        project.join("schema/shared.graphql"),
        "type Query { shared: String }\n",
    )
    .expect("shared schema should write");
    std::fs::write(
        project.join("schema/none.graphql"),
        "type Query { none: String }\n",
    )
    .expect("none schema should write");

    write_descriptor(
        &project.join("targets/sqlite/target.json"),
        "sqlite",
        "./bin/wesley-sqlite",
    );
    write_descriptor(
        &project.join("targets/parley-vous/target.json"),
        "parley-vous",
        "./bin/parley-vous",
    );

    std::fs::write(
        project.join("wesley.config.json"),
        r#"{
  "apiVersion": "wesley.project-manifest/v1",
  "schemaPaths": [
    { "id": "db", "path": "schema/db.graphql", "targets": ["sqlite"] },
    { "id": "messages", "path": "schema/messages.graphql", "targets": ["parley-vous"] },
    "schema/shared.graphql",
    { "id": "unbound", "path": "schema/none.graphql", "targets": [] }
  ],
  "targets": [
    {
      "name": "sqlite",
      "descriptor": "targets/sqlite/target.json",
      "outputDir": "generated/sqlite",
      "default": true
    },
    {
      "name": "parley-vous",
      "descriptor": "targets/parley-vous/target.json",
      "outputDir": "generated/messages"
    }
  ]
}"#,
    )
    .expect("manifest should write");

    // Run from parent dir (not manifest dir) to prove manifest-directory-relative resolution.
    let validate_output = wesley()
        .current_dir(&dir)
        .args([
            "config",
            "validate",
            "--config",
            "project/wesley.config.json",
            "--json",
        ])
        .output()
        .expect("wesley config validate should run");
    assert_success(&validate_output);
    let validate_json: serde_json::Value =
        serde_json::from_slice(&validate_output.stdout).expect("validate stdout should be json");
    assert_eq!(validate_json["valid"], true);

    let inspect_json_output = wesley()
        .current_dir(&dir)
        .args([
            "config",
            "inspect",
            "--config",
            "project/wesley.config.json",
            "--json",
        ])
        .output()
        .expect("wesley config inspect --json should run");
    assert_success(&inspect_json_output);
    let report: serde_json::Value =
        serde_json::from_slice(&inspect_json_output.stdout).expect("inspect stdout should be json");

    // Additive check: existing fields remain intact.
    assert_eq!(report["valid"], true);
    assert_eq!(report["manifestPath"], "project/wesley.config.json");
    assert_eq!(
        report["resolvedSchemaPaths"][0]["targets"],
        serde_json::json!(["sqlite"])
    );
    assert_eq!(
        report["resolvedSchemaPaths"][1]["targets"],
        serde_json::json!(["parley-vous"])
    );
    assert_eq!(
        report["resolvedSchemaPaths"][2]["targets"],
        serde_json::json!(["sqlite"])
    );
    assert_eq!(
        report["resolvedSchemaPaths"][3]["targets"],
        serde_json::json!([])
    );

    // Resolved targets include manifest-relative descriptor paths.
    assert_eq!(report["resolvedTargets"][0]["name"], "sqlite");
    assert_eq!(
        report["resolvedTargets"][0]["descriptor"],
        "project/targets/sqlite/target.json"
    );
    assert_eq!(report["resolvedTargets"][1]["name"], "parley-vous");
    assert_eq!(
        report["resolvedTargets"][1]["descriptor"],
        "project/targets/parley-vous/target.json"
    );

    // Schema-target binding matrix joins each schema with its targets and resolved descriptors.
    assert_eq!(report["schemaTargetBindings"][0]["schemaId"], "db");
    assert_eq!(
        report["schemaTargetBindings"][0]["targets"][0]["name"],
        "sqlite"
    );
    assert_eq!(
        report["schemaTargetBindings"][0]["targets"][0]["descriptor"],
        "project/targets/sqlite/target.json"
    );
    assert_eq!(report["schemaTargetBindings"][1]["schemaId"], "messages");
    assert_eq!(
        report["schemaTargetBindings"][1]["targets"][0]["name"],
        "parley-vous"
    );
    assert_eq!(
        report["schemaTargetBindings"][1]["targets"][0]["descriptor"],
        "project/targets/parley-vous/target.json"
    );
    assert_eq!(
        report["schemaTargetBindings"][2]["targets"][0]["name"],
        "sqlite"
    );
    assert_eq!(
        report["schemaTargetBindings"][3]["targets"],
        serde_json::json!([])
    );

    // Human text output also prints per-schema targets and resolved descriptor paths.
    let inspect_text_output = wesley()
        .current_dir(&dir)
        .args([
            "config",
            "inspect",
            "--config",
            "project/wesley.config.json",
        ])
        .output()
        .expect("wesley config inspect should run");
    assert_success(&inspect_text_output);
    let stdout = String::from_utf8(inspect_text_output.stdout).expect("stdout should be utf8");
    assert!(stdout.contains("Schema db: schema/db.graphql (targets: sqlite)"));
    assert!(stdout.contains("Schema messages: schema/messages.graphql (targets: parley-vous)"));
    assert!(stdout.contains("Schema unbound: schema/none.graphql (targets: none)"));
    assert!(stdout.contains("Target sqlite: descriptor=project/targets/sqlite/target.json"));
    assert!(
        stdout.contains("Target parley-vous: descriptor=project/targets/parley-vous/target.json")
    );
}

#[test]
fn config_validate_and_inspect_support_yaml_manifest_with_target_descriptors() {
    let dir = temp_dir("config-bindings-yaml");
    write_descriptor(
        &dir.path().join("targets/sqlite/target.json"),
        "sqlite",
        "./bin/wesley-sqlite",
    );
    std::fs::write(
        dir.path().join("wesley.config.yaml"),
        r#"apiVersion: wesley.project-manifest/v1
schemaPaths:
  - id: db
    path: schema/db.graphql
    targets:
      - sqlite
targets:
  - name: sqlite
    descriptor: targets/sqlite/target.json
    outputDir: generated/sqlite
    default: true
"#,
    )
    .expect("yaml manifest should write");

    let validate = wesley()
        .current_dir(&dir)
        .args(["config", "validate", "--config", "wesley.config.yaml"])
        .output()
        .expect("wesley config validate should run");
    assert_success(&validate);

    let inspect = wesley()
        .current_dir(&dir)
        .args([
            "config",
            "inspect",
            "--config",
            "wesley.config.yaml",
            "--json",
        ])
        .output()
        .expect("wesley config inspect should run");
    assert_success(&inspect);
    let report: serde_json::Value =
        serde_json::from_slice(&inspect.stdout).expect("inspect stdout should be json");
    assert_eq!(
        report["resolvedTargets"][0]["descriptor"],
        "targets/sqlite/target.json"
    );
    assert_eq!(
        report["schemaTargetBindings"][0]["targets"][0]["descriptor"],
        "targets/sqlite/target.json"
    );
}

#[test]
fn config_validate_fails_when_declared_descriptor_file_is_missing() {
    let dir = temp_dir("config-missing-descriptor");
    std::fs::write(
        dir.path().join("wesley.config.json"),
        r#"{
  "apiVersion": "wesley.project-manifest/v1",
  "schemaPaths": ["schema/db.graphql"],
  "targets": [
    {
      "name": "sqlite",
      "descriptor": "targets/sqlite/missing.json",
      "default": true
    }
  ]
}"#,
    )
    .expect("manifest should write");

    let output = wesley()
        .current_dir(&dir)
        .args([
            "config",
            "validate",
            "--config",
            "wesley.config.json",
            "--json",
        ])
        .output()
        .expect("wesley should run");

    assert_eq!(output.status.code(), Some(2));
    assert!(
        output.stdout.is_empty(),
        "missing descriptor must not emit a valid report"
    );
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");
    assert!(stderr.contains("failed to access target descriptor"));
    assert!(stderr.contains("targets/sqlite/missing.json"));
}

#[test]
fn config_validate_fails_when_declared_descriptor_is_malformed_json() {
    let dir = temp_dir("config-malformed-descriptor");
    std::fs::create_dir_all(dir.path().join("targets/sqlite")).expect("target dir should create");
    std::fs::write(dir.path().join("targets/sqlite/target.json"), "{ not-json")
        .expect("malformed descriptor should write");
    std::fs::write(
        dir.path().join("wesley.config.json"),
        r#"{
  "apiVersion": "wesley.project-manifest/v1",
  "schemaPaths": ["schema/db.graphql"],
  "targets": [
    {
      "name": "sqlite",
      "descriptor": "targets/sqlite/target.json",
      "default": true
    }
  ]
}"#,
    )
    .expect("manifest should write");

    let output = wesley()
        .current_dir(&dir)
        .args([
            "config",
            "validate",
            "--config",
            "wesley.config.json",
            "--json",
        ])
        .output()
        .expect("wesley should run");

    assert_eq!(output.status.code(), Some(2));
    assert!(
        output.stdout.is_empty(),
        "malformed descriptor must not emit a validation report"
    );
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");
    assert!(stderr.contains("failed to parse target descriptor"));
    assert!(stderr.contains("targets/sqlite/target.json"));
}

#[test]
fn config_validate_rejects_descriptor_with_bare_or_unsafe_program() {
    let dir = temp_dir("config-invalid-descriptor-program");
    write_descriptor(
        &dir.path().join("targets/bare/target.json"),
        "bare",
        "wesley-sqlite",
    );
    write_descriptor(
        &dir.path().join("targets/unsafe/target.json"),
        "unsafe",
        "../bin/wesley-sqlite",
    );
    std::fs::write(
        dir.path().join("wesley.config.json"),
        r#"{
  "apiVersion": "wesley.project-manifest/v1",
  "schemaPaths": ["schema/db.graphql"],
  "targets": [
    { "name": "bare", "descriptor": "targets/bare/target.json" },
    { "name": "unsafe", "descriptor": "targets/unsafe/target.json" }
  ]
}"#,
    )
    .expect("manifest should write");

    let output = wesley()
        .current_dir(&dir)
        .args([
            "config",
            "validate",
            "--config",
            "wesley.config.json",
            "--json",
        ])
        .output()
        .expect("wesley should run");

    assert_eq!(output.status.code(), Some(2));
    let report: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("stdout should be json report");
    assert_eq!(report["valid"], false);
    let codes: Vec<&str> = report["diagnostics"]
        .as_array()
        .expect("diagnostics should be an array")
        .iter()
        .map(|entry| entry["code"].as_str().expect("diagnostic code"))
        .collect();
    assert!(codes.contains(&"target.command.program_bare"));
    assert!(codes.contains(&"target.command.program_unsafe"));

    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");
    assert!(stderr.contains("target.command.program_bare"));
    assert!(stderr.contains("target.command.program_unsafe"));
}

#[test]
fn config_validate_rejects_descriptor_name_mismatch() {
    let dir = temp_dir("config-descriptor-name-mismatch");
    write_descriptor(
        &dir.path().join("targets/sqlite/target.json"),
        "wrong-name",
        "./bin/wesley-sqlite",
    );
    std::fs::write(
        dir.path().join("wesley.config.json"),
        r#"{
  "apiVersion": "wesley.project-manifest/v1",
  "schemaPaths": ["schema/db.graphql"],
  "targets": [
    { "name": "sqlite", "descriptor": "targets/sqlite/target.json", "default": true }
  ]
}"#,
    )
    .expect("manifest should write");

    let output = wesley()
        .current_dir(&dir)
        .args([
            "config",
            "validate",
            "--config",
            "wesley.config.json",
            "--json",
        ])
        .output()
        .expect("wesley should run");

    assert_eq!(output.status.code(), Some(2));
    let report: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("stdout should be json report");
    assert_eq!(report["valid"], false);
    let diagnostics = report["diagnostics"]
        .as_array()
        .expect("diagnostics should be an array");
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0]["code"], "target.name.mismatch");
    assert_eq!(diagnostics[0]["target"], "sqlite");

    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");
    assert!(stderr.contains("target.name.mismatch"));
    assert!(stderr.contains("wrong-name"));
    assert!(stderr.contains("sqlite"));
}

#[test]
fn config_validate_rejects_parent_traversal_in_manifest_descriptor_path() {
    let dir = temp_dir("config-descriptor-traversal");
    std::fs::write(
        dir.path().join("wesley.config.json"),
        r#"{
  "apiVersion": "wesley.project-manifest/v1",
  "schemaPaths": ["schema/db.graphql"],
  "targets": [
    { "name": "sqlite", "descriptor": "../outside/target.json", "default": true }
  ]
}"#,
    )
    .expect("manifest should write");

    let output = wesley()
        .current_dir(&dir)
        .args(["config", "validate", "--config", "wesley.config.json"])
        .output()
        .expect("wesley should run");

    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");
    assert!(stderr.contains("descriptor"));
}

#[test]
fn config_inspect_handles_manifest_targets_without_descriptors() {
    let dir = temp_dir("config-builtin-target-only");
    std::fs::write(
        dir.path().join("wesley.config.json"),
        r#"{
  "apiVersion": "wesley.project-manifest/v1",
  "schemaPaths": ["schema/app.graphql"],
  "targets": [
    { "name": "rust-models", "module": "wesley.emit.rust", "default": true }
  ]
}"#,
    )
    .expect("manifest should write");

    let validate = wesley()
        .current_dir(&dir)
        .args(["config", "validate", "--config", "wesley.config.json"])
        .output()
        .expect("wesley config validate should run");
    assert_success(&validate);

    let inspect = wesley()
        .current_dir(&dir)
        .args([
            "config",
            "inspect",
            "--config",
            "wesley.config.json",
            "--json",
        ])
        .output()
        .expect("wesley config inspect should run");
    assert_success(&inspect);
    let report: serde_json::Value =
        serde_json::from_slice(&inspect.stdout).expect("stdout should be json");
    assert_eq!(report["resolvedTargets"][0]["name"], "rust-models");
    assert!(report["resolvedTargets"][0].get("descriptor").is_none());
    assert_eq!(
        report["schemaTargetBindings"][0]["targets"][0]["name"],
        "rust-models"
    );
    assert!(
        report["schemaTargetBindings"][0]["targets"][0]
            .get("descriptor")
            .is_none()
    );
}
