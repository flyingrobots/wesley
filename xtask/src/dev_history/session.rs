//! Fail-open Parley-vous recording session for an `xtask` invocation.

#[cfg(unix)]
use super::git_identity::{GitIdentity, discover_git_identity};
use super::ports::is_dev_history_disabled;
#[cfg(unix)]
use super::ports::{DevRoot, SilentStreams, resolve_dev_history_root_with};
use super::records::{
    DiagnosticPresence, build_error_record, build_step_record, diagnostic_record_map, error_extra,
    failure_error_copy, step_detail,
};
#[cfg(unix)]
use super::records::{HeadSpec, build_receipt_head, derive_invocation_id};
use super::runner::{ProcessTermination, RunOutput, run_streaming_command};
use super::signals;
use crate::{Error, command_label};
#[cfg(unix)]
use parley_vous_core::write::{
    ERROR_STATUS, OutputMode, Retention, Run, SecretSet, StartConfig, Started, Supplied,
    reserve_run_with_output,
};
use parley_vous_core::write::{Record, Route, Scrub};
use serde_json::{Map, Value, json};
use std::io::Write as _;
#[cfg(unix)]
use std::num::NonZeroU64;
use std::time::Instant;

#[cfg(unix)]
const TOOL_NAME: &str = "wesley-xtask";
#[cfg(unix)]
const MAX_RETAINED_RECEIPTS: u64 = 500;

/// Active development-history recording session for one `xtask` invocation.
pub(crate) struct Session {
    #[cfg(unix)]
    state: RecorderState,
    had_error: bool,
}

#[cfg(unix)]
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

#[cfg(unix)]
enum RecorderState {
    Active(Box<ActiveRun>),
    Degraded,
}

impl Session {
    fn degraded() -> Self {
        Self {
            #[cfg(unix)]
            state: RecorderState::Degraded,
            had_error: false,
        }
    }

    pub(super) fn start(
        command: &str,
        selected_checks: &[&str],
        executed_command: Option<&[String]>,
        argv: Vec<String>,
    ) -> Self {
        signals::install_session_signal_handler();
        if is_dev_history_disabled() {
            return Self::degraded();
        }
        #[cfg(unix)]
        {
            let git = discover_git_identity();
            let root = resolve_dev_history_root_with(|| git.git_common_dir.clone());
            let spec = SessionSpec {
                command,
                selected_checks,
                executed_command,
                argv,
            };
            let state = start_recorder(&root, &git, &spec);
            Self {
                state,
                had_error: false,
            }
        }
        #[cfg(not(unix))]
        {
            let _ = (command, selected_checks, executed_command, argv);
            warn_degraded("native Parley-vous filesystem adapter is only compiled on Unix hosts");
            Self::degraded()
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
        if let Some(sig) = signals::pending_signal() {
            return self.record_interrupted_step(check_id, &label, sig);
        }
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
        if let Some(sig) = signals::pending_signal() {
            return self.record_interrupted_step(check_id, check_id, sig);
        }
        let started = Instant::now();
        let result = check();
        let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        match &result {
            Ok(()) => {
                if let Some(sig) = signals::pending_signal() {
                    return self.record_interrupted_step(check_id, check_id, sig);
                }
                self.record_in_process_pass(check_id, duration_ms);
            }
            Err(err) => self.record_in_process_failure(check_id, duration_ms, err),
        }
        result
    }

    pub(super) fn record_unrecorded_failure(&mut self, check_id: &str, err: &Error) {
        if self.had_error {
            return;
        }
        self.record_runner_error(check_id, check_id, err);
    }

    #[cfg(unix)]
    pub(super) fn finish(mut self) {
        if let RecorderState::Active(mut active) =
            std::mem::replace(&mut self.state, RecorderState::Degraded)
        {
            let status = if self.had_error { ERROR_STATUS } else { 0 };
            match active.run.end(
                &mut active.fs,
                &mut active.clock,
                &mut active.streams,
                status,
            ) {
                Ok(ended) => {
                    if ended.status != status {
                        warn_degraded("receipt finalization reported a sink write failure");
                    }
                    if let Some(kind) = ended.history_failed {
                        warn_degraded(&format!(
                            "shared history append failed during finalization: {kind:?}"
                        ));
                    }
                    if let Some(cause) = ended.history_withheld {
                        warn_degraded(&format!(
                            "shared history withheld terminal record: {cause:?}"
                        ));
                    }
                }
                Err(err) => warn_degraded(&format!("failed to finalize receipt: {err:?}")),
            }
            active.run.release(&mut active.fs);
        }
    }

    #[cfg(not(unix))]
    pub(super) fn finish(self) {}

    fn record_in_process_pass(&mut self, check_id: &str, duration_ms: u64) {
        let mut detail = Map::new();
        detail.insert("check_id".to_owned(), Value::String(check_id.to_owned()));
        detail.insert("outcome".to_owned(), Value::String("pass".to_owned()));
        detail.insert("duration_ms".to_owned(), json!(duration_ms));
        self.emit_step(format!("check.{check_id}"), "passed", detail);
    }

    fn record_in_process_failure(&mut self, check_id: &str, duration_ms: u64, err: &Error) {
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

    fn record_interrupted_step(
        &mut self,
        check_id: &str,
        label: &str,
        signal: i32,
    ) -> Result<(), Error> {
        let termination = ProcessTermination::Interrupted(signal);
        let code = termination.exit_code();
        self.had_error = true;
        let mut detail = Map::new();
        detail.insert("check_id".to_owned(), Value::String(check_id.to_owned()));
        detail.insert("command".to_owned(), Value::String(label.to_owned()));
        detail.insert(
            "outcome".to_owned(),
            Value::String("interrupted".to_owned()),
        );
        detail.insert("signal".to_owned(), json!(signal));
        detail.insert("exit_code".to_owned(), json!(code));
        self.emit_step(format!("check.{check_id}"), "interrupted", detail);

        let (err_code, problem, remedy) =
            failure_error_copy(check_id, label, termination, DiagnosticPresence::None);
        let mut extra = Map::new();
        extra.insert("check_id".to_owned(), Value::String(check_id.to_owned()));
        extra.insert("command".to_owned(), Value::String(label.to_owned()));
        extra.insert("signal".to_owned(), json!(signal));
        extra.insert("exit_code".to_owned(), json!(code));
        self.emit_error(err_code, &problem, Some(remedy), extra);

        Err(Error::CommandFailed {
            command: label.to_owned(),
            code,
        })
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

        let diagnostics =
            if let Ok(record) = Record::from_map(diagnostic_record_map(check_id, label, output)) {
                self.emit_record(Route::Receipt, &record, &Scrub::Tool);
                DiagnosticPresence::Saved
            } else {
                warn_degraded("failed to construct diagnostic record");
                DiagnosticPresence::None
            };

        let (code, problem, remedy) =
            failure_error_copy(check_id, label, output.termination, diagnostics);
        let extra = error_extra(check_id, label, output);
        self.emit_error(code, &problem, Some(remedy), extra);
    }

    fn emit_step(&mut self, decision: String, because: &str, detail: Map<String, Value>) {
        match build_step_record(decision, because, detail) {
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
        match build_error_record(code, problem, remedy, extra) {
            Ok(record) => self.emit_record(Route::Stderr, &record, &Scrub::Tool),
            Err(err) => warn_degraded(&format!("failed to build error record: {err:?}")),
        }
    }

    fn emit_record(&mut self, route: Route, record: &Record, scrub: &Scrub<'_>) {
        #[cfg(unix)]
        {
            let degrade_reason = if let RecorderState::Active(active) = &mut self.state {
                match active.run.emit(
                    &mut active.fs,
                    &mut active.clock,
                    &mut active.streams,
                    route,
                    record,
                    scrub,
                ) {
                    Ok(emitted) if !emitted.receipt => {
                        Some("receipt append was not confirmed by sink".to_owned())
                    }
                    Ok(_) => None,
                    Err(err) => Some(format!("failed to emit receipt record: {err:?}")),
                }
            } else {
                None
            };
            if let Some(reason) = degrade_reason {
                warn_degraded(&reason);
                if let RecorderState::Active(mut active) =
                    std::mem::replace(&mut self.state, RecorderState::Degraded)
                {
                    active.run.release(&mut active.fs);
                }
            }
        }
        #[cfg(not(unix))]
        let _ = (route, record, scrub);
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

#[cfg(unix)]
struct StartPorts {
    fs: parley_vous::NativeFilesystem,
    clock: parley_vous::NativeClock,
    randomness: parley_vous::NativeRandomness,
    streams: SilentStreams,
}

#[cfg(unix)]
fn try_start_recorder(
    root: &DevRoot,
    git: &GitIdentity,
    spec: &SessionSpec<'_>,
) -> Result<ActiveRun, String> {
    root.ensure_exists()?;
    let env = root.environment()?;
    let mut ports = StartPorts {
        fs: parley_vous::NativeFilesystem::default(),
        clock: parley_vous::NativeClock::default(),
        randomness: parley_vous::NativeRandomness,
        streams: SilentStreams,
    };
    let head_spec = HeadSpec {
        command: spec.command,
        selected_checks: spec.selected_checks,
        executed_command: spec.executed_command,
        argv: &spec.argv,
    };
    let inv = derive_invocation_id(&head_spec, git)?;
    let started = bootstrap_parley_run(&mut ports, &env, inv.as_deref())?;
    let head = build_receipt_head(&started, &head_spec, git, inv.as_deref())?;
    let supplied = Supplied::default();
    let mut run = Run::new(started);
    if let Err(err) = run.write_head(
        &mut ports.fs,
        &mut ports.clock,
        &mut ports.streams,
        &head,
        &supplied,
    ) {
        let _ = run.abort(&mut ports.fs);
        return Err(format!("failed to write receipt head: {err:?}"));
    }
    apply_retention(&mut run, &mut ports);

    Ok(ActiveRun {
        fs: ports.fs,
        clock: ports.clock,
        streams: ports.streams,
        run,
    })
}

#[cfg(unix)]
fn bootstrap_parley_run(
    ports: &mut StartPorts,
    env: &super::ports::DevEnvironment,
    inv: Option<&str>,
) -> Result<Started, String> {
    let start_config = StartConfig {
        tool: TOOL_NAME,
        version: env!("CARGO_PKG_VERSION"),
        session: None,
        inv,
        dry_run: false,
        secrets: SecretSet::default(),
        early_failure: None,
    };
    let reserved = reserve_run_with_output(
        &mut ports.fs,
        env,
        &mut ports.clock,
        &mut ports.randomness,
        &mut ports.streams,
        &start_config,
        OutputMode::default(),
    )
    .map_err(|err| format!("failed to reserve Parley-vous receipt: {err:?}"))?;
    reserved
        .bootstrap(
            &mut ports.fs,
            &mut ports.clock,
            &mut ports.streams,
            &start_config,
        )
        .map_err(|err| format!("failed to bootstrap Parley-vous receipt: {err:?}"))
}

#[cfg(unix)]
fn apply_retention(run: &mut Run, ports: &mut StartPorts) {
    if let Some(limit) = NonZeroU64::new(MAX_RETAINED_RECEIPTS) {
        let _ = run.retain(
            &mut ports.fs,
            &mut ports.clock,
            &mut ports.streams,
            &mut ports.randomness,
            Retention::by_count(limit),
        );
    }
    let _ = run.retain_history(
        &mut ports.fs,
        &mut ports.clock,
        &mut ports.streams,
        &mut ports.randomness,
    );
}

fn warn_degraded(reason: &str) {
    let _ = writeln!(
        std::io::stderr(),
        "xtask: dev-history warning: {reason} (continuing without recording)"
    );
}
