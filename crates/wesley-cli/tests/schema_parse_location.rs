//! Schema and operation parse errors report path, line, and column on stderr.

use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn schema_commands_report_parse_error_file_line_and_column() {
    let dir = temp_dir("schema-parse-location");
    let schema = dir.join("probe.graphql");
    let out = dir.join("out");
    let good_schema = dir.join("good.graphql");
    let operation = dir.join("op.graphql");

    std::fs::write(
        &schema,
        "\
type A {
  a: String!
}

type B {
  b: String!
  c String!
}
",
    )
    .expect("broken schema should write");
    std::fs::write(&good_schema, "type Query { ok: String }\n").expect("good schema should write");
    std::fs::write(&operation, "query Q { ok }\n").expect("operation should write");

    let location = format!("{}:7:5:", schema.display());
    let cases: Vec<Vec<&str>> = vec![
        vec!["normalize-sdl", "--schema"],
        vec!["schema", "lower", "--schema"],
        vec!["schema", "hash", "--schema"],
        vec!["schema", "operations", "--schema"],
        vec!["schema", "diff", "--old"],
        vec!["emit", "typescript", "--schema"],
        vec!["emit", "rust", "--schema"],
        vec!["emit", "le-binary-typescript", "--schema"],
        vec!["emit", "le-binary-rust", "--schema"],
        vec!["operation", "selections", "--schema"],
    ];

    for args_prefix in cases {
        let mut command = wesley();
        command.args(&args_prefix);
        if args_prefix == ["schema", "diff", "--old"] {
            command.arg(&schema).arg("--new").arg(&good_schema);
        } else if args_prefix[0] == "emit" {
            command
                .arg(&schema)
                .arg("--out")
                .arg(out.with_extension(args_prefix[1]));
        } else if args_prefix[0] == "operation" {
            command.arg(&schema).arg("--operation").arg(&operation);
        } else {
            command.arg(&schema);
        }

        let output = command.output().expect("wesley should run");
        let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");
        assert_eq!(
            output.status.code(),
            Some(1),
            "{args_prefix:?} should fail\nstderr:\n{stderr}"
        );
        assert!(
            stderr.contains(&location),
            "{args_prefix:?} stderr should contain {location}\nstderr:\n{stderr}"
        );
        assert!(
            stderr.to_ascii_lowercase().contains("type")
                || stderr.to_ascii_lowercase().contains("expected"),
            "{args_prefix:?} stderr should name the parse problem\nstderr:\n{stderr}"
        );
    }

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn operation_selections_attribute_parse_error_to_operation_file() {
    let dir = temp_dir("operation-parse-location");
    let schema = dir.join("schema.graphql");
    let operation = dir.join("op.graphql");

    std::fs::write(&schema, "type Query { ok: String }\n").expect("schema should write");
    std::fs::write(&operation, "query Q { ok @@@ }\n").expect("broken operation should write");

    let output = wesley()
        .args(["operation", "selections", "--schema"])
        .arg(&schema)
        .arg("--operation")
        .arg(&operation)
        .output()
        .expect("wesley should run");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");
    let location = format!("{}:1:15:", operation.display());

    assert_eq!(
        output.status.code(),
        Some(1),
        "operation selections should fail\nstderr:\n{stderr}"
    );
    assert!(
        stderr.contains(&location),
        "stderr should contain {location}\nstderr:\n{stderr}"
    );
    assert!(
        !stderr.contains(&format!("{}:", schema.display())),
        "stderr must not blame the valid schema\nstderr:\n{stderr}"
    );

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn operation_selections_attribute_undefined_schema_root_to_schema_file() {
    let dir = temp_dir("undefined-query-root");
    let schema = dir.join("schema.graphql");
    let operation = dir.join("good-operation.graphql");

    std::fs::write(
        &schema,
        "schema { query: Missing }\n\ntype Query { ok: String }\n",
    )
    .expect("schema should write");
    std::fs::write(&operation, "query Q { ok }\n").expect("operation should write");

    let output = wesley()
        .args(["operation", "selections", "--schema"])
        .arg(&schema)
        .arg("--operation")
        .arg(&operation)
        .output()
        .expect("wesley should run");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");

    assert_eq!(
        output.status.code(),
        Some(1),
        "operation selections should fail\nstderr:\n{stderr}"
    );
    assert!(
        stderr.starts_with(&format!("{}:", schema.display())),
        "stderr should blame the schema file first\nstderr:\n{stderr}"
    );
    assert!(
        stderr.contains("Missing"),
        "stderr should name the undefined root type\nstderr:\n{stderr}"
    );
    assert!(
        !stderr.contains(&format!("{}:", operation.display())),
        "stderr must not blame the valid operation\nstderr:\n{stderr}"
    );

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn operation_selections_resolve_a_valid_schema_and_operation() {
    let dir = temp_dir("valid-pair");
    let schema = dir.join("schema.graphql");
    let operation = dir.join("op.graphql");

    std::fs::write(
        &schema,
        "schema { query: Root }\n\ntype Root { ok: String }\n",
    )
    .expect("schema should write");
    std::fs::write(&operation, "query Q { ok }\n").expect("operation should write");

    let output = wesley()
        .args(["operation", "selections", "--schema"])
        .arg(&schema)
        .arg("--operation")
        .arg(&operation)
        .output()
        .expect("wesley should run");
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");

    assert_eq!(
        output.status.code(),
        Some(0),
        "a valid pair should resolve\nstderr:\n{stderr}"
    );
    assert!(
        stdout.contains("Root.ok"),
        "stdout should list the selection\nstdout:\n{stdout}"
    );

    let _ = std::fs::remove_dir_all(dir);
}

/// The label of a revision-side parse error is the Git object expression that was
/// read, so `git show <label>` finds the file from the repository root, from a
/// nested directory and for an absolute argument.
#[test]
fn revision_diff_labels_parse_errors_with_the_git_object_expression() {
    let repo = temp_dir("revision-diff-label");
    let nested = repo.join("schemas").join("nested");
    std::fs::create_dir_all(&nested).expect("nested directory should create");
    let schema = nested.join("probe.graphql");

    git(&repo, &["init", "-q"]);
    std::fs::write(&schema, "type Query {\n  ok String\n}\n").expect("broken schema should write");
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-q", "-m", "broken schema"]);
    std::fs::write(&schema, "type Query { ok: String }\n").expect("fixed schema should write");

    let expected = "HEAD:schemas/nested/probe.graphql:2:6:";
    let absolute = std::fs::canonicalize(&schema).expect("schema should canonicalize");
    let cases: Vec<(&std::path::Path, std::path::PathBuf)> = vec![
        (
            repo.as_path(),
            std::path::PathBuf::from("schemas/nested/probe.graphql"),
        ),
        (nested.as_path(), std::path::PathBuf::from("probe.graphql")),
        (nested.as_path(), absolute),
    ];

    for (cwd, schema_arg) in cases {
        let output = wesley()
            .current_dir(cwd)
            .args(["schema", "diff", "--schema"])
            .arg(&schema_arg)
            .args(["--against", "HEAD"])
            .output()
            .expect("wesley should run");
        let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");

        assert_eq!(
            output.status.code(),
            Some(1),
            "{schema_arg:?} from {cwd:?} should fail\nstderr:\n{stderr}"
        );
        assert!(
            stderr.starts_with(expected),
            "{schema_arg:?} from {cwd:?}: stderr should start with {expected}\nstderr:\n{stderr}"
        );

        let object = expected.trim_end_matches(":2:6:");
        let show = Command::new("git")
            .current_dir(cwd)
            .args(["show", object])
            .output()
            .expect("git should run");
        assert!(
            show.status.success(),
            "`git show {object}` from {cwd:?} should find the file: {}",
            String::from_utf8_lossy(&show.stderr)
        );
    }

    let _ = std::fs::remove_dir_all(repo);
}

fn git(dir: &std::path::Path, args: &[&str]) {
    let output = Command::new("git")
        .current_dir(dir)
        .args(args)
        .env("GIT_AUTHOR_NAME", "test")
        .env("GIT_AUTHOR_EMAIL", "test@example.com")
        .env("GIT_COMMITTER_NAME", "test")
        .env("GIT_COMMITTER_EMAIL", "test@example.com")
        .output()
        .expect("git should run");
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn wesley() -> Command {
    Command::new(env!("CARGO_BIN_EXE_wesley"))
}

fn temp_dir(name: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time should be after unix epoch")
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "wesley-cli-parse-location-{}-{nanos}-{name}",
        std::process::id()
    ));
    std::fs::create_dir_all(&path).expect("temp directory should create");
    path
}
