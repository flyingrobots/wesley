use super::cli_command::run_with_stdin;
use super::{assert_success, temp_file, wesley};

#[test]
fn operation_selections_emit_response_paths_as_json() {
    let operation = temp_file(
        "response-paths.graphql",
        r#"
        query Viewer {
          viewer {
            id
            profile {
              handle
            }
          }
        }
        "#,
    );

    let output = wesley()
        .args(["operation", "selections", "--operation"])
        .arg(operation.as_os_str())
        .arg("--json")
        .output()
        .expect("wesley should run");

    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let selections: Vec<String> = serde_json::from_str(&stdout).expect("stdout should be json");

    assert_eq!(
        selections,
        vec![
            "viewer".to_string(),
            "viewer.id".to_string(),
            "viewer.profile".to_string(),
            "viewer.profile.handle".to_string(),
        ]
    );
}

#[test]
fn operation_selections_can_use_schema_coordinates() {
    let schema = temp_file(
        "schema-coordinates-schema.graphql",
        r#"
        type Query {
          viewer: Viewer!
        }

        type Viewer {
          id: ID!
          profile: Profile!
        }

        type Profile {
          handle: String!
        }
        "#,
    );
    let operation = temp_file(
        "schema-coordinates-operation.graphql",
        r#"
        query Viewer {
          viewer {
            id
            profile {
              handle
            }
          }
        }
        "#,
    );

    let output = wesley()
        .args(["operation", "selections", "--schema"])
        .arg(schema.as_os_str())
        .arg("--operation")
        .arg(operation.as_os_str())
        .arg("--json")
        .output()
        .expect("wesley should run");

    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let selections: Vec<String> = serde_json::from_str(&stdout).expect("stdout should be json");

    assert_eq!(
        selections,
        vec![
            "Query.viewer".to_string(),
            "Viewer.id".to_string(),
            "Viewer.profile".to_string(),
            "Profile.handle".to_string(),
        ]
    );
}

#[test]
fn operation_directive_args_emit_generic_directive_data() {
    let operation = temp_file(
        "directive-args.graphql",
        r#"
        query Viewer @wes_footprint(reads: ["viewer", "viewer.id"], writes: []) {
          viewer {
            id
          }
        }
        "#,
    );

    let output = wesley()
        .args([
            "operation",
            "directive-args",
            "--operation",
            operation.to_str().expect("temp path should be utf8"),
            "--directive",
            "@wes_footprint",
            "--json",
        ])
        .output()
        .expect("wesley should run");

    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let directives: serde_json::Value =
        serde_json::from_str(&stdout).expect("stdout should be json");

    assert_eq!(directives[0]["directiveName"], "wes_footprint");
    assert_eq!(
        directives[0]["arguments"]["reads"],
        serde_json::json!(["viewer", "viewer.id"])
    );
    assert_eq!(directives[0]["arguments"]["writes"], serde_json::json!([]));
}

#[test]
fn operation_selections_accepts_schema_stdin_via_dash() {
    let schema = r#"
        type Query {
          viewer: Viewer
        }

        type Viewer {
          id: ID!
        }
    "#;
    let operation = temp_file(
        "stdin-schema-operation.graphql",
        r#"
        query Viewer {
          viewer {
            id
          }
        }
        "#,
    );

    let output = run_with_stdin(
        &[
            "operation",
            "selections",
            "--operation",
            operation.to_str().expect("temp path should be utf8"),
            "--schema",
            "-",
            "--json",
        ],
        schema.as_bytes(),
    );

    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let selections: Vec<String> = serde_json::from_str(&stdout).expect("stdout should be json");

    assert_eq!(
        selections,
        vec!["Query.viewer".to_string(), "Viewer.id".to_string()]
    );
}
