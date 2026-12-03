//! Schema and operation parse errors report path, line, and column on stderr.

#[path = "support/receipt_paths.rs"]
mod receipt_paths;

use std::process::Command;
use tempfile::TempDir;

fn assert_schema_location(args: &[&str]) {
    let dir = TempDir::new().expect("exclusive temporary directory");
    let cwd = dir.path();
    std::fs::write(
        cwd.join("probe.graphql"),
        "type A {\n  a: String!\n}\n\ntype B {\n  b: String!\n  c String!\n}\n",
    )
    .unwrap();
    std::fs::write(cwd.join("good.graphql"), "type Query { ok: String }").unwrap();
    std::fs::write(cwd.join("op.graphql"), "{ ok }").unwrap();
    let output = wesley(cwd).args(args).output().unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(2), "{stderr}");
    assert!(
        stderr.contains("probe.graphql:7:5: expected a type"),
        "{stderr}"
    );
}

#[test]
fn normalize_reports_schema_location() {
    assert_schema_location(&["normalize-sdl", "--schema", "probe.graphql"]);
}

#[test]
fn lower_reports_schema_location() {
    assert_schema_location(&["schema", "lower", "--schema", "probe.graphql"]);
}

#[test]
fn hash_reports_schema_location() {
    assert_schema_location(&["schema", "hash", "--schema", "probe.graphql"]);
}

#[test]
fn operations_reports_schema_location() {
    assert_schema_location(&["schema", "operations", "--schema", "probe.graphql"]);
}

#[test]
fn diff_reports_schema_location() {
    assert_schema_location(&[
        "schema",
        "diff",
        "--old",
        "probe.graphql",
        "--new",
        "good.graphql",
    ]);
}

#[test]
fn typescript_reports_schema_location() {
    assert_schema_location(&[
        "emit",
        "typescript",
        "--schema",
        "probe.graphql",
        "--out",
        "out",
    ]);
}

#[test]
fn rust_reports_schema_location() {
    assert_schema_location(&["emit", "rust", "--schema", "probe.graphql", "--out", "out"]);
}

#[test]
fn le_binary_typescript_reports_schema_location() {
    assert_schema_location(&[
        "emit",
        "le-binary-typescript",
        "--schema",
        "probe.graphql",
        "--out",
        "out",
    ]);
}

#[test]
fn le_binary_rust_reports_schema_location() {
    assert_schema_location(&[
        "emit",
        "le-binary-rust",
        "--schema",
        "probe.graphql",
        "--out",
        "out",
    ]);
}

#[test]
fn selections_reports_schema_location() {
    assert_schema_location(&[
        "operation",
        "selections",
        "--schema",
        "probe.graphql",
        "--operation",
        "op.graphql",
    ]);
}

#[test]
fn operation_selections_attribute_parse_error_to_operation_file() {
    let fixture = TempDir::new().expect("exclusive temporary directory");
    let dir = fixture.path();
    let schema = dir.join("schema.graphql");
    let operation = dir.join("op.graphql");

    std::fs::write(&schema, "type Query { ok: String }\n").expect("schema should write");
    std::fs::write(&operation, "query Q { ok @@@ }\n").expect("broken operation should write");

    let output = wesley(dir)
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
        Some(2),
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
}

#[test]
fn operation_selections_attribute_undefined_schema_root_to_schema_file() {
    assert_missing_schema_type(
        "schema { query: Missing } type Query { ok: String }",
        "{ ok }",
    );
}

#[test]
fn operation_selections_name_schema_for_undefined_field_return_type() {
    assert_missing_schema_type("type Query { viewer: Missing }", "{ viewer { id } }");
}

fn assert_missing_schema_type(schema_text: &str, query: &str) {
    let fixture = TempDir::new().expect("exclusive temporary directory");
    let dir = fixture.path();
    let schema = dir.join("schema.graphql");
    let operation = dir.join("good-operation.graphql");

    std::fs::write(&schema, schema_text).expect("schema should write");
    std::fs::write(&operation, query).expect("operation should write");

    let output = wesley(dir)
        .args(["operation", "selections", "--schema"])
        .arg(&schema)
        .arg("--operation")
        .arg(&operation)
        .output()
        .expect("wesley should run");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");

    assert_eq!(
        output.status.code(),
        Some(2),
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
}

#[test]
fn operation_selections_resolve_a_valid_schema_and_operation() {
    let fixture = TempDir::new().expect("exclusive temporary directory");
    let dir = fixture.path();
    let schema = dir.join("schema.graphql");
    let operation = dir.join("op.graphql");

    std::fs::write(
        &schema,
        "schema { query: Root }\n\ntype Root { ok: String }\n",
    )
    .expect("schema should write");
    std::fs::write(&operation, "query Q { ok }\n").expect("operation should write");

    let output = wesley(dir)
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
}

/// The label of a revision-side parse error is the Git object expression that was
/// read, so `git show <label>` finds the file from the repository root, from a
/// nested directory and for an absolute argument.
#[test]
fn revision_diff_labels_parse_errors_with_the_git_object_expression() {
    let fixture = TempDir::new().expect("exclusive temporary directory");
    let repo = fixture.path();
    let nested = repo.join("schemas").join("nested");
    std::fs::create_dir_all(&nested).expect("nested directory should create");
    let schema = nested.join("probe.graphql");

    git(repo, &["init", "-q"]);
    std::fs::write(&schema, "type Query {\n  ok String\n}\n").expect("broken schema should write");
    git(repo, &["add", "."]);
    git(repo, &["commit", "-q", "-m", "broken schema"]);
    std::fs::write(&schema, "type Query { ok: String }\n").expect("fixed schema should write");

    let expected = "HEAD:schemas/nested/probe.graphql:2:6:";
    let absolute = std::fs::canonicalize(&schema).expect("schema should canonicalize");
    check_locator(
        repo,
        std::path::Path::new("schemas/nested/probe.graphql"),
        expected,
    );
    check_locator(&nested, std::path::Path::new("probe.graphql"), expected);
    check_locator(&nested, &absolute, expected);
}

fn check_locator(cwd: &std::path::Path, schema_arg: &std::path::Path, expected: &str) {
    let output = wesley(cwd)
        .args(["schema", "diff", "--schema"])
        .arg(schema_arg)
        .args(["--against", "HEAD"])
        .output()
        .expect("wesley should run");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");

    assert_eq!(
        output.status.code(),
        Some(2),
        "{schema_arg:?} from {cwd:?} should fail\nstderr:\n{stderr}"
    );
    assert!(
        stderr.starts_with(expected),
        "{schema_arg:?} from {cwd:?}: stderr should start with {expected}\nstderr:\n{stderr}"
    );

    let (object, _) = stderr.split_once(":2:6:").expect("diagnostic locator");
    let show = isolated_command("git")
        .current_dir(cwd)
        .args(["show", object])
        .output()
        .expect("git should run");
    assert!(
        show.status.success(),
        "`git show {object}` from {cwd:?} should find the file: {}",
        String::from_utf8_lossy(&show.stderr)
    );
    assert_eq!(show.stdout, b"type Query {\n  ok String\n}\n");
}

fn git(dir: &std::path::Path, args: &[&str]) {
    let output = isolated_command("git")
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

fn wesley(directory: &std::path::Path) -> Command {
    let mut command = isolated_command(env!("CARGO_BIN_EXE_wesley"));
    receipt_paths::use_fixture(&mut command, directory);
    command.arg("--human");
    command
}

fn isolated_command(program: &str) -> Command {
    let mut command = Command::new(program);
    command.env_clear();
    for key in ["PATH", "SystemRoot", "WINDIR", "TMP", "TEMP", "TMPDIR"] {
        if let Some(value) = std::env::var_os(key) {
            command.env(key, value);
        }
    }
    // Both the fixture Git and the CLI's Git subprocess ignore host configuration.
    command
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            if cfg!(windows) { "NUL" } else { "/dev/null" },
        )
        .env("GIT_TEMPLATE_DIR", "");
    command
}
