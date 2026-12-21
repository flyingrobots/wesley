//! Reusable five-stage external-target process executor (`wesley-target-v1`).
//!
//! Stages 1–4 (`execute_external_target`) validate the descriptor, construct the
//! request envelope, spawn the child process under `execution.timeoutMs`, and
//! verify the response and staged artifacts inside an RAII-cleaned staging root.
//! Stage 5 (`StagedTargetExecution::publish`) writes verified bytes atomically
//! into `workspaceRoot`.

use crate::artifact::write_bytes;
use crate::error::CliError;
use crate::target_descriptor::{
    ExternalTargetDescriptor, TargetVerifyDiagnostic, push_target_diagnostic,
    resolve_descriptor_program, validate_external_target_descriptor,
};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use wesley_bin::target_protocol::{
    DiagnosticSeverity, TargetCapabilityContextInput, TargetRequestInput, TargetRequestIr,
    TargetRequestOperations, TargetRequestSchemaInput, TargetRequestTargetInput, TargetRequestV1,
    TargetResponseStatus, TargetResponseV1, VerifiedStagedArtifact, parse_and_validate_response,
    verify_staged_manifest,
};
use wesley_core::{SchemaOperation, WesleyIR, list_schema_operations_sdl, lower_schema_sdl};

const POLL_INTERVAL: Duration = Duration::from_millis(5);
const STDERR_PREVIEW_LIMIT: usize = 512;

pub(crate) struct ExternalTargetRunSpec {
    pub(crate) descriptor_path: PathBuf,
    pub(crate) expected_target_name: Option<String>,
    pub(crate) workspace_root: PathBuf,
    pub(crate) schema_id: String,
    pub(crate) schema_path: String,
    pub(crate) schema_sdl: String,
    pub(crate) output_dir_override: Option<String>,
    pub(crate) target_module: Option<String>,
}

pub(crate) struct StagedTargetExecution {
    _staging_dir: tempfile::TempDir,
    request_id: String,
    target_name: String,
    schema_path: String,
    output_dir: String,
    response: TargetResponseV1,
    verified_artifacts: Vec<VerifiedStagedArtifact>,
}

impl StagedTargetExecution {
    pub(crate) fn request_id(&self) -> &str {
        &self.request_id
    }

    pub(crate) fn target_name(&self) -> &str {
        &self.target_name
    }

    pub(crate) fn schema_path(&self) -> &str {
        &self.schema_path
    }

    pub(crate) fn output_dir(&self) -> &str {
        &self.output_dir
    }

    pub(crate) fn response(&self) -> &TargetResponseV1 {
        &self.response
    }

    pub(crate) fn verified_artifacts(&self) -> &[VerifiedStagedArtifact] {
        &self.verified_artifacts
    }

    /// Stage 5: atomically publishes every verified staged artifact into `workspace_root`.
    pub(crate) fn publish(&self, workspace_root: &Path) -> Result<(), CliError> {
        for verified in &self.verified_artifacts {
            let destination = workspace_destination(workspace_root, verified.artifact_path());
            let bytes = fs::read(verified.staged_path()).map_err(|source| CliError::Io {
                label: "staged target artifact".to_string(),
                path: verified.staged_path().to_path_buf(),
                source: source.to_string(),
            })?;
            write_bytes(&destination, &bytes, "target artifact")?;
        }
        Ok(())
    }
}

pub(crate) struct TargetExecutionFailure {
    pub(crate) request_id: Option<String>,
    pub(crate) target_name: String,
    pub(crate) schema_path: String,
    pub(crate) output_dir: String,
    pub(crate) diagnostics: Vec<TargetVerifyDiagnostic>,
}

struct RunContext {
    request_id: Option<String>,
    target_name: String,
    schema_path: String,
    output_dir: String,
}

impl RunContext {
    fn new(descriptor: &ExternalTargetDescriptor, spec: &ExternalTargetRunSpec) -> Self {
        let output_dir = spec
            .output_dir_override
            .clone()
            .unwrap_or_else(|| descriptor.outputs.default_out_dir.clone());
        Self {
            request_id: None,
            target_name: descriptor.name.clone(),
            schema_path: spec.schema_path.clone(),
            output_dir,
        }
    }

    fn fail(&self, code: &str, message: String, subject: Option<&str>) -> TargetExecutionFailure {
        let mut diagnostics = Vec::new();
        push_target_diagnostic(&mut diagnostics, code, &message, subject);
        self.fail_many(diagnostics)
    }

    fn fail_many(&self, diagnostics: Vec<TargetVerifyDiagnostic>) -> TargetExecutionFailure {
        TargetExecutionFailure {
            request_id: self.request_id.clone(),
            target_name: self.target_name.clone(),
            schema_path: self.schema_path.clone(),
            output_dir: self.output_dir.clone(),
            diagnostics,
        }
    }
}

/// Runs Stages 1–4 of the `wesley-target-v1` execution handshake into an
/// RAII-cleaned staging directory without mutating `workspace_root`.
pub(crate) fn execute_external_target(
    descriptor: &ExternalTargetDescriptor,
    spec: &ExternalTargetRunSpec,
) -> Result<StagedTargetExecution, TargetExecutionFailure> {
    let ctx = RunContext::new(descriptor, spec);
    validate_stage_one(descriptor, spec, &ctx)?;
    let ir = lower_schema_sdl(&spec.schema_sdl)
        .map_err(|err| ctx.fail("compiler.invalid", err.to_string(), Some(&spec.schema_path)))?;
    let operations = list_schema_operations_sdl(&spec.schema_sdl)
        .map_err(|err| ctx.fail("compiler.invalid", err.to_string(), Some(&spec.schema_path)))?;
    execute_external_target_with_ir(descriptor, spec, &ir, &operations)
}

/// Runs Stages 1–4 using pre-lowered IR and operations so multi-target builds
/// lower each schema once.
pub(crate) fn execute_external_target_with_ir(
    descriptor: &ExternalTargetDescriptor,
    spec: &ExternalTargetRunSpec,
    ir: &WesleyIR,
    operations: &[SchemaOperation],
) -> Result<StagedTargetExecution, TargetExecutionFailure> {
    let mut ctx = RunContext::new(descriptor, spec);
    validate_stage_one(descriptor, spec, &ctx)?;

    let (staging_dir, request, request_json) =
        build_stage_two_request(descriptor, spec, ir, operations, &mut ctx)?;
    let stdout_bytes = run_stage_three_process(descriptor, spec, &ctx, &request_json)?;
    validate_stage_four_response(staging_dir, &ctx, &request, stdout_bytes)
}

/// Runs Stages 1–5: validates, executes, verifies staged artifacts, and publishes
/// them atomically into `spec.workspace_root`.
pub(crate) fn run_external_target(
    descriptor: &ExternalTargetDescriptor,
    spec: &ExternalTargetRunSpec,
) -> Result<StagedTargetExecution, TargetExecutionFailure> {
    let staged = execute_external_target(descriptor, spec)?;
    if let Err(error) = staged.publish(&spec.workspace_root) {
        let mut diagnostics = Vec::new();
        push_target_diagnostic(
            &mut diagnostics,
            "target.output.publish_failed",
            &error.to_string(),
            None,
        );
        return Err(TargetExecutionFailure {
            request_id: Some(staged.request_id().to_owned()),
            target_name: staged.target_name().to_owned(),
            schema_path: staged.schema_path().to_owned(),
            output_dir: staged.output_dir().to_owned(),
            diagnostics,
        });
    }
    Ok(staged)
}

fn validate_stage_one(
    descriptor: &ExternalTargetDescriptor,
    spec: &ExternalTargetRunSpec,
    ctx: &RunContext,
) -> Result<(), TargetExecutionFailure> {
    let mut diagnostics = validate_external_target_descriptor(descriptor);
    if let Some(expected) = spec.expected_target_name.as_deref()
        && descriptor.name != expected
    {
        push_target_diagnostic(
            &mut diagnostics,
            "target.name.mismatch",
            &format!(
                "descriptor name `{}` does not match manifest target `{expected}`",
                descriptor.name
            ),
            Some(&descriptor.name),
        );
    }

    if diagnostics.is_empty() {
        Ok(())
    } else {
        Err(ctx.fail_many(diagnostics))
    }
}

fn build_stage_two_request(
    descriptor: &ExternalTargetDescriptor,
    spec: &ExternalTargetRunSpec,
    ir: &WesleyIR,
    operations: &[SchemaOperation],
    ctx: &mut RunContext,
) -> Result<(tempfile::TempDir, TargetRequestV1, String), TargetExecutionFailure> {
    let request_id = generate_request_id()
        .map_err(|err| ctx.fail("target.execution.request_id_failed", err, None))?;
    ctx.request_id = Some(request_id.clone());

    let (staging_dir, staging_root) = create_staging_root(ctx)?;
    let workspace_root = canonical_utf8_path(&spec.workspace_root)
        .map_err(|err| ctx.fail("target.execution.workspace_invalid", err, None))?;

    let schema = TargetRequestSchemaInput::from_ir(&spec.schema_id, &spec.schema_path, ir)
        .map_err(|err| ctx.fail("target.protocol.invalid_request", err.to_string(), None))?;
    let request_ir = TargetRequestIr::from_ir(ir)
        .map_err(|err| ctx.fail("target.protocol.invalid_request", err.to_string(), None))?;
    let request_ops = TargetRequestOperations::from_operations(operations)
        .map_err(|err| ctx.fail("target.protocol.invalid_request", err.to_string(), None))?;

    let request = TargetRequestV1::new(TargetRequestInput {
        request_id,
        workspace_root,
        schema,
        ir: request_ir,
        operations: request_ops,
        target: TargetRequestTargetInput {
            name: descriptor.name.clone(),
            module: spec.target_module.clone(),
            output_dir: ctx.output_dir.clone(),
        },
        capability_context: TargetCapabilityContextInput {
            allowed_output_dirs: vec![ctx.output_dir.clone()],
            staging_output_root: staging_root,
        },
    })
    .map_err(|err| ctx.fail("target.protocol.invalid_request", err.to_string(), None))?;

    let request_json = request
        .to_json_string()
        .map_err(|err| ctx.fail("target.protocol.invalid_request", err.to_string(), None))?;

    Ok((staging_dir, request, request_json))
}

fn create_staging_root(
    ctx: &RunContext,
) -> Result<(tempfile::TempDir, String), TargetExecutionFailure> {
    let staging_dir = tempfile::Builder::new()
        .prefix("wesley-target-staging-")
        .tempdir()
        .map_err(|err| {
            ctx.fail(
                "target.execution.staging_create_failed",
                format!("failed to create staging output directory: {err}"),
                None,
            )
        })?;
    let staging_root = canonical_utf8_path(staging_dir.path())
        .map_err(|err| ctx.fail("target.execution.staging_invalid", err, None))?;
    Ok((staging_dir, staging_root))
}

fn run_stage_three_process(
    descriptor: &ExternalTargetDescriptor,
    spec: &ExternalTargetRunSpec,
    ctx: &RunContext,
    request_json: &str,
) -> Result<Vec<u8>, TargetExecutionFailure> {
    let program_path =
        resolve_descriptor_program(&spec.descriptor_path, descriptor).map_err(|err| {
            ctx.fail(
                "target.execution.spawn_failed",
                err,
                Some(&descriptor.command.program),
            )
        })?;

    let mut child = Command::new(&program_path)
        .args(&descriptor.command.args)
        .current_dir(&spec.workspace_root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| {
            ctx.fail(
                "target.execution.spawn_failed",
                format!(
                    "failed to spawn target command `{}`: {err}",
                    program_path.display()
                ),
                Some(&descriptor.command.program),
            )
        })?;

    let stdin_handle = spawn_stdin_writer(child.stdin.take(), request_json.as_bytes().to_vec());
    let stdout_handle = spawn_pipe_reader(child.stdout.take());
    let stderr_handle = spawn_pipe_reader(child.stderr.take());

    let timeout = Duration::from_millis(descriptor.execution.timeout_ms);
    let wait_outcome = wait_with_timeout(&mut child, timeout);

    match wait_outcome {
        WaitOutcome::Exited(status) => {
            let _ = stdin_handle.join();
            let stdout_bytes = stdout_handle.join().unwrap_or_default();
            let stderr_bytes = stderr_handle.join().unwrap_or_default();
            if status.success() {
                Ok(stdout_bytes)
            } else {
                Err(ctx.fail(
                    "target.execution.nonzero_exit",
                    format_nonzero_exit_message(&descriptor.name, status, &stderr_bytes),
                    Some(&descriptor.name),
                ))
            }
        }
        WaitOutcome::TimedOut => Err(ctx.fail(
            "target.execution.timeout",
            format!(
                "target `{}` exceeded timeout of {} ms and was terminated",
                descriptor.name, descriptor.execution.timeout_ms
            ),
            Some(&descriptor.name),
        )),
        WaitOutcome::WaitFailed(err) => Err(ctx.fail(
            "target.execution.wait_failed",
            format!("failed waiting on target `{}`: {err}", descriptor.name),
            Some(&descriptor.name),
        )),
    }
}

fn validate_stage_four_response(
    staging_dir: tempfile::TempDir,
    ctx: &RunContext,
    request: &TargetRequestV1,
    stdout_bytes: Vec<u8>,
) -> Result<StagedTargetExecution, TargetExecutionFailure> {
    let stdout_text = String::from_utf8(stdout_bytes).map_err(|err| {
        ctx.fail(
            "target.protocol.invalid_response",
            format!("target stdout was not valid UTF-8: {err}"),
            Some(&ctx.target_name),
        )
    })?;

    let response = parse_and_validate_response(
        &stdout_text,
        request.request_id(),
        request.capability_context().allowed_output_dirs(),
    )
    .map_err(|err| {
        ctx.fail(
            "target.protocol.invalid_response",
            err.to_string(),
            Some(&ctx.target_name),
        )
    })?;

    if response.status() == TargetResponseStatus::Error {
        return Err(forward_reported_errors(ctx, &response));
    }

    let Some(manifest) = response.artifacts() else {
        return Err(ctx.fail(
            "target.protocol.invalid_response",
            "response with status `ok` omitted required `artifacts` manifest".to_owned(),
            Some(&ctx.target_name),
        ));
    };

    let verified_artifacts =
        verify_staged_manifest(staging_dir.path(), manifest).map_err(|err| {
            ctx.fail(
                "target.protocol.staging_invalid",
                err.to_string(),
                Some(&ctx.target_name),
            )
        })?;

    Ok(StagedTargetExecution {
        _staging_dir: staging_dir,
        request_id: request.request_id().to_owned(),
        target_name: ctx.target_name.clone(),
        schema_path: ctx.schema_path.clone(),
        output_dir: ctx.output_dir.clone(),
        response,
        verified_artifacts,
    })
}

fn forward_reported_errors(
    ctx: &RunContext,
    response: &TargetResponseV1,
) -> TargetExecutionFailure {
    let mut diagnostics = response
        .diagnostics()
        .iter()
        .map(|entry| TargetVerifyDiagnostic {
            severity: severity_as_str(entry.severity()).to_owned(),
            code: entry.code().to_owned(),
            message: entry.message().to_owned(),
            subject: entry.subject().map(ToOwned::to_owned),
        })
        .collect::<Vec<_>>();
    if diagnostics.is_empty() {
        push_target_diagnostic(
            &mut diagnostics,
            "target.execution.reported_error",
            "target reported status `error` without diagnostics",
            Some(&ctx.target_name),
        );
    }
    ctx.fail_many(diagnostics)
}

enum WaitOutcome {
    Exited(ExitStatus),
    TimedOut,
    WaitFailed(std::io::Error),
}

fn wait_with_timeout(child: &mut Child, timeout: Duration) -> WaitOutcome {
    let deadline = Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return WaitOutcome::Exited(status),
            Ok(None) => {
                let now = Instant::now();
                if now >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return WaitOutcome::TimedOut;
                }
                let remaining = deadline.saturating_duration_since(now);
                thread::sleep(remaining.min(POLL_INTERVAL));
            }
            Err(err) => {
                let _ = child.kill();
                let _ = child.wait();
                return WaitOutcome::WaitFailed(err);
            }
        }
    }
}

fn spawn_stdin_writer(
    stdin: Option<std::process::ChildStdin>,
    payload: Vec<u8>,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        if let Some(mut pipe) = stdin {
            let _ = pipe.write_all(&payload);
            let _ = pipe.flush();
        }
    })
}

fn spawn_pipe_reader<R: Read + Send + 'static>(pipe: Option<R>) -> thread::JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(mut reader) = pipe {
            let _ = reader.read_to_end(&mut bytes);
        }
        bytes
    })
}

fn format_nonzero_exit_message(target: &str, status: ExitStatus, stderr_bytes: &[u8]) -> String {
    let base = match status.code() {
        Some(code) => format!("target `{target}` exited with status {code}"),
        None => format!("target `{target}` was terminated by signal"),
    };
    let preview = String::from_utf8_lossy(stderr_bytes);
    let trimmed = preview.trim();
    if trimmed.is_empty() {
        base
    } else {
        let snippet: String = trimmed.chars().take(STDERR_PREVIEW_LIMIT).collect();
        format!("{base}: {snippet}")
    }
}

fn severity_as_str(severity: DiagnosticSeverity) -> &'static str {
    match severity {
        DiagnosticSeverity::Error => "error",
        DiagnosticSeverity::Warning => "warning",
        DiagnosticSeverity::Info => "info",
    }
}

fn workspace_destination(workspace_root: &Path, artifact_path: &str) -> PathBuf {
    let mut path = workspace_root.to_path_buf();
    for segment in artifact_path.split('/') {
        if !segment.is_empty() && segment != "." {
            path.push(segment);
        }
    }
    path
}

fn canonical_utf8_path(path: &Path) -> Result<String, String> {
    let canonical = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    canonical
        .to_str()
        .map(ToOwned::to_owned)
        .ok_or_else(|| format!("path `{}` is not valid UTF-8", canonical.display()))
}

fn generate_request_id() -> Result<String, String> {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).map_err(|err| format!("failed to generate requestId: {err}"))?;
    Ok(format!("req-{}", hex::encode(bytes)))
}
