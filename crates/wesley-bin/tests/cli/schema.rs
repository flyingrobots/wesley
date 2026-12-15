use super::cli_command::run_with_stdin;
use super::{
    assert_success, clear_git_repository_environment, fixture, temp_dir, temp_file, wesley,
};
use std::process::Command;

#[test]
fn schema_lower_reports_missing_schema_path() {
    let dir = temp_dir("missing-schema-path");
    let missing_schema = dir.path().join("missing-schema.graphql");

    let output = wesley()
        .args(["schema", "lower", "--schema"])
        .arg(&missing_schema)
        .arg("--json")
        .output()
        .expect("wesley should run");

    assert_eq!(output.status.code(), Some(2));
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");
    assert!(stdout.is_empty());
    assert!(stderr.contains("failed to access schema"));
    assert!(stderr.contains("missing-schema.graphql"));
}

#[test]
fn normalize_sdl_emits_sorted_consolidated_sdl() {
    assert_normalized_sdl_fixture("extension-folded");
}

#[test]
fn normalize_sdl_preserves_semantic_directives_descriptions_and_defaults() {
    assert_normalized_sdl_fixture("directives-and-defaults");
}

#[test]
fn normalize_sdl_keeps_the_schema_description_directives_and_root_bindings() {
    assert_normalized_sdl_fixture("schema-definition");
}

#[test]
fn normalize_sdl_hash_emits_sha256_evidence() {
    use sha2::{Digest, Sha256};

    let output = wesley()
        .args(["normalize-sdl", "--schema"])
        .arg(fixture(
            "test/fixtures/normalized-sdl/directives-and-defaults.graphql",
        ))
        .arg("--hash")
        .output()
        .expect("wesley should run");

    assert_success(&output);
    let goldens = fixture("test/fixtures/normalized-sdl");
    let normalized = std::fs::read(goldens.join("directives-and-defaults.normalized.graphql"))
        .expect("read reviewed human SDL");
    let expected = std::fs::read(goldens.join("directives-and-defaults.normalized.sha256"))
        .expect("read reviewed digest line");
    // Human output appends one LF; the hash covers the normalized text before that LF.
    let text = normalized
        .strip_suffix(b"\n")
        .expect("human golden ends in LF");
    let digest_line = format!("{}\n", hex::encode(Sha256::digest(text)));
    assert_eq!(
        digest_line.as_bytes(),
        expected,
        "digest of reviewed normalized bytes"
    );
    assert_eq!(output.stdout, expected, "exact human hash output");
    assert!(output.stderr.is_empty());
}

#[test]
fn schema_lower_emits_l1_ir_json() {
    let output = wesley()
        .args(["schema", "lower", "--schema"])
        .arg(fixture("test/fixtures/ir-parity/small-schema.graphql"))
        .arg("--json")
        .output()
        .expect("wesley should run");

    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let json: serde_json::Value = serde_json::from_str(&stdout).expect("stdout should be json");

    assert_eq!(json["version"], "1.2.0");
    assert_eq!(json["types"][0]["name"], "User");
    assert_eq!(json["types"][0]["kind"], "OBJECT");
}

#[test]
fn schema_hash_matches_l1_hash_fixture() {
    let output = wesley()
        .args(["schema", "hash", "--schema"])
        .arg(fixture("test/fixtures/ir-parity/small-schema.graphql"))
        .output()
        .expect("wesley should run");

    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let expected = std::fs::read_to_string(fixture("test/fixtures/ir-parity/small-schema.l1.hash"))
        .expect("hash fixture should read");

    assert_eq!(stdout.trim(), expected.trim());
}

#[test]
fn schema_operations_emit_root_operation_catalog_as_json() {
    let output = wesley()
        .args(["schema", "operations", "--schema"])
        .arg(fixture("test/fixtures/consumer-models/collections.graphql"))
        .arg("--json")
        .output()
        .expect("wesley should run");

    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let operations: serde_json::Value =
        serde_json::from_str(&stdout).expect("stdout should be json");

    assert_eq!(
        operations
            .as_array()
            .expect("operations should be array")
            .len(),
        5
    );

    let create_collection = operations
        .as_array()
        .expect("operations should be array")
        .iter()
        .find(|operation| operation["fieldName"] == "createCollection")
        .expect("createCollection should be present");
    assert_eq!(create_collection["operationType"], "MUTATION");
    assert_eq!(create_collection["rootTypeName"], "Mutation");
    assert_eq!(
        create_collection["arguments"][0]["type"]["base"],
        "CreateCollectionInput"
    );
    assert_eq!(
        create_collection["resultType"]["base"],
        "CreateCollectionResult"
    );
    assert_eq!(
        create_collection["directives"]["wes_op"]["name"],
        "createCollection"
    );
    assert_eq!(
        create_collection["directives"]["wes_footprint"]["creates"][0],
        "Collection"
    );

    let item_page = operations
        .as_array()
        .expect("operations should be array")
        .iter()
        .find(|operation| operation["fieldName"] == "itemPage")
        .expect("itemPage should be present");
    assert_eq!(item_page["operationType"], "QUERY");
    assert_eq!(item_page["rootTypeName"], "Query");
    assert_eq!(item_page["arguments"][0]["type"]["base"], "ItemPageInput");
    assert_eq!(item_page["resultType"]["base"], "ItemPageResult");
}

#[test]
fn schema_diff_emits_l1_delta_as_json() {
    let old_schema = temp_file(
        "schema-diff-old.graphql",
        r#"
        type Query {
          viewer: Viewer
        }

        type Viewer {
          id: ID!
          name: String
        }
        "#,
    );
    let new_schema = temp_file(
        "schema-diff-new.graphql",
        r#"
        type Query {
          viewer: Viewer
        }

        type Viewer {
          id: ID!
          handle: String
        }

        type Team {
          id: ID!
        }
        "#,
    );

    let output = wesley()
        .args(["schema", "diff", "--old"])
        .arg(old_schema.as_os_str())
        .arg("--new")
        .arg(new_schema.as_os_str())
        .arg("--json")
        .output()
        .expect("wesley should run");

    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let json: serde_json::Value = serde_json::from_str(&stdout).expect("stdout should be json");

    assert_eq!(json["addedTypes"][0]["name"], "Team");
    assert_eq!(json["modifiedTypes"][0]["name"], "Viewer");
    assert_eq!(
        json["modifiedTypes"][0]["fieldChanges"][0]["name"],
        "handle"
    );
}

#[test]
fn schema_diff_exit_code_reports_breaking_changes() {
    let old_schema = temp_file(
        "schema-diff-breaking-old.graphql",
        r#"
        type Query {
          viewer: Viewer
        }

        type Viewer {
          id: ID!
          name: String
        }
        "#,
    );
    let new_schema = temp_file(
        "schema-diff-breaking-new.graphql",
        r#"
        type Query {
          viewer: Viewer
        }

        type Viewer {
          id: ID!
        }
        "#,
    );

    let output = wesley()
        .args([
            "schema",
            "diff",
            "--format",
            "summary",
            "--breaking-only",
            "--exit-code",
            "--old",
        ])
        .arg(old_schema.as_os_str())
        .arg("--new")
        .arg(new_schema.as_os_str())
        .output()
        .expect("wesley should run");

    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");
    assert_eq!(stdout.trim(), "1 breaking");
    assert!(stderr.is_empty());
}

#[test]
fn schema_diff_can_compare_worktree_schema_against_git_revision() {
    let repo = temp_dir("schema-diff-git-against");
    run_git(repo.path(), ["init"]);
    run_git(repo.path(), ["config", "user.email", "wesley@example.test"]);
    run_git(repo.path(), ["config", "user.name", "Wesley CLI Test"]);

    let schema = repo.path().join("schema.graphql");
    std::fs::write(
        &schema,
        r#"
        type Query {
          viewer: Viewer
        }

        type Viewer {
          id: ID!
          name: String
        }
        "#,
    )
    .expect("schema should write");
    run_git(repo.path(), ["add", "schema.graphql"]);
    run_git(repo.path(), ["commit", "-m", "initial schema"]);

    std::fs::write(
        &schema,
        r#"
        type Query {
          viewer: Viewer
        }

        type Viewer {
          id: ID!
          handle: String
        }
        "#,
    )
    .expect("schema should write");

    let output = wesley()
        .current_dir(&repo)
        .args([
            "schema",
            "diff",
            "--schema",
            "schema.graphql",
            "--against",
            "HEAD",
            "--format",
            "summary",
        ])
        .output()
        .expect("wesley should run");

    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    assert_eq!(stdout.trim(), "1 breaking, 1 safe");
}

#[test]
fn schema_diff_base_alias_accepts_absolute_schema_paths() {
    let repo = temp_dir("schema-diff-git-base");
    run_git(repo.path(), ["init"]);
    run_git(repo.path(), ["config", "user.email", "wesley@example.test"]);
    run_git(repo.path(), ["config", "user.name", "Wesley CLI Test"]);

    let schema = repo.path().join("schema.graphql");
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
    run_git(repo.path(), ["add", "schema.graphql"]);
    run_git(repo.path(), ["commit", "-m", "initial schema"]);

    std::fs::write(
        &schema,
        r#"
        type Query {
          viewer: Viewer
        }

        type Viewer {
          id: ID!
        }

        type Team {
          id: ID!
        }
        "#,
    )
    .expect("schema should write");

    let outside_repository = temp_dir("outside-repo");
    let output = wesley()
        .current_dir(outside_repository.path())
        .args(["schema", "diff", "--schema"])
        .arg(&schema)
        .args(["--base", "HEAD", "--json"])
        .output()
        .expect("wesley should run");

    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let json: serde_json::Value = serde_json::from_str(&stdout).expect("stdout should be json");
    assert_eq!(json["addedTypes"][0]["name"], "Team");
}

#[test]
fn repeated_schema_flag_is_a_usage_error() {
    let dir = temp_dir("repeated-schema-flag");
    let first = dir.path().join("first.graphql");
    let second = dir.path().join("second.graphql");
    std::fs::write(&first, "type OnlyInFirst { id: ID! }\n").expect("first schema should write");
    std::fs::write(&second, "type OnlyInSecond { id: ID! }\n").expect("second schema should write");

    for args in [
        [
            "schema",
            "lower",
            "--schema",
            first.to_str().expect("utf8 path"),
            "--schema",
            second.to_str().expect("utf8 path"),
            "--json",
        ],
        [
            "schema",
            "lower",
            "-s",
            first.to_str().expect("utf8 path"),
            "--schema",
            second.to_str().expect("utf8 path"),
            "--json",
        ],
    ] {
        let output = wesley().args(args).output().expect("wesley should run");

        assert_eq!(output.status.code(), Some(2), "{args:?}");
        let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
        let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");
        assert!(stdout.is_empty(), "{args:?}: {stdout}");
        assert!(
            stderr.contains("pass only one schema file with --schema"),
            "{args:?}: {stderr}"
        );
    }
}

fn run_schema_hash_json(sdl: &str, name: &str) -> serde_json::Value {
    let schema_path = temp_file(&format!("{name}.graphql"), sdl);
    let output = wesley()
        .args(["schema", "hash", "--schema"])
        .arg(&schema_path)
        .arg("--json")
        .output()
        .expect("wesley should run");

    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    serde_json::from_str(&stdout).expect("stdout should be json")
}

fn is_hex_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

#[test]
fn schema_hash_json_emits_per_type_hashes_alongside_schema_hash() {
    let sdl = r#"
        enum Status {
            OK
            ERROR
        }

        type Bootstrap {
            version: String!
            status: Status!
        }

        type End {
            code: Int!
        }
    "#;
    let json = run_schema_hash_json(sdl, "per-type-hashes-basic");

    let schema_hash = json["schemaHash"]
        .as_str()
        .expect("schemaHash should be a string");
    assert!(is_hex_sha256(schema_hash), "schemaHash: {schema_hash}");

    let type_hashes = json["typeHashes"]
        .as_object()
        .expect("typeHashes should be a JSON object");
    assert_eq!(
        type_hashes.len(),
        2,
        "expected 2 object types: {type_hashes:?}"
    );
    assert!(type_hashes.contains_key("Bootstrap"));
    assert!(type_hashes.contains_key("End"));
    assert!(!type_hashes.contains_key("Status"));

    let mut checked = 0usize;
    for (name, hash) in type_hashes {
        let hash_str = hash.as_str().expect("type hash should be a string");
        assert!(is_hex_sha256(hash_str), "{name}: {hash_str}");
        checked += 1;
    }
    assert_eq!(checked, 2);
}

#[test]
fn editing_one_type_changes_only_its_hash_and_types_that_reach_it() {
    let base_sdl = r#"
        enum Severity {
            WARN
            FATAL
        }

        type Detail {
            severity: Severity!
            message: String!
        }

        type ErrorEvent {
            detail: Detail!
        }

        type Heartbeat {
            seq: Int!
        }
    "#;
    let base = run_schema_hash_json(base_sdl, "reachability-base");

    // Edit `Severity`: Detail reaches Severity, ErrorEvent reaches Detail -> Severity,
    // while Heartbeat does not reach Severity.
    let edited_enum_sdl = r#"
        enum Severity {
            INFO
            WARN
            FATAL
        }

        type Detail {
            severity: Severity!
            message: String!
        }

        type ErrorEvent {
            detail: Detail!
        }

        type Heartbeat {
            seq: Int!
        }
    "#;
    let edited_enum = run_schema_hash_json(edited_enum_sdl, "reachability-enum");

    assert_ne!(base["schemaHash"], edited_enum["schemaHash"]);
    assert_ne!(
        base["typeHashes"]["Detail"],
        edited_enum["typeHashes"]["Detail"]
    );
    assert_ne!(
        base["typeHashes"]["ErrorEvent"],
        edited_enum["typeHashes"]["ErrorEvent"]
    );
    assert_eq!(
        base["typeHashes"]["Heartbeat"],
        edited_enum["typeHashes"]["Heartbeat"]
    );

    // Edit `Heartbeat` only: Detail and ErrorEvent stay unchanged.
    let edited_heartbeat_sdl = r#"
        enum Severity {
            WARN
            FATAL
        }

        type Detail {
            severity: Severity!
            message: String!
        }

        type ErrorEvent {
            detail: Detail!
        }

        type Heartbeat {
            seq: Int!
            ts: String!
        }
    "#;
    let edited_heartbeat = run_schema_hash_json(edited_heartbeat_sdl, "reachability-heartbeat");

    assert_ne!(base["schemaHash"], edited_heartbeat["schemaHash"]);
    assert_eq!(
        base["typeHashes"]["Detail"],
        edited_heartbeat["typeHashes"]["Detail"]
    );
    assert_eq!(
        base["typeHashes"]["ErrorEvent"],
        edited_heartbeat["typeHashes"]["ErrorEvent"]
    );
    assert_ne!(
        base["typeHashes"]["Heartbeat"],
        edited_heartbeat["typeHashes"]["Heartbeat"]
    );
}

#[test]
fn reordering_types_preserves_per_type_hashes() {
    let first_sdl = r#"
        type Alpha {
            beta: Beta!
        }

        type Beta {
            id: ID!
        }
    "#;
    let second_sdl = r#"
        type Beta {
            id: ID!
        }

        type Alpha {
            beta: Beta!
        }
    "#;
    let first = run_schema_hash_json(first_sdl, "reorder-first");
    let second = run_schema_hash_json(second_sdl, "reorder-second");

    let first_hashes = first["typeHashes"]
        .as_object()
        .expect("typeHashes should be an object");
    assert_eq!(first_hashes.len(), 2);
    assert_eq!(first["typeHashes"], second["typeHashes"]);
}

#[test]
fn cyclic_type_references_produce_deterministic_per_type_hashes() {
    let first_sdl = r#"
        type NodeA {
            b: NodeB
            selfRef: NodeA
        }

        type NodeB {
            a: NodeA
        }
    "#;
    let second_sdl = r#"
        type NodeB {
            a: NodeA
        }

        type NodeA {
            b: NodeB
            selfRef: NodeA
        }
    "#;
    let first = run_schema_hash_json(first_sdl, "cyclic-first");
    let second = run_schema_hash_json(second_sdl, "cyclic-second");

    let first_hashes = first["typeHashes"]
        .as_object()
        .expect("typeHashes should be an object");
    assert_eq!(first_hashes.len(), 2);
    assert_eq!(first["typeHashes"], second["typeHashes"]);
    assert_ne!(first["typeHashes"]["NodeA"], first["typeHashes"]["NodeB"]);
}

fn assert_normalized_sdl_fixture(name: &str) {
    let output = wesley()
        .args(["normalize-sdl", "--schema"])
        .arg(fixture(format!(
            "test/fixtures/normalized-sdl/{name}.graphql"
        )))
        .output()
        .expect("wesley should run");

    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");
    let expected = std::fs::read_to_string(fixture(format!(
        "test/fixtures/normalized-sdl/{name}.normalized.graphql"
    )))
    .expect("normalized SDL fixture should read");

    assert_eq!(stdout, expected);
    assert!(stderr.is_empty());
}

fn run_git<const N: usize>(repo: &std::path::Path, args: [&str; N]) {
    let mut command = Command::new("git");
    command.current_dir(repo).args(args);
    clear_git_repository_environment(&mut command);
    let output = command.output().expect("git should run");

    if !output.status.success() {
        panic!(
            "git command failed with {:?}\nstdout:\n{}\nstderr:\n{}",
            output.status.code(),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn schema_lower_accepts_stdin_via_dash() {
    let sdl = std::fs::read(fixture("test/fixtures/ir-parity/small-schema.graphql"))
        .expect("fixture should read");
    let expected = wesley()
        .args(["schema", "lower", "--schema"])
        .arg(fixture("test/fixtures/ir-parity/small-schema.graphql"))
        .arg("--json")
        .output()
        .expect("wesley file run should succeed");
    assert_success(&expected);

    let actual = run_with_stdin(&["schema", "lower", "--schema", "-", "--json"], &sdl);
    assert_success(&actual);
    assert_eq!(actual.stdout, expected.stdout);
    assert!(actual.stderr.is_empty());
}

#[test]
fn schema_hash_accepts_short_flag_stdin_via_dash() {
    let sdl = std::fs::read(fixture("test/fixtures/ir-parity/small-schema.graphql"))
        .expect("fixture should read");
    let expected = std::fs::read_to_string(fixture("test/fixtures/ir-parity/small-schema.l1.hash"))
        .expect("hash fixture should read");

    let actual = run_with_stdin(&["schema", "hash", "-s", "-"], &sdl);
    assert_success(&actual);
    let stdout = String::from_utf8(actual.stdout).expect("stdout should be utf8");
    assert_eq!(stdout.trim(), expected.trim());
    assert!(actual.stderr.is_empty());
}

#[test]
fn schema_operations_accepts_stdin_via_dash() {
    let sdl = std::fs::read(fixture("test/fixtures/consumer-models/collections.graphql"))
        .expect("fixture should read");
    let expected = wesley()
        .args(["schema", "operations", "--schema"])
        .arg(fixture("test/fixtures/consumer-models/collections.graphql"))
        .arg("--json")
        .output()
        .expect("wesley file run should succeed");
    assert_success(&expected);

    let actual = run_with_stdin(&["schema", "operations", "--schema", "-", "--json"], &sdl);
    assert_success(&actual);
    assert_eq!(actual.stdout, expected.stdout);
    assert!(actual.stderr.is_empty());
}

#[test]
fn normalize_sdl_accepts_stdin_via_dash() {
    let sdl = std::fs::read(fixture(
        "test/fixtures/normalized-sdl/directives-and-defaults.graphql",
    ))
    .expect("fixture should read");
    let expected = std::fs::read(fixture(
        "test/fixtures/normalized-sdl/directives-and-defaults.normalized.graphql",
    ))
    .expect("normalized fixture should read");

    let actual = run_with_stdin(&["normalize-sdl", "--schema", "-"], &sdl);
    assert_success(&actual);
    assert_eq!(actual.stdout, expected);
    assert!(actual.stderr.is_empty());
}

#[test]
fn schema_lower_rejects_empty_stdin_with_deterministic_error() {
    for empty_input in [b"".as_slice(), b"   \n\t\n".as_slice()] {
        let output = run_with_stdin(&["schema", "lower", "--schema", "-", "--json"], empty_input);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");
        assert!(
            stderr.contains("<stdin>") && stderr.contains("empty"),
            "unexpected stderr: {stderr}"
        );
    }
}

#[test]
fn schema_lower_reports_stdin_parse_error_location() {
    let invalid_sdl = b"type A {\n  a: String!\n}\n\ntype B {\n  b: String!\n  c String!\n}\n";
    let output = run_with_stdin(&["schema", "lower", "--schema", "-"], invalid_sdl);
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");
    assert!(
        stderr.contains("<stdin>:7:5: expected a type"),
        "unexpected stderr: {stderr}"
    );
}

#[test]
fn schema_diff_rejects_stdin_schema_path() {
    let output = run_with_stdin(
        &["schema", "diff", "--schema", "-", "--against", "HEAD"],
        b"type Query { ok: Boolean }\n",
    );
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");
    assert!(
        stderr.contains("requires a file path for --schema"),
        "unexpected stderr: {stderr}"
    );
}
