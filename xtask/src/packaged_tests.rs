//! Run a crate's tests from its packaged archive, outside the workspace.
//!
//! A test or documentation example that reads a file outside its crate
//! directory compiles in the workspace and fails from the `.crate` archive,
//! because the archive holds only the crate directory. Workspace tests cannot
//! see that, so this check packages the crate, unpacks the archive into a
//! scratch directory and runs `cargo test` there.

use crate::{EXIT_FAILURE, Error, command_label, run_command};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Crates whose packaged tests must build and pass.
const PACKAGED_TEST_CRATES: &[&str] = &["wesley-cli-canon"];

/// What `cargo metadata` says about the workspace this check runs in.
struct Workspace {
    root: PathBuf,
    target_directory: PathBuf,
    packages: Vec<serde_json::Value>,
}

/// Packages each listed crate and runs its tests from the unpacked archive.
pub(crate) fn run() -> Result<(), Error> {
    let workspace = read_workspace()?;
    for crate_name in PACKAGED_TEST_CRATES {
        run_packaged_tests(&workspace, crate_name)?;
    }
    Ok(())
}

fn run_packaged_tests(workspace: &Workspace, crate_name: &str) -> Result<(), Error> {
    let version = workspace.version_of(crate_name)?;
    let unpacked_name = format!("{crate_name}-{version}");
    run_command(
        "cargo",
        &[
            "package",
            "-p",
            crate_name,
            "--locked",
            "--offline",
            "--allow-dirty",
        ],
    )?;
    let archive = workspace
        .target_directory
        .join("package")
        .join(format!("{unpacked_name}.crate"));

    let scratch = tempfile::tempdir()
        .map_err(|source| Error::with_source("failed to create a scratch directory", source))?;
    let outcome = run_in_scratch(
        workspace,
        crate_name,
        &unpacked_name,
        &archive,
        scratch.path(),
    );
    close_scratch(scratch, outcome)
}

fn run_in_scratch(
    workspace: &Workspace,
    crate_name: &str,
    unpacked_name: &str,
    archive: &Path,
    scratch_root: &Path,
) -> Result<(), Error> {
    require_outside_workspace(&workspace.root, scratch_root)?;

    // The archive is unpacked as deep below an empty directory as the crate
    // lies below the workspace root. A path that climbs out of the crate and
    // stays in the workspace then ends in that empty directory, never in
    // whatever happens to surround the scratch directory.
    let unpack_into = scratch_root
        .join("workspace")
        .join(workspace.parent_of(crate_name)?);
    std::fs::create_dir_all(&unpack_into)
        .map_err(|source| Error::with_source("failed to create a scratch directory", source))?;
    let unpack = [
        "-xzf".as_ref(),
        archive.as_os_str(),
        "-C".as_ref(),
        unpack_into.as_os_str(),
    ];
    let label = format!("tar -xzf {unpacked_name}.crate -C <scratch directory>");
    println!("xtask: {label}");
    require_success(&label, &captured(Command::new("tar").args(unpack), &label)?)?;

    // The build is new on every run. Cargo gives every packaged file the same
    // modification time, so a reused build makes it treat changed sources as
    // unchanged and rerun the tests it built before. Both variables are set
    // because either a target or a build directory named in the environment
    // or in a Cargo configuration file would otherwise be shared between runs.
    let label = format!("cargo test --locked --offline (in the unpacked {unpacked_name})");
    println!("xtask: {label}");
    let build = scratch_root.join("target");
    let mut cargo_test = Command::new("cargo");
    cargo_test
        .args(["test", "--locked", "--offline"])
        .current_dir(unpack_into.join(unpacked_name))
        .env("CARGO_TARGET_DIR", &build)
        .env("CARGO_BUILD_BUILD_DIR", &build);
    let output = captured(&mut cargo_test, &label)?;
    require_success(&label, &output)?;

    let passed = require_tests_ran(crate_name, &String::from_utf8_lossy(&output.stdout))?;
    println!("xtask: packaged {unpacked_name}: {passed} tests passed from the unpacked archive");
    Ok(())
}

fn close_scratch(scratch: tempfile::TempDir, outcome: Result<(), Error>) -> Result<(), Error> {
    let path = scratch.path().to_path_buf();
    finish_with_cleanup(&path, outcome, || scratch.close(), &mut std::io::stderr())
}

/// Returns the number of tests that passed, refusing a run in which none did.
///
/// `cargo test` exits zero when a package has no tests, which would let this
/// check pass after proving nothing.
fn require_tests_ran(crate_name: &str, cargo_test_stdout: &str) -> Result<usize, Error> {
    match passed_test_count(cargo_test_stdout) {
        0 => Err(Error::CheckFailed {
            check: format!("packaged {crate_name} tests"),
            failures: vec!["cargo test passed without running a test".to_string()],
        }),
        passed => Ok(passed),
    }
}

impl Workspace {
    fn field_of(&self, crate_name: &str, field: &str) -> Result<&str, Error> {
        self.packages
            .iter()
            .find(|package| package.get("name").and_then(|name| name.as_str()) == Some(crate_name))
            .and_then(|package| package.get(field))
            .and_then(|value| value.as_str())
            .ok_or_else(|| Error::Usage(format!("`{crate_name}` is not a workspace package")))
    }

    fn version_of(&self, crate_name: &str) -> Result<&str, Error> {
        self.field_of(crate_name, "version")
    }

    /// The directory that holds the crate directory, relative to the workspace
    /// root. It is empty for a crate directly under the root.
    fn parent_of(&self, crate_name: &str) -> Result<&Path, Error> {
        Path::new(self.field_of(crate_name, "manifest_path")?)
            .parent()
            .and_then(Path::parent)
            .and_then(|parent| parent.strip_prefix(&self.root).ok())
            .ok_or_else(|| {
                Error::Usage(format!(
                    "`{crate_name}` is not in a directory below the workspace root"
                ))
            })
    }
}

fn read_workspace() -> Result<Workspace, Error> {
    let args = ["metadata", "--format-version", "1", "--no-deps", "--locked"];
    let label = command_label("cargo", &args);
    println!("xtask: {label}");
    let output = captured(Command::new("cargo").args(args), &label)?;
    if !output.status.success() {
        return Err(command_failed(label, &output));
    }
    let metadata = parse_workspace_metadata(&label, &output.stdout)?;
    let path = |key: &str| {
        metadata
            .get(key)
            .and_then(|value| value.as_str())
            .map(PathBuf::from)
            .ok_or_else(|| Error::Usage(format!("`{label}` printed no `{key}`")))
    };
    Ok(Workspace {
        root: path("workspace_root")?,
        target_directory: path("target_directory")?,
        packages: metadata
            .get("packages")
            .and_then(|packages| packages.as_array())
            .cloned()
            .unwrap_or_default(),
    })
}

fn parse_workspace_metadata(label: &str, stdout: &[u8]) -> Result<serde_json::Value, Error> {
    serde_json::from_slice(stdout)
        .map_err(|source| Error::with_source(format!("`{label}` did not print JSON"), source))
}

fn finish_with_cleanup(
    scratch_path: &Path,
    outcome: Result<(), Error>,
    close: impl FnOnce() -> std::io::Result<()>,
    stderr: &mut impl std::io::Write,
) -> Result<(), Error> {
    match (outcome, close()) {
        (Ok(()), Ok(())) => Ok(()),
        (Ok(()), Err(source)) => Err(Error::with_source(
            format!(
                "failed to remove scratch directory {}",
                scratch_path.display()
            ),
            source,
        )),
        (Err(run_error), Ok(())) => Err(run_error),
        (Err(run_error), Err(source)) => {
            let _ = writeln!(
                stderr,
                "xtask: failed to remove scratch directory {}: {source}",
                scratch_path.display()
            );
            Err(run_error)
        }
    }
}

/// Refuses a scratch directory inside the workspace, where Cargo would treat
/// the unpacked crate as a workspace member and the run would prove nothing
/// about the archive.
fn require_outside_workspace(workspace_root: &Path, scratch: &Path) -> Result<(), Error> {
    let resolve = |path: &Path| {
        path.canonicalize().map_err(|source| {
            Error::with_source(format!("failed to resolve {}", path.display()), source)
        })
    };
    if resolve(scratch)?.starts_with(resolve(workspace_root)?) {
        return Err(Error::Usage(format!(
            "the scratch directory {} is inside the workspace; set TMPDIR to a directory outside it",
            scratch.display()
        )));
    }
    Ok(())
}

fn captured(command: &mut Command, label: &str) -> Result<Output, Error> {
    command
        .output()
        .map_err(|source| Error::with_source(format!("failed to spawn `{label}`"), source))
}

/// Replays what the command printed, then fails if it did.
fn require_success(label: &str, output: &Output) -> Result<(), Error> {
    print!("{}", String::from_utf8_lossy(&output.stdout));
    eprint!("{}", String::from_utf8_lossy(&output.stderr));
    if output.status.success() {
        Ok(())
    } else {
        Err(command_failed(label.to_string(), output))
    }
}

fn command_failed(command: String, output: &Output) -> Error {
    Error::CommandFailed {
        command,
        code: output.status.code().unwrap_or(i32::from(EXIT_FAILURE)),
    }
}

/// Counts the tests that `cargo test` reported as passed.
///
/// Sums the `N passed` figure of every `test result: ok.` line, one line per
/// test target and one for the documentation examples. A target that failed
/// contributes nothing.
fn passed_test_count(cargo_test_stdout: &str) -> usize {
    cargo_test_stdout
        .lines()
        .filter_map(|line| line.strip_prefix("test result: ok. "))
        .filter_map(|counts| counts.split_whitespace().next())
        .filter_map(|passed| passed.parse::<usize>().ok())
        .sum()
}

#[cfg(test)]
mod tests {
    use super::{
        captured, finish_with_cleanup, parse_workspace_metadata, passed_test_count,
        require_outside_workspace, require_tests_ran,
    };
    use crate::Error;
    use std::error::Error as _;
    use std::path::Path;
    use std::process::Command;

    #[test]
    fn a_run_in_which_no_test_passed_is_refused_and_names_the_crate() {
        let stdout = "\
running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
";

        let refusal = require_tests_ran("wesley-cli-canon", stdout);

        assert!(
            matches!(
                &refusal,
                Err(Error::CheckFailed { check, failures })
                    if check == "packaged wesley-cli-canon tests"
                        && failures == &["cargo test passed without running a test".to_string()]
            ),
            "expected a refusal naming the crate, got {refusal:?}"
        );
    }

    #[test]
    fn a_run_with_passed_tests_reports_their_number() {
        let stdout = "\
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
";

        let passed = require_tests_ran("wesley-cli-canon", stdout);

        assert!(
            matches!(passed, Ok(17)),
            "expected 17 passed tests, got {passed:?}"
        );
    }

    #[test]
    fn passed_tests_are_summed_over_every_target_and_the_documentation_examples() {
        let stdout = "\
running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

running 12 tests
test duplicate_json_keys_are_rejected_before_map_conversion ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

running 4 tests

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

running 1 test
test src/lib.rs - (line 8) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.36s
";

        assert_eq!(passed_test_count(stdout), 17);
    }

    #[test]
    fn a_failed_target_contributes_no_passed_tests() {
        let stdout = "\
running 4 tests

test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
";

        assert_eq!(passed_test_count(stdout), 0);
    }

    #[test]
    fn output_without_a_result_line_counts_no_tests() {
        assert_eq!(passed_test_count("error: could not compile\n"), 0);
    }

    #[test]
    fn a_test_name_that_quotes_a_result_line_is_not_counted() {
        let stdout = "\
running 1 test
test prints test result: ok. 9 passed ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
";

        assert_eq!(passed_test_count(stdout), 1);
    }

    #[test]
    fn packaged_tests_errors_preserve_their_underlying_source() {
        let json_err = parse_workspace_metadata("cargo metadata", b"not json").unwrap_err();
        assert!(
            json_err
                .source()
                .and_then(|source| source.downcast_ref::<serde_json::Error>())
                .is_some(),
            "expected serde_json::Error source, got {json_err:?}"
        );

        let missing = Path::new("/nonexistent-wesley-packaged-tests-path-for-source-check");
        let resolve_err = require_outside_workspace(missing, missing).unwrap_err();
        assert!(
            resolve_err
                .source()
                .and_then(|source| source.downcast_ref::<std::io::Error>())
                .is_some(),
            "expected io::Error source from canonicalize, got {resolve_err:?}"
        );

        let mut missing_cmd = Command::new("/nonexistent-wesley-packaged-tests-bin");
        let spawn_err = captured(&mut missing_cmd, "missing-bin").unwrap_err();
        assert!(
            spawn_err
                .source()
                .and_then(|source| source.downcast_ref::<std::io::Error>())
                .is_some(),
            "expected io::Error source from spawn, got {spawn_err:?}"
        );
    }

    #[test]
    fn passing_run_reports_scratch_removal_failure_with_path_and_source() {
        let scratch = Path::new("/tmp/wesley-scratch-removal-test");
        let mut stderr = Vec::new();
        let result = finish_with_cleanup(
            scratch,
            Ok(()),
            || {
                Err(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    "busy",
                ))
            },
            &mut stderr,
        );

        let err = result.expect_err("expected removal failure to be returned");
        assert!(
            err.to_string().contains("/tmp/wesley-scratch-removal-test"),
            "expected error to name scratch path, got: {err}"
        );
        assert!(
            err.source()
                .and_then(|source| source.downcast_ref::<std::io::Error>())
                .is_some(),
            "expected io::Error source, got {err:?}"
        );
    }

    #[test]
    fn failing_run_keeps_its_own_error_and_prints_scratch_removal_error() {
        let scratch = Path::new("/tmp/wesley-scratch-removal-test");
        let mut stderr = Vec::new();
        let result = finish_with_cleanup(
            scratch,
            Err(Error::CommandFailed {
                command: "cargo test".to_string(),
                code: 101,
            }),
            || {
                Err(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    "busy",
                ))
            },
            &mut stderr,
        );

        assert!(
            matches!(
                result,
                Err(Error::CommandFailed { ref command, code: 101 }) if command == "cargo test"
            ),
            "expected original run error to be preserved, got {result:?}"
        );
        let printed = String::from_utf8(stderr).unwrap();
        assert!(
            printed.contains("/tmp/wesley-scratch-removal-test") && printed.contains("busy"),
            "expected removal error with path on stderr, got: {printed:?}"
        );
    }
}
