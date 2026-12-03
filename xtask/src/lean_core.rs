//! Validation of the compiler kernel without its optional async runtime.

use std::process::Command;

use crate::{EXIT_FAILURE, Error, command_label, run_command};

/// Crates a `wesley-core` build without default features must not pull in.
///
/// The compiler kernel is synchronous and pure. The async runtime stack belongs
/// to the optional `resilience` feature, so a consumer that only lowers SDL
/// does not pay for it.
const LEAN_CORE_FORBIDDEN_DEPENDENCIES: &[&str] = &["async-trait", "ninelives", "tokio", "tower"];

/// Returns the forbidden crates named in `cargo tree --prefix none` output.
fn lean_core_forbidden_dependencies(tree: &str) -> Vec<String> {
    let mut found: Vec<String> = tree
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .filter(|name| LEAN_CORE_FORBIDDEN_DEPENDENCIES.contains(name))
        .map(str::to_string)
        .collect();
    found.sort();
    found.dedup();
    found
}

/// Lints and tests the compiler kernel, and checks that it stays free of the
/// async runtime stack when built without default features.
pub(crate) fn run() -> Result<(), Error> {
    run_command(
        "cargo",
        &[
            "clippy",
            "-p",
            "wesley-core",
            "--all-targets",
            "--no-default-features",
            "--locked",
            "--",
            "-D",
            "warnings",
        ],
    )?;
    run_command(
        "cargo",
        &["test", "-p", "wesley-core", "--no-default-features"],
    )?;

    let args = [
        "tree",
        "-p",
        "wesley-core",
        "--no-default-features",
        "-e",
        "normal",
        "--prefix",
        "none",
    ];
    let label = command_label("cargo", &args);
    println!("xtask: {label}");
    let output = Command::new("cargo")
        .args(args)
        .output()
        .map_err(|source| Error::Usage(format!("failed to spawn `{label}`: {source}")))?;
    if !output.status.success() {
        return Err(Error::CommandFailed {
            command: label,
            code: output.status.code().unwrap_or(i32::from(EXIT_FAILURE)),
        });
    }

    let failures = lean_core_forbidden_dependencies(&String::from_utf8_lossy(&output.stdout));
    if failures.is_empty() {
        Ok(())
    } else {
        Err(Error::CheckFailed {
            check: "lean wesley-core must not depend on the async runtime stack".to_string(),
            failures,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::lean_core_forbidden_dependencies;

    #[test]
    fn lean_core_check_names_each_forbidden_crate_once_in_sorted_order() {
        let tree = "wesley-core v0.3.0-alpha.2 (/repo/crates/wesley-core)\n\
                    tokio v1.47.1\n\
                    serde v1.0.229\n\
                    tokio v1.47.1 (*)\n\
                    async-trait v0.1.89 (proc-macro)\n";

        assert_eq!(
            lean_core_forbidden_dependencies(tree),
            vec!["async-trait".to_string(), "tokio".to_string()]
        );
    }

    #[test]
    fn lean_core_check_matches_whole_crate_names_only() {
        let tree =
            "tokio-util v0.7.16\ntower-layer v0.3.3\nasync-trait-fn v0.1.0\nserde v1.0.229\n";

        assert!(lean_core_forbidden_dependencies(tree).is_empty());
    }

    #[test]
    fn lean_core_check_passes_a_tree_without_the_async_stack() {
        let tree = "wesley-core v0.3.0-alpha.2\napollo-parser v0.8.4\nserde_json v1.0.145\n";

        assert!(lean_core_forbidden_dependencies(tree).is_empty());
    }
}
