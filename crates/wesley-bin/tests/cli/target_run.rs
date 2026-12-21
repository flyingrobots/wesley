//! Integration tests for `wesley target run` external-process execution.
//!
//! Oracle (Testing Standard rule 6): Specified by ADR-0005 Table 1 and
//! `schemas/wesley-target-{descriptor,request,response,artifact-manifest,diagnostic}-v1.schema.json`.
//! Size class (rule 9): Medium (spawns `wesley` and a POSIX mock target subprocess).

use super::{assert_success, temp_dir, wesley};
#[cfg(unix)]
use sha2::{Digest, Sha256};
#[cfg(unix)]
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
fn write_descriptor(path: &Path, name: &str, program: &str, args: &[&str], timeout_ms: u64) {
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
            "args": args
        },
        "execution": {
            "timeoutMs": timeout_ms
        },
        "capabilities": {
            "inputs": ["wesley.l1-ir/v1", "wesley.schema-operations/v1"],
            "outputs": ["wesley.target-artifact-manifest/v1"],
            "requiresNetwork": false,
            "requiresAmbientFilesystem": false
        },
        "outputs": {
            "defaultOutDir": "generated/mock"
        }
    });
    std::fs::write(
        path,
        serde_json::to_string_pretty(&doc).expect("descriptor json"),
    )
    .expect("descriptor should write");
}

#[cfg(unix)]
fn mock_target_script(payload: &str, declared_sha256: &str) -> String {
    format!(
        r#"#!/bin/sh
set -eu
capture_file=""
args_file=""
while [ "$#" -gt 0 ]; do
  case "$1" in
    --capture-request)
      capture_file="$2"
      shift 2
      ;;
    --capture-args)
      args_file="$2"
      shift 2
      ;;
    *)
      shift
      ;;
  esac
done

req=$(cat)
if [ -n "$capture_file" ]; then
  printf '%s' "$req" > "$capture_file"
fi
if [ -n "$args_file" ]; then
  printf '%s\n' "$(pwd)" > "$args_file"
fi

req_id=$(printf '%s' "$req" | sed -n 's/.*"requestId":"\([^"]*\)".*/\1/p')
staging_root=$(printf '%s' "$req" | sed -n 's/.*"stagingOutputRoot":"\([^"]*\)".*/\1/p')
out_dir=$(printf '%s' "$req" | sed -n 's/.*"outputDir":"\([^"]*\)".*/\1/p')

mkdir -p "$staging_root/$out_dir"
printf '%s' '{payload}' > "$staging_root/$out_dir/hello.txt"

printf '{{"apiVersion":"wesley.target-response/v1","requestId":"%s","status":"ok","diagnostics":[],"artifacts":{{"apiVersion":"wesley.target-artifact-manifest/v1","items":[{{"path":"%s/hello.txt","kind":"text","sha256":"{declared_sha256}"}}]}}}}' "$req_id" "$out_dir"
"#
    )
}

#[test]
fn target_run_rejects_invalid_descriptor_before_spawning_child() {
    let dir = temp_dir("target-run-invalid-descriptor");
    let schema = dir.path().join("schema.graphql");
    std::fs::write(&schema, "type Query { ping: String! }\n").expect("schema should write");

    let marker = dir.path().join("should-not-exist");
    #[cfg(unix)]
    write_executable(
        &dir.path().join("bin/escape-target"),
        &format!("#!/bin/sh\ntouch {}\n", marker.display()),
    );

    let descriptor = dir.path().join("target.json");
    std::fs::write(
        &descriptor,
        r#"{
  "apiVersion": "wesley.target-descriptor/v1",
  "name": "bad-target",
  "protocol": {
    "kind": "external-process",
    "version": "wesley.target-process/v1"
  },
  "command": {
    "program": "bare-program-name",
    "args": []
  },
  "execution": {
    "timeoutMs": 5000
  },
  "capabilities": {
    "inputs": ["wesley.l1-ir/v1"],
    "outputs": ["wesley.target-artifact-manifest/v1"],
    "requiresNetwork": false,
    "requiresAmbientFilesystem": false
  },
  "outputs": {
    "defaultOutDir": "generated/bad"
  }
}"#,
    )
    .expect("descriptor should write");

    let output = wesley()
        .current_dir(&dir)
        .args([
            "target",
            "run",
            "target.json",
            "--schema",
            "schema.graphql",
            "--json",
        ])
        .output()
        .expect("wesley should run");

    assert_eq!(output.status.code(), Some(2));
    assert!(!marker.exists(), "invalid descriptor must not spawn child");
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let report: serde_json::Value = serde_json::from_str(&stdout).expect("stdout should be json");
    assert_eq!(report["ok"], false);
    let codes: Vec<&str> = report["diagnostics"]
        .as_array()
        .expect("diagnostics array")
        .iter()
        .filter_map(|d| d["code"].as_str())
        .collect();
    assert!(
        codes.contains(&"target.command.program_bare"),
        "expected target.command.program_bare in {codes:?}"
    );
}

#[cfg(unix)]
#[test]
fn target_run_executes_mock_target_validates_request_and_publishes_artifacts() {
    let dir = temp_dir("target-run-golden");
    std::fs::write(
        dir.path().join("schema.graphql"),
        "type Query { greeting: String! }\n",
    )
    .expect("schema should write");

    let payload = "hello from mock target\n";
    let digest = format!("sha256:{}", hex::encode(Sha256::digest(payload.as_bytes())));
    let capture_request = dir.path().join("captured-request.json");
    let capture_cwd = dir.path().join("captured-cwd.txt");

    let descriptor_path = dir.path().join("targets/mock/target.json");
    write_executable(
        &dir.path().join("targets/mock/bin/mock-target"),
        &mock_target_script(payload, &digest),
    );
    write_descriptor(
        &descriptor_path,
        "mock-target",
        "./bin/mock-target",
        &[
            "--capture-request",
            capture_request.to_str().expect("utf8 path"),
            "--capture-args",
            capture_cwd.to_str().expect("utf8 path"),
        ],
        10_000,
    );

    let output = wesley()
        .current_dir(&dir)
        .args([
            "target",
            "run",
            "targets/mock/target.json",
            "--schema",
            "schema.graphql",
            "--json",
        ])
        .output()
        .expect("wesley should run");

    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let report: serde_json::Value = serde_json::from_str(&stdout).expect("stdout should be json");
    assert_eq!(report["ok"], true);
    assert_eq!(report["target"], "mock-target");
    assert_eq!(report["outputDir"], "generated/mock");
    assert_eq!(report["artifacts"][0]["path"], "generated/mock/hello.txt");
    assert_eq!(report["artifacts"][0]["sha256"], digest);

    let published = dir.path().join("generated/mock/hello.txt");
    assert_eq!(
        std::fs::read_to_string(&published).expect("published artifact should exist"),
        payload
    );

    let request_raw =
        std::fs::read_to_string(&capture_request).expect("mock target should capture stdin");
    let request_json: serde_json::Value =
        serde_json::from_str(&request_raw).expect("captured request should be json");
    assert_eq!(request_json["apiVersion"], "wesley.target-request/v1");
    assert_eq!(request_json["capabilityContext"]["network"], "denied");
    assert_eq!(
        request_json["capabilityContext"]["ambientFilesystem"],
        "denied"
    );
    assert_eq!(
        request_json["capabilityContext"]["allowedOutputDirs"],
        serde_json::json!(["generated/mock"])
    );

    let staging_root = request_json["capabilityContext"]["stagingOutputRoot"]
        .as_str()
        .expect("stagingOutputRoot string");
    assert!(
        !Path::new(staging_root).exists(),
        "staging directory must be cleaned up after run"
    );

    let request_schema: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../schemas/wesley-target-request-v1.schema.json"
    ))
    .expect("request schema should parse");
    let validator = jsonschema::validator_for(&request_schema).expect("validator should compile");
    validator
        .validate(&request_json)
        .expect("captured request must conform to wesley-target-request-v1.schema.json");

    let observed_cwd = std::fs::read_to_string(&capture_cwd).expect("cwd should be captured");
    assert_eq!(
        std::fs::canonicalize(observed_cwd.trim()).expect("canonical observed cwd"),
        std::fs::canonicalize(dir.path()).expect("canonical workspace root")
    );
}

#[cfg(unix)]
#[test]
fn target_run_out_dir_flag_overrides_descriptor_default() {
    let dir = temp_dir("target-run-out-dir");
    std::fs::write(
        dir.path().join("schema.graphql"),
        "type Query { greeting: String! }\n",
    )
    .expect("schema should write");

    let payload = "custom out dir payload\n";
    let digest = format!("sha256:{}", hex::encode(Sha256::digest(payload.as_bytes())));
    write_executable(
        &dir.path().join("targets/mock/bin/mock-target"),
        &mock_target_script(payload, &digest),
    );
    write_descriptor(
        &dir.path().join("targets/mock/target.json"),
        "mock-target",
        "./bin/mock-target",
        &[],
        10_000,
    );

    let output = wesley()
        .current_dir(&dir)
        .args([
            "target",
            "run",
            "targets/mock/target.json",
            "--schema",
            "schema.graphql",
            "--out-dir",
            "custom/out",
            "--json",
        ])
        .output()
        .expect("wesley should run");

    assert_success(&output);
    let published = dir.path().join("custom/out/hello.txt");
    assert_eq!(
        std::fs::read_to_string(&published).expect("artifact should publish to --out-dir"),
        payload
    );
    assert!(!dir.path().join("generated/mock/hello.txt").exists());
}

#[cfg(unix)]
#[test]
fn target_run_enforces_timeout_and_reaps_child() {
    let dir = temp_dir("target-run-timeout");
    std::fs::write(
        dir.path().join("schema.graphql"),
        "type Query { ping: String! }\n",
    )
    .expect("schema should write");

    write_executable(
        &dir.path().join("targets/slow/bin/slow-target"),
        "#!/bin/sh\nsleep 30\n",
    );
    write_descriptor(
        &dir.path().join("targets/slow/target.json"),
        "slow-target",
        "./bin/slow-target",
        &[],
        350,
    );

    let start = std::time::Instant::now();
    let output = wesley()
        .current_dir(&dir)
        .args([
            "target",
            "run",
            "targets/slow/target.json",
            "--schema",
            "schema.graphql",
            "--json",
        ])
        .output()
        .expect("wesley should run");
    let elapsed = start.elapsed();

    assert_eq!(output.status.code(), Some(2));
    assert!(
        elapsed < std::time::Duration::from_secs(5),
        "timed-out child took too long to terminate: {elapsed:?}"
    );
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let report: serde_json::Value = serde_json::from_str(&stdout).expect("stdout should be json");
    assert_eq!(report["ok"], false);
    assert_eq!(report["diagnostics"][0]["code"], "target.execution.timeout");
}

#[cfg(unix)]
#[test]
fn target_run_timeout_returns_promptly_when_grandchild_inherits_pipes() {
    let dir = temp_dir("target-run-timeout-grandchild");
    std::fs::write(
        dir.path().join("schema.graphql"),
        "type Query { ping: String! }\n",
    )
    .expect("schema should write");

    // Spawn a background grandchild that inherits stdout/stderr; killing only
    // the wrapper shell leaves the grandchild holding the pipes open.
    write_executable(
        &dir.path().join("targets/slow/bin/slow-wrapper"),
        "#!/bin/sh\nsleep 5\necho after\n",
    );
    write_descriptor(
        &dir.path().join("targets/slow/target.json"),
        "slow-wrapper",
        "./bin/slow-wrapper",
        &[],
        350,
    );

    let start = std::time::Instant::now();
    let output = wesley()
        .current_dir(&dir)
        .args([
            "target",
            "run",
            "targets/slow/target.json",
            "--schema",
            "schema.graphql",
            "--json",
        ])
        .output()
        .expect("wesley should run");
    let elapsed = start.elapsed();

    assert_eq!(output.status.code(), Some(2));
    assert!(
        elapsed < std::time::Duration::from_secs(2),
        "timed-out wrapper with grandchild pipe holder blocked for {elapsed:?}"
    );
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let report: serde_json::Value = serde_json::from_str(&stdout).expect("stdout should be json");
    assert_eq!(report["ok"], false);
    assert_eq!(report["diagnostics"][0]["code"], "target.execution.timeout");
}

#[cfg(unix)]
#[test]
fn target_run_fails_closed_on_nonzero_child_exit() {
    let dir = temp_dir("target-run-nonzero");
    std::fs::write(
        dir.path().join("schema.graphql"),
        "type Query { ping: String! }\n",
    )
    .expect("schema should write");

    write_executable(
        &dir.path().join("targets/fail/bin/fail-target"),
        "#!/bin/sh\necho 'boom on stderr' >&2\nexit 17\n",
    );
    write_descriptor(
        &dir.path().join("targets/fail/target.json"),
        "fail-target",
        "./bin/fail-target",
        &[],
        5_000,
    );

    let output = wesley()
        .current_dir(&dir)
        .args([
            "target",
            "run",
            "targets/fail/target.json",
            "--schema",
            "schema.graphql",
            "--json",
        ])
        .output()
        .expect("wesley should run");

    assert_eq!(output.status.code(), Some(2));
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let report: serde_json::Value = serde_json::from_str(&stdout).expect("stdout should be json");
    assert_eq!(report["ok"], false);
    assert_eq!(
        report["diagnostics"][0]["code"],
        "target.execution.nonzero_exit"
    );
    assert!(!dir.path().join("generated/mock").exists());
}

#[cfg(unix)]
#[test]
fn target_run_fails_closed_on_malformed_stdout_json() {
    let dir = temp_dir("target-run-malformed-stdout");
    std::fs::write(
        dir.path().join("schema.graphql"),
        "type Query { ping: String! }\n",
    )
    .expect("schema should write");

    write_executable(
        &dir.path().join("targets/badjson/bin/badjson-target"),
        "#!/bin/sh\nprintf '{not-json'\n",
    );
    write_descriptor(
        &dir.path().join("targets/badjson/target.json"),
        "badjson-target",
        "./bin/badjson-target",
        &[],
        5_000,
    );

    let output = wesley()
        .current_dir(&dir)
        .args([
            "target",
            "run",
            "targets/badjson/target.json",
            "--schema",
            "schema.graphql",
            "--json",
        ])
        .output()
        .expect("wesley should run");

    assert_eq!(output.status.code(), Some(2));
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let report: serde_json::Value = serde_json::from_str(&stdout).expect("stdout should be json");
    assert_eq!(report["ok"], false);
    assert_eq!(
        report["diagnostics"][0]["code"],
        "target.protocol.invalid_response"
    );
}

#[cfg(unix)]
#[test]
fn target_run_fails_closed_on_staged_digest_mismatch() {
    let dir = temp_dir("target-run-digest-mismatch");
    std::fs::write(
        dir.path().join("schema.graphql"),
        "type Query { ping: String! }\n",
    )
    .expect("schema should write");

    let wrong_digest = "sha256:0000000000000000000000000000000000000000000000000000000000000000";
    write_executable(
        &dir.path().join("targets/corrupt/bin/corrupt-target"),
        &mock_target_script("actual bytes", wrong_digest),
    );
    write_descriptor(
        &dir.path().join("targets/corrupt/target.json"),
        "corrupt-target",
        "./bin/corrupt-target",
        &[],
        5_000,
    );

    let output = wesley()
        .current_dir(&dir)
        .args([
            "target",
            "run",
            "targets/corrupt/target.json",
            "--schema",
            "schema.graphql",
            "--json",
        ])
        .output()
        .expect("wesley should run");

    assert_eq!(output.status.code(), Some(2));
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let report: serde_json::Value = serde_json::from_str(&stdout).expect("stdout should be json");
    assert_eq!(report["ok"], false);
    assert_eq!(
        report["diagnostics"][0]["code"],
        "target.protocol.staging_invalid"
    );
    assert!(!dir.path().join("generated/mock/hello.txt").exists());
}

#[cfg(unix)]
#[test]
fn target_run_fails_closed_on_response_status_error() {
    let dir = temp_dir("target-run-status-error");
    std::fs::write(
        dir.path().join("schema.graphql"),
        "type Query { ping: String! }\n",
    )
    .expect("schema should write");

    let script = r#"#!/bin/sh
set -eu
req=$(cat)
req_id=$(printf '%s' "$req" | sed -n 's/.*"requestId":"\([^"]*\)".*/\1/p')
printf '{"apiVersion":"wesley.target-response/v1","requestId":"%s","status":"error","diagnostics":[{"severity":"error","code":"mock.schema.unsupported","message":"mock refused schema"}]}' "$req_id"
"#;
    write_executable(&dir.path().join("targets/err/bin/err-target"), script);
    write_descriptor(
        &dir.path().join("targets/err/target.json"),
        "err-target",
        "./bin/err-target",
        &[],
        5_000,
    );

    let output = wesley()
        .current_dir(&dir)
        .args([
            "target",
            "run",
            "targets/err/target.json",
            "--schema",
            "schema.graphql",
            "--json",
        ])
        .output()
        .expect("wesley should run");

    assert_eq!(output.status.code(), Some(2));
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let report: serde_json::Value = serde_json::from_str(&stdout).expect("stdout should be json");
    assert_eq!(report["ok"], false);
    assert_eq!(report["diagnostics"][0]["code"], "mock.schema.unsupported");
}

#[cfg(unix)]
#[test]
fn target_run_out_alias_overrides_descriptor_default() {
    let dir = temp_dir("target-run-out-alias");
    std::fs::write(
        dir.path().join("schema.graphql"),
        "type Query { greeting: String! }\n",
    )
    .expect("schema should write");

    let payload = "alias out payload\n";
    let digest = format!("sha256:{}", hex::encode(Sha256::digest(payload.as_bytes())));
    write_executable(
        &dir.path().join("targets/mock/bin/mock-target"),
        &mock_target_script(payload, &digest),
    );
    write_descriptor(
        &dir.path().join("targets/mock/target.json"),
        "mock-target",
        "./bin/mock-target",
        &[],
        10_000,
    );

    let output = wesley()
        .current_dir(&dir)
        .args([
            "target",
            "run",
            "targets/mock/target.json",
            "--schema",
            "schema.graphql",
            "--out",
            "alias/out",
        ])
        .output()
        .expect("wesley should run");

    assert_success(&output);
    let published = dir.path().join("alias/out/hello.txt");
    assert_eq!(
        std::fs::read_to_string(&published).expect("artifact should publish to --out"),
        payload
    );
}
