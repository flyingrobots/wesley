#![cfg_attr(
    not(test),
    deny(
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::unreachable,
        clippy::unwrap_used
    )
)]
//! Enforce the release preparation and tag policy in their existing order.
use crate::git_checks::{assert_clean_worktree, check_git_identity_guard};
use crate::package_archives::check_package_file_sets;
use crate::release_files::check_release_required_files;
use crate::release_history::{check_breaking_change_version_bump, check_no_wip_fixup_commits};
use crate::release_issues::check_release_tracker_clear;
use crate::release_manifests::check_publish_manifest_versions;
use crate::release_version::{version_from_release_arg, version_from_tag};
use crate::{EXIT_FAILURE, run_command};
use crate::{Error, git_output, git_status_success, preflight, print_help, release_ci};
use std::{ffi::OsString, process::Command};

pub(super) fn run_release_guard(args: &[OsString]) -> Result<(), Error> {
    let options = ReleaseGuardOptions::parse(args)?;
    run_release_guard_for_tag(&options.tag)
}

pub(super) fn run_release_prep_guard(args: &[OsString]) -> Result<(), Error> {
    let options = ReleasePrepOptions::parse(args)?;
    let tag = format!("v{}", options.version);
    check_git_identity_guard()?;
    check_publish_manifest_versions(&options.version)?;
    check_release_required_files(&options.version)?;
    check_release_tracker_clear(&tag, &options.version)?;
    check_package_file_sets()?;
    println!("xtask: release prep guard passed for {}", options.version);
    Ok(())
}

pub(super) fn run_release_guard_for_tag(tag: &str) -> Result<(), Error> {
    let version = version_from_tag(tag)?;
    check_git_identity_guard()?;
    check_release_tag_points_to_head(tag)?;
    check_release_tag_is_annotated(tag)?;
    check_release_tag_is_on_main(tag)?;
    assert_clean_worktree()?;
    check_publish_manifest_versions(&version)?;
    check_release_required_files(&version)?;
    check_release_tracker_clear(tag, &version)?;
    check_no_wip_fixup_commits(tag)?;
    check_breaking_change_version_bump(tag, &version)?;
    preflight::run()?;
    release_ci::require_checks(release_ci::PendingPolicy::Reject)?;
    check_cargo_audit_clean()?;
    check_cargo_doc_clean()?;
    println!("xtask: release guard passed for {tag}");
    Ok(())
}

fn check_release_tag_points_to_head(tag: &str) -> Result<(), Error> {
    let tag_ref = format!("{tag}^{{commit}}");
    let tag_commit = git_output(&["rev-parse", "--verify", &tag_ref])?;
    let head = git_output(&["rev-parse", "HEAD"])?;
    if tag_commit == head {
        Ok(())
    } else {
        Err(Error::CheckFailed {
            check: "release tag".to_string(),
            failures: vec![format!(
                "tag `{tag}` points at {tag_commit}, but workflow HEAD is {head}"
            )],
        })
    }
}

/// Why a release tag's object type is unacceptable, or `None` when it is an
/// annotated tag. `object_type` is what `git cat-file -t refs/tags/<tag>` prints.
fn release_tag_object_failure(tag: &str, object_type: &str) -> Option<String> {
    match object_type {
        "tag" => None,
        "commit" => Some(format!(
            "tag `{tag}` is a lightweight tag; release tags are annotated"
        )),
        other => Some(format!(
            "tag `{tag}` names a `{other}` object; release tags are annotated tags"
        )),
    }
}

/// Release tags are annotated: autotag creates them with `git tag -a`, and the
/// manual fallback signs them. A lightweight tag peels to the same commit, so
/// every other tag check would pass it.
fn check_release_tag_is_annotated(tag: &str) -> Result<(), Error> {
    let reference = format!("refs/tags/{tag}");
    let object_type = git_output(&["cat-file", "-t", reference.as_str()])?;
    release_tag_object_failure(tag, object_type.trim()).map_or(Ok(()), |failure| {
        Err(Error::CheckFailed {
            check: "release tag".to_string(),
            failures: vec![failure],
        })
    })
}

fn check_release_tag_is_on_main(tag: &str) -> Result<(), Error> {
    let tag_ref = format!("{tag}^{{commit}}");
    let tag_commit = git_output(&["rev-parse", "--verify", &tag_ref])?;
    if git_status_success(&["merge-base", "--is-ancestor", &tag_commit, "origin/main"])? {
        Ok(())
    } else {
        Err(Error::CheckFailed {
            check: "release tag".to_string(),
            failures: vec![format!(
                "tag `{tag}` points at {tag_commit}, which is not reachable from origin/main"
            )],
        })
    }
}

struct ReleaseGuardOptions {
    tag: String,
}

struct ReleasePrepOptions {
    version: String,
}

impl ReleasePrepOptions {
    fn parse(args: &[OsString]) -> Result<Self, Error> {
        let mut version = None;
        let mut index = 0;
        while let Some(argument) = args.get(index) {
            let Some(arg) = argument.to_str() else {
                return Err(Error::Usage(
                    "release-prep-guard options must be UTF-8".to_string(),
                ));
            };
            match arg {
                "--version" => {
                    index += 1;
                    let Some(value) = args.get(index).and_then(|arg| arg.to_str()) else {
                        return Err(Error::Usage(
                            "release-prep-guard --version requires a UTF-8 value".to_string(),
                        ));
                    };
                    version = Some(version_from_release_arg(value)?);
                }
                value if value.starts_with("--version=") => {
                    let value = value.trim_start_matches("--version=");
                    version = Some(version_from_release_arg(value)?);
                }
                "--help" | "-h" => {
                    print_help();
                    return Err(Error::Usage(
                        "release-prep-guard help requested; see usage above".to_string(),
                    ));
                }
                other => {
                    return Err(Error::Usage(format!(
                        "unknown release-prep-guard option `{other}`"
                    )));
                }
            }
            index += 1;
        }

        let Some(version) = version else {
            return Err(Error::Usage(
                "release-prep-guard requires --version X.Y.Z".to_string(),
            ));
        };
        Ok(Self { version })
    }
}

impl ReleaseGuardOptions {
    fn parse(args: &[OsString]) -> Result<Self, Error> {
        let mut tag = None;
        let mut index = 0;
        while let Some(argument) = args.get(index) {
            let Some(arg) = argument.to_str() else {
                return Err(Error::Usage(
                    "release-guard options must be UTF-8".to_string(),
                ));
            };
            match arg {
                "--tag" => {
                    index += 1;
                    let Some(value) = args.get(index).and_then(|arg| arg.to_str()) else {
                        return Err(Error::Usage(
                            "release-guard --tag requires a UTF-8 value".to_string(),
                        ));
                    };
                    tag = Some(value.to_string());
                }
                value if value.starts_with("--tag=") => {
                    tag = Some(value.trim_start_matches("--tag=").to_string());
                }
                "--help" | "-h" => {
                    print_help();
                    return Err(Error::Usage(
                        "release-guard help requested; see usage above".to_string(),
                    ));
                }
                other => {
                    return Err(Error::Usage(format!(
                        "unknown release-guard option `{other}`"
                    )));
                }
            }
            index += 1;
        }

        let Some(tag) = tag else {
            return Err(Error::Usage(
                "release-guard requires --tag vX.Y.Z".to_string(),
            ));
        };
        Ok(Self { tag })
    }
}

fn check_cargo_audit_clean() -> Result<(), Error> {
    run_command("cargo", &["audit"])
}

fn check_cargo_doc_clean() -> Result<(), Error> {
    println!("xtask: cargo doc --workspace --no-deps");
    let status = Command::new("cargo")
        .env("RUSTDOCFLAGS", "-D warnings")
        .args(["doc", "--workspace", "--no-deps"])
        .status()
        .map_err(|source| Error::Usage(format!("failed to spawn `cargo doc`: {source}")))?;

    if status.success() {
        Ok(())
    } else {
        Err(Error::CommandFailed {
            command: "cargo doc --workspace --no-deps".to_string(),
            code: status.code().unwrap_or(i32::from(EXIT_FAILURE)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_annotated_release_tag_is_accepted() {
        assert_eq!(release_tag_object_failure("v1.2.3", "tag"), None);
    }

    #[test]
    fn a_lightweight_release_tag_is_refused() {
        // `git cat-file -t refs/tags/<tag>` reports `commit` for a lightweight
        // tag, because the ref names the commit directly.
        let failure = release_tag_object_failure("v1.2.3", "commit")
            .expect("a lightweight tag should be refused");

        assert!(failure.contains("lightweight"), "{failure}");
        assert!(failure.contains("v1.2.3"), "{failure}");
    }

    #[test]
    fn a_release_tag_naming_any_other_object_is_refused() {
        let failure = release_tag_object_failure("v1.2.3", "blob")
            .expect("a tag ref naming a blob should be refused");

        assert!(failure.contains("`blob`"), "{failure}");
    }

    // --- looks_like_file_path ---

    // --- looks_like_commit_sha ---
}
