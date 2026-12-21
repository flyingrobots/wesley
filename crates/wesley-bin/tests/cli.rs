//! CLI help, diagnostics, and command-family integration tests.

#[path = "cli/build.rs"]
mod build;
#[path = "cli/build_check.rs"]
mod build_check;
#[path = "cli/cli_canon.rs"]
mod cli_canon;
#[path = "support/cli_command.rs"]
mod cli_command;
#[path = "cli/config.rs"]
mod config;
#[path = "cli/config_bindings.rs"]
mod config_bindings;
#[path = "cli/emit.rs"]
mod emit;
#[path = "cli/operation.rs"]
mod operation;
#[path = "cli/schema.rs"]
mod schema;
#[path = "cli/schema_diff.rs"]
mod schema_diff;
#[path = "support/scratch.rs"]
mod scratch;
#[path = "cli/target.rs"]
mod target;
#[path = "cli/target_run.rs"]
mod target_run;

use cli_command::wesley;
use scratch::temp_dir;
use std::process::Command;

#[test]
fn help_exits_zero_without_footprint_command() {
    let output = wesley().arg("--help").output().expect("wesley should run");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    assert!(stdout.contains("Wesley native CLI"));
    assert!(stdout.contains("normalize-sdl"));
    assert!(stdout.contains("schema lower"));
    assert!(stdout.contains("schema operations"));
    assert!(stdout.contains("schema diff"));
    assert!(stdout.contains("config validate"));
    assert!(stdout.contains("config changed-schemas"));
    assert!(stdout.contains("target verify"));
    assert!(stdout.contains("doctor"));
    assert!(stdout.contains("emit rust"));
    assert!(stdout.contains("emit typescript"));
    assert!(stdout.contains("emit le-binary-typescript"));
    assert!(stdout.contains("operation selections"));
    assert!(!stdout.contains("check-footprint"));
}

#[test]
fn removed_footprint_checker_is_not_a_wesley_command() {
    let output = wesley()
        .arg("check-footprint")
        .output()
        .expect("wesley should run");

    assert_eq!(output.status.code(), Some(2));
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");
    assert!(stdout.is_empty());
    assert!(stderr.contains("unknown command 'check-footprint'"));
}

#[test]
fn removed_law_commands_and_options_are_usage_errors() {
    for (args, expected) in [
        (vec!["law", "lint"], "unknown command 'law'"),
        (vec!["init-law"], "unknown command 'init-law'"),
        (
            vec!["emit", "rust", "--law", "law.yaml"],
            "unknown option '--law' for `emit rust`",
        ),
    ] {
        let output = wesley().args(&args).output().expect("wesley should run");

        assert_eq!(output.status.code(), Some(2), "{args:?}");
        let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");
        assert!(stderr.contains(expected), "{args:?}: {stderr}");
    }
}

#[test]
fn nested_command_help_exits_zero() {
    let output = wesley()
        .args(["schema", "lower", "--help"])
        .output()
        .expect("wesley should run");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    assert!(stdout.contains("wesley schema lower --schema <path>"));
}

/// Runs `wesley <args>` and returns its stdout, or why it could not.
fn help_text(args: &[&str]) -> Result<String, String> {
    let output = wesley()
        .args(args)
        .output()
        .map_err(|source| format!("`wesley {}` did not run: {source}", args.join(" ")))?;
    if !output.status.success() {
        return Err(format!("`wesley {}` failed", args.join(" ")));
    }
    String::from_utf8(output.stdout).map_err(|source| source.to_string())
}

/// The lines of one section of a help page, from its heading to the next blank line.
fn help_section<'a>(help: &'a str, heading: &str) -> Vec<&'a str> {
    help.lines()
        .skip_while(|line| line.trim() != heading)
        .skip(1)
        .take_while(|line| !line.trim().is_empty())
        .collect()
}

// Oracle: the help page against itself. Whatever a usage line offers, the
// Options list on the same page must describe. Families are harvested from the
// root help, so a new one is covered without editing this test.

#[test]
fn every_option_a_usage_line_names_is_described_under_options() -> Result<(), String> {
    let root = help_text(&["--help"])?;
    let mut families: Vec<&str> = help_section(&root, "Commands:")
        .iter()
        .filter_map(|row| row.split_whitespace().next())
        .filter(|family| *family != "version")
        .collect();
    families.dedup();
    assert!(families.len() >= 5, "root help listed {families:?}");

    let mut checked = 0;
    let mut undescribed = Vec::new();
    for family in families {
        let help = help_text(&[family, "--help"])?;
        let described = help_section(&help, "Options:").join("\n");
        for option in help_section(&help, "Usage:")
            .iter()
            .flat_map(|line| line.split(|c: char| c.is_whitespace() || "[]|".contains(c)))
            .filter(|token| token.starts_with("--"))
        {
            checked += 1;
            if !described.contains(option) {
                undescribed.push(format!("{family}: {option}"));
            }
        }
    }
    undescribed.sort();
    undescribed.dedup();

    assert!(
        checked > 40,
        "only {checked} usage options were found to check"
    );
    assert_eq!(undescribed, Vec::<String>::new());
    Ok(())
}

// Required, not harvested: an option that no usage line mentions cannot be
// found by the test above, which is how `--config` went missing.

#[test]
fn schema_help_documents_the_manifest_option_the_schema_commands_accept() -> Result<(), String> {
    let dir = temp_dir("schema-help-config");
    let write = |name: &str, content: &str| {
        std::fs::write(dir.path().join(name), content).map_err(|source| source.to_string())
    };
    std::fs::create_dir_all(&dir).map_err(|source| source.to_string())?;
    write("schema.graphql", "type Query { health: Boolean }\n")?;
    write(
        "other.json",
        r#"{"apiVersion":"wesley.project-manifest/v1","schemaPaths":["schema.graphql"]}"#,
    )?;
    let accepted = wesley()
        .current_dir(&dir)
        .args(["schema", "hash", "--config", "other.json"])
        .output()
        .map_err(|source| source.to_string())?;
    assert!(
        accepted.status.success(),
        "`schema hash --config` is accepted"
    );

    let help = help_text(&["schema", "--help"])?;
    let described = help_section(&help, "Options:").join("\n");
    assert!(
        described.contains("--config <path>"),
        "schema help does not describe --config:\n{help}"
    );
    Ok(())
}

#[test]
fn doctor_help_exits_zero() {
    let output = wesley()
        .args(["doctor", "--help"])
        .output()
        .expect("wesley should run");

    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");

    assert!(stdout.contains("Wesley native doctor"));
    assert!(stdout.contains("wesley doctor [--json]"));
    assert!(stdout.contains("Rust-native health checks only"));
    assert!(stderr.is_empty());
}

#[test]
fn doctor_reports_rust_native_health_checks_as_text() {
    let output = wesley().arg("doctor").output().expect("wesley should run");

    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");

    assert!(stdout.contains("[pass] wesley-bin "));
    assert!(stdout.contains("[pass] wesley-core lowerer accepts minimal SDL"));
    assert!(stdout.contains("[pass] normalized SDL hash evidence is available"));
    assert!(stdout.contains("[pass] wesley-emit-rust "));
    assert!(stdout.contains("[pass] wesley-emit-typescript "));
    assert!(!stdout.contains("Node.js"));
    assert!(!stdout.contains("wesley.config.mjs"));
    assert!(!stdout.contains("Plugins"));
    assert!(stderr.is_empty());
}

#[test]
fn doctor_reports_rust_native_health_checks_as_json() {
    let output = wesley()
        .args(["doctor", "--json"])
        .output()
        .expect("wesley should run");

    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");
    let report: serde_json::Value = serde_json::from_str(&stdout).expect("stdout should be json");

    assert_eq!(report["ok"], true);
    assert_eq!(report["executionMode"], "rust-native");
    assert_eq!(
        report["checks"]
            .as_array()
            .expect("checks should be array")
            .len(),
        5
    );
    assert_eq!(report["checks"][0]["id"], "native-cli");
    assert_eq!(report["checks"][1]["id"], "rust-core-lowering");
    assert_eq!(report["checks"][2]["id"], "normalized-sdl-hash");
    assert_eq!(report["checks"][3]["id"], "rust-emitter");
    assert_eq!(report["checks"][4]["id"], "typescript-emitter");
    assert!(stderr.is_empty());
}

#[test]
fn doctor_json_flag_wins_over_text_format_regardless_of_order() {
    let json_first = wesley()
        .args(["doctor", "--json", "--format", "text"])
        .output()
        .expect("wesley should run");
    assert_success(&json_first);
    let json_first_stderr = String::from_utf8(json_first.stderr).expect("stderr should be utf8");
    assert!(json_first_stderr.is_empty());
    let json_first_stdout = String::from_utf8(json_first.stdout).expect("stdout should be utf8");
    let first_report: serde_json::Value =
        serde_json::from_str(&json_first_stdout).expect("json-first stdout should be json");

    let format_first = wesley()
        .args(["doctor", "--format", "text", "--json"])
        .output()
        .expect("wesley should run");
    assert_success(&format_first);
    let format_first_stderr =
        String::from_utf8(format_first.stderr).expect("stderr should be utf8");
    assert!(format_first_stderr.is_empty());
    let format_first_stdout =
        String::from_utf8(format_first.stdout).expect("stdout should be utf8");
    let second_report: serde_json::Value =
        serde_json::from_str(&format_first_stdout).expect("format-first stdout should be json");

    assert_eq!(first_report["ok"], true);
    assert_eq!(first_report["executionMode"], "rust-native");
    assert_eq!(
        first_report["checks"]
            .as_array()
            .expect("checks should be array")
            .len(),
        5
    );
    assert_eq!(first_report, second_report);
}

#[test]
fn doctor_rejects_unknown_format_even_when_json_is_set() {
    let output = wesley()
        .args(["doctor", "--json", "--format", "bogus"])
        .output()
        .expect("wesley should run");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr should be utf8");
    assert!(stderr.contains("unknown output format 'bogus'"));
}

fn assert_success(output: &std::process::Output) {
    if !output.status.success() {
        panic!(
            "expected success, got {:?}\nstdout:\n{}\nstderr:\n{}",
            output.status.code(),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

fn fixture(relative: impl AsRef<std::path::Path>) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(relative)
}

#[test]
fn scratch_directory_is_removed_when_its_owner_leaves_scope() {
    let path = {
        let directory = temp_dir("cleanup");
        let path = directory.path().to_owned();
        assert!(
            path.is_dir(),
            "scratch directory missing while owned: {path:?}"
        );
        path
    };
    assert!(
        !path.exists(),
        "scratch directory survived its owner: {path:?}"
    );
}

#[test]
fn scratch_file_is_removed_when_its_owner_leaves_scope() {
    let path = {
        let file = temp_file("cleanup.graphql", "type Query { ok: Boolean }");
        let path = file.to_path_buf();
        assert!(path.is_file(), "scratch file missing while owned: {path:?}");
        path
    };
    assert!(!path.exists(), "scratch file survived its owner: {path:?}");
}

fn temp_file(name: &str, content: &str) -> tempfile::TempPath {
    use std::io::Write;

    let mut file = tempfile::Builder::new()
        .suffix(name)
        .tempfile()
        .expect("create an owned test file");
    file.write_all(content.as_bytes())
        .expect("write test input");
    file.into_temp_path()
}

fn clear_git_repository_environment(command: &mut Command) {
    // Git hooks export their repository context; fixture repos must discover
    // identity and worktree state from their own current directory.
    for variable in [
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_COMMON_DIR",
        "GIT_DIR",
        "GIT_INDEX_FILE",
        "GIT_OBJECT_DIRECTORY",
        "GIT_PREFIX",
        "GIT_WORK_TREE",
    ] {
        command.env_remove(variable);
    }
}
