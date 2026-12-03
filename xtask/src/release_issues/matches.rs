//! Read issue-list responses and identify blockers for the release.
use crate::Error;
use semver::Version;

pub(super) struct ReleaseIssueMatch {
    pub(super) key: String,
    pub(super) display: String,
}

fn is_release_version_boundary(ch: Option<char>) -> bool {
    match ch {
        None => true,
        Some(c) => !c.is_ascii_alphanumeric() && c != '.' && c != '-' && c != '+' && c != '_',
    }
}

pub(super) fn parse_release_issue_list(
    content: &str,
    source: &str,
) -> Result<Vec<ReleaseIssueMatch>, Error> {
    let issues = serde_json::from_str::<serde_json::Value>(content).map_err(|source| {
        Error::Usage(format!(
            "failed to parse release issue tracker output as JSON: {source}"
        ))
    })?;
    let Some(issues) = issues.as_array() else {
        return Err(Error::Usage(
            "release issue tracker output must be a JSON array".to_string(),
        ));
    };

    let mut matches = Vec::new();
    for issue in issues {
        let number = issue
            .get("number")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| {
                Error::Usage("release issue tracker issue is missing numeric `number`".to_string())
            })?;
        let title = issue
            .get("title")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| {
                Error::Usage("release issue tracker issue is missing string `title`".to_string())
            })?;
        let url = issue
            .get("url")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| {
                Error::Usage("release issue tracker issue is missing string `url`".to_string())
            })?;
        matches.push(ReleaseIssueMatch {
            key: url.to_string(),
            display: format!("#{number} {title} {url} ({source})"),
        });
    }
    Ok(matches)
}

pub(super) fn parse_current_version_issue_text(
    content: &str,
    tag: &str,
    version: &str,
) -> Result<Vec<ReleaseIssueMatch>, Error> {
    let issues = serde_json::from_str::<serde_json::Value>(content).map_err(|source| {
        Error::Usage(format!(
            "failed to parse release issue tracker title/body output as JSON: {source}"
        ))
    })?;
    let Some(issues) = issues.as_array() else {
        return Err(Error::Usage(
            "release issue tracker title/body output must be a JSON array".to_string(),
        ));
    };

    let mut matches = Vec::new();
    for issue in issues {
        let number = issue
            .get("number")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| {
                Error::Usage(
                    "release issue tracker title/body issue is missing numeric `number`"
                        .to_string(),
                )
            })?;
        let title = issue
            .get("title")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| {
                Error::Usage(
                    "release issue tracker title/body issue is missing string `title`".to_string(),
                )
            })?;
        let url = issue
            .get("url")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| {
                Error::Usage(
                    "release issue tracker title/body issue is missing string `url`".to_string(),
                )
            })?;
        let body = issue
            .get("body")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("");

        if contains_exact_release_reference(title, tag, version)
            || contains_exact_release_reference(body, tag, version)
        {
            matches.push(ReleaseIssueMatch {
                key: url.to_string(),
                display: format!("#{number} {title} {url} (title/body text)"),
            });
        }
    }
    Ok(matches)
}

fn contains_exact_release_reference(content: &str, tag: &str, version: &str) -> bool {
    contains_exact_release_token(content, tag) || contains_exact_release_token(content, version)
}

fn contains_exact_release_token(content: &str, needle: &str) -> bool {
    let mut search = content;
    while let Some((prefix, after)) = search.split_once(needle) {
        if is_release_version_boundary(prefix.chars().next_back())
            && is_release_issue_token_end_boundary(after)
        {
            return true;
        }
        // Advance one character from the match start so overlapping candidates
        // are examined as well.
        let Some(matched) = search.get(prefix.len()..) else {
            return false;
        };
        let mut chars = matched.chars();
        if chars.next().is_none() {
            return false;
        }
        search = chars.as_str();
    }
    false
}

fn is_release_issue_token_end_boundary(after: &str) -> bool {
    let mut chars = after.chars();
    match chars.next() {
        None => true,
        Some('.') => match chars.next() {
            None => true,
            Some(c) => c.is_whitespace(),
        },
        Some(c) => !c.is_ascii_alphanumeric() && c != '-' && c != '+' && c != '_',
    }
}

pub(super) fn parse_prior_version_issue_lanes(
    content: &str,
    current_version: &str,
) -> Result<Vec<ReleaseIssueMatch>, Error> {
    let current = Version::parse(current_version).map_err(|source| {
        Error::Usage(format!(
            "failed to parse current release version `{current_version}` for prior-version issue check: {source}"
        ))
    })?;
    let issues = serde_json::from_str::<serde_json::Value>(content).map_err(|source| {
        Error::Usage(format!(
            "failed to parse prior-version issue tracker output as JSON: {source}"
        ))
    })?;
    let Some(issues) = issues.as_array() else {
        return Err(Error::Usage(
            "prior-version issue tracker output must be a JSON array".to_string(),
        ));
    };

    let mut matches = Vec::new();
    for issue in issues {
        let number = issue
            .get("number")
            .and_then(serde_json::Value::as_u64)
            .ok_or_else(|| {
                Error::Usage(
                    "prior-version issue tracker issue is missing numeric `number`".to_string(),
                )
            })?;
        let title = issue
            .get("title")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| {
                Error::Usage(
                    "prior-version issue tracker issue is missing string `title`".to_string(),
                )
            })?;
        let url = issue
            .get("url")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| {
                Error::Usage(
                    "prior-version issue tracker issue is missing string `url`".to_string(),
                )
            })?;

        let lanes = prior_version_lanes(issue, &current);
        if !lanes.is_empty() {
            matches.push(ReleaseIssueMatch {
                key: url.to_string(),
                display: format!(
                    "#{number} {title} {url} (prior version {})",
                    lanes.join(", ")
                ),
            });
        }
    }

    Ok(matches)
}

fn prior_version_lanes(issue: &serde_json::Value, current: &Version) -> Vec<String> {
    let mut lanes = Vec::new();
    if let Some(title) = issue
        .get("milestone")
        .and_then(|milestone| milestone.get("title"))
        .and_then(serde_json::Value::as_str)
        && version_lane_is_prior(title, current)
    {
        lanes.push(format!("milestone `{title}`"));
    }

    if let Some(labels) = issue.get("labels").and_then(serde_json::Value::as_array) {
        for label in labels {
            if let Some(name) = label.get("name").and_then(serde_json::Value::as_str)
                && version_lane_is_prior(name, current)
            {
                lanes.push(format!("label `{name}`"));
            }
        }
    }
    lanes
}

fn version_lane_is_prior(lane: &str, current: &Version) -> bool {
    version_from_lane_name(lane).is_some_and(|version| version < *current)
}

fn version_from_lane_name(lane: &str) -> Option<Version> {
    let lane = lane.trim();
    let version = lane.strip_prefix('v').unwrap_or(lane);
    let parsed = Version::parse(version).ok()?;
    if parsed.build.is_empty() {
        Some(parsed)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_release_issue_text_ignores_comment_only_matches() {
        let content = serde_json::json!([
            {
                "number": 1,
                "title": "release: ship v1.2.3",
                "url": "https://github.com/flyingrobots/wesley/issues/1",
                "body": "release umbrella"
            },
            {
                "number": 2,
                "title": "future runtime work",
                "url": "https://github.com/flyingrobots/wesley/issues/2",
                "body": "No current release assignment here."
            },
            {
                "number": 3,
                "title": "future evidence work",
                "url": "https://github.com/flyingrobots/wesley/issues/3",
                "body": "Related PR comment mentions are not part of this JSON payload."
            },
            {
                "number": 4,
                "title": "version substring",
                "url": "https://github.com/flyingrobots/wesley/issues/4",
                "body": "v1.2.30 belongs to another release lane."
            },
            {
                "number": 5,
                "title": "bare version blocker",
                "url": "https://github.com/flyingrobots/wesley/issues/5",
                "body": "Must clear before 1.2.3."
            },
            {
                "number": 6,
                "title": "unrelated method migration",
                "url": "https://github.com/flyingrobots/wesley/issues/6",
                "body": "METHOD v2.1.0 migration text is not this release lane."
            }
        ])
        .to_string();

        let matches = parse_current_version_issue_text(&content, "v1.2.3", "1.2.3").unwrap();

        assert_eq!(matches.len(), 2);
        assert_eq!(
            matches[0].display,
            "#1 release: ship v1.2.3 https://github.com/flyingrobots/wesley/issues/1 (title/body text)"
        );
        assert_eq!(
            matches[1].display,
            "#5 bare version blocker https://github.com/flyingrobots/wesley/issues/5 (title/body text)"
        );
    }

    #[test]
    fn prior_version_issue_lanes_find_older_semver_labels_and_milestones() {
        let content = serde_json::json!([
            {
                "number": 1,
                "title": "Older label",
                "url": "https://github.com/flyingrobots/wesley/issues/1",
                "labels": [
                    { "name": "triage:bad-code" },
                    { "name": "v0.0.4" },
                    { "name": "v0.0.5" },
                    { "name": "v0.0.4+build" }
                ],
                "milestone": null
            },
            {
                "number": 2,
                "title": "Older milestone",
                "url": "https://github.com/flyingrobots/wesley/issues/2",
                "labels": [],
                "milestone": { "title": "0.0.3" }
            },
            {
                "number": 3,
                "title": "Current release",
                "url": "https://github.com/flyingrobots/wesley/issues/3",
                "labels": [{ "name": "v0.0.5" }],
                "milestone": { "title": "0.0.5" }
            }
        ])
        .to_string();

        let matches = parse_prior_version_issue_lanes(&content, "0.0.5").unwrap();

        assert_eq!(matches.len(), 2);
        assert_eq!(
            matches[0].display,
            "#1 Older label https://github.com/flyingrobots/wesley/issues/1 (prior version label `v0.0.4`)"
        );
        assert_eq!(
            matches[1].display,
            "#2 Older milestone https://github.com/flyingrobots/wesley/issues/2 (prior version milestone `0.0.3`)"
        );
        assert!(version_from_lane_name("v0.0.4").is_some());
        assert!(version_from_lane_name("triage:bad-code").is_none());
        assert!(version_from_lane_name("v0.0.4+build").is_none());
    }
}
