//! Validate real command and receipt records against the schemas the binary advertises.
use serde_json::Value;
use std::sync::OnceLock;
use std::{
    collections::BTreeMap,
    fs,
    path::Path,
    process::{Command, Output},
};

fn invoke(work: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_wesley"))
        .args(args)
        .current_dir(work)
        .output()
        .expect("execute the binary")
}
fn records(bytes: &[u8]) -> Vec<Value> {
    assert!(bytes.is_empty() || bytes.ends_with(b"\n"));
    std::str::from_utf8(bytes)
        .expect("UTF-8")
        .lines()
        .map(|s| serde_json::from_str(s).expect("JSON record"))
        .collect()
}
type SchemaMap = BTreeMap<String, jsonschema::Validator>;
fn schemas() -> &'static SchemaMap {
    static SCHEMAS: OnceLock<SchemaMap> = OnceLock::new();
    SCHEMAS.get_or_init(|| {
        let dir = tempfile::tempdir().expect("temporary directory");
        let discovery = invoke(dir.path(), &["--schema"]);
        assert!(discovery.status.success());
        records(&discovery.stdout)
            .into_iter()
            .filter(|r| r["event"] == "schema")
            .map(|line| {
                let id = line["id"].as_str().expect("schema id").to_owned();
                (
                    id,
                    jsonschema::validator_for(&line["schema"]).expect("compile schema"),
                )
            })
            .collect()
    })
}
fn validate(line: &Value) {
    let id = line["_schema"]["id"].as_str().expect("declared id");
    assert_eq!(line["_schema"]["version"], "1.0.0");
    schemas()[id]
        .validate(line)
        .unwrap_or_else(|e| panic!("{id}: {e}"));
}
fn check(output: Output, status: i32) -> Vec<Value> {
    assert_eq!(
        output.status.code(),
        Some(status),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = records(&output.stdout);
    let stderr = records(&output.stderr);
    assert_eq!(stdout.first().expect("bootstrap")["seq"], 0);
    let base = &stdout[0];
    let path = base["paths"]["receipt"].as_str().expect("receipt path");
    let receipt = records(&fs::read(path).expect("read real receipt"));
    assert_eq!(receipt[0]["event"], "receipt.head");
    for (i, entry) in receipt.iter().enumerate() {
        assert_eq!(entry["seq"], i + 1);
        assert_eq!(entry["run"], base["run"]);
        validate(entry);
    }
    for line in stdout.iter().skip(1).chain(stderr.iter()) {
        assert!(receipt.contains(line));
    }
    validate(base);
    assert_eq!(stdout.last(), receipt.last());
    assert_eq!(receipt.last().expect("end")["status"], status);
    stdout
}
fn fixture() -> tempfile::TempDir {
    let work = tempfile::tempdir().expect("temporary project");
    let dir = work.path();
    fs::write(dir.join("s.graphql"), "type Query { id: ID! }").expect("schema");
    fs::write(dir.join("q.graphql"), "query Fetch { id }").expect("operation");
    fs::write(dir.join("wesley.config.json"),r#"{"apiVersion":"wesley.project-manifest/v1","schemaPaths":[{"id":"core","path":"s.graphql","rebuildOnGlobs":["*.graphql"]}],"targets":[]}"#).expect("manifest");
    fs::write(
        dir.join("target.json"),
        include_str!("fixtures/valid_target_descriptor.json"),
    )
    .expect("target");
    work
}
macro_rules! command {
    ($name:ident,$id:literal,$($arg:literal),+)=>{#[test]fn $name(){
        let work=fixture();
        let lines=check(invoke(work.path(),&[$($arg),+]),0);
        assert_eq!(lines[1]["_schema"]["id"],concat!("wesley.",$id,".result"));
    }}
}
command!(version, "version", "version");
command!(doctor, "doctor", "doctor");
command!(
    normalize,
    "normalize_sdl",
    "normalize-sdl",
    "--schema",
    "s.graphql"
);
command!(
    lower,
    "schema_lower",
    "schema",
    "lower",
    "--schema",
    "s.graphql"
);
command!(
    hash,
    "schema_hash",
    "schema",
    "hash",
    "--schema",
    "s.graphql"
);
command!(
    operations,
    "schema_operations",
    "schema",
    "operations",
    "--schema",
    "s.graphql"
);
command!(
    diff,
    "schema_diff",
    "schema",
    "diff",
    "--old",
    "s.graphql",
    "--new",
    "s.graphql"
);
command!(
    selections,
    "operation_selections",
    "operation",
    "selections",
    "--schema",
    "s.graphql",
    "--operation",
    "q.graphql"
);
command!(
    directives,
    "operation_directive_args",
    "operation",
    "directive-args",
    "--operation",
    "q.graphql",
    "--directive",
    "custom"
);
command!(
    rust,
    "emit_rust",
    "emit",
    "rust",
    "--schema",
    "s.graphql",
    "--out",
    "out.rs"
);
command!(
    typescript,
    "emit_typescript",
    "emit",
    "typescript",
    "--schema",
    "s.graphql",
    "--out",
    "out.ts"
);
command!(
    binary_rust,
    "emit_le_binary_rust",
    "emit",
    "le-binary-rust",
    "--schema",
    "s.graphql",
    "--out",
    "out.rs"
);
command!(
    binary_ts,
    "emit_le_binary_typescript",
    "emit",
    "le-binary-typescript",
    "--schema",
    "s.graphql",
    "--out",
    "out.ts"
);
command!(
    config_valid,
    "config_validate",
    "config",
    "validate",
    "--config",
    "wesley.config.json"
);
command!(
    config_inspect,
    "config_inspect",
    "config",
    "inspect",
    "--config",
    "wesley.config.json"
);
command!(
    changed,
    "config_changed_schemas",
    "config",
    "changed-schemas",
    "--changed",
    "s.graphql"
);
command!(target, "target_verify", "target", "verify", "target.json");
command!(build, "build", "build");

#[test]
fn nested_help_identifies_the_specific_command_and_lists_failure_schemas() {
    let dir = fixture();
    let stdout = check(invoke(dir.path(), &["schema", "lower", "--help"]), 0);
    assert_eq!(stdout[1]["name"], "schema lower");
    assert!(
        stdout
            .iter()
            .any(|s| s["id"] == "wesley.schema_lower.result")
    );
    assert!(
        stdout
            .iter()
            .any(|s| s["id"] == "parley-vous.startup.failed")
    );
}
#[test]
fn bad_sdl_produces_a_diagnostic_and_a_failed_receipt() {
    let dir = fixture();
    fs::write(dir.path().join("s.graphql"), "type Query { id }").expect("write invalid SDL");
    let output = invoke(dir.path(), &["schema", "lower", "--schema", "s.graphql"]);
    let errors = records(&output.stderr);
    assert_eq!(errors[0]["code"], "compiler.invalid");
    check(output, 2);
}

#[test]
fn startup_with_no_writable_receipt_has_one_diagnostic_and_no_bootstrap() {
    let dir = fixture();
    let blocked = dir.path().join(".parley-vous");
    fs::write(&blocked, "ordinary file").expect("make the local receipt path unusable");
    let output = Command::new(env!("CARGO_BIN_EXE_wesley"))
        .current_dir(dir.path())
        .env("XDG_STATE_HOME", &blocked)
        .env_remove("HOME")
        .arg("version")
        .output()
        .expect("run");
    assert_eq!(output.status.code(), Some(3));
    assert!(output.stdout.is_empty());
    let errors = records(&output.stderr);
    assert_eq!(errors.len(), 1);
    validate(&errors[0]);
    assert_eq!(errors[0]["event"], "startup.failed");
    assert_eq!(errors[0]["seq"], 0);
}
#[test]
fn unwritable_artifact_produces_a_completed_failure() {
    let work = fixture();
    fs::create_dir(work.path().join("exists.rs")).expect("directory at requested file path");
    let output = invoke(
        work.path(),
        &[
            "emit",
            "rust",
            "--schema",
            "s.graphql",
            "--out",
            "exists.rs",
        ],
    );
    let errors = records(&output.stderr);
    assert_eq!(errors[0]["code"], "file.access");
    check(output, 2);
}
#[cfg(unix)]
#[test]
fn a_read_only_stdout_descriptor_fails_the_protocol_instead_of_panicking() {
    let work = fixture();
    let file = fs::File::open(work.path().join("s.graphql")).expect("read-only descriptor");
    let output = Command::new(env!("CARGO_BIN_EXE_wesley"))
        .current_dir(work.path())
        .arg("version")
        .stdout(file)
        .output()
        .expect("execute with broken sink");
    assert_eq!(output.status.code(), Some(4));
    let stderr = records(&output.stderr);
    assert_eq!(stderr.len(), 1);
    validate(&stderr[0]);
    assert_eq!(stderr[0]["code"], "output.unwritable");
}
#[test]
fn rejected_local_ignore_uses_state_without_modifying_user_rules() {
    let work = fixture();
    let local = work.path().join(".parley-vous");
    fs::create_dir(&local).expect("local receipt root");
    fs::write(local.join(".gitignore"), "*\n!receipts/\n").expect("user rules");
    let state = work.path().join("state");
    let output = Command::new(env!("CARGO_BIN_EXE_wesley"))
        .current_dir(work.path())
        .env("XDG_STATE_HOME", &state)
        .arg("version")
        .output()
        .expect("run");
    let diagnostics = records(&output.stderr);
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0]["event"], "warning");
    assert_eq!(diagnostics[0]["code"], "receipt.local_unavailable");
    let stdout = check(output, 0);
    assert!(
        Path::new(
            stdout[0]["paths"]["receipt"]
                .as_str()
                .expect("receipt path")
        )
        .canonicalize()
        .expect("canonical receipt")
        .starts_with(state.canonicalize().expect("state path"))
    );
    assert_eq!(
        fs::read_to_string(local.join(".gitignore")).expect("user rules"),
        "*\n!receipts/\n"
    );
}
#[test]
fn humanize_is_an_alias_for_human_and_writes_a_receipt() {
    let dir = fixture();
    let a = invoke(dir.path(), &["--human", "version"]);
    let b = invoke(dir.path(), &["version", "--humanize"]);
    assert_eq!(
        a.stdout,
        format!("{}\n", env!("CARGO_PKG_VERSION")).as_bytes()
    );
    assert_eq!(a.stdout, b.stdout);
    assert!(a.status.success() && b.status.success());
    assert_eq!(
        fs::read_dir(dir.path().join(".parley-vous/receipts"))
            .expect("receipt directory")
            .count(),
        2
    );
}

#[test]
fn receipt_digests_match_the_input_the_command_actually_read() {
    let work = fixture();
    let out = check(
        invoke(work.path(), &["schema", "lower", "--schema", "s.graphql"]),
        0,
    );
    let path = out[0]["paths"]["receipt"].as_str().expect("receipt path");
    let receipt = records(&fs::read(path).expect("receipt"));
    let event = receipt
        .iter()
        .find(|line| line["event"] == "receipt.inputs")
        .expect("input evidence");
    let expected = "type Query { id: ID! }";
    use sha2::{Digest, Sha256};
    assert_eq!(
        event["inputs"][0]["sha256"],
        hex::encode(Sha256::digest(expected.as_bytes()))
    );
    assert_eq!(receipt[0]["inputs"][0]["role"], "schema");
}

#[cfg(unix)]
#[test]
fn broken_bootstrap_still_starts_the_reserved_receipt_with_its_head() {
    let work = fixture();
    let handle = fs::File::open(work.path().join("s.graphql")).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_wesley"))
        .arg("version")
        .current_dir(work.path())
        .stdout(handle)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(4));
    let file = fs::read_dir(work.path().join(".parley-vous/receipts"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let lines = records(&fs::read(file).unwrap());
    let kinds: Vec<_> = lines.iter().map(|v| v["event"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["receipt.head", "error", "end"]);
    assert_eq!(lines[0]["seq"], 1);
    assert_eq!(lines[1], records(&output.stderr)[0]);
    assert_eq!(lines[2]["status"], 4);
}
#[cfg(unix)]
#[test]
fn failed_startup_diagnostic_write_exits_four() {
    let work = fixture();
    let blocked = work.path().join(".parley-vous");
    fs::write(&blocked, "file").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_wesley"))
        .arg("version")
        .current_dir(work.path())
        .env("XDG_STATE_HOME", &blocked)
        .env_remove("HOME")
        .stderr(fs::File::open(&blocked).unwrap())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(4));
}
#[cfg(unix)]
#[test]
fn invalid_utf8_in_human_mode_reports_prose() {
    use std::os::unix::ffi::OsStringExt;
    let work = fixture();
    let out = Command::new(env!("CARGO_BIN_EXE_wesley"))
        .arg("--humanize")
        .arg(std::ffi::OsString::from_vec(vec![0xff]))
        .current_dir(work.path())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(3));
    assert_eq!(out.stderr, b"argument is not UTF-8\n");
}
#[test]
fn short_aliases_declare_the_same_schema_and_operation_as_their_digests() {
    let work = fixture();
    let stdout = check(
        invoke(
            work.path(),
            &[
                "operation",
                "selections",
                "-s",
                "s.graphql",
                "-o",
                "q.graphql",
            ],
        ),
        0,
    );
    let receipt = records(&fs::read(stdout[0]["paths"]["receipt"].as_str().unwrap()).unwrap());
    let declarations = receipt[0]["inputs"].as_array().unwrap();
    assert_eq!(declarations.len(), 2);
    let hashes = receipt
        .iter()
        .find(|r| r["event"] == "receipt.inputs")
        .unwrap()["inputs"]
        .as_array()
        .unwrap();
    for input in declarations {
        assert!(hashes.iter().any(|r| r["role"] == input["role"]
            && Path::new(input["path"].as_str().unwrap()).ends_with(r["path"].as_str().unwrap())));
    }
}
#[test]
fn root_help_discovers_every_executable_route() {
    let work = fixture();
    let lines = check(invoke(work.path(), &["--help"]), 0);
    assert!(lines.iter().any(|r| r["name"] == "schema lower"));
    assert!(lines.iter().any(|r| r["name"] == "operation selections"));
}

#[test]
fn advertised_hash_schema_refuses_arrays_that_coerce_to_a_digest_string() {
    let work = fixture();
    let lines = check(
        invoke(work.path(), &["schema", "hash", "--schema", "s.graphql"]),
        0,
    );
    let mut forged = lines[1].clone();
    forged["value"]["schemaHash"] = serde_json::json!([lines[1]["value"]["schemaHash"]]);
    assert!(!schemas()["wesley.schema_hash.result"].is_valid(&forged));
}

#[test]
fn failed_descriptor_preserves_diagnostic_codes_before_the_final_failure() {
    let work = fixture();
    let path = work.path().join("target.json");
    let mut descriptor: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    descriptor["name"] = "".into();
    fs::write(&path, descriptor.to_string()).unwrap();
    let output = invoke(work.path(), &["target", "verify", "target.json"]);
    let errors = records(&output.stderr);
    let codes: Vec<_> = errors.iter().map(|e| e["code"].as_str().unwrap()).collect();
    assert_eq!(codes, ["target.name.path_unsafe", "command.invalid"]);
    check(output, 2);
}

#[test]
fn breaking_diff_returns_a_result_and_end_status_one_without_an_error() {
    let work = fixture();
    fs::write(
        work.path().join("new.graphql"),
        "type Query { title: String }",
    )
    .unwrap();
    let output = invoke(
        work.path(),
        &[
            "schema",
            "diff",
            "--old",
            "s.graphql",
            "--new",
            "new.graphql",
            "--format",
            "summary",
            "--exit-code",
        ],
    );
    assert!(output.stderr.is_empty());
    let stdout = check(output, 1);
    assert_eq!(stdout[1]["_schema"]["id"], "wesley.schema_diff.result");
    assert_eq!(stdout[1]["value"], "1 breaking, 1 safe");
}

#[cfg(unix)]
#[test]
fn target_run_machine_result_validates_against_advertised_schema() {
    use sha2::{Digest, Sha256};
    use std::os::unix::fs::PermissionsExt;

    let work = fixture();
    let payload = "parley-run-artifact\n";
    let digest = format!("sha256:{}", hex::encode(Sha256::digest(payload.as_bytes())));
    let bin_dir = work.path().join("bin");
    fs::create_dir_all(&bin_dir).expect("bin dir");
    let program = bin_dir.join("hello-wesley-target");
    let script = format!(
        r#"#!/bin/sh
set -eu
req=$(cat)
req_id=$(printf '%s' "$req" | sed -n 's/.*"requestId":"\([^"]*\)".*/\1/p')
staging_root=$(printf '%s' "$req" | sed -n 's/.*"stagingOutputRoot":"\([^"]*\)".*/\1/p')
out_dir=$(printf '%s' "$req" | sed -n 's/.*"outputDir":"\([^"]*\)".*/\1/p')
mkdir -p "$staging_root/$out_dir"
printf '%s' '{payload}' > "$staging_root/$out_dir/out.txt"
printf '{{"apiVersion":"wesley.target-response/v1","requestId":"%s","status":"ok","diagnostics":[],"artifacts":{{"apiVersion":"wesley.target-artifact-manifest/v1","items":[{{"path":"%s/out.txt","kind":"text","sha256":"{digest}"}}]}}}}' "$req_id" "$out_dir"
"#
    );
    fs::write(&program, script).expect("write mock target");
    let mut perms = fs::metadata(&program).expect("metadata").permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&program, perms).expect("chmod");

    let stdout = check(
        invoke(
            work.path(),
            &["target", "run", "target.json", "--schema", "s.graphql"],
        ),
        0,
    );
    assert_eq!(stdout[1]["_schema"]["id"], "wesley.target_run.result");
    assert_eq!(stdout[1]["value"]["ok"], true);
}

#[test]
fn build_check_machine_results_validate_against_advertised_schema() {
    let work = fixture();
    fs::write(
        work.path().join("wesley.config.json"),
        r#"{"apiVersion":"wesley.project-manifest/v1","schemaPaths":[{"id":"core","path":"s.graphql","targets":["rust"]}],"targets":[{"name":"rust","outputDir":"generated/rust"}]}"#,
    )
    .expect("manifest");

    // Drifted (missing) --check emits a schema-valid result and exits 2.
    let drifted = check(invoke(work.path(), &["build", "--check"]), 2);
    assert_eq!(drifted[1]["_schema"]["id"], "wesley.build.result");
    assert_eq!(drifted[1]["value"]["ok"], false);
    assert_eq!(drifted[1]["value"]["checked"], true);
    assert_eq!(
        drifted[1]["value"]["drifted"]
            .as_array()
            .expect("drifted array")
            .len(),
        1
    );

    // Build, then clean --check emits a schema-valid result and exits 0.
    let built = check(invoke(work.path(), &["build"]), 0);
    assert_eq!(built[1]["_schema"]["id"], "wesley.build.result");
    assert!(built[1]["value"]["checked"].is_null());

    let clean = check(invoke(work.path(), &["build", "--check"]), 0);
    assert_eq!(clean[1]["_schema"]["id"], "wesley.build.result");
    assert_eq!(clean[1]["value"]["ok"], true);
    assert_eq!(clean[1]["value"]["checked"], true);
    assert_eq!(
        clean[1]["value"]["drifted"]
            .as_array()
            .expect("drifted array")
            .len(),
        0
    );
}

// Medium. Both the machine result and the stored receipt must satisfy discovery.
command!(
    emit_toml,
    "emit_toml",
    "emit",
    "toml",
    "--schema",
    "s.graphql",
    "--root",
    "Query",
    "--out",
    "bundle"
);
