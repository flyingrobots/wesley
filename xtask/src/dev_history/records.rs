//! Structured receipt record payloads emitted by development-history sessions.

use super::runner::{ProcessTermination, RunOutput};
use serde_json::{Map, Value, json};

const DIAGNOSTIC_SCHEMA_ID: &str = "wesley.xtask.check_diagnostic";
const DIAGNOSTIC_SCHEMA_VERSION: &str = "1.0.0";

pub(super) fn step_detail(check_id: &str, label: &str, output: &RunOutput) -> Map<String, Value> {
    let mut detail = Map::new();
    detail.insert("check_id".to_owned(), Value::String(check_id.to_owned()));
    detail.insert("command".to_owned(), Value::String(label.to_owned()));
    detail.insert(
        "outcome".to_owned(),
        Value::String(output.termination.outcome_label().to_owned()),
    );
    detail.insert(
        "exit_code".to_owned(),
        json!(output.termination.exit_code()),
    );
    if let Some(signal) = output.termination.signal() {
        detail.insert("signal".to_owned(), json!(signal));
    }
    detail.insert("duration_ms".to_owned(), json!(output.duration_ms));
    detail.insert("stdout_bytes".to_owned(), json!(output.stdout_bytes));
    detail.insert("stderr_bytes".to_owned(), json!(output.stderr_bytes));
    detail.insert("total_bytes".to_owned(), json!(output.total_bytes));
    detail
}

pub(super) fn diagnostic_record_map(
    check_id: &str,
    label: &str,
    output: &RunOutput,
) -> Map<String, Value> {
    let mut diagnostic = step_detail(check_id, label, output);
    diagnostic.insert(
        "event".to_owned(),
        Value::String("check.diagnostic".to_owned()),
    );
    diagnostic.insert(
        "ordering".to_owned(),
        Value::String("observed_arrival_best_effort".to_owned()),
    );
    diagnostic.insert("truncated".to_owned(), Value::Bool(output.truncated));
    diagnostic.insert("sha256".to_owned(), Value::String(output.sha256.clone()));
    diagnostic.insert("failing_tests".to_owned(), json!(output.failing_tests));
    diagnostic.insert(
        "output".to_owned(),
        Value::String(output.captured_text.clone()),
    );
    diagnostic.insert(
        "_schema".to_owned(),
        json!({
            "id": DIAGNOSTIC_SCHEMA_ID,
            "version": DIAGNOSTIC_SCHEMA_VERSION,
        }),
    );
    diagnostic
}

pub(super) fn error_extra(check_id: &str, label: &str, output: &RunOutput) -> Map<String, Value> {
    let mut extra = Map::new();
    extra.insert("check_id".to_owned(), Value::String(check_id.to_owned()));
    extra.insert("command".to_owned(), Value::String(label.to_owned()));
    extra.insert(
        "exit_code".to_owned(),
        json!(output.termination.exit_code()),
    );
    extra.insert("duration_ms".to_owned(), json!(output.duration_ms));
    extra.insert(
        "output_sha256".to_owned(),
        Value::String(output.sha256.clone()),
    );
    extra.insert("output_bytes".to_owned(), json!(output.total_bytes));
    extra.insert("truncated".to_owned(), Value::Bool(output.truncated));
    if !output.failing_tests.is_empty() {
        extra.insert("failing_tests".to_owned(), json!(output.failing_tests));
    }
    extra
}

pub(super) fn failure_error_copy(
    check_id: &str,
    label: &str,
    termination: ProcessTermination,
) -> (&'static str, String, &'static str) {
    match termination {
        ProcessTermination::Interrupted(signal) => (
            "check.interrupted",
            format!("check `{check_id}` (`{label}`) was interrupted by signal {signal}"),
            "re-run the check once ready; partial diagnostics were saved in the receipt",
        ),
        ProcessTermination::Exited(_) | ProcessTermination::Signaled(_) => (
            "check.failed",
            format!(
                "check `{check_id}` (`{label}`) failed with exit code {}",
                termination.exit_code()
            ),
            "run `cargo xtask history open <run>:<seq>` to inspect captured diagnostics",
        ),
    }
}
