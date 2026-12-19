//! Plan crate publication, run dry checks, verify crates.io ownership/checksums, and publish in dependency order.

use crate::crates_io_verify::{
    IndexedCrateStatus, VerificationError, VerifiedIndexedCrate, verify_indexed_crate,
};
use crate::git_checks::assert_clean_worktree;
use crate::package_archives::{check_package_file_sets, run_release_artifact_check};
use crate::release_crates::PUBLISH_CRATES;
use crate::release_manifests::check_publish_manifest_versions;
use crate::release_version::{version_from_release_arg, version_from_tag};
use crate::{Error, finish_check, print_help, release_guard, run_command};
use ninelives::{Backoff, Jitter, ResilienceError, RetryPolicy};
use std::collections::HashMap;
use std::env;
use std::ffi::OsString;
use std::sync::Mutex;
use std::time::Duration;

const INDEX_POLL_MAX_ATTEMPTS: usize = 30;
const INDEX_POLL_INTERVAL: Duration = Duration::from_secs(10);

pub(super) fn run_package_crates(args: &[OsString]) -> Result<(), Error> {
    let options = PublishOptions::parse(args, None, "package-crates")?;
    check_publish_manifest_versions(&options.version)?;
    check_package_file_sets()
}

pub(super) fn run_verify_published_crates(args: &[OsString]) -> Result<(), Error> {
    let version = parse_version_only_args(args, "verify-published-crates")?;
    check_publish_manifest_versions(&version)?;
    verify_published_crates_with(&version, wait_for_crate_version)?;
    println!(
        "xtask: verified all {} published Wesley crates for {version}",
        PUBLISH_CRATES.len()
    );
    Ok(())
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
                let mut port = ProductionPublishPort;
                let _ =
                    execute_publish_crate_with(publish_crate.name, &options.version, &mut port)?;
                Ok(())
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

fn verify_published_crates_with<W>(version: &str, mut wait_verified: W) -> Result<(), Error>
where
    W: FnMut(&str, &str) -> Result<VerifiedIndexedCrate, Error>,
{
    for publish_crate in PUBLISH_CRATES {
        let verified = wait_verified(publish_crate.name, version)?;
        println!(
            "xtask: verified {} {version} on crates.io (owners: {}, sha256: {})",
            publish_crate.name,
            verified.owners.join(", "),
            verified.cksum
        );
    }
    Ok(())
}

trait PublishCratePort {
    fn verify_indexed(
        &mut self,
        crate_name: &str,
        version: &str,
    ) -> Result<IndexedCrateStatus, VerificationError>;
    fn run_dry_run(&mut self, crate_name: &str) -> Result<(), Error>;
    fn publish_crate(&mut self, crate_name: &str) -> Result<(), Error>;
    fn wait_for_index(
        &mut self,
        crate_name: &str,
        version: &str,
    ) -> Result<VerifiedIndexedCrate, Error>;
}

struct ProductionPublishPort;

impl PublishCratePort for ProductionPublishPort {
    fn verify_indexed(
        &mut self,
        crate_name: &str,
        version: &str,
    ) -> Result<IndexedCrateStatus, VerificationError> {
        verify_indexed_crate(crate_name, version)
    }

    fn run_dry_run(&mut self, crate_name: &str) -> Result<(), Error> {
        run_publish_dry_run_for_crate(crate_name, false)
    }

    fn publish_crate(&mut self, crate_name: &str) -> Result<(), Error> {
        publish_crate_to_crates_io(crate_name)
    }

    fn wait_for_index(
        &mut self,
        crate_name: &str,
        version: &str,
    ) -> Result<VerifiedIndexedCrate, Error> {
        wait_for_crate_version(crate_name, version)
    }
}

fn execute_publish_crate_with(
    crate_name: &str,
    version: &str,
    port: &mut dyn PublishCratePort,
) -> Result<PublishDecision, Error> {
    match port.verify_indexed(crate_name, version) {
        Ok(IndexedCrateStatus::Verified(verified)) => {
            println!(
                "xtask: skipping {crate_name} {version}; verified on crates.io (owners: {}, sha256: {})",
                verified.owners.join(", "),
                verified.cksum
            );
            Ok(PublishDecision::SkipAlreadyIndexed)
        }
        Ok(IndexedCrateStatus::NotIndexed) => {
            port.run_dry_run(crate_name)?;
            port.publish_crate(crate_name)?;
            let verified = port.wait_for_index(crate_name, version)?;
            println!(
                "xtask: verified {crate_name} {version} on crates.io (owners: {}, sha256: {})",
                verified.owners.join(", "),
                verified.cksum
            );
            Ok(PublishDecision::Publish)
        }
        Err(err) => Err(Error::CheckFailed {
            check: "crates.io ownership and checksum verification".to_string(),
            failures: vec![err.to_string()],
        }),
    }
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
    let mut dep_cache: HashMap<&str, Result<IndexedCrateStatus, VerificationError>> =
        HashMap::new();

    for publish_crate in PUBLISH_CRATES {
        let mut missing_dependencies = Vec::new();
        let mut verification_failed = false;

        for &dependency in publish_crate.dependencies {
            let status = dep_cache
                .entry(dependency)
                .or_insert_with(|| verify_indexed_crate(dependency, version));
            match status {
                Ok(IndexedCrateStatus::Verified(_)) => {}
                Ok(IndexedCrateStatus::NotIndexed) => missing_dependencies.push(dependency),
                Err(err) => {
                    verification_failed = true;
                    failures.push(format!(
                        "{} dependency verification failed for {dependency}@{version}: {err}",
                        publish_crate.name
                    ));
                }
            }
        }

        if verification_failed {
            continue;
        }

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

fn wait_for_crate_version(crate_name: &str, version: &str) -> Result<VerifiedIndexedCrate, Error> {
    println!("xtask: waiting for verified {crate_name} {version} on crates.io");
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .map_err(|source| Error::Usage(format!("failed to build retry runtime: {source}")))?;

    runtime.block_on(wait_for_crate_version_with(
        crate_name,
        version,
        INDEX_POLL_MAX_ATTEMPTS,
        INDEX_POLL_INTERVAL,
        verify_indexed_crate,
    ))
}

async fn wait_for_crate_version_with<F>(
    crate_name: &str,
    version: &str,
    max_attempts: usize,
    poll_interval: Duration,
    verify_indexed: F,
) -> Result<VerifiedIndexedCrate, Error>
where
    F: FnMut(&str, &str) -> Result<IndexedCrateStatus, VerificationError> + Send,
{
    let policy = RetryPolicy::<IndexPollError>::builder()
        .max_attempts(max_attempts)
        .backoff(Backoff::constant(poll_interval))
        .with_jitter(Jitter::None)
        .should_retry(IndexPollError::is_retryable)
        .build()
        .map_err(|source| {
            Error::Usage(format!(
                "failed to build crates.io index retry policy: {source}"
            ))
        })?;

    let verify_indexed = Mutex::new(verify_indexed);
    policy
        .execute(|| async {
            let outcome = match verify_indexed.lock() {
                Ok(mut guard) => (*guard)(crate_name, version),
                Err(poisoned) => (*poisoned.into_inner())(crate_name, version),
            };
            match outcome {
                Ok(IndexedCrateStatus::Verified(verified)) => Ok(verified),
                Ok(IndexedCrateStatus::NotIndexed) => {
                    Err(ResilienceError::Inner(IndexPollError::NotIndexedYet {
                        crate_name: crate_name.to_owned(),
                        version: version.to_owned(),
                    }))
                }
                Err(err) if err.is_retryable() => {
                    Err(ResilienceError::Inner(IndexPollError::Transient(err)))
                }
                Err(err) => Err(ResilienceError::Inner(IndexPollError::Fatal(err))),
            }
        })
        .await
        .map_err(|source| Error::CheckFailed {
            check: "crates.io ownership and checksum verification".to_string(),
            failures: vec![source.to_string()],
        })
}

fn parse_version_only_args(args: &[OsString], command_name: &str) -> Result<String, Error> {
    let mut version = String::new();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let Some(arg) = arg.to_str() else {
            return Err(Error::Usage(format!(
                "{command_name} options must be UTF-8"
            )));
        };
        match arg {
            "--tag" | "--version" => {
                let value = iter.next().and_then(|v| v.to_str()).ok_or_else(|| {
                    Error::Usage(format!("{command_name} {arg} requires a UTF-8 value"))
                })?;
                version = if arg == "--tag" {
                    version_from_tag(value)?
                } else {
                    version_from_release_arg(value)?
                };
            }
            value if value.starts_with("--tag=") => {
                if let Some(tag) = value.strip_prefix("--tag=") {
                    version = version_from_tag(tag)?;
                }
            }
            value if value.starts_with("--version=") => {
                if let Some(ver) = value.strip_prefix("--version=") {
                    version = version_from_release_arg(ver)?;
                }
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
    if version.is_empty() {
        return Err(Error::Usage(format!(
            "{command_name} requires --tag vX.Y.Z or --version X.Y.Z"
        )));
    }
    Ok(version)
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
                    if let Some(tag) = value.strip_prefix("--tag=") {
                        options.set_tag(tag)?;
                    }
                }
                value if value.starts_with("--version=") => {
                    if let Some(version) = value.strip_prefix("--version=") {
                        options.version = version_from_release_arg(version)?;
                    }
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
enum IndexPollError {
    NotIndexedYet { crate_name: String, version: String },
    Transient(VerificationError),
    Fatal(VerificationError),
}

impl IndexPollError {
    fn is_retryable(&self) -> bool {
        match self {
            Self::NotIndexedYet { .. } | Self::Transient(_) => true,
            Self::Fatal(_) => false,
        }
    }
}

impl std::fmt::Display for IndexPollError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotIndexedYet {
                crate_name,
                version,
            } => write!(
                f,
                "{crate_name} {version} is not visible in the crates.io index yet"
            ),
            Self::Transient(err) | Self::Fatal(err) => err.fmt(f),
        }
    }
}

impl std::error::Error for IndexPollError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::NotIndexedYet { .. } => None,
            Self::Transient(err) | Self::Fatal(err) => Some(err),
        }
    }
}

#[cfg(test)]
mod tests;
