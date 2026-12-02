//! Require the latest main push for each release prerequisite at the tagged commit.

use super::{git_output, Error};
use serde::Deserialize;
use std::process::Command;
use std::time::{Duration, Instant};

const REQUIRED: [&str; 2] = ["rust-native.yml", "preflight.yml"];

#[derive(Deserialize)]
struct Runs {
    workflow_runs: Vec<Run>,
}

#[derive(Deserialize)]
struct Run {
    status: String,
    conclusion: Option<String>,
}

// A missing run can appear after the push event. A failed run needs intervention.
fn pending_checks(
    mut fetch: impl FnMut(&str) -> Result<Runs, Error>,
) -> Result<Vec<&'static str>, Error> {
    let mut pending = Vec::new();
    for workflow in REQUIRED {
        let runs = fetch(workflow)?;
        match runs.workflow_runs.first() {
            Some(run) if run.status == "completed" => {
                if run.conclusion.as_deref() != Some("success") {
                    return Err(Error::CheckFailed {
                        check: "CI green on HEAD".into(),
                        failures: vec![format!("{workflow} concluded {:?}", run.conclusion)],
                    });
                }
            }
            _ => pending.push(workflow),
        }
    }
    Ok(pending)
}

fn latest_run(workflow: &str, head: &str) -> Result<Runs, Error> {
    let route = format!(
            "repos/{{owner}}/{{repo}}/actions/workflows/{workflow}/runs?branch=main&event=push&head_sha={head}&per_page=1"
        );
    let output = Command::new("gh")
        .args(["api", &route])
        .output()
        .map_err(|error| Error::Usage(format!("cannot query {workflow}: {error}")))?;
    if !output.status.success() {
        return Err(Error::Usage(format!(
            "query for {workflow} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    serde_json::from_slice(&output.stdout)
        .map_err(|error| Error::Usage(format!("invalid {workflow} response: {error}")))
}

pub(super) enum PendingPolicy {
    Wait,
    Reject,
}

pub(super) fn require_checks(policy: PendingPolicy) -> Result<(), Error> {
    let head = git_output(&["rev-parse", "HEAD"])?;
    let start = Instant::now();
    loop {
        let pending = pending_checks(|workflow| latest_run(workflow, &head))?;
        if pending.is_empty() {
            return Ok(());
        }
        let message = format!(
            "{} awaiting a successful main push at {head}",
            pending.join(", ")
        );
        if matches!(policy, PendingPolicy::Reject) || start.elapsed() >= Duration::from_secs(3000) {
            return Err(Error::CheckFailed {
                check: "CI green on HEAD".into(),
                failures: vec![message],
            });
        }
        eprintln!("{message}");
        std::thread::sleep(Duration::from_secs(30));
    }
}
