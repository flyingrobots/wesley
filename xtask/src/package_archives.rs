//! Build release artifacts and verify the contents of Cargo packages.

use crate::release_crates::{PUBLISH_CRATES, PublishCrate, VERIFIED_PACKAGE_ARGS};
use crate::{EXIT_FAILURE, Error, command_label, finish_check, run_command};
use std::process::Command;

pub(super) fn run_release_artifact_check() -> Result<(), Error> {
    run_release_artifact_check_with(run_command)
}

pub(crate) fn run_release_artifact_check_with<F>(mut run: F) -> Result<(), Error>
where
    F: FnMut(&str, &[&str]) -> Result<(), Error>,
{
    run("cargo", &["build", "--release", "--bin", "wesley"])?;
    run(
        "cargo",
        &["run", "--release", "--bin", "wesley", "--", "--help"],
    )?;
    run("cargo", VERIFIED_PACKAGE_ARGS)
}

pub(super) fn check_package_file_sets() -> Result<(), Error> {
    let mut failures = Vec::new();
    for publish_crate in PUBLISH_CRATES {
        let files = cargo_package_file_list(publish_crate.name)?;
        for required_file in required_package_files(publish_crate) {
            if !files.iter().any(|file| file == required_file) {
                failures.push(format!(
                    "{} package is missing {required_file}",
                    publish_crate.name
                ));
            }
        }
    }

    finish_check("crate package file sets", failures)
}

pub(super) fn cargo_package_file_list(crate_name: &str) -> Result<Vec<String>, Error> {
    let args = [
        "package",
        "--offline",
        "--allow-dirty",
        "--list",
        "-p",
        crate_name,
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

    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(ToOwned::to_owned)
        .collect())
}

fn required_package_files(publish_crate: &PublishCrate) -> Vec<&'static str> {
    let mut files = vec!["Cargo.toml", "README.md"];
    if publish_crate.name == "wesley-bin" {
        files.push("src/main.rs");
    } else {
        files.push("src/lib.rs");
    }
    files
}
