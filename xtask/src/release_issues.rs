//! Check current release issue selectors and earlier version lanes on GitHub.

use crate::{Error, finish_check, git_output};
mod matches;
use matches::{
    parse_current_version_issue_text, parse_prior_version_issue_lanes, parse_release_issue_list,
};
use std::collections::BTreeMap;
use std::env;
use std::process::Command;

pub(super) fn check_release_tracker_clear(tag: &str, version: &str) -> Result<(), Error> {
    let repo = release_github_repository()?;
    let queries = release_issue_query_specs(tag, version, &repo);
    let mut matches = BTreeMap::new();

    let text_query = release_issue_title_body_query(&repo);
    let text_output = Command::new("gh")
        .args(&text_query)
        .output()
        .map_err(|source| {
            Error::Usage(format!(
                "failed to spawn `gh {}` for release issue tracker check: {source}",
                text_query.join(" ")
            ))
        })?;

    if !text_output.status.success() {
        let stderr = String::from_utf8_lossy(&text_output.stderr);
        return Err(Error::CheckFailed {
            check: "release issue tracker".to_string(),
            failures: vec![format!(
                "`gh {}` failed: {}",
                text_query.join(" "),
                stderr.trim()
            )],
        });
    }

    let text_stdout = String::from_utf8_lossy(&text_output.stdout);
    for issue in parse_current_version_issue_text(&text_stdout, tag, version)? {
        matches.entry(issue.key).or_insert(issue.display);
    }

    for query in queries {
        for issue in issues_matching_selector(&query)? {
            matches.entry(issue.key).or_insert(issue.display);
        }
    }

    for issue in prior_version_issues(&repo, version)? {
        matches.entry(issue.key).or_insert(issue.display);
    }

    finish_check(
        "release issue tracker",
        matches.into_values().collect::<Vec<_>>(),
    )
}

fn issues_matching_selector(
    query: &ReleaseIssueQuery,
) -> Result<Vec<matches::ReleaseIssueMatch>, Error> {
    let output = Command::new("gh")
        .args(&query.args)
        .output()
        .map_err(|source| {
            Error::Usage(format!(
                "failed to spawn `gh {}` for release issue tracker check: {source}",
                query.args.join(" ")
            ))
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if query.ignore_missing_selector && is_missing_issue_selector_error(&stderr) {
            return Ok(Vec::new());
        }
        return Err(Error::CheckFailed {
            check: "release issue tracker".to_string(),
            failures: vec![format!(
                "`gh {}` failed: {}",
                query.args.join(" "),
                stderr.trim()
            )],
        });
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_release_issue_list(&stdout, &query.source)
}

fn prior_version_issues(
    repo: &str,
    version: &str,
) -> Result<Vec<matches::ReleaseIssueMatch>, Error> {
    let prior_output = Command::new("gh")
        .args([
            "issue",
            "list",
            "--repo",
            repo,
            "--state",
            "open",
            "--limit",
            "1000",
            "--json",
            "number,title,url,labels,milestone",
        ])
        .output()
        .map_err(|source| {
            Error::Usage(format!(
                "failed to spawn `gh issue list --repo {repo}` for prior-version issue check: {source}"
            ))
        })?;

    if !prior_output.status.success() {
        let stderr = String::from_utf8_lossy(&prior_output.stderr);
        return Err(Error::CheckFailed {
            check: "release issue tracker".to_string(),
            failures: vec![format!(
                "`gh issue list --repo {repo}` failed: {}",
                stderr.trim()
            )],
        });
    }

    let prior_stdout = String::from_utf8_lossy(&prior_output.stdout);
    parse_prior_version_issue_lanes(&prior_stdout, version)
}

struct ReleaseIssueQuery {
    args: Vec<String>,
    source: String,
    ignore_missing_selector: bool,
}

#[cfg(test)]
fn release_issue_queries(tag: &str, version: &str, repo: &str) -> Vec<Vec<String>> {
    std::iter::once(release_issue_title_body_query(repo))
        .chain(
            release_issue_query_specs(tag, version, repo)
                .into_iter()
                .map(|query| query.args),
        )
        .collect()
}

fn release_issue_query_specs(tag: &str, version: &str, _repo: &str) -> Vec<ReleaseIssueQuery> {
    vec![
        ReleaseIssueQuery {
            args: release_issue_selector_query("--label", tag),
            source: format!("release label `{tag}`"),
            ignore_missing_selector: true,
        },
        ReleaseIssueQuery {
            args: release_issue_selector_query("--label", tag),
            source: format!("label `{tag}`"),
            ignore_missing_selector: true,
        },
        ReleaseIssueQuery {
            args: release_issue_selector_query("--label", version),
            source: format!("label `{version}`"),
            ignore_missing_selector: true,
        },
    ]
}

fn release_issue_title_body_query(repo: &str) -> Vec<String> {
    vec![
        "issue".to_string(),
        "list".to_string(),
        "--repo".to_string(),
        repo.to_string(),
        "--state".to_string(),
        "open".to_string(),
        "--limit".to_string(),
        "1000".to_string(),
        "--json".to_string(),
        "number,title,url,body".to_string(),
    ]
}

fn release_issue_selector_query(selector: &str, value: &str) -> Vec<String> {
    vec![
        "issue".to_string(),
        "list".to_string(),
        "--state".to_string(),
        "open".to_string(),
        selector.to_string(),
        value.to_string(),
        "--json".to_string(),
        "number,title,url".to_string(),
    ]
}

fn is_missing_issue_selector_error(stderr: &str) -> bool {
    let stderr = stderr.to_ascii_lowercase();
    stderr.contains("could not resolve")
        || stderr.contains("not found")
        || stderr.contains("no milestone")
        || stderr.contains("no label")
}

fn release_github_repository() -> Result<String, Error> {
    if let Ok(repository) = env::var("GITHUB_REPOSITORY")
        && parse_github_repository_path(&repository).is_some()
    {
        return Ok(repository);
    }

    let remote = git_output(&["remote", "get-url", "origin"])?;
    parse_github_repository_remote(&remote).ok_or_else(|| {
        Error::Usage(format!(
            "could not infer GitHub repository from origin remote `{remote}`"
        ))
    })
}

fn parse_github_repository_remote(remote: &str) -> Option<String> {
    let remote = remote.trim();
    let remote = remote.strip_suffix(".git").unwrap_or(remote);
    if let Some(path) = remote.strip_prefix("git@github.com:") {
        return parse_github_repository_path(path);
    }
    if let Some(path) = remote.strip_prefix("ssh://git@github.com/") {
        return parse_github_repository_path(path);
    }
    if let Some(path) = remote.strip_prefix("https://github.com/") {
        return parse_github_repository_path(path);
    }
    if let Some(path) = remote.strip_prefix("http://github.com/") {
        return parse_github_repository_path(path);
    }
    None
}

fn parse_github_repository_path(path: &str) -> Option<String> {
    let (owner, repo) = path.split_once('/')?;
    if owner.is_empty() || repo.is_empty() || repo.contains('/') {
        return None;
    }
    Some(format!("{owner}/{repo}"))
}

#[cfg(test)]
mod tests;
