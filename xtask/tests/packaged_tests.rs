//! Run `cargo xtask packaged-tests` on a stand-in workspace whose packaged
//! targets read a file that is not in the archive, including under ambient
//! settings that could let it reuse an earlier build or find such a file.
//!
//! Size class: large. Each run of the command packages, unpacks and tests a
//! crate with no dependencies, after verifying with `--version` that `cargo`
//! and `tar` are present on `PATH`. One test checks missing-tool reporting,
//! one runs the command twice and two run it once. Budget: 60 seconds per test.
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};
use tempfile::TempDir;

const CRATE_DIRECTORY: &str = "crates/wesley-cli-canon";
const PASSING_TEST: &str = "#[test]\nfn passes() {}\n";
const TEST_THAT_READS_OUTSIDE_THE_CRATE: &str = "\
const _OUTSIDE: &str = include_str!(\"../../../outside.txt\");

#[test]
fn passes() {}
";

fn put(root: &Path, path: &str, body: &str) {
    let file = root.join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, body).unwrap();
}

/// A workspace whose one member has the name the command packages, one
/// passing test and no dependencies. `outside.txt` is in the workspace and
/// outside the crate, so it is not in the archive.
fn workspace() -> TempDir {
    let root = tempfile::tempdir().unwrap();
    let p = root.path();
    put(
        p,
        "Cargo.toml",
        "[workspace]\nresolver = \"3\"\nmembers = [\"crates/wesley-cli-canon\"]\n",
    );
    put(
        p,
        "Cargo.lock",
        "version = 4\n\n[[package]]\nname = \"wesley-cli-canon\"\nversion = \"0.0.0\"\n",
    );
    put(
        p,
        &format!("{CRATE_DIRECTORY}/Cargo.toml"),
        "[package]\nname = \"wesley-cli-canon\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\
         description = \"Stand-in\"\nlicense = \"Apache-2.0\"\n",
    );
    put(
        p,
        &format!("{CRATE_DIRECTORY}/src/lib.rs"),
        "//! Stand-in.\n",
    );
    put(
        p,
        &format!("{CRATE_DIRECTORY}/tests/reads.rs"),
        PASSING_TEST,
    );
    put(p, "outside.txt", "in the workspace, not in the crate\n");
    root
}

/// A documentation example whose `include_str!` path is relative to
/// `src/lib.rs` and ends at the workspace's `outside.txt`.
const DOCUMENTATION_EXAMPLE_THAT_READS_OUTSIDE_THE_CRATE: &str = "\
//! Stand-in.
//!
//! ```
//! const _OUTSIDE: &str = include_str!(\"../../../outside.txt\");
//! ```
";

fn read_outside_the_crate(workspace: &Path) {
    put(
        workspace,
        &format!("{CRATE_DIRECTORY}/tests/reads.rs"),
        TEST_THAT_READS_OUTSIDE_THE_CRATE,
    );
}

/// Runs the command in `workspace` with only the given Cargo build settings
/// and temporary directory in its environment.
fn packaged_tests(workspace: &Path, ambient: &[(&str, &Path)]) -> Output {
    require_tools();
    let mut command = Command::new(env!("CARGO_BIN_EXE_xtask"));
    for name in [
        "CARGO_TARGET_DIR",
        "CARGO_BUILD_TARGET_DIR",
        "CARGO_BUILD_BUILD_DIR",
    ] {
        command.env_remove(name);
    }
    command
        .arg("packaged-tests")
        .current_dir(workspace)
        .envs(ambient.iter().copied())
        .output()
        .unwrap()
}

fn transcript(output: &Output) -> String {
    format!(
        "exit status: {:?}\nstdout:\n{}\nstderr:\n{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn assert_one_packaged_test_passed(output: &Output) {
    assert!(
        output.status.success()
            && String::from_utf8_lossy(&output.stdout).contains(": 1 tests passed"),
        "expected the unchanged crate to pass with one test\n{}",
        transcript(output)
    );
}

fn assert_refused_for_the_file_outside_the_crate(output: &Output) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success()
            && stderr.contains("couldn't read")
            && stderr.contains("outside.txt"),
        "expected a failure to read outside.txt from the unpacked archive\n{}",
        transcript(output)
    );
}

// The configuration file reaches only the run in the unpacked archive. The
// same settings given as environment variables also reach `cargo package`,
// whose verification build rewrites this stand-in's library and so hides a
// reused build; with them this test cannot fail.
fn require_tool_in_path(tool: &str, path_env: Option<&std::ffi::OsStr>) -> Result<(), String> {
    let mut command = Command::new(tool);
    command.arg("--version");
    if let Some(path) = path_env {
        command.env("PATH", path);
    }
    match command.output() {
        Ok(output) if output.status.success() => Ok(()),
        Ok(output) => Err(format!(
            "required tool `{tool}` failed `{tool} --version` (exit {:?})",
            output.status.code()
        )),
        Err(source) => Err(format!(
            "required tool `{tool}` is not available on PATH: {source}"
        )),
    }
}

fn require_tools() {
    for tool in ["cargo", "tar"] {
        if let Err(message) = require_tool_in_path(tool, None) {
            panic!("{message}");
        }
    }
}

#[test]
fn missing_required_tool_on_path_is_reported_by_name() {
    let empty = tempfile::tempdir().unwrap();
    for tool in ["cargo", "tar"] {
        let refusal = require_tool_in_path(tool, Some(empty.path().as_os_str()));
        assert!(
            matches!(&refusal, Err(message) if message.contains(tool)),
            "expected an error naming `{tool}` when absent from PATH, got {refusal:?}"
        );
    }
}

#[test]
fn a_cargo_configuration_above_the_scratch_directory_does_not_carry_a_build_into_the_next_run() {
    let workspace = workspace();
    let shared = tempfile::tempdir().unwrap();
    let temporary = tempfile::tempdir().unwrap();
    put(
        temporary.path(),
        ".cargo/config.toml",
        &format!(
            "[build]\nbuild-dir = '{0}'\ntarget-dir = '{0}'\n",
            shared.path().display()
        ),
    );
    let ambient = [
        ("TMPDIR", temporary.path()),
        ("TMP", temporary.path()),
        ("TEMP", temporary.path()),
    ];

    assert_one_packaged_test_passed(&packaged_tests(workspace.path(), &ambient));
    read_outside_the_crate(workspace.path());

    assert_refused_for_the_file_outside_the_crate(&packaged_tests(workspace.path(), &ambient));
}

#[test]
fn a_file_beside_the_scratch_directory_does_not_stand_in_for_a_workspace_file() {
    let workspace = workspace();
    let temporary = tempfile::tempdir().unwrap();
    put(temporary.path(), "outside.txt", "planted\n");
    let ambient = [
        ("TMPDIR", temporary.path()),
        ("TMP", temporary.path()),
        ("TEMP", temporary.path()),
    ];
    read_outside_the_crate(workspace.path());

    assert_refused_for_the_file_outside_the_crate(&packaged_tests(workspace.path(), &ambient));
}

// The integration test passes before the documentation example is compiled,
// so the count of passed tests is not zero and only the exit status of
// `cargo test` can refuse this run. Rustdoc reports the compile error on
// stdout.
#[test]
fn a_documentation_example_that_reads_outside_the_crate_fails_the_run_after_other_tests_passed() {
    let workspace = workspace();
    put(
        workspace.path(),
        &format!("{CRATE_DIRECTORY}/src/lib.rs"),
        DOCUMENTATION_EXAMPLE_THAT_READS_OUTSIDE_THE_CRATE,
    );

    let output = packaged_tests(workspace.path(), &[]);

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        !output.status.success()
            && stdout.contains("couldn't read")
            && stdout.contains("outside.txt")
            && !stdout.contains("tests passed from the unpacked archive"),
        "expected the documentation example's failure to read outside.txt to fail the run\n{}",
        transcript(&output)
    );
}
