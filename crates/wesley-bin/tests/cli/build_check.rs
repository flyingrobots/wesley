//! Integration tests for `wesley build --check` drift verification.
//!
//! Oracle (Testing Standard rule 6): Specified by ADR-0005 Table 1 and
//! issue `flyingrobots/wesley#1208`.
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
fn mock_target_script(filename: &str, payload: &str, staging_record: Option<&Path>) -> String {
    let digest = format!("sha256:{}", hex::encode(Sha256::digest(payload.as_bytes())));
    let record_line = staging_record.map_or_else(String::new, |path| {
        format!("printf '%s\\n' \"$staging_root\" > '{}'\n", path.display())
    });
    format!(
        r#"#!/bin/sh
set -eu
req=$(cat)
req_id=$(printf '%s' "$req" | sed -n 's/.*"requestId":"\([^"]*\)".*/\1/p')
staging_root=$(printf '%s' "$req" | sed -n 's/.*"stagingOutputRoot":"\([^"]*\)".*/\1/p')
out_dir=$(printf '%s' "$req" | sed -n 's/.*"outputDir":"\([^"]*\)".*/\1/p')
{record_line}mkdir -p "$staging_root/$out_dir"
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
fn build_help_documents_check_flag() {
    let output = wesley()
        .args(["build", "--help"])
        .output()
        .expect("wesley should run");

    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    assert!(
        stdout.contains("--check"),
        "expected --check in build help, got:\n{stdout}"
    );
}

#[cfg(unix)]
#[test]
fn build_check_exits_zero_when_builtin_and_external_artifacts_match() {
    let dir = temp_dir("build-check-clean");
    let staging_record = dir.path().join("last-staging-root.txt");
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
        &mock_target_script("events.txt", "mock-events-output\n", Some(&staging_record)),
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

    let build = wesley()
        .current_dir(dir.path())
        .args(["build"])
        .output()
        .expect("wesley build should run");
    assert_success(&build);

    let check_json = wesley()
        .current_dir(dir.path())
        .args(["build", "--check", "--json"])
        .output()
        .expect("wesley build --check --json should run");
    assert_success(&check_json);
    let report: Value =
        serde_json::from_slice(&check_json.stdout).expect("check --json stdout should parse");
    assert_eq!(report["ok"], true);
    assert_eq!(report["checked"], true);
    assert_eq!(report["drifted"].as_array().expect("drifted").len(), 0);
    assert_eq!(report["artifacts"].as_array().expect("artifacts").len(), 2);
    assert!(
        report["diagnostics"]
            .as_array()
            .expect("diagnostics")
            .is_empty()
    );

    let staging_root = std::fs::read_to_string(&staging_record).expect("staging record");
    assert!(
        !Path::new(staging_root.trim()).exists(),
        "staging root '{}' must be cleaned up after --check",
        staging_root.trim()
    );

    let check_text = wesley()
        .current_dir(dir.path())
        .args(["build", "--check"])
        .output()
        .expect("wesley build --check should run");
    assert_success(&check_text);
    let stdout = String::from_utf8(check_text.stdout).expect("stdout utf8");
    assert!(stdout.contains("2 artifact(s) up to date"), "{stdout}");
}

#[test]
fn build_check_reports_modified_file_without_mutating_workspace() {
    let dir = temp_dir("build-check-modified");
    write_file(
        &dir.path().join("schema/users.graphql"),
        "type User { id: ID! }\n",
    );
    write_file(
        &dir.path().join("wesley.config.json"),
        r#"{
  "apiVersion": "wesley.project-manifest/v1",
  "schemaPaths": [
    { "id": "users", "path": "schema/users.graphql", "targets": ["rust"] }
  ],
  "targets": [
    { "name": "rust", "outputDir": "generated/rust" }
  ]
}"#,
    );

    let build = wesley()
        .current_dir(dir.path())
        .args(["build"])
        .output()
        .expect("wesley build should run");
    assert_success(&build);

    let artifact_path = dir.path().join("generated/rust/users.rs");
    let drifted_content = "// hand-edited drift\n";
    std::fs::write(&artifact_path, drifted_content).expect("modify artifact");

    let check_json = wesley()
        .current_dir(dir.path())
        .args(["build", "--check", "--json"])
        .output()
        .expect("wesley build --check --json should run");
    assert_eq!(check_json.status.code(), Some(2));
    let report: Value =
        serde_json::from_slice(&check_json.stdout).expect("check --json stdout should parse");
    assert_eq!(report["ok"], false);
    assert_eq!(report["checked"], true);
    let drifted = report["drifted"].as_array().expect("drifted array");
    assert_eq!(drifted.len(), 1);
    assert_eq!(drifted[0]["path"], "generated/rust/users.rs");
    assert_eq!(drifted[0]["status"], "modified");
    assert!(drifted[0]["expectedSha256"].as_str().is_some());
    assert!(drifted[0]["actualSha256"].as_str().is_some());
    assert_ne!(drifted[0]["expectedSha256"], drifted[0]["actualSha256"]);

    assert_eq!(
        std::fs::read_to_string(&artifact_path).expect("artifact should remain readable"),
        drifted_content,
        "--check must not overwrite modified file on disk"
    );

    let check_text = wesley()
        .current_dir(dir.path())
        .args(["build", "--check"])
        .output()
        .expect("wesley build --check should run");
    assert_eq!(check_text.status.code(), Some(2));
    let stdout = String::from_utf8(check_text.stdout).expect("stdout utf8");
    let stderr = String::from_utf8(check_text.stderr).expect("stderr utf8");
    assert!(
        stdout.contains("generated/rust/users.rs") || stderr.contains("generated/rust/users.rs"),
        "expected drifted path in output:\nstdout: {stdout}\nstderr: {stderr}"
    );
    assert!(
        stdout.contains("modified") || stderr.contains("modified"),
        "expected modified status in output:\nstdout: {stdout}\nstderr: {stderr}"
    );
    assert_eq!(
        std::fs::read_to_string(&artifact_path).expect("artifact should still be unmodified"),
        drifted_content
    );
}

#[test]
fn build_check_reports_missing_file_without_creating_it() {
    let dir = temp_dir("build-check-missing");
    write_file(
        &dir.path().join("schema/users.graphql"),
        "type User { id: ID! }\n",
    );
    write_file(
        &dir.path().join("wesley.config.json"),
        r#"{
  "apiVersion": "wesley.project-manifest/v1",
  "schemaPaths": [
    { "id": "users", "path": "schema/users.graphql", "targets": ["rust"] }
  ],
  "targets": [
    { "name": "rust", "outputDir": "generated/rust" }
  ]
}"#,
    );

    let check = wesley()
        .current_dir(dir.path())
        .args(["build", "--check", "--json"])
        .output()
        .expect("wesley build --check --json should run");
    assert_eq!(check.status.code(), Some(2));
    let report: Value = serde_json::from_slice(&check.stdout).expect("json report");
    assert_eq!(report["ok"], false);
    assert_eq!(report["checked"], true);
    let drifted = report["drifted"].as_array().expect("drifted array");
    assert_eq!(drifted.len(), 1);
    assert_eq!(drifted[0]["path"], "generated/rust/users.rs");
    assert_eq!(drifted[0]["status"], "missing");
    assert!(drifted[0]["actualSha256"].is_null());

    assert!(
        !dir.path().join("generated").exists(),
        "--check must not create missing output directories or files"
    );
}

#[test]
fn build_check_reports_non_regular_file_as_drifted_without_mutating_it() {
    let dir = temp_dir("build-check-non-regular");
    write_file(
        &dir.path().join("schema/users.graphql"),
        "type User { id: ID! }\n",
    );
    write_file(
        &dir.path().join("wesley.config.json"),
        r#"{
  "apiVersion": "wesley.project-manifest/v1",
  "schemaPaths": [
    { "id": "users", "path": "schema/users.graphql", "targets": ["rust"] }
  ],
  "targets": [
    { "name": "rust", "outputDir": "generated/rust" }
  ]
}"#,
    );
    let occupied = dir.path().join("generated/rust/users.rs");
    std::fs::create_dir_all(&occupied).expect("directory at artifact path");

    let check = wesley()
        .current_dir(dir.path())
        .args(["build", "--check", "--json"])
        .output()
        .expect("wesley build --check --json should run");
    assert_eq!(check.status.code(), Some(2));
    let report: Value = serde_json::from_slice(&check.stdout).expect("json report");
    assert_eq!(report["ok"], false);
    assert_eq!(report["checked"], true);
    let drifted = report["drifted"].as_array().expect("drifted array");
    assert_eq!(drifted.len(), 1);
    assert_eq!(drifted[0]["path"], "generated/rust/users.rs");
    assert_eq!(drifted[0]["status"], "not_regular_file");
    assert!(occupied.is_dir(), "--check must leave directory untouched");
}

#[test]
fn build_check_respects_schema_and_target_filters() {
    let dir = temp_dir("build-check-filters");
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

    // Build only alpha + typescript; leave all other targets missing.
    let build = wesley()
        .current_dir(dir.path())
        .args(["build", "--schema", "alpha", "--target", "typescript"])
        .output()
        .expect("scoped build should run");
    assert_success(&build);

    // Scoped --check for alpha + typescript must pass.
    let scoped_pass = wesley()
        .current_dir(dir.path())
        .args([
            "build",
            "--check",
            "--schema",
            "alpha",
            "--target",
            "typescript",
            "--json",
        ])
        .output()
        .expect("scoped check should run");
    assert_success(&scoped_pass);
    let pass_report: Value = serde_json::from_slice(&scoped_pass.stdout).expect("json report");
    assert_eq!(pass_report["ok"], true);
    assert_eq!(pass_report["checked"], true);
    assert_eq!(pass_report["drifted"].as_array().expect("drifted").len(), 0);
    assert_eq!(
        pass_report["artifacts"]
            .as_array()
            .expect("artifacts")
            .len(),
        1
    );

    // Unscoped --check must fail and report the 3 missing artifacts.
    let unscoped_fail = wesley()
        .current_dir(dir.path())
        .args(["build", "--check", "--json"])
        .output()
        .expect("unscoped check should run");
    assert_eq!(unscoped_fail.status.code(), Some(2));
    let fail_report: Value = serde_json::from_slice(&unscoped_fail.stdout).expect("json report");
    assert_eq!(fail_report["ok"], false);
    assert_eq!(fail_report["drifted"].as_array().expect("drifted").len(), 3);
}

#[cfg(unix)]
#[test]
fn build_check_fails_closed_when_external_target_fails() {
    let dir = temp_dir("build-check-external-failure");
    write_file(
        &dir.path().join("schema/core.graphql"),
        "type Item { id: ID! }\n",
    );
    write_executable(
        &dir.path().join("targets/fail/bin/run"),
        "#!/bin/sh\necho 'target boom' >&2\nexit 19\n",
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
        .args(["build", "--check", "--json"])
        .output()
        .expect("wesley build --check should run");

    assert_eq!(output.status.code(), Some(2));
    let report: Value = serde_json::from_slice(&output.stdout).expect("json report");
    assert_eq!(report["ok"], false);
    assert_eq!(report["checked"], true);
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
        "--check failure must not create any workspace files"
    );
}
