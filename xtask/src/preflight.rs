//! Run native product checks in dependency order.
use crate::docs_check::run_docs_check;
use crate::git_checks::check_git_identity_guard;
use crate::release_manifests::read_toml_manifest;
use crate::{Error, docs_replay, lean_core, packaged_tests, run_command, rust_file_limits};
use std::path::Path;

pub(super) fn run() -> Result<(), Error> {
    check_git_identity_guard()?;
    run_command("cargo", &["fmt", "--check"])?;
    rust_file_limits::run()?;
    check_manifest_lints()?;
    let clippy = [
        "clippy",
        "--workspace",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ];
    run_command("cargo", &clippy)?;
    // JavaScript dependency advisories are covered by the dependency-review
    // workflow and Dependabot. `pnpm audit` is intentionally not run here: npm
    // retired its audit endpoint (HTTP 410), so the call always fails, and the
    // Rust-native compiler preflight should not depend on npm registry health.
    run_docs_check()?;
    run_command("cargo", &["test", "--workspace"])?;
    lean_core::run()?;
    packaged_tests::run()?;
    run_command("cargo", &["run", "--bin", "wesley", "--", "--help"])?;
    docs_replay::run()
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
