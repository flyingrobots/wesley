//! Plan crate publication, run dry checks, and publish in dependency order.

use crate::git_checks::assert_clean_worktree;
use crate::package_archives::{check_package_file_sets, run_release_artifact_check};
use crate::release_crates::PUBLISH_CRATES;
use crate::release_manifests::check_publish_manifest_versions;
use crate::release_version::{version_from_release_arg, version_from_tag};
use crate::{Error, finish_check, print_help, release_guard, run_command};
use ninelives::{Backoff, Jitter, ResilienceError, RetryPolicy};
use std::env;
use std::ffi::OsString;
use std::process::{Command, Stdio};
use std::time::Duration;

pub(super) fn run_package_crates(args: &[OsString]) -> Result<(), Error> {
    let options = PublishOptions::parse(args, None, "package-crates")?;
    check_publish_manifest_versions(&options.version)?;
    check_package_file_sets()
}

pub(super) fn run_publish_crates(
    args: &[OsString],
    default_version: Option<&str>,
    command_name: &str,
    allow_dependency_skips: bool,
) -> Result<(), Error> {
    let options = PublishOptions::parse(args, default_version, command_name)?;
    check_publish_manifest_versions(&options.version)?;

    if options.execute {
        assert_github_actions_release_environment(options.tag.as_deref())?;
        assert_clean_worktree()?;
        let pre_upload_checks = if options.skip_checks {
            PreUploadChecks::Skip
        } else {
            PreUploadChecks::Run
        };
        execute_publish_sequence(
            pre_upload_checks,
            || {
                if let Some(tag) = &options.tag {
                    release_guard::run_release_guard_for_tag(tag)?;
                }
                // The release guard runs the strict preflight. Only run the artifact checks here.
                run_release_artifact_check()
            },
            |publish_crate| {
                if publish_decision(crate_version_is_indexed(
                    publish_crate.name,
                    &options.version,
                )) == PublishDecision::SkipAlreadyIndexed
                {
                    println!(
                        "xtask: skipping {} {}; already visible in crates.io index",
                        publish_crate.name, options.version
                    );
                    return Ok(());
                }
                run_publish_dry_run_for_crate(publish_crate.name, false)?;
                publish_crate_to_crates_io(publish_crate.name)?;
                wait_for_crate_version(publish_crate.name, &options.version)
            },
        )?;
        println!("xtask: published Wesley crates {}", options.version);
        Ok(())
    } else {
        print_publish_crates_plan(&options.version);
        run_publish_crates_dry_run(&options.version, allow_dependency_skips)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PreUploadChecks {
    Run,
    Skip,
}

pub(crate) fn execute_publish_sequence<V, P>(
    checks: PreUploadChecks,
    mut verify: V,
    mut publish: P,
) -> Result<(), Error>
where
    V: FnMut() -> Result<(), Error>,
    P: FnMut(&crate::release_crates::PublishCrate) -> Result<(), Error>,
{
    if checks == PreUploadChecks::Run {
        verify()?;
    }
    for publish_crate in PUBLISH_CRATES {
        publish(publish_crate)?;
    }
    Ok(())
}

fn print_publish_crates_plan(version: &str) {
    println!("Wesley crates.io publish plan");
    println!();
    println!("Version: {version}");
    println!("Mode: dry-run/plan. Pass --execute for real crates.io uploads.");
    println!();
    println!("Publish order:");
    for publish_crate in PUBLISH_CRATES {
        println!(" - {}", publish_crate.name);
    }
    println!();
}

fn run_publish_crates_dry_run(version: &str, allow_dependency_skips: bool) -> Result<(), Error> {
    let mut failures = Vec::new();
    for publish_crate in PUBLISH_CRATES {
        let missing_dependencies = publish_crate
            .dependencies
            .iter()
            .filter(|dependency| !crate_version_is_indexed(dependency, version))
            .copied()
            .collect::<Vec<_>>();

        if missing_dependencies.is_empty() {
            run_publish_dry_run_for_crate(publish_crate.name, true)?;
        } else if allow_dependency_skips {
            println!(
                "xtask: skipping dry-run for {} until crates.io indexes {}",
                publish_crate.name,
                missing_dependencies.join(", ")
            );
        } else {
            failures.push(dry_run_dependency_failure(
                publish_crate.name,
                &missing_dependencies,
            ));
        }
    }

    finish_check("publish dry-run", failures)
}

#[derive(Debug, PartialEq, Eq)]
enum PublishDecision {
    SkipAlreadyIndexed,
    Publish,
}

fn publish_decision(crate_version_is_indexed: bool) -> PublishDecision {
    if crate_version_is_indexed {
        PublishDecision::SkipAlreadyIndexed
    } else {
        PublishDecision::Publish
    }
}

fn dry_run_dependency_failure(crate_name: &str, missing_dependencies: &[&str]) -> String {
    format!(
        "{crate_name} dry-run cannot run until crates.io indexes {}",
        missing_dependencies.join(", ")
    )
}

fn assert_github_actions_release_environment(tag: Option<&str>) -> Result<(), Error> {
    let mut failures = Vec::new();
    if env::var("GITHUB_ACTIONS").ok().as_deref() != Some("true") {
        failures.push("real crates.io publish must run inside GitHub Actions".to_string());
    }
    if env::var("GITHUB_REF_TYPE").ok().as_deref() != Some("tag") {
        failures.push("real crates.io publish must run from a GitHub tag ref".to_string());
    }

    let Some(tag) = tag else {
        failures.push("real crates.io publish requires --tag vX.Y.Z".to_string());
        return finish_check("release authority", failures);
    };

    match env::var("GITHUB_REF_NAME") {
        Ok(ref_name) if ref_name == tag => {}
        Ok(ref_name) => failures.push(format!(
            "requested tag `{tag}` does not match GITHUB_REF_NAME `{ref_name}`"
        )),
        Err(_) => failures.push("GITHUB_REF_NAME is missing".to_string()),
    }

    finish_check("release authority", failures)
}

fn run_publish_dry_run_for_crate(crate_name: &str, allow_dirty: bool) -> Result<(), Error> {
    if allow_dirty {
        run_command(
            "cargo",
            &["publish", "--dry-run", "--allow-dirty", "-p", crate_name],
        )
    } else {
        run_command("cargo", &["publish", "--dry-run", "-p", crate_name])
    }
}

fn publish_crate_to_crates_io(crate_name: &str) -> Result<(), Error> {
    run_command("cargo", &["publish", "-p", crate_name])
}

fn wait_for_crate_version(crate_name: &str, version: &str) -> Result<(), Error> {
    println!("xtask: waiting for {crate_name} {version} in crates.io index");
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .map_err(|source| Error::Usage(format!("failed to build retry runtime: {source}")))?;

    runtime.block_on(wait_for_crate_version_async(
        crate_name.to_string(),
        version.to_string(),
    ))
}

async fn wait_for_crate_version_async(crate_name: String, version: String) -> Result<(), Error> {
    let policy = RetryPolicy::<IndexPollError>::builder()
        .max_attempts(30)
        .backoff(Backoff::constant(Duration::from_secs(10)))
        .with_jitter(Jitter::None)
        .should_retry(|_| true)
        .build()
        .map_err(|source| {
            Error::Usage(format!(
                "failed to build crates.io index retry policy: {source}"
            ))
        })?;

    policy
        .execute(|| {
            let crate_name = crate_name.clone();
            let version = version.clone();
            async move {
                if crate_version_is_indexed(&crate_name, &version) {
                    Ok(())
                } else {
                    Err(ResilienceError::Inner(IndexPollError {
                        crate_name,
                        version,
                    }))
                }
            }
        })
        .await
        .map_err(|source| Error::CheckFailed {
            check: "crates.io index propagation".to_string(),
            failures: vec![source.to_string()],
        })
}

fn crate_version_is_indexed(crate_name: &str, version: &str) -> bool {
    let spec = format!("{crate_name}@{version}");
    Command::new("cargo")
        .args(["info", &spec])
        .current_dir(env::temp_dir())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

#[derive(Default)]
struct PublishOptions {
    execute: bool,
    skip_checks: bool,
    tag: Option<String>,
    version: String,
}

impl PublishOptions {
    fn set_tag(&mut self, tag: &str) -> Result<(), Error> {
        self.version = version_from_tag(tag)?;
        self.tag = Some(tag.to_owned());
        Ok(())
    }

    fn parse(
        args: &[OsString],
        default_version: Option<&str>,
        command_name: &str,
    ) -> Result<Self, Error> {
        let mut options = Self {
            version: default_version.unwrap_or_default().to_string(),
            ..Default::default()
        };

        let mut args = args.iter();
        while let Some(arg) = args.next() {
            let Some(arg) = arg.to_str() else {
                return Err(Error::Usage(format!(
                    "{command_name} options must be UTF-8"
                )));
            };
            match arg {
                "--dry-run" => options.execute = false,
                "--execute" => options.execute = true,
                "--skip-checks" => options.skip_checks = true,
                "--tag" | "--version" => {
                    let value = args.next().and_then(|arg| arg.to_str()).ok_or_else(|| {
                        Error::Usage(format!("{command_name} {arg} requires a UTF-8 value"))
                    })?;
                    if arg == "--tag" {
                        options.set_tag(value)?;
                    } else {
                        options.version = version_from_release_arg(value)?;
                    }
                }
                value if value.starts_with("--tag=") => {
                    options.set_tag(value.trim_start_matches("--tag="))?;
                }
                value if value.starts_with("--version=") => {
                    let version = value.trim_start_matches("--version=");
                    options.version = version_from_release_arg(version)?;
                }
                "--help" | "-h" => {
                    print_help();
                    return Err(Error::Usage(format!(
                        "{command_name} help requested; see usage above"
                    )));
                }
                other => {
                    return Err(Error::Usage(format!(
                        "unknown {command_name} option `{other}`"
                    )));
                }
            }
        }

        if options.version.is_empty() {
            return Err(Error::Usage(format!(
                "{command_name} requires --tag vX.Y.Z or --version X.Y.Z"
            )));
        }
        Ok(options)
    }
}

#[derive(Debug)]
struct IndexPollError {
    crate_name: String,
    version: String,
}

impl std::fmt::Display for IndexPollError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} {} is not visible in the crates.io index yet",
            self.crate_name, self.version
        )
    }
}

impl std::error::Error for IndexPollError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn official_dry_run_reports_missing_internal_dependency_as_failure() {
        let failure = dry_run_dependency_failure("wesley-emit-rust", &["wesley-core"]);
        assert_eq!(
            failure,
            "wesley-emit-rust dry-run cannot run until crates.io indexes wesley-core"
        );
    }

    #[test]
    fn execute_publish_skips_crates_that_are_already_indexed() {
        assert_eq!(publish_decision(true), PublishDecision::SkipAlreadyIndexed);
        assert_eq!(publish_decision(false), PublishDecision::Publish);
    }
}
