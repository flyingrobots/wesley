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
