//! Run native product checks in dependency order.
use crate::dev_history;
use crate::docs_check::run_docs_check;
use crate::git_checks::check_git_identity_guard;
use crate::release_manifests::read_toml_manifest;
use crate::{Error, docs_replay, lean_core, packaged_tests, rust_file_limits};
use std::env;
use std::path::Path;

const PREFLIGHT_CHECKS: &[&str] = &[
    "git-identity",
    "cargo-fmt",
    "rust-file-limits",
    "manifest-lints",
    "cargo-clippy",
    "docs-check",
    "cargo-test-workspace",
    "lean-core-check",
    "packaged-tests",
    "wesley-help",
    "docs-replay",
];

const PREFLIGHT_FAST_CHECKS: &[&str] = &[
    "git-identity",
    "cargo-fmt",
    "rust-file-limits",
    "manifest-lints",
    "cargo-clippy",
    "docs-check",
    "cargo-test-workspace",
    "cargo-test-xtask-fast",
    "lean-core-check",
    "packaged-tests",
    "wesley-help",
    "docs-replay",
];

pub(super) fn run() -> Result<(), Error> {
    let argv: Vec<String> = env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let skip_slow_xtask =
        env::var_os("WESLEY_PREFLIGHT_SKIP_SLOW_XTASK_TESTS").is_some_and(|v| v == "1");
    let checks = if skip_slow_xtask {
        PREFLIGHT_FAST_CHECKS
    } else {
        PREFLIGHT_CHECKS
    };
    dev_history::run_scoped("preflight", checks, argv, |session| {
        session.run_in_process("git-identity", check_git_identity_guard)?;
        session.run_command("cargo-fmt", "cargo", &["fmt", "--check"])?;
        session.run_in_process("rust-file-limits", rust_file_limits::run)?;
        session.run_in_process("manifest-lints", check_manifest_lints)?;
        let clippy = [
            "clippy",
            "--workspace",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ];
        session.run_command("cargo-clippy", "cargo", &clippy)?;
        // JavaScript dependency advisories are covered by the dependency-review
        // workflow and Dependabot. `pnpm audit` is intentionally not run here: npm
        // retired its audit endpoint (HTTP 410), so the call always fails, and the
        // Rust-native compiler preflight should not depend on npm registry health.
        session.run_in_process("docs-check", run_docs_check)?;
        if skip_slow_xtask {
            run_fast_workspace_tests(session)?;
        } else {
            session.run_command("cargo-test-workspace", "cargo", &["test", "--workspace"])?;
        }
        lean_core::run_with(session)?;
        session.run_in_process("packaged-tests", packaged_tests::run)?;
        session.run_command(
            "wesley-help",
            "cargo",
            &["run", "--bin", "wesley", "--", "--help"],
        )?;
        docs_replay::run_with(session)
    })
}

fn run_fast_workspace_tests(session: &mut dev_history::Session) -> Result<(), Error> {
    session.run_command(
        "cargo-test-workspace",
        "cargo",
        &["test", "--workspace", "--exclude", "xtask"],
    )?;
    let mut stems = Vec::new();
    for entry in std::fs::read_dir(Path::new("xtask/tests"))
        .map_err(|err| Error::Usage(format!("failed to read xtask/tests: {err}")))?
    {
        let path = entry
            .map_err(|err| Error::Usage(format!("failed to read xtask/tests entry: {err}")))?
            .path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("rs") {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if matches!(stem, "generation_recovery" | "generation_stage") {
            continue;
        }
        stems.push(stem.to_string());
    }
    stems.sort();
    let mut args = vec!["test", "-p", "xtask", "--bins"];
    for stem in &stems {
        args.push("--test");
        args.push(stem);
    }
    session.run_command("cargo-test-xtask-fast", "cargo", &args)
}

fn check_manifest_lints() -> Result<(), Error> {
    let workspace = read_toml_manifest(Path::new("Cargo.toml")).map_err(Error::Usage)?;
    let bridge =
        read_toml_manifest(Path::new("crates/wesley-wasm/Cargo.toml")).map_err(Error::Usage)?;
    let mut expected = workspace
        .get("workspace")
        .and_then(|workspace| workspace.get("lints"))
        .cloned()
        .ok_or_else(|| Error::Usage("Cargo.toml must declare workspace lints".into()))?;
    let fuzz = read_toml_manifest(Path::new("fuzz/Cargo.toml")).map_err(Error::Usage)?;
    let fuzz_workspace_lints = fuzz
        .get("workspace")
        .and_then(|workspace| workspace.get("lints"));
    let fuzz_inherits_lints = fuzz
        .get("lints")
        .and_then(|lints| lints.get("workspace"))
        .and_then(toml::Value::as_bool);
    if fuzz_workspace_lints != Some(&expected) || fuzz_inherits_lints != Some(true) {
        return Err(Error::Usage(
            "fuzz/Cargo.toml must inherit a copy of the product workspace lint tables".into(),
        ));
    }

    let rust = expected
        .get_mut("rust")
        .and_then(toml::Value::as_table_mut)
        .ok_or_else(|| Error::Usage("Cargo.toml must declare workspace Rust lints".into()))?;
    rust.insert("unsafe_code".into(), toml::Value::String("deny".into()));
    rust.insert(
        "unsafe_op_in_unsafe_fn".into(),
        toml::Value::String("deny".into()),
    );
    if bridge.get("lints") != Some(&expected) {
        return Err(Error::Usage(
            "crates/wesley-wasm/Cargo.toml must match the workspace lint tables, with unsafe_code and unsafe_op_in_unsafe_fn set to deny for the ABI".into(),
        ));
    }
    Ok(())
}
