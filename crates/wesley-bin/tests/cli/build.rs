//! Integration tests for `wesley build` multi-schema orchestration.
//!
//! Oracle (Testing Standard rule 6): Specified by ADR-0005 Table 1 and
//! issue `flyingrobots/wesley#1204`.
//! Size class (rule 9): Medium (spawns `wesley` and optional POSIX mock target subprocesses).

use super::{assert_success, temp_dir, wesley};
use serde_json::Value;
#[cfg(unix)]
use sha2::{Digest, Sha256};
use std::path::Path;

#[cfg(unix)]
fn write_executable(path: &Path, script: &str) {
    use std::os::unix::fs::PermissionsExt;

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("parent dir should create");
    }
    std::fs::write(path, script).expect("script should write");
    let mut permissions = std::fs::metadata(path)
        .expect("script metadata should read")
        .permissions();
    permissions.set_mode(0o755);
    std::fs::set_permissions(path, permissions).expect("script mode should update");
}

#[cfg(unix)]
fn write_descriptor(path: &Path, name: &str, program: &str, default_out_dir: &str) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("descriptor parent should create");
    }
    let doc = serde_json::json!({
        "apiVersion": "wesley.target-descriptor/v1",
        "name": name,
        "protocol": {
            "kind": "external-process",
            "version": "wesley.target-process/v1"
        },
        "command": {
            "program": program,
            "args": []
        },
        "execution": {
            "timeoutMs": 5000
        },
        "capabilities": {
            "inputs": ["wesley.l1-ir/v1", "wesley.schema-operations/v1"],
            "outputs": ["wesley.target-artifact-manifest/v1"],
            "requiresNetwork": false,
            "requiresAmbientFilesystem": false
        },
        "outputs": {
            "defaultOutDir": default_out_dir
        }
    });
    std::fs::write(
        path,
        serde_json::to_string_pretty(&doc).expect("descriptor json"),
    )
    .expect("descriptor should write");
}

#[cfg(unix)]
fn mock_target_script(filename: &str, payload: &str, marker: Option<&Path>) -> String {
    let digest = format!("sha256:{}", hex::encode(Sha256::digest(payload.as_bytes())));
    let touch_line =
        marker.map_or_else(String::new, |path| format!("touch '{}'\n", path.display()));
    format!(
        r#"#!/bin/sh
set -eu
{touch_line}req=$(cat)
req_id=$(printf '%s' "$req" | sed -n 's/.*"requestId":"\([^"]*\)".*/\1/p')
staging_root=$(printf '%s' "$req" | sed -n 's/.*"stagingOutputRoot":"\([^"]*\)".*/\1/p')
out_dir=$(printf '%s' "$req" | sed -n 's/.*"outputDir":"\([^"]*\)".*/\1/p')

mkdir -p "$staging_root/$out_dir"
printf '%s' '{payload}' > "$staging_root/$out_dir/{filename}"

printf '{{"apiVersion":"wesley.target-response/v1","requestId":"%s","status":"ok","diagnostics":[],"artifacts":{{"apiVersion":"wesley.target-artifact-manifest/v1","items":[{{"path":"%s/{filename}","kind":"text","sha256":"{digest}"}}]}}}}' "$req_id" "$out_dir"
"#
    )
}

fn write_file(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("parent dir should create");
    }
    std::fs::write(path, content).expect("file should write");
}

#[test]
fn build_help_exits_zero_and_documents_flags() {
    let output = wesley()
        .args(["build", "--help"])
        .output()
        .expect("wesley should run");

    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    assert!(stdout.contains("wesley build"));
    assert!(stdout.contains("--config <path>"));
    assert!(stdout.contains("--schema <id-or-path>"));
    assert!(stdout.contains("--target <name>"));
    assert!(stdout.contains("--json"));
}

#[cfg(unix)]
#[test]
fn build_compiles_multi_schema_manifest_across_builtin_and_external_targets() {
    let dir = temp_dir("build-multi-schema");
    write_file(
        &dir.path().join("schema/users.graphql"),
        "type User { id: ID! name: String! }\ntype Query { user(id: ID!): User }\n",
    );
    write_file(
        &dir.path().join("schema/events.graphql"),
        "type Event { id: ID! kind: String! }\ntype Query { events: [Event!]! }\n",
    );
    write_executable(
        &dir.path().join("targets/mock/bin/run"),
        &mock_target_script("events.txt", "mock-events-output\n", None),
    );
    write_descriptor(
        &dir.path().join("targets/mock/target.json"),
        "mock-ext",
        "./bin/run",
        "generated/mock-default",
    );
    write_file(
        &dir.path().join("wesley.config.json"),
        r#"{
  "apiVersion": "wesley.project-manifest/v1",
  "schemaPaths": [
    { "id": "users", "path": "schema/users.graphql", "targets": ["rust"] },
    { "id": "events", "path": "schema/events.graphql", "targets": ["mock-ext"] }
  ],
  "targets": [
    { "name": "rust", "outputDir": "generated/rust" },
    { "name": "mock-ext", "descriptor": "targets/mock/target.json", "outputDir": "generated/events" }
  ]
}"#,
    );

    let output = wesley()
        .current_dir(dir.path())
        .args(["build", "--json"])
        .output()
        .expect("wesley build should run");

    assert_success(&output);
    let report: Value =
        serde_json::from_slice(&output.stdout).expect("build --json stdout should parse");
    assert_eq!(report["ok"], true);
    assert_eq!(report["schemas"].as_array().expect("schemas").len(), 2);
    assert_eq!(report["targets"].as_array().expect("targets").len(), 2);
    assert_eq!(report["artifacts"].as_array().expect("artifacts").len(), 2);
    assert!(
        report["diagnostics"]
            .as_array()
            .expect("diagnostics")
            .is_empty()
    );

    let rust_file = dir.path().join("generated/rust/users.rs");
    let rust_src = std::fs::read_to_string(&rust_file).expect("generated rust file should exist");
    assert!(rust_src.contains("pub struct User"));

    let ext_file = dir.path().join("generated/events/events.txt");
    let ext_src = std::fs::read_to_string(&ext_file).expect("generated external file should exist");
    assert_eq!(ext_src, "mock-events-output\n");
}

#[test]
fn build_emits_all_four_builtin_targets_for_one_schema() {
    let dir = temp_dir("build-all-builtins");
    write_file(
        &dir.path().join("schema/core.graphql"),
        "type Item { id: ID! count: Int! }\ntype Query { item(id: ID!): Item }\n",
    );
    write_file(
        &dir.path().join("wesley.config.yaml"),
        r#"apiVersion: wesley.project-manifest/v1
schemaPaths:
  - id: core
    path: schema/core.graphql
    targets:
      - rust
      - typescript
      - le-binary-rust
      - le-binary-typescript
targets:
  - name: rust
    outputDir: generated/rust
  - name: typescript
    outputDir: generated/ts
  - name: le-binary-rust
    outputDir: generated/codec-rs
  - name: le-binary-typescript
    outputDir: generated/codec-ts
"#,
    );
    let nested = dir.path().join("sub/dir");
    std::fs::create_dir_all(&nested).expect("nested dir");

    let output = wesley()
        .current_dir(&nested)
        .args(["build", "--json"])
        .output()
        .expect("wesley build should run from subdirectory");

    assert_success(&output);
    let report: Value =
        serde_json::from_slice(&output.stdout).expect("build --json stdout should parse");
    assert_eq!(report["ok"], true);
    assert_eq!(report["schemas"].as_array().expect("schemas").len(), 1);
    assert_eq!(report["targets"].as_array().expect("targets").len(), 4);
    assert_eq!(report["artifacts"].as_array().expect("artifacts").len(), 4);

    assert!(dir.path().join("generated/rust/core.rs").is_file());
    assert!(dir.path().join("generated/ts/core.ts").is_file());
    assert!(dir.path().join("generated/codec-rs/core.rs").is_file());
    assert!(dir.path().join("generated/codec-ts/core.ts").is_file());
}

#[test]
fn build_schema_and_target_filters_narrow_matrix() {
    let dir = temp_dir("build-filters");
    write_file(
        &dir.path().join("schema/alpha.graphql"),
        "type Alpha { id: ID! }\n",
    );
    write_file(
        &dir.path().join("schema/beta.graphql"),
        "type Beta { id: ID! }\n",
    );
    write_file(
        &dir.path().join("wesley.config.json"),
        r#"{
  "apiVersion": "wesley.project-manifest/v1",
  "schemaPaths": [
    { "id": "alpha", "path": "schema/alpha.graphql", "targets": ["rust", "typescript"] },
    { "id": "beta", "path": "schema/beta.graphql", "targets": ["rust", "typescript"] }
  ],
  "targets": [
    { "name": "rust", "outputDir": "generated/rust" },
    { "name": "typescript", "outputDir": "generated/ts" }
  ]
}"#,
    );

    let output = wesley()
        .current_dir(dir.path())
        .args([
            "build",
            "--schema",
            "alpha",
            "--target",
            "typescript",
            "--json",
        ])
        .output()
        .expect("wesley build should run");

    assert_success(&output);
    let report: Value = serde_json::from_slice(&output.stdout).expect("json report");
    assert_eq!(report["ok"], true);
    assert_eq!(report["artifacts"].as_array().expect("artifacts").len(), 1);
    assert!(dir.path().join("generated/ts/alpha.ts").is_file());
    assert!(!dir.path().join("generated/rust/alpha.rs").exists());
    assert!(!dir.path().join("generated/ts/beta.ts").exists());
    assert!(!dir.path().join("generated/rust/beta.rs").exists());

    // Also filter by schema path.
    let by_path = wesley()
        .current_dir(dir.path())
        .args([
            "build",
            "--schema",
            "schema/beta.graphql",
            "--target",
            "rust",
            "--json",
        ])
        .output()
        .expect("wesley build by path should run");
    assert_success(&by_path);
    assert!(dir.path().join("generated/rust/beta.rs").is_file());
    assert!(!dir.path().join("generated/ts/beta.ts").exists());
}

#[cfg(unix)]
#[test]
fn build_rejects_unknown_schema_or_target_before_invoking_any_target() {
    let dir = temp_dir("build-unknown-filters");
    let marker = dir.path().join("invoked.marker");
    write_file(
        &dir.path().join("schema/core.graphql"),
        "type Query { ok: Boolean }\n",
    );
    write_executable(
        &dir.path().join("targets/mock/bin/run"),
        &mock_target_script("out.txt", "hi\n", Some(&marker)),
    );
    write_descriptor(
        &dir.path().join("targets/mock/target.json"),
        "mock-ext",
        "./bin/run",
        "generated/mock",
    );
    write_file(
        &dir.path().join("wesley.config.json"),
        r#"{
  "apiVersion": "wesley.project-manifest/v1",
  "schemaPaths": [
    { "id": "core", "path": "schema/core.graphql", "targets": ["mock-ext"] }
  ],
  "targets": [
    { "name": "mock-ext", "descriptor": "targets/mock/target.json" }
  ]
}"#,
    );

    let bad_schema = wesley()
        .current_dir(dir.path())
        .args(["build", "--schema", "missing"])
        .output()
        .expect("wesley build should run");
    assert!(!bad_schema.status.success());
    let bad_schema_stderr = String::from_utf8(bad_schema.stderr).expect("stderr utf8");
    assert!(
        bad_schema_stderr.contains("unknown schema 'missing'"),
        "expected unknown schema error, got: {bad_schema_stderr}"
    );
    assert!(!marker.exists(), "unknown --schema must not invoke targets");

    let bad_target = wesley()
        .current_dir(dir.path())
        .args(["build", "--target", "missing"])
        .output()
        .expect("wesley build should run");
    assert!(!bad_target.status.success());
    let bad_target_stderr = String::from_utf8(bad_target.stderr).expect("stderr utf8");
    assert!(
        bad_target_stderr.contains("unknown target 'missing'"),
        "expected unknown target error, got: {bad_target_stderr}"
    );
    assert!(!marker.exists(), "unknown --target must not invoke targets");
}

#[test]
fn build_rejects_output_path_collision_before_writing_any_files() {
    let dir = temp_dir("build-collision");
    write_file(
        &dir.path().join("schema/core.graphql"),
        "type Item { id: ID! }\n",
    );
    write_file(
        &dir.path().join("schema/other.graphql"),
        "type Other { id: ID! }\n",
    );
    write_file(
        &dir.path().join("wesley.config.json"),
        r#"{
  "apiVersion": "wesley.project-manifest/v1",
  "schemaPaths": [
    { "id": "other", "path": "schema/other.graphql", "targets": ["typescript"] },
    { "id": "core", "path": "schema/core.graphql", "targets": ["rust", "le-binary-rust"] }
  ],
  "targets": [
    { "name": "typescript", "outputDir": "generated/ts" },
    { "name": "rust", "outputDir": "generated/shared" },
    { "name": "le-binary-rust", "outputDir": "generated/shared" }
  ]
}"#,
    );

    let output = wesley()
        .current_dir(dir.path())
        .args(["build", "--json"])
        .output()
        .expect("wesley build should run");

    assert!(!output.status.success());
    let report: Value = serde_json::from_slice(&output.stdout).expect("json report");
    assert_eq!(report["ok"], false);
    assert!(
        report["diagnostics"]
            .as_array()
            .expect("diagnostics")
            .iter()
            .any(|diag| diag["code"] == "build.output.collision"),
        "expected build.output.collision diagnostic, got: {report}"
    );
    assert!(
        !dir.path().join("generated").exists(),
        "collision must abort before writing any files to workspace"
    );
}

#[cfg(unix)]
#[test]
fn build_fails_closed_without_partial_writes_when_external_target_fails() {
    let dir = temp_dir("build-external-failure");
    write_file(
        &dir.path().join("schema/core.graphql"),
        "type Item { id: ID! }\n",
    );
    write_executable(
        &dir.path().join("targets/fail/bin/run"),
        "#!/bin/sh\necho 'boom from target' >&2\nexit 17\n",
    );
    write_descriptor(
        &dir.path().join("targets/fail/target.json"),
        "failing-ext",
        "./bin/run",
        "generated/fail",
    );
    write_file(
        &dir.path().join("wesley.config.json"),
        r#"{
  "apiVersion": "wesley.project-manifest/v1",
  "schemaPaths": [
    { "id": "core", "path": "schema/core.graphql", "targets": ["rust", "failing-ext"] }
  ],
  "targets": [
    { "name": "rust", "outputDir": "generated/rust" },
    { "name": "failing-ext", "descriptor": "targets/fail/target.json" }
  ]
}"#,
    );

    let output = wesley()
        .current_dir(dir.path())
        .args(["build", "--json"])
        .output()
        .expect("wesley build should run");

    assert!(!output.status.success());
    let report: Value = serde_json::from_slice(&output.stdout).expect("json report");
    assert_eq!(report["ok"], false);
    assert!(
        report["diagnostics"]
            .as_array()
            .expect("diagnostics")
            .iter()
            .any(|diag| diag["code"] == "target.execution.nonzero_exit"),
        "expected target.execution.nonzero_exit diagnostic, got: {report}"
    );
    assert!(
        !dir.path().join("generated").exists(),
        "external target failure must prevent partial writes from earlier targets"
    );
}

#[cfg(unix)]
#[test]
fn build_rejects_descriptor_name_mismatch_before_invoking_any_target() {
    let dir = temp_dir("build-descriptor-mismatch");
    let marker = dir.path().join("should-not-run.marker");
    write_file(
        &dir.path().join("schema/core.graphql"),
        "type Item { id: ID! }\n",
    );
    write_executable(
        &dir.path().join("targets/good/bin/run"),
        &mock_target_script("good.txt", "ok\n", Some(&marker)),
    );
    write_descriptor(
        &dir.path().join("targets/good/target.json"),
        "good-ext",
        "./bin/run",
        "generated/good",
    );
    write_executable(
        &dir.path().join("targets/bad/bin/run"),
        &mock_target_script("bad.txt", "bad\n", None),
    );
    write_descriptor(
        &dir.path().join("targets/bad/target.json"),
        "wrong-name",
        "./bin/run",
        "generated/bad",
    );
    write_file(
        &dir.path().join("wesley.config.json"),
        r#"{
  "apiVersion": "wesley.project-manifest/v1",
  "schemaPaths": [
    { "id": "core", "path": "schema/core.graphql", "targets": ["good-ext", "bad-ext"] }
  ],
  "targets": [
    { "name": "good-ext", "descriptor": "targets/good/target.json" },
    { "name": "bad-ext", "descriptor": "targets/bad/target.json" }
  ]
}"#,
    );

    let output = wesley()
        .current_dir(dir.path())
        .args(["build", "--json"])
        .output()
        .expect("wesley build should run");

    assert!(!output.status.success());
    let report: Value = serde_json::from_slice(&output.stdout).expect("json report");
    assert_eq!(report["ok"], false);
    assert!(
        report["diagnostics"]
            .as_array()
            .expect("diagnostics")
            .iter()
            .any(|diag| diag["code"] == "target.name.mismatch"),
        "expected target.name.mismatch diagnostic, got: {report}"
    );
    assert!(
        !marker.exists(),
        "invalid descriptor in later target must abort before invoking earlier targets"
    );
    assert!(!dir.path().join("generated").exists());
}

#[cfg(unix)]
#[test]
fn build_rejects_builtin_and_external_output_path_collision_before_writing() {
    let dir = temp_dir("build-builtin-external-collision");
    write_file(
        &dir.path().join("schema/core.graphql"),
        "type Item { id: ID! }\n",
    );
    write_executable(
        &dir.path().join("targets/ext/bin/run"),
        &mock_target_script("core.rs", "// external rust\n", None),
    );
    write_descriptor(
        &dir.path().join("targets/ext/target.json"),
        "ext-rust",
        "./bin/run",
        "generated/shared",
    );
    write_file(
        &dir.path().join("wesley.config.json"),
        r#"{
  "apiVersion": "wesley.project-manifest/v1",
  "schemaPaths": [
    { "id": "core", "path": "schema/core.graphql", "targets": ["rust", "ext-rust"] }
  ],
  "targets": [
    { "name": "rust", "outputDir": "generated/shared" },
    { "name": "ext-rust", "descriptor": "targets/ext/target.json", "outputDir": "generated/shared" }
  ]
}"#,
    );

    let output = wesley()
        .current_dir(dir.path())
        .args(["build", "--json"])
        .output()
        .expect("wesley build should run");

    assert!(!output.status.success());
    let report: Value = serde_json::from_slice(&output.stdout).expect("json report");
    assert_eq!(report["ok"], false);
    assert!(
        report["diagnostics"]
            .as_array()
            .expect("diagnostics")
            .iter()
            .any(|diag| diag["code"] == "build.output.collision"),
        "expected build.output.collision diagnostic, got: {report}"
    );
    assert!(
        !dir.path().join("generated").exists(),
        "built-in vs external collision must abort before writing any files"
    );
}

#[test]
fn build_rejects_unsupported_target_without_descriptor() {
    let dir = temp_dir("build-unsupported-target");
    write_file(
        &dir.path().join("schema/core.graphql"),
        "type Item { id: ID! }\n",
    );
    write_file(
        &dir.path().join("wesley.config.json"),
        r#"{
  "apiVersion": "wesley.project-manifest/v1",
  "schemaPaths": [
    { "id": "core", "path": "schema/core.graphql", "targets": ["custom-unwired"] }
  ],
  "targets": [
    { "name": "custom-unwired" }
  ]
}"#,
    );

    let output = wesley()
        .current_dir(dir.path())
        .args(["build", "--json"])
        .output()
        .expect("wesley build should run");

    assert!(!output.status.success());
    let report: Value = serde_json::from_slice(&output.stdout).expect("json report");
    assert_eq!(report["ok"], false);
    assert!(
        report["diagnostics"]
            .as_array()
            .expect("diagnostics")
            .iter()
            .any(|diag| diag["code"] == "target.unsupported"),
        "expected target.unsupported diagnostic, got: {report}"
    );
}
