//! Run native product checks in dependency order.
use crate::docs_check::run_docs_check;
use crate::git_checks::check_git_identity_guard;
use crate::{Error, docs_replay, lean_core, run_command, rust_file_limits};

pub(super) fn run() -> Result<(), Error> {
    check_git_identity_guard()?;
    run_command("cargo", &["fmt", "--check"])?;
    rust_file_limits::run()?;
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
    run_command("cargo", &["run", "--bin", "wesley", "--", "--help"])?;
    docs_replay::run()
}
