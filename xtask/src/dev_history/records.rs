//! Structured receipt record payloads emitted by development-history sessions.

#[cfg(unix)]
use super::git_identity::{
    GitIdentity, build_bookkeeping, build_head_resolved, build_inv_resolved,
};
use super::runner::{ProcessTermination, RunOutput};
#[cfg(unix)]
use parley_vous_core::messages::HeadEffects;
use parley_vous_core::messages::{Error as ParleyError, ReceiptStep, SchemaRef};
use parley_vous_core::write::Record;
#[cfg(unix)]
use parley_vous_core::write::{
    DeclaredSecrets, Head, HeadInput, Question, SecretSet, Started, Supplied, build_head,
};
use serde_json::{Map, Value, json};

#[cfg(unix)]
const TOOL_NAME: &str = "wesley-xtask";
const DIAGNOSTIC_SCHEMA_ID: &str = "wesley.xtask.check_diagnostic";
const DIAGNOSTIC_SCHEMA_VERSION: &str = "1.0.0";

/// Whether a check failure or interruption produced a saved `check.diagnostic` record.
#[derive(Debug, Clone, Copy)]
pub(super) enum DiagnosticPresence {
    Saved,
    None,
}

#[cfg(unix)]
pub(super) struct HeadSpec<'a> {
    pub(super) command: &'a str,
    pub(super) selected_checks: &'a [&'a str],
    pub(super) executed_command: Option<&'a [String]>,
    pub(super) argv: &'a [String],
}

#[cfg(unix)]
pub(super) fn derive_invocation_id(
    spec: &HeadSpec<'_>,
    git: &GitIdentity,
) -> Result<Option<String>, String> {
    let inv_resolved = build_inv_resolved(
        spec.command,
        spec.selected_checks,
        spec.executed_command,
        git,
    );
    let question = Question {
        tool: TOOL_NAME,
        version: env!("CARGO_PKG_VERSION"),
        command: spec.command,
        resolved: &inv_resolved,
    };
    let secrets = SecretSet::default();
    question
        .inv(&secrets, &[])
        .map_err(|err| format!("failed to derive invocation identity: {err:?}"))
}

#[cfg(unix)]
pub(super) fn build_receipt_head(
    started: &Started,
    spec: &HeadSpec<'_>,
    git: &GitIdentity,
    inv: Option<&str>,
) -> Result<Head, String> {
    let bookkeeping = build_bookkeeping(&started.place.dir, &started.history_bookkeeping());
    let mut effects_extra = Map::new();
    effects_extra.insert("bookkeeping".to_owned(), Value::Array(bookkeeping));
    let effects = HeadEffects {
        reads: Some(vec!["workspace".to_owned()]),
        writes: Some(Vec::new()),
        network: Some(false),
        idempotent: Some(true),
        extra: effects_extra,
    };
    let head_resolved = build_head_resolved(
        spec.command,
        spec.selected_checks,
        spec.executed_command,
        git,
    );
    let head_input = HeadInput {
        tool: TOOL_NAME,
        version: env!("CARGO_PKG_VERSION"),
        inv,
        session: None,
        argv: spec.argv,
        resolved: &head_resolved,
        inputs: &[],
        effects,
        dry_run: false,
    };
    let declared = DeclaredSecrets::default();
    let supplied = Supplied::default();
    build_head(&head_input, &declared, &supplied)
        .map_err(|err| format!("failed to build receipt head: {err:?}"))
}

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
    diagnostics: DiagnosticPresence,
) -> (&'static str, String, &'static str) {
    match termination {
        ProcessTermination::Interrupted(signal) => (
            "check.interrupted",
            format!("check `{check_id}` (`{label}`) was interrupted by signal {signal}"),
            match diagnostics {
                DiagnosticPresence::Saved => {
                    "re-run the check once ready; partial diagnostics were saved in the receipt"
                }
                DiagnosticPresence::None => {
                    "re-run the check once ready; the check was interrupted before any diagnostics were captured"
                }
            },
        ),
        ProcessTermination::Exited(_) | ProcessTermination::Signaled(_) => (
            "check.failed",
            format!(
                "check `{check_id}` (`{label}`) failed with exit code {}",
                termination.exit_code()
            ),
            match diagnostics {
                DiagnosticPresence::Saved => {
                    "inspect the sibling `check.diagnostic` record for this run via `cargo xtask history open <run>:<seq>` (list sequences with `cargo xtask history query --view everything --no-fold`)"
                }
                DiagnosticPresence::None => {
                    "re-run the check; diagnostic capture could not be recorded in this receipt"
                }
            },
        ),
    }
}

pub(super) fn build_step_record(
    decision: String,
    because: &str,
    detail: Map<String, Value>,
) -> Result<Record, parley_vous_core::write::Refusal> {
    let step = ReceiptStep {
        event: "receipt.step".to_owned(),
        t: 0,
        seq: 0,
        run: String::new(),
        decision,
        because: because.to_owned(),
        detail: Some(detail),
        schema: SchemaRef {
            id: ReceiptStep::SCHEMA_ID.to_owned(),
            version: ReceiptStep::SCHEMA_VERSION.to_owned(),
        },
        extra: Map::new(),
    };
    Record::from_message(&step)
}

pub(super) fn build_error_record(
    code: &str,
    problem: &str,
    remedy: Option<&str>,
    extra: Map<String, Value>,
) -> Result<Record, parley_vous_core::write::Refusal> {
    let error = ParleyError {
        event: "error".to_owned(),
        t: 0,
        seq: 0,
        run: String::new(),
        code: code.to_owned(),
        problem: problem.to_owned(),
        measured: None,
        limit: None,
        remedy: remedy.map(str::to_owned),
        remedy_target: None,
        retryable: Some(true),
        schema: SchemaRef {
            id: ParleyError::SCHEMA_ID.to_owned(),
            version: ParleyError::SCHEMA_VERSION.to_owned(),
        },
        extra,
    };
    Record::from_message(&error)
}

#[cfg(test)]
mod tests {
    use super::{DiagnosticPresence, failure_error_copy};
    use crate::dev_history::runner::ProcessTermination;

    #[test]
    fn interrupted_copy_reflects_whether_diagnostics_were_saved() {
        let (code_saved, _, remedy_saved) = failure_error_copy(
            "lint",
            "cargo clippy",
            ProcessTermination::Interrupted(2),
            DiagnosticPresence::Saved,
        );
        assert_eq!(code_saved, "check.interrupted");
        assert!(remedy_saved.contains("partial diagnostics were saved"));

        let (code_none, _, remedy_none) = failure_error_copy(
            "lint",
            "cargo clippy",
            ProcessTermination::Interrupted(2),
            DiagnosticPresence::None,
        );
        assert_eq!(code_none, "check.interrupted");
        assert!(!remedy_none.contains("partial diagnostics were saved"));
        assert!(remedy_none.contains("before any diagnostics were captured"));
    }

    #[test]
    fn failed_copy_reflects_whether_diagnostics_were_saved() {
        let (code_saved, _, remedy_saved) = failure_error_copy(
            "lint",
            "cargo clippy",
            ProcessTermination::Exited(1),
            DiagnosticPresence::Saved,
        );
        assert_eq!(code_saved, "check.failed");
        assert!(remedy_saved.contains("check.diagnostic"));

        let (code_none, _, remedy_none) = failure_error_copy(
            "lint",
            "cargo clippy",
            ProcessTermination::Exited(1),
            DiagnosticPresence::None,
        );
        assert_eq!(code_none, "check.failed");
        assert!(!remedy_none.contains("check.diagnostic"));
        assert!(remedy_none.contains("could not be recorded"));
    }
}
