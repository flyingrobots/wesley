//! Check the release commit range, version bump.

use crate::release_version::version_from_tag;
use crate::{EXIT_FAILURE, Error, finish_check};
use semver::Version;
use std::process::Command;

fn previous_tag_from_sorted_list<'a>(tags: &[&'a str], current_tag: &str) -> Option<&'a str> {
    let pos = tags.iter().position(|t| *t == current_tag)?;
    tags.get(pos + 1).copied()
}

fn find_previous_release_tag(current_tag: &str) -> Result<Option<String>, Error> {
    let output = Command::new("git")
        .args(["tag", "--sort=-version:refname"])
        .output()
        .map_err(|source| {
            Error::Usage(format!(
                "failed to spawn `git tag --sort=-version:refname`: {source}"
            ))
        })?;

    if !output.status.success() {
        return Ok(None);
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let tags: Vec<&str> = stdout
        .lines()
        .map(str::trim)
        .filter(|t| !t.is_empty() && version_from_tag(t).is_ok())
        .collect();
    Ok(previous_tag_from_sorted_list(&tags, current_tag).map(ToOwned::to_owned))
}

pub(super) fn check_no_wip_fixup_commits(tag: &str) -> Result<(), Error> {
    let prev = find_previous_release_tag(tag)?;
    let range = match prev.as_deref() {
        Some(prev_tag) => format!("{prev_tag}..{tag}"),
        None => tag.to_string(),
    };

    let label = format!("git log {range} --format=%s");
    let output = Command::new("git")
        .args(["log", &range, "--format=%s"])
        .output()
        .map_err(|source| Error::Usage(format!("failed to spawn `{label}`: {source}")))?;

    if !output.status.success() {
        return Err(Error::CommandFailed {
            command: label,
            code: output.status.code().unwrap_or(i32::from(EXIT_FAILURE)),
        });
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let failures: Vec<String> = stdout
        .lines()
        .map(str::trim)
        .filter(|subject| subject.starts_with("WIP") || subject.starts_with("fixup!"))
        .map(|subject| format!("release range {range} contains WIP/fixup commit: {subject}"))
        .collect();

    finish_check("no WIP or fixup commits", failures)
}

pub(super) fn check_breaking_change_version_bump(tag: &str, version: &str) -> Result<(), Error> {
    let Some(prev_tag) = find_previous_release_tag(tag)? else {
        return Ok(());
    };

    let range = format!("{prev_tag}..{tag}");
    let label = format!("git log {range} --format=%B");
    let output = Command::new("git")
        .args(["log", &range, "--format=%B"])
        .output()
        .map_err(|source| Error::Usage(format!("failed to spawn `{label}`: {source}")))?;

    if !output.status.success() {
        return Err(Error::CommandFailed {
            command: label,
            code: output.status.code().unwrap_or(i32::from(EXIT_FAILURE)),
        });
    }

    let full_log = String::from_utf8_lossy(&output.stdout);
    if !full_log.contains("BREAKING CHANGE") {
        return Ok(());
    }

    let prev_version = match version_from_tag(&prev_tag) {
        Ok(v) => v,
        Err(_) => return Ok(()),
    };
    let prev_parsed = match Version::parse(&prev_version) {
        Ok(v) => v,
        Err(_) => return Ok(()),
    };
    let curr_parsed = match Version::parse(version) {
        Ok(v) => v,
        Err(_) => return Ok(()),
    };

    let is_major_bump = curr_parsed.major > prev_parsed.major;
    let is_minor_bump =
        curr_parsed.major == prev_parsed.major && curr_parsed.minor > prev_parsed.minor;

    if is_major_bump || is_minor_bump {
        Ok(())
    } else {
        Err(Error::CheckFailed {
            check: "BREAKING CHANGE version bump".to_string(),
            failures: vec![format!(
                "release range {range} contains BREAKING CHANGE commits but version bumped from {prev_version} to {version} without a major or minor increment"
            )],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn previous_tag_returns_tag_immediately_before_current_in_sorted_list() {
        let tags = vec!["v0.1.0", "v0.0.5", "v0.0.4", "v0.0.3"];
        assert_eq!(
            previous_tag_from_sorted_list(&tags, "v0.1.0"),
            Some("v0.0.5")
        );
        assert_eq!(
            previous_tag_from_sorted_list(&tags, "v0.0.5"),
            Some("v0.0.4")
        );
    }

    #[test]
    fn previous_tag_returns_none_for_earliest_tag_and_unknown_tag() {
        let tags = vec!["v0.1.0", "v0.0.5", "v0.0.3"];
        assert_eq!(previous_tag_from_sorted_list(&tags, "v0.0.3"), None);
        assert_eq!(previous_tag_from_sorted_list(&tags, "v99.0.0"), None);
    }
}
