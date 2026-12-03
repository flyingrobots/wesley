//! Verify required release files and dated changelog headings.

use crate::release_crates::PUBLISH_CRATES;
use crate::release_manifests::read_toml_manifest;
use crate::{Error, finish_check};
use std::env;
use std::fs;

pub(super) fn check_release_required_files(version: &str) -> Result<(), Error> {
    let root = env::current_dir()
        .map_err(|source| Error::Usage(format!("failed to resolve current directory: {source}")))?;
    let mut failures = Vec::new();

    for required in ["README.md", "CHANGELOG.md"] {
        if !root.join(required).is_file() {
            failures.push(format!("missing root {required}"));
        }
    }

    if let Ok(changelog) = fs::read_to_string(root.join("CHANGELOG.md")) {
        match changelog_release_heading_status(&changelog, version) {
            ChangelogReleaseHeadingStatus::Dated => {}
            ChangelogReleaseHeadingStatus::Undated => {
                failures.push(format!(
                    "CHANGELOG.md has a section for {version} but it is missing a date; expected format: `## [{version}] - YYYY-MM-DD`"
                ));
            }
            ChangelogReleaseHeadingStatus::MalformedDate => {
                failures.push(format!(
                    "CHANGELOG.md has a section for {version} but its date is malformed; expected format: `## [{version}] - YYYY-MM-DD`"
                ));
            }
            ChangelogReleaseHeadingStatus::Missing => {
                failures.push(format!(
                    "CHANGELOG.md has no release notes section for {version}"
                ));
            }
        }
    }

    for publish_crate in PUBLISH_CRATES {
        check_crate_files(&root, publish_crate, &mut failures);
    }

    finish_check("release required files", failures)
}

fn check_crate_files(
    root: &std::path::Path,
    publish_crate: &crate::release_crates::PublishCrate,
    failures: &mut Vec<String>,
) {
    let crate_root = root.join(publish_crate.path);
    let manifest_path = crate_root.join("Cargo.toml");
    if !manifest_path.is_file() {
        failures.push(format!("{}/Cargo.toml is missing", publish_crate.path));
    }
    if !crate_root.join("README.md").is_file() {
        failures.push(format!("{}/README.md is missing", publish_crate.path));
    }
    if !crate_root.join("src/lib.rs").is_file() && !crate_root.join("src/main.rs").is_file() {
        failures.push(format!(
            "{} must contain src/lib.rs or src/main.rs",
            publish_crate.path
        ));
    }

    let Ok(manifest) = read_toml_manifest(&manifest_path) else {
        return;
    };
    let readme = manifest
        .get("package")
        .and_then(toml::Value::as_table)
        .and_then(|package| package.get("readme"))
        .and_then(toml::Value::as_str)
        .unwrap_or_default();
    if readme.is_empty() {
        failures.push(format!("{} package.readme is missing", publish_crate.path));
    } else if !crate_root.join(readme).is_file() {
        failures.push(format!(
            "{} package.readme points at missing `{readme}`",
            publish_crate.path
        ));
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ChangelogReleaseHeadingStatus {
    Dated,
    Undated,
    MalformedDate,
    Missing,
}

fn changelog_release_heading_status(
    changelog: &str,
    version: &str,
) -> ChangelogReleaseHeadingStatus {
    let plain = format!("## [{version}]");
    let with_v = format!("## [v{version}]");
    let plain_prefix = format!("{plain} - ");
    let with_v_prefix = format!("{with_v} - ");

    for line in changelog.lines().map(str::trim_end) {
        if line == plain || line == with_v {
            return ChangelogReleaseHeadingStatus::Undated;
        }
        if let Some(rest) = line
            .strip_prefix(&plain_prefix)
            .or_else(|| line.strip_prefix(&with_v_prefix))
        {
            let date = rest.trim();
            return if looks_like_yyyy_mm_dd(date) {
                ChangelogReleaseHeadingStatus::Dated
            } else {
                ChangelogReleaseHeadingStatus::MalformedDate
            };
        }
    }

    ChangelogReleaseHeadingStatus::Missing
}

fn looks_like_yyyy_mm_dd(value: &str) -> bool {
    let Some((year, rest)) = value.split_once('-') else {
        return false;
    };
    let Some((month, day)) = rest.split_once('-') else {
        return false;
    };
    let digits =
        |part: &str, width| part.len() == width && part.bytes().all(|byte| byte.is_ascii_digit());
    if !digits(year, 4) || !digits(month, 2) || !digits(day, 2) {
        return false;
    }
    let (Ok(year), Ok(month), Ok(day)) =
        (year.parse::<u16>(), month.parse::<u8>(), day.parse::<u8>())
    else {
        return false;
    };

    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => return false,
    };
    day >= 1 && day <= max_day
}

fn is_leap_year(year: u16) -> bool {
    let year = u32::from(year);
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changelog_release_heading_requires_exact_dated_heading() {
        assert_eq!(
            changelog_release_heading_status("## [0.0.5] - 2026-05-21", "0.0.5"),
            ChangelogReleaseHeadingStatus::Dated
        );
        assert_eq!(
            changelog_release_heading_status("## [v0.0.5] - 2026-05-21", "0.0.5"),
            ChangelogReleaseHeadingStatus::Dated
        );
        assert_eq!(
            changelog_release_heading_status("## [0.0.5] - 2024-02-29", "0.0.5"),
            ChangelogReleaseHeadingStatus::Dated
        );
        assert_eq!(
            changelog_release_heading_status("## [0.0.5] - 2025-02-29", "0.0.5"),
            ChangelogReleaseHeadingStatus::MalformedDate
        );
        assert_eq!(
            changelog_release_heading_status("## [0.0.5]", "0.0.5"),
            ChangelogReleaseHeadingStatus::Undated
        );
        assert_eq!(
            changelog_release_heading_status("## [0.0.5] - soon", "0.0.5"),
            ChangelogReleaseHeadingStatus::MalformedDate
        );
        assert_eq!(
            changelog_release_heading_status("## [0.0.5] - 2026-99-99", "0.0.5"),
            ChangelogReleaseHeadingStatus::MalformedDate
        );
        assert_eq!(
            changelog_release_heading_status("## [0.0.5] - 2026-05-21 release", "0.0.5"),
            ChangelogReleaseHeadingStatus::MalformedDate
        );
        assert_eq!(
            changelog_release_heading_status("## [0.0.4] - 2026-05-21", "0.0.5"),
            ChangelogReleaseHeadingStatus::Missing
        );
    }
}
