//! Repository automation for Wesley.

mod autotag;
mod bench_ir;
mod built_cli;
mod cli_result;
mod cli_result_schemas;
mod crates_io_verify;
mod dev_history;
mod docs_check;
mod docs_replay;
mod generation_inputs;
mod git_checks;
mod lean_core;
mod node_retirement;
mod package_archives;
mod package_readme;
mod packaged_tests;
mod preflight;
mod publish;
mod release_ci;
mod release_crates;
mod release_files;
mod release_guard;
mod release_history;
mod release_issues;
mod release_manifests;
mod release_version;
mod rust_file_limits;
mod toml_check;
mod toml_decode;

use crate::docs_check::run_docs_check;
use crate::package_archives::run_release_artifact_check;
use crate::publish::{run_package_crates, run_publish_crates, run_verify_published_crates};
use std::env;
use std::ffi::OsString;
use std::path::Path;
use std::process::{Command, ExitCode};

const EXIT_OK: u8 = 0;
const EXIT_FAILURE: u8 = 1;
const EXIT_USAGE: u8 = 2;
const ALPHA_VERSION: &str = "0.0.1";

fn main() -> ExitCode {
    match run(env::args_os().skip(1).collect()) {
        Ok(()) => ExitCode::from(EXIT_OK),
        Err(Error::Usage(message)) => {
            eprintln!("{message}");
            eprintln!("Run `cargo xtask --help` for usage.");
            ExitCode::from(EXIT_USAGE)
        }
        Err(Error::DecodeRefusal) => ExitCode::from(EXIT_FAILURE),
        Err(Error::TomlInput(error)) => {
            eprintln!("xtask: {error}");
            ExitCode::from(EXIT_USAGE)
        }
        Err(Error::WithSource { message, source }) => {
            eprintln!("xtask: {message}: {source}");
            ExitCode::from(EXIT_FAILURE)
        }
        Err(Error::CommandFailed { command, code }) => {
            eprintln!("xtask: `{command}` failed with exit code {code}");
            ExitCode::from(exit_code_from_i32(code))
        }
        Err(Error::CheckFailed { check, failures }) => {
            eprintln!("xtask: {check} failed");
            for failure in failures {
                eprintln!(" - {failure}");
            }
            ExitCode::from(EXIT_FAILURE)
        }
    }
}

fn exit_code_from_i32(code: i32) -> u8 {
    u8::try_from(code)
        .ok()
        .filter(|&value| value != EXIT_OK)
        .unwrap_or(EXIT_FAILURE)
}

fn run(args: Vec<OsString>) -> Result<(), Error> {
    let mut words = args.iter();
    let Some(command) = words.next().and_then(|word| word.to_str()) else {
        print_help();
        return Ok(());
    };

    let rest = words.as_slice();
    match command {
        "--help" | "-h" | "help" => {
            print_help();
            Ok(())
        }
        "test" => dev_history::run_single_command(
            "test",
            "cargo-test-workspace",
            "cargo",
            &["test", "--workspace"],
        ),
        "bench-ir" => bench_ir::run(rest),
        #[cfg(unix)]
        "generation-verify" => generation_inputs::ownership::verify::run(rest),
        #[cfg(not(unix))]
        "generation-verify" => Err(Error::Usage("generation-verify requires Unix".into())),
        "generation-inputs" => generation_inputs::run(rest),
        #[cfg(unix)]
        "generation-ownership" => generation_inputs::ownership::run(rest),
        #[cfg(not(unix))]
        "generation-ownership" => Err(Error::Usage("generation-ownership requires Unix".into())),
        #[cfg(unix)]
        "generation-stage" => generation_inputs::ownership::stage::run(rest),
        #[cfg(not(unix))]
        "generation-stage" => Err(Error::Usage("generation-stage requires Unix".into())),
        #[cfg(unix)]
        "generation-recover" => generation_inputs::ownership::stage::recover(rest),
        #[cfg(unix)]
        "generation-read" => generation_inputs::ownership::stage::read_fixture(rest),
        #[cfg(not(unix))]
        "generation-recover" | "generation-read" => {
            Err(Error::Usage("fixture recovery requires Unix".into()))
        }
        "preflight" | "strict-preflight" => preflight::run(),
        "check" => dev_history::run_check_cli(rest),
        "history" => dev_history::run_history_cli(rest),
        "repo-bats" => dev_history::run_single_command(
            "repo-bats",
            "repo-bats",
            "bash",
            &["scripts/smoke/repo-bats-prepush.sh"],
        ),
        "docs-check" => run_docs_check(),
        "rust-file-limits" => rust_file_limits::run(),
        "toml-decode" => toml_decode::run(rest),
        "toml-check" => toml_check::run(rest),
        "lean-core-check" => lean_core::run(),
        "packaged-tests" => packaged_tests::run(),
        "built-cli" => built_cli::print_path(),
        "docs-replay" => docs_replay::run(),
        "release-autotag-plan" => autotag::run_release_autotag_plan(),
        "package-crates" => run_package_crates(rest),
        "verify-published-crates" => run_verify_published_crates(rest),
        "publish-alpha" => run_publish_crates(rest, Some(ALPHA_VERSION), "publish-alpha", true),
        "publish-crates" => run_publish_crates(rest, None, "publish-crates", false),
        "release-prep-guard" => release_guard::run_release_prep_guard(rest),
        "release-guard" => release_guard::run_release_guard(rest),
        "check-release-ci" => release_ci::require_checks(release_ci::PendingPolicy::Reject),
        "wait-release-ci" => release_ci::require_checks(release_ci::PendingPolicy::Wait),
        "release-artifacts" => run_release_artifact_check(),
        "release-check" => {
            preflight::run()?;
            run_release_artifact_check()
        }
        "legacy-preflight" => dev_history::run_single_command(
            "legacy-preflight",
            "pnpm-legacy-preflight",
            "pnpm",
            &["run", "legacy-preflight"],
        ),
        other => Err(Error::Usage(format!("unknown xtask command `{other}`"))),
    }
}

fn git_output(args: &[&str]) -> Result<String, Error> {
    let label = command_label("git", args);
    let output = Command::new("git")
        .args(args)
        .output()
        .map_err(|source| Error::Usage(format!("failed to spawn `{label}`: {source}")))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        Err(Error::CommandFailed {
            command: label,
            code: output.status.code().unwrap_or(i32::from(EXIT_FAILURE)),
        })
    }
}

fn git_status_success(args: &[&str]) -> Result<bool, Error> {
    let label = command_label("git", args);
    Command::new("git")
        .args(args)
        .status()
        .map(|status| status.success())
        .map_err(|source| Error::Usage(format!("failed to spawn `{label}`: {source}")))
}

fn finish_check(check: &str, failures: Vec<String>) -> Result<(), Error> {
    if failures.is_empty() {
        Ok(())
    } else {
        Err(Error::CheckFailed {
            check: check.to_string(),
            failures,
        })
    }
}

fn display_path(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn run_command(program: &str, args: &[&str]) -> Result<(), Error> {
    let label = command_label(program, args);
    println!("xtask: {label}");

    run_command_with_label(program, args, label)
}

fn run_command_with_label(program: &str, args: &[&str], label: String) -> Result<(), Error> {
    let status = Command::new(program)
        .args(args)
        .status()
        .map_err(|source| Error::Usage(format!("failed to spawn `{label}`: {source}")))?;

    if status.success() {
        Ok(())
    } else {
        Err(Error::CommandFailed {
            command: label,
            code: status.code().unwrap_or(i32::from(EXIT_FAILURE)),
        })
    }
}

fn command_label(program: &str, args: &[&str]) -> String {
    let mut parts = Vec::with_capacity(args.len() + 1);
    parts.push(program.to_string());
    parts.extend(args.iter().map(|arg| (*arg).to_string()));
    parts.join(" ")
}

fn print_help() {
    println!(
        "\
Wesley repository automation

Usage:
  cargo xtask <command>

Commands:
  test              Run Rust workspace tests
  bench-ir          Run advisory Rust-native IR lowering benchmarks
  generation-verify Check a native checkout without writing to it (Unix)
                    consistency CHECKOUT SOURCE RECIPE SHA256 VERSION REVISION LOCKFILE
                    reproduce CHECKOUT SOURCE RECIPE SHA256 VERSION REVISION LOCKFILE WESLEY SCRATCH
  generation-inputs Print an advisory native generation input vector
                    ROOT RECIPE WESLEY SHA256 REVISION LOCKFILE SCRATCH
  generation-ownership Compare a dedicated output tree with native generation (Unix)
                    ROOT RECIPE WESLEY SHA256 REVISION LOCKFILE SCRATCH OUTPUT [PRIOR PRIOR_SHA256]
  generation-stage  Exercise staged generation in a fresh disposable fixture (Unix)
                    WESLEY SHA256 REVISION LOCKFILE SCRATCH [--step|--trace] [--dry-run] [--new-metadata]
  generation-recover Restart interrupted publication in its original fixture (Unix)
                    WESLEY SHA256 REVISION LOCKFILE SCRATCH [--step|--trace] [--new-metadata]
  generation-read   Read a complete, idle fixture vector (Unix)
                    SCRATCH [--step]
  docs-check        Run Rust-native documentation hygiene checks
  rust-file-limits   Check Rust source line limits and forbidden file names
  lean-core-check   Lint and test wesley-core without default features and check its dependencies
  packaged-tests    Run the wesley-cli-canon tests from its packaged crate, outside the workspace
  built-cli         Build the wesley binary and print the path Cargo gave it
  toml-decode       Decode original TOML against a reviewed v1 schema (SCHEMA FILE)
  toml-check        Check a TOML file against a trusted generated schema (SCHEMA TEMPLATE)
  docs-replay       Replay the documented CLI sessions and check the generated CLI reference
  preflight         Run the strict pre-PR/release quality gate
  strict-preflight  Alias for preflight
  check             Run an arbitrary check command with Parley-vous dev-history recording
  history           Query or open records in the repository Parley-vous dev-history stream
  repo-bats         Run the repo Bats pre-push smoke suite with dev-history recording
  package-crates    Check package file sets for the crates.io release set
  verify-published-crates Verify crates.io ownership and `.crate` SHA-256 for a release tag
  publish-alpha     Publish the crates.io alpha package set; dry-run by default
  publish-crates    Publish crates.io package set for a release tag
  release-prep-guard Verify release prep before a tag exists
  release-guard     Verify that a release tag is eligible to publish
  release-autotag-plan Decide whether the checked-out main commit earns a release tag
  check-release-ci  Require successful main push validation for HEAD
  wait-release-ci   Wait for the required main push workflows
  release-artifacts Build and check release artifacts after preflight
  release-check     Run strict preflight, then build and package release artifacts
  legacy-preflight  Run the historical pnpm package preflight for legacy changes
  help              Show help

Publish options:
  cargo xtask publish-alpha                    Print alpha plan and run safe dry-runs
  cargo xtask publish-alpha --execute          CI tag-only compatibility publish path
  cargo xtask package-crates --tag vX.Y.Z      Check release package file sets
  cargo xtask package-crates --version X.Y.Z   Check pre-tag release package file sets
  cargo xtask verify-published-crates --tag vX.Y.Z  Verify crates.io owners and archive SHA-256
  cargo xtask bench-ir --iterations 5 --warmups 1 --json
  cargo xtask bench-ir --output out/ir-benchmark.json
  cargo xtask publish-crates --tag vX.Y.Z      Print tag-derived plan and run safe dry-runs
  cargo xtask publish-crates --tag vX.Y.Z --execute  Publish in GitHub Actions only
  cargo xtask release-prep-guard --version X.Y.Z
  cargo xtask release-guard --tag vX.Y.Z"
    );
}

#[derive(Debug)]
enum Error {
    Usage(String),
    DecodeRefusal,
    TomlInput(Box<toml_check::InputError>),
    WithSource {
        message: String,
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    CommandFailed {
        command: String,
        code: i32,
    },
    CheckFailed {
        check: String,
        failures: Vec<String>,
    },
}

impl Error {
    fn with_source(
        message: impl Into<String>,
        source: impl std::error::Error + Send + Sync + 'static,
    ) -> Self {
        Self::WithSource {
            message: message.into(),
            source: Box::new(source),
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Usage(message) => f.write_str(message),
            Self::DecodeRefusal => f.write_str("TOML decode failed"),
            Self::TomlInput(error) => error.fmt(f),
            Self::WithSource { message, source } => write!(f, "{message}: {source}"),
            Self::CommandFailed { command, code } => {
                write!(f, "`{command}` failed with exit code {code}")
            }
            Self::CheckFailed { check, failures } => {
                write!(f, "{check} failed ({} failure(s))", failures.len())
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::WithSource { source, .. } => Some(source.as_ref()),
            Self::TomlInput(error) => Some(error.as_ref()),
            Self::Usage(_)
            | Self::DecodeRefusal
            | Self::CommandFailed { .. }
            | Self::CheckFailed { .. } => None,
        }
    }
}
