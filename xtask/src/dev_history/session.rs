//! Fail-open Parley-vous recording session for an `xtask` invocation.

use super::git_identity::{
    GitIdentity, build_bookkeeping, build_head_resolved, build_inv_resolved, discover_git_identity,
};
use super::ports::{DevHistoryMode, DevRoot, SilentStreams, resolve_dev_history_mode};
use super::runner::{ProcessTermination, RunOutput, run_streaming_command};
use crate::{Error, command_label};
use parley_vous_core::messages::{Error as ParleyError, HeadEffects, ReceiptStep, SchemaRef};
use parley_vous_core::write::{
    DeclaredSecrets, ERROR_STATUS, HeadInput, OutputMode, Question, Record, Retention, Route, Run,
    Scrub, SecretSet, StartConfig, Supplied, build_head, reserve_run_with_output,
};
use serde_json::{Map, Value, json};
use std::num::NonZeroU64;
use std::time::Instant;

const TOOL_NAME: &str = "wesley-xtask";
const DIAGNOSTIC_SCHEMA_ID: &str = "wesley.xtask.check_diagnostic";
const DIAGNOSTIC_SCHEMA_VERSION: &str = "1.0.0";
const MAX_RETAINED_RECEIPTS: u64 = 500;

/// Active development-history recording session for one `xtask` invocation.
pub(crate) struct Session {
    state: RecorderState,
    had_error: bool,
}

struct SessionSpec<'a> {
    command: &'a str,
    selected_checks: &'a [&'a str],
    executed_command: Option<&'a [String]>,
    argv: Vec<String>,
}

#[cfg(unix)]
struct ActiveRun {
    fs: parley_vous::NativeFilesystem,
    clock: parley_vous::NativeClock,
    streams: SilentStreams,
    run: Run,
}

enum RecorderState {
    #[cfg(unix)]
    Active(Box<ActiveRun>),
    Degraded,
}

impl Session {
    pub(super) fn start(
        command: &str,
        selected_checks: &[&str],
        executed_command: Option<&[String]>,
        argv: Vec<String>,
    ) -> Self {
        let git = discover_git_identity();
        let mode = resolve_dev_history_mode(git.git_common_dir.as_deref());
        let spec = SessionSpec {
            command,
            selected_checks,
            executed_command,
            argv,
        };
        let state = match mode {
            DevHistoryMode::Disabled => RecorderState::Degraded,
            DevHistoryMode::Enabled(root) => start_recorder(&root, &git, &spec),
        };
        Self {
            state,
            had_error: false,
        }
    }

    /// Runs a child command, streaming output live and recording structured receipt evidence.
    pub(crate) fn run_command(
        &mut self,
        check_id: &str,
        program: &str,
        args: &[&str],
    ) -> Result<(), Error> {
        let label = command_label(program, args);
        println!("xtask: {label}");

        let output = match run_streaming_command(program, args, &label) {
            Ok(output) => output,
            Err(err) => {
                self.record_runner_error(check_id, &label, &err);
                return Err(err);
            }
        };
        self.record_command_outcome(check_id, &label, &output);

        if output.termination.is_success() {
            Ok(())
        } else {
            Err(Error::CommandFailed {
                command: label,
                code: output.termination.exit_code(),
            })
        }
    }

    /// Runs an in-process Rust check and records its structured outcome in the receipt.
    pub(crate) fn run_in_process<F>(&mut self, check_id: &str, check: F) -> Result<(), Error>
    where
        F: FnOnce() -> Result<(), Error>,
    {
        let started = Instant::now();
        let result = check();
        let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        match &result {
            Ok(()) => {
                let mut detail = Map::new();
                detail.insert("check_id".to_owned(), Value::String(check_id.to_owned()));
                detail.insert("outcome".to_owned(), Value::String("pass".to_owned()));
                detail.insert("duration_ms".to_owned(), json!(duration_ms));
                self.emit_step(format!("check.{check_id}"), "passed", detail);
            }
            Err(err) => {
                self.had_error = true;
                let mut detail = Map::new();
                detail.insert("check_id".to_owned(), Value::String(check_id.to_owned()));
                detail.insert("outcome".to_owned(), Value::String("fail".to_owned()));
                detail.insert("duration_ms".to_owned(), json!(duration_ms));
                detail.insert("error".to_owned(), Value::String(err.to_string()));
                if let Error::CheckFailed { failures, .. } = err {
                    detail.insert("failures".to_owned(), json!(failures));
                }
                self.emit_step(format!("check.{check_id}"), "failed", detail);

                let mut extra = Map::new();
                extra.insert("check_id".to_owned(), Value::String(check_id.to_owned()));
                extra.insert("duration_ms".to_owned(), json!(duration_ms));
                if let Error::CheckFailed { failures, .. } = err {
                    extra.insert("failures".to_owned(), json!(failures));
                }
                self.emit_error(
                    "check.failed",
                    &format!("in-process check `{check_id}` failed: {err}"),
                    Some("inspect the reported check failures and re-run the check"),
                    extra,
                );
            }
        }
        result
    }

    pub(super) fn record_unrecorded_failure(&mut self, check_id: &str, err: &Error) {
        if self.had_error {
            return;
        }
        self.record_runner_error(check_id, check_id, err);
    }

    pub(super) fn finish(mut self) {
        #[cfg(unix)]
        if let RecorderState::Active(mut active) = self.state {
            let status = if self.had_error { ERROR_STATUS } else { 0 };
            if let Err(err) = active.run.end(
                &mut active.fs,
                &mut active.clock,
                &mut active.streams,
                status,
            ) {
                warn_degraded(&format!("failed to finalize receipt: {err:?}"));
            }
            active.run.release(&mut active.fs);
            self.state = RecorderState::Degraded;
        }
    }

    fn record_runner_error(&mut self, check_id: &str, label: &str, err: &Error) {
        self.had_error = true;
        let message = err.to_string();
        let mut detail = Map::new();
        detail.insert("check_id".to_owned(), Value::String(check_id.to_owned()));
        detail.insert("command".to_owned(), Value::String(label.to_owned()));
        detail.insert("outcome".to_owned(), Value::String("fail".to_owned()));
        detail.insert("error".to_owned(), Value::String(message.clone()));
        self.emit_step(format!("check.{check_id}"), "failed", detail);

        let mut extra = Map::new();
        extra.insert("check_id".to_owned(), Value::String(check_id.to_owned()));
        extra.insert("command".to_owned(), Value::String(label.to_owned()));
        extra.insert("error".to_owned(), Value::String(message.clone()));
        self.emit_error(
            "check.runner_error",
            &format!("check `{check_id}` (`{label}`) failed before completion: {message}"),
            Some("verify the required tool is installed and executable, then re-run the check"),
            extra,
        );
    }

    fn record_command_outcome(&mut self, check_id: &str, label: &str, output: &RunOutput) {
        let mut detail = step_detail(check_id, label, output);
        if output.termination.is_success() {
            self.emit_step(format!("check.{check_id}"), "passed", detail);
            return;
        }

        self.had_error = true;
        detail.insert(
            "output_sha256".to_owned(),
            Value::String(output.sha256.clone()),
        );
        detail.insert("truncated".to_owned(), Value::Bool(output.truncated));
        if !output.failing_tests.is_empty() {
            detail.insert("failing_tests".to_owned(), json!(output.failing_tests));
        }
        self.emit_step(
            format!("check.{check_id}"),
            output.termination.outcome_label(),
            detail,
        );

        if let Ok(record) = Record::from_map(diagnostic_record_map(check_id, label, output)) {
            self.emit_record(Route::Receipt, &record, &Scrub::Tool);
        } else {
            warn_degraded("failed to construct diagnostic record");
        }

        let (code, problem, remedy) = failure_error_copy(check_id, label, output.termination);
        let extra = error_extra(check_id, label, output);
        self.emit_error(code, &problem, Some(remedy), extra);
    }

    fn emit_step(&mut self, decision: String, because: &str, detail: Map<String, Value>) {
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
        match Record::from_message(&step) {
            Ok(record) => self.emit_record(Route::Receipt, &record, &Scrub::Tool),
            Err(err) => warn_degraded(&format!("failed to build receipt step: {err:?}")),
        }
    }

    fn emit_error(
        &mut self,
        code: &str,
        problem: &str,
        remedy: Option<&str>,
        extra: Map<String, Value>,
    ) {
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
        match Record::from_message(&error) {
            Ok(record) => self.emit_record(Route::Stderr, &record, &Scrub::Tool),
            Err(err) => warn_degraded(&format!("failed to build error record: {err:?}")),
        }
    }

    fn emit_record(&mut self, route: Route, record: &Record, scrub: &Scrub<'_>) {
        #[cfg(unix)]
        if let RecorderState::Active(active) = &mut self.state
            && let Err(err) = active.run.emit(
                &mut active.fs,
                &mut active.clock,
                &mut active.streams,
                route,
                record,
                scrub,
            )
        {
            warn_degraded(&format!("failed to emit receipt record: {err:?}"));
            self.state = RecorderState::Degraded;
        }
        #[cfg(not(unix))]
        let _ = (route, record, scrub);
    }
}

fn step_detail(check_id: &str, label: &str, output: &RunOutput) -> Map<String, Value> {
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

fn diagnostic_record_map(check_id: &str, label: &str, output: &RunOutput) -> Map<String, Value> {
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

fn error_extra(check_id: &str, label: &str, output: &RunOutput) -> Map<String, Value> {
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

fn failure_error_copy(
    check_id: &str,
    label: &str,
    termination: ProcessTermination,
) -> (&'static str, String, &'static str) {
    match termination {
        ProcessTermination::Interrupted => (
            "check.interrupted",
            format!("check `{check_id}` (`{label}`) was interrupted before completion"),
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

#[cfg(unix)]
fn start_recorder(root: &DevRoot, git: &GitIdentity, spec: &SessionSpec<'_>) -> RecorderState {
    match try_start_recorder(root, git, spec) {
        Ok(active) => RecorderState::Active(Box::new(active)),
        Err(reason) => {
            warn_degraded(&reason);
            RecorderState::Degraded
        }
    }
}

#[cfg(not(unix))]
fn start_recorder(_root: &DevRoot, _git: &GitIdentity, _spec: &SessionSpec<'_>) -> RecorderState {
    warn_degraded("native Parley-vous filesystem adapter is only compiled on Unix hosts");
    RecorderState::Degraded
}

#[cfg(unix)]
fn try_start_recorder(
    root: &DevRoot,
    git: &GitIdentity,
    spec: &SessionSpec<'_>,
) -> Result<ActiveRun, String> {
    root.ensure_exists()?;
    let env = root.environment()?;
    let mut fs = parley_vous::NativeFilesystem::default();
    let mut clock = parley_vous::NativeClock::default();
    let mut randomness = parley_vous::NativeRandomness;
    let mut streams = SilentStreams;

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
    let inv = question
        .inv(&secrets, &[])
        .map_err(|err| format!("failed to derive invocation identity: {err:?}"))?;

    let start_config = StartConfig {
        tool: TOOL_NAME,
        version: env!("CARGO_PKG_VERSION"),
        session: None,
        inv: inv.as_deref(),
        dry_run: false,
        secrets,
        early_failure: None,
    };
    let reserved = reserve_run_with_output(
        &mut fs,
        &env,
        &mut clock,
        &mut randomness,
        &mut streams,
        &start_config,
        OutputMode::default(),
    )
    .map_err(|err| format!("failed to reserve Parley-vous receipt: {err:?}"))?;

    let started = reserved
        .bootstrap(&mut fs, &mut clock, &mut streams, &start_config)
        .map_err(|err| format!("failed to bootstrap Parley-vous receipt: {err:?}"))?;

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
        inv: inv.as_deref(),
        session: None,
        argv: &spec.argv,
        resolved: &head_resolved,
        inputs: &[],
        effects,
        dry_run: false,
    };
    let declared = DeclaredSecrets::default();
    let supplied = Supplied::default();
    let head = build_head(&head_input, &declared, &supplied)
        .map_err(|err| format!("failed to build receipt head: {err:?}"))?;

    let mut run = Run::new(started);
    if let Err(err) = run.write_head(&mut fs, &mut clock, &mut streams, &head, &supplied) {
        let _ = run.abort(&mut fs);
        return Err(format!("failed to write receipt head: {err:?}"));
    }

    if let Some(limit) = NonZeroU64::new(MAX_RETAINED_RECEIPTS) {
        let _ = run.retain(
            &mut fs,
            &mut clock,
            &mut streams,
            &mut randomness,
            Retention::by_count(limit),
        );
    }
    let _ = run.retain_history(&mut fs, &mut clock, &mut streams, &mut randomness);

    Ok(ActiveRun {
        fs,
        clock,
        streams,
        run,
    })
}

fn warn_degraded(reason: &str) {
    eprintln!("xtask: dev-history warning: {reason} (continuing without recording)");
}
