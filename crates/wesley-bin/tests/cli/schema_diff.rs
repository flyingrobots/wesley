use super::{assert_success, temp_file, wesley};

#[test]
fn schema_diff_text_groups_changes_per_root_type() {
    let old_schema = temp_file(
        "diff-group-old.graphql",
        r#"
        enum Role {
          ADMIN
          USER
        }

        type User {
          id: ID!
          role: Role!
        }

        type Ping {
          seq: Int!
        }
        "#,
    );
    let new_schema = temp_file(
        "diff-group-new.graphql",
        r#"
        enum Role {
          ADMIN
          USER
          GUEST
        }

        type User {
          id: ID!
          role: Role!
        }

        type Ping {
          seq: Int!
        }
        "#,
    );

    let output = wesley()
        .args(["schema", "diff", "--old"])
        .arg(old_schema.as_os_str())
        .arg("--new")
        .arg(new_schema.as_os_str())
        .output()
        .expect("wesley should run");

    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    assert!(
        stdout.contains("User:"),
        "expected User root type header in output:\n{stdout}"
    );
    assert!(
        !stdout.contains("Ping"),
        "unchanged Ping root type should not appear in output:\n{stdout}"
    );
    assert!(
        stdout.contains("Enum value \"GUEST\" added to Role"),
        "expected Role change under User:\n{stdout}"
    );
}

#[test]
fn schema_diff_description_only_change_reports_patch_in_json_wire_profile() {
    let old_schema = temp_file(
        "diff-desc-old.graphql",
        r#"
        "User record."
        type User {
          id: ID!
          name: String
        }
        "#,
    );
    let new_schema = temp_file(
        "diff-desc-new.graphql",
        r#"
        "Registered user record."
        type User {
          id: ID!
          "Display name."
          name: String
        }
        "#,
    );

    let output = wesley()
        .args(["schema", "diff", "--profile", "json-wire", "--old"])
        .arg(old_schema.as_os_str())
        .arg("--new")
        .arg(new_schema.as_os_str())
        .output()
        .expect("wesley should run");

    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    assert!(
        stdout.contains("User (patch):"),
        "expected User (patch) header:\n{stdout}"
    );
    assert!(
        stdout.contains("patch"),
        "expected patch tag in output:\n{stdout}"
    );
    assert!(
        stdout.contains("description changed"),
        "expected description change message:\n{stdout}"
    );
}

#[test]
fn schema_diff_json_wire_classifies_optional_and_required_fields_and_exit_code() {
    let old_schema = temp_file(
        "diff-wire-old.graphql",
        r#"
        type Message {
          id: ID!
          body: String
        }
        "#,
    );
    let minor_schema = temp_file(
        "diff-wire-minor.graphql",
        r#"
        type Message {
          id: ID!
          body: String
          note: String
        }
        "#,
    );
    let major_schema = temp_file(
        "diff-wire-major.graphql",
        r#"
        type Message {
          id: ID!
          body: String!
          requiredCode: Int!
        }
        "#,
    );

    let minor_output = wesley()
        .args([
            "schema",
            "diff",
            "--profile",
            "json-wire",
            "--exit-code",
            "--json",
            "--old",
        ])
        .arg(old_schema.as_os_str())
        .arg("--new")
        .arg(minor_schema.as_os_str())
        .output()
        .expect("wesley should run");

    assert_success(&minor_output);
    let minor_stdout = String::from_utf8(minor_output.stdout).expect("stdout should be utf8");
    let minor_json: serde_json::Value =
        serde_json::from_str(&minor_stdout).expect("stdout should be json");
    assert_eq!(minor_json["semverBump"], "minor");
    assert_eq!(minor_json["rootTypes"][0]["name"], "Message");
    assert_eq!(minor_json["rootTypes"][0]["semverBump"], "minor");

    let major_output = wesley()
        .args([
            "schema",
            "diff",
            "--profile",
            "json-wire",
            "--exit-code",
            "--json",
            "--old",
        ])
        .arg(old_schema.as_os_str())
        .arg("--new")
        .arg(major_schema.as_os_str())
        .output()
        .expect("wesley should run");

    assert_eq!(major_output.status.code(), Some(1));
    let major_stdout = String::from_utf8(major_output.stdout).expect("stdout should be utf8");
    let major_json: serde_json::Value =
        serde_json::from_str(&major_stdout).expect("stdout should be json");
    assert_eq!(major_json["semverBump"], "major");
    assert_eq!(major_json["rootTypes"][0]["semverBump"], "major");
}

#[test]
fn schema_diff_rejects_unknown_profile() {
    let old_schema = temp_file("diff-bad-prof-old.graphql", "type User { id: ID! }\n");
    let new_schema = temp_file("diff-bad-prof-new.graphql", "type User { id: ID! }\n");

    let output = wesley()
        .args(["schema", "diff", "--profile", "bogus", "--old"])
        .arg(old_schema.as_os_str())
        .arg("--new")
        .arg(new_schema.as_os_str())
        .output()
        .expect("wesley should run");

    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");
    assert!(
        stderr.contains("unknown diff profile 'bogus'"),
        "unexpected stderr: {stderr}"
    );
}

#[test]
fn schema_diff_summary_reports_semver_counts_in_json_wire_profile() {
    let old_schema = temp_file(
        "diff-wire-sum-old.graphql",
        r#"
        "Old doc"
        type Message {
          id: ID!
          body: String
        }
        "#,
    );
    let new_schema = temp_file(
        "diff-wire-sum-new.graphql",
        r#"
        "New doc"
        type Message {
          id: ID!
          body: String!
          note: String
        }
        "#,
    );

    let output = wesley()
        .args([
            "schema",
            "diff",
            "--profile",
            "json-wire",
            "--format",
            "summary",
            "--old",
        ])
        .arg(old_schema.as_os_str())
        .arg("--new")
        .arg(new_schema.as_os_str())
        .output()
        .expect("wesley should run");

    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    assert_eq!(stdout.trim(), "1 major, 1 minor, 1 patch");
}

#[test]
fn schema_diff_version_check_fails_when_shape_changes_without_required_bump() {
    let old_schema = temp_file(
        "diff-ver-fail-old.graphql",
        r#"
        directive @contract(version: String!) on OBJECT

        type User @contract(version: "1.0.0") {
          id: ID!
        }
        "#,
    );
    let unbumped_schema = temp_file(
        "diff-ver-fail-none.graphql",
        r#"
        directive @contract(version: String!) on OBJECT

        type User @contract(version: "1.0.0") {
          id: ID!
          email: String!
        }
        "#,
    );
    let underbumped_schema = temp_file(
        "diff-ver-fail-minor.graphql",
        r#"
        directive @contract(version: String!) on OBJECT

        type User @contract(version: "1.1.0") {
          id: ID!
          email: String!
        }
        "#,
    );

    for (new_schema, expected_declared) in
        [(&unbumped_schema, "none"), (&underbumped_schema, "minor")]
    {
        let output = wesley()
            .args([
                "schema",
                "diff",
                "--profile",
                "json-wire",
                "--check-version",
                "--version-directive",
                "contract",
                "--json",
                "--old",
            ])
            .arg(old_schema.as_os_str())
            .arg("--new")
            .arg(new_schema.as_os_str())
            .output()
            .expect("wesley should run");

        assert_eq!(
            output.status.code(),
            Some(1),
            "expected exit code 1, stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
        let json: serde_json::Value = serde_json::from_str(&stdout).expect("stdout should be json");
        assert_eq!(json["versionCheck"]["passed"], false);
        assert_eq!(json["versionCheck"]["directive"], "contract");
        assert_eq!(json["versionCheck"]["rootTypes"][0]["name"], "User");
        assert_eq!(
            json["versionCheck"]["rootTypes"][0]["requiredBump"],
            "major"
        );
        assert_eq!(
            json["versionCheck"]["rootTypes"][0]["declaredBump"],
            expected_declared
        );
        assert_eq!(json["versionCheck"]["rootTypes"][0]["passed"], false);
    }
}

#[test]
fn schema_diff_version_check_passes_when_declared_bump_satisfies_required_level() {
    let old_schema = temp_file(
        "diff-ver-pass-old.graphql",
        r#"
        directive @contract(version: String!) on OBJECT

        type User @contract(version: "1.0.0") {
          id: ID!
        }
        "#,
    );
    let minor_schema = temp_file(
        "diff-ver-pass-minor.graphql",
        r#"
        directive @contract(version: String!) on OBJECT

        type User @contract(version: "1.1.0") {
          id: ID!
          note: String
        }
        "#,
    );
    let major_schema = temp_file(
        "diff-ver-pass-major.graphql",
        r#"
        directive @contract(version: String!) on OBJECT

        type User @contract(version: "2.0.0") {
          id: ID!
          email: String!
        }
        "#,
    );

    for (new_schema, expected_required, expected_declared) in [
        (&minor_schema, "minor", "minor"),
        (&major_schema, "major", "major"),
    ] {
        let output = wesley()
            .args([
                "schema",
                "diff",
                "--profile",
                "json-wire",
                "--check-version",
                "--version-directive",
                "@contract",
                "--json",
                "--old",
            ])
            .arg(old_schema.as_os_str())
            .arg("--new")
            .arg(new_schema.as_os_str())
            .output()
            .expect("wesley should run");

        assert_success(&output);
        let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
        let json: serde_json::Value = serde_json::from_str(&stdout).expect("stdout should be json");
        assert_eq!(json["versionCheck"]["passed"], true);
        assert_eq!(
            json["versionCheck"]["rootTypes"][0]["requiredBump"],
            expected_required
        );
        assert_eq!(
            json["versionCheck"]["rootTypes"][0]["declaredBump"],
            expected_declared
        );
        assert_eq!(json["versionCheck"]["rootTypes"][0]["passed"], true);
    }
}

#[test]
fn schema_diff_version_check_detects_transitive_closure_change_on_unannotated_helper() {
    let old_schema = temp_file(
        "diff-ver-trans-old.graphql",
        r#"
        directive @contract(version: String!) on OBJECT

        type Address {
          street: String!
        }

        type User @contract(version: "1.0.0") {
          id: ID!
          address: Address!
        }
        "#,
    );
    let new_schema = temp_file(
        "diff-ver-trans-new.graphql",
        r#"
        directive @contract(version: String!) on OBJECT

        type Address {
          street: String!
          zip: String!
        }

        type User @contract(version: "1.0.0") {
          id: ID!
          address: Address!
        }
        "#,
    );

    let output = wesley()
        .args([
            "schema",
            "diff",
            "--profile",
            "json-wire",
            "--check-version",
            "--version-directive",
            "contract",
            "--old",
        ])
        .arg(old_schema.as_os_str())
        .arg("--new")
        .arg(new_schema.as_os_str())
        .output()
        .expect("wesley should run");

    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    assert!(
        stdout.contains("FAIL") && stdout.contains("User"),
        "expected User version-check failure in output:\n{stdout}"
    );
}

#[test]
fn schema_diff_version_check_requires_version_directive_flag() {
    let old_schema = temp_file("diff-ver-req-old.graphql", "type User { id: ID! }\n");
    let new_schema = temp_file("diff-ver-req-new.graphql", "type User { id: ID! }\n");

    let output = wesley()
        .args(["schema", "diff", "--check-version", "--old"])
        .arg(old_schema.as_os_str())
        .arg("--new")
        .arg(new_schema.as_os_str())
        .output()
        .expect("wesley should run");

    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");
    assert!(
        stderr.contains("--version-directive"),
        "expected missing --version-directive error in stderr:\n{stderr}"
    );
}

#[test]
fn schema_diff_profile_does_not_consume_the_next_flag() {
    let schema = temp_file("diff-profile-flag-same.graphql", "type User { id: ID! }\n");

    let output = wesley()
        .args([
            "schema",
            "diff",
            "--profile",
            "--human",
            "json-wire",
            "--old",
        ])
        .arg(schema.as_os_str())
        .arg("--new")
        .arg(schema.as_os_str())
        .output()
        .expect("wesley should run");

    assert_eq!(
        output.status.code(),
        Some(0),
        "--human after --profile must not be read as the profile value: stderr {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    assert!(
        stdout.contains("No changes detected"),
        "unexpected output:\n{stdout}"
    );
}

#[test]
fn schema_diff_version_check_passing_release_exits_zero_with_exit_code() {
    let old_schema = temp_file(
        "diff-ver-pass-old.graphql",
        "directive @contract(version: String!) on OBJECT\ntype User @contract(version: \"1.0.0\") { id: ID! }\n",
    );
    let new_schema = temp_file(
        "diff-ver-pass-new.graphql",
        "directive @contract(version: String!) on OBJECT\ntype User @contract(version: \"1.0.1\") { \"The identifier.\" id: ID! }\n",
    );

    let output = wesley()
        .args([
            "schema",
            "diff",
            "--profile",
            "graphql",
            "--check-version",
            "--version-directive",
            "contract",
            "--exit-code",
            "--old",
        ])
        .arg(old_schema.as_os_str())
        .arg("--new")
        .arg(new_schema.as_os_str())
        .output()
        .expect("wesley should run");

    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    assert_eq!(
        output.status.code(),
        Some(0),
        "a correctly versioned release must exit 0 when the version check passes:\n{stdout}"
    );
    assert!(
        stdout.contains("PASS"),
        "expected PASS in summary output:\n{stdout}"
    );
    assert!(
        !stdout.contains("BREAKING Directive"),
        "the version directive's own value change must not print as breaking:\n{stdout}"
    );
}

#[test]
fn schema_diff_directive_alias_runs_the_version_check() {
    let old_schema = temp_file(
        "diff-alias-old.graphql",
        "directive @contract(version: String!) on OBJECT\ntype User @contract(version: \"1.0.0\") { id: ID! }\n",
    );
    let new_schema = temp_file(
        "diff-alias-new.graphql",
        "directive @contract(version: String!) on OBJECT\ntype User @contract(version: \"1.0.0\") { id: ID!, email: String }\n",
    );

    let output = wesley()
        .args([
            "schema",
            "diff",
            "--profile",
            "json-wire",
            "--check-version",
            "--directive",
            "contract",
            "--old",
        ])
        .arg(old_schema.as_os_str())
        .arg("--new")
        .arg(new_schema.as_os_str())
        .output()
        .expect("wesley should run");

    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    assert_eq!(
        output.status.code(),
        Some(1),
        "unbumped change must fail:\n{stdout}"
    );
    assert!(
        stdout.contains("FAIL"),
        "expected FAIL from --directive:\n{stdout}"
    );
}

#[test]
fn schema_diff_breaking_only_json_reports_the_version_check_verdict() {
    let old_schema = temp_file(
        "diff-breaking-only-old.graphql",
        r#"
        directive @contract(version: String!) on OBJECT

        type User @contract(version: "1.0.0") {
          id: ID!
          email: String!
        }
        "#,
    );
    let correctly_bumped = temp_file(
        "diff-breaking-only-pass.graphql",
        r#"
        directive @contract(version: String!) on OBJECT

        type User @contract(version: "2.0.0") {
          id: ID!
        }
        "#,
    );
    let unbumped = temp_file(
        "diff-breaking-only-fail.graphql",
        r#"
        directive @contract(version: String!) on OBJECT

        type User @contract(version: "1.0.0") {
          id: ID!
        }
        "#,
    );

    for (new_schema, expect_passed) in [(&correctly_bumped, true), (&unbumped, false)] {
        let output = wesley()
            .args([
                "schema",
                "diff",
                "--profile",
                "json-wire",
                "--check-version",
                "--version-directive",
                "contract",
                "--breaking-only",
                "--format",
                "json",
                "--old",
            ])
            .arg(old_schema.as_os_str())
            .arg("--new")
            .arg(new_schema.as_os_str())
            .output()
            .expect("wesley should run");

        let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
        let json: serde_json::Value = serde_json::from_str(&stdout).expect("stdout should be json");
        let changes = json["changes"]
            .as_array()
            .expect("changes should be an array");
        assert!(!changes.is_empty(), "a removed field is breaking: {stdout}");
        assert!(
            changes.iter().all(|change| change["breaking"] == true),
            "--breaking-only must list only breaking changes: {stdout}"
        );
        assert_eq!(json["versionCheck"]["passed"], expect_passed, "{stdout}");
        assert_eq!(json["versionCheck"]["directive"], "contract");
    }
}

#[test]
fn schema_diff_version_directive_with_at_prefix_passes_a_bumped_release() {
    let old_schema = temp_file(
        "diff-at-prefix-old.graphql",
        "directive @contract(version: String!) on OBJECT\ntype User @contract(version: \"1.0.0\") { id: ID! }\n",
    );
    let new_schema = temp_file(
        "diff-at-prefix-new.graphql",
        "directive @contract(version: String!) on OBJECT\ntype User @contract(version: \"1.1.0\") { id: ID!, email: String }\n",
    );

    let output = wesley()
        .args([
            "schema",
            "diff",
            "--profile",
            "json-wire",
            "--check-version",
            "--version-directive",
            "@contract",
            "--exit-code",
            "--old",
        ])
        .arg(old_schema.as_os_str())
        .arg("--new")
        .arg(new_schema.as_os_str())
        .output()
        .expect("wesley should run");

    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    assert_eq!(
        output.status.code(),
        Some(0),
        "a minor bump for an added field must pass with --version-directive @contract:\n{stdout}"
    );
    assert!(stdout.contains("PASS"), "expected PASS:\n{stdout}");
}

#[test]
fn schema_diff_format_value_is_not_taken_from_a_flag() {
    let schema = temp_file("diff-format-flag.graphql", "type User { id: ID! }\n");

    let output = wesley()
        .args(["schema", "diff", "--format", "--human", "json", "--old"])
        .arg(schema.as_os_str())
        .arg("--new")
        .arg(schema.as_os_str())
        .output()
        .expect("wesley should run");

    assert_eq!(
        output.status.code(),
        Some(2),
        "--format must keep taking --human as its value, which is a usage error: stderr {}",
        String::from_utf8_lossy(&output.stderr)
    );
}
