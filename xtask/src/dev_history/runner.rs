//! Live-streaming subprocess runner with bounded diagnostic capture and signal flushing.

use super::capture::{BoundedCapture, FinishedCapture, OutputStream};
use super::signals::{InterruptGuard, arm_interrupt_guard, pending_signal};
use crate::{EXIT_FAILURE, Error};
use std::io::{self, Write};
use std::process::{ExitStatus, Stdio};
use std::time::{Duration, Instant};
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::{Child, Command};
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

/// Bounded stream chunk size read per pipe operation.
const READ_CHUNK_BYTES: usize = 8 * 1024;

/// Bounded channel depth between pipe reader tasks and the terminal/capture consumer.
const STREAM_CHANNEL_CAPACITY: usize = 64;

/// Grace period while draining pipes after child exit or interruption.
const PIPE_DRAIN_TIMEOUT: Duration = Duration::from_secs(2);

/// How the child subprocess terminated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ProcessTermination {
    Exited(i32),
    Signaled(Option<i32>),
    Interrupted(i32),
}

impl ProcessTermination {
    pub(super) const fn is_success(self) -> bool {
        matches!(self, Self::Exited(0))
    }

    pub(super) const fn outcome_label(self) -> &'static str {
        match self {
            Self::Exited(0) => "pass",
            Self::Interrupted(_) => "interrupted",
            Self::Exited(_) | Self::Signaled(_) => "fail",
        }
    }

    pub(super) fn exit_code(self) -> i32 {
        match self {
            Self::Exited(code) => code,
            Self::Interrupted(signal) | Self::Signaled(Some(signal)) => {
                128_i32.saturating_add(signal)
            }
            Self::Signaled(None) => i32::from(EXIT_FAILURE),
        }
    }

    pub(super) const fn signal(self) -> Option<i32> {
        match self {
            Self::Signaled(signal) => signal,
            Self::Interrupted(signal) => Some(signal),
            Self::Exited(_) => None,
        }
    }
}

/// Observed output and status of a streamed child command.
#[derive(Debug)]
pub(super) struct RunOutput {
    pub(super) termination: ProcessTermination,
    pub(super) duration_ms: u64,
    pub(super) captured_text: String,
    pub(super) total_bytes: u64,
    pub(super) stdout_bytes: u64,
    pub(super) stderr_bytes: u64,
    pub(super) truncated: bool,
    pub(super) sha256: String,
    pub(super) failing_tests: Vec<String>,
}

/// Runs `program` with `args`, streaming stdout and stderr live while recording bounded output.
pub(super) fn run_streaming_command(
    program: &str,
    args: &[&str],
    label: &str,
) -> Result<RunOutput, Error> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()
        .map_err(|source| Error::with_source("failed to start async check runtime", source))?;
    runtime.block_on(run_streaming_async(program, args, label))
}

async fn run_streaming_async(
    program: &str,
    args: &[&str],
    label: &str,
) -> Result<RunOutput, Error> {
    let started = Instant::now();
    let mut interrupt = arm_interrupt_guard();
    if let Some(sig) = pending_signal() {
        return Ok(build_run_output(
            ProcessTermination::Interrupted(sig),
            started,
            BoundedCapture::new().finish(),
        ));
    }

    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|source| Error::Usage(format!("failed to spawn `{label}`: {source}")))?;

    let (tx, mut rx) = mpsc::channel::<(OutputStream, Vec<u8>)>(STREAM_CHANNEL_CAPACITY);
    let mut out_task = tokio::spawn(pump_stream(
        child.stdout.take(),
        OutputStream::Stdout,
        tx.clone(),
    ));
    let mut err_task = tokio::spawn(pump_stream(child.stderr.take(), OutputStream::Stderr, tx));
    let consumer_task = tokio::spawn(async move {
        let mut capture = BoundedCapture::new();
        while let Some((stream, chunk)) = rx.recv().await {
            write_live(stream, &chunk);
            capture.push(stream, &chunk);
        }
        capture.finish()
    });

    let mut termination = await_child_or_interrupt(&mut child, &mut interrupt, label).await?;
    let deadline = tokio::time::Instant::now() + PIPE_DRAIN_TIMEOUT;
    drain_stream_task(deadline, &mut out_task).await;
    drain_stream_task(deadline, &mut err_task).await;
    if !matches!(termination, ProcessTermination::Interrupted(_))
        && let Some(sig) = pending_signal()
    {
        termination = ProcessTermination::Interrupted(sig);
    }

    let finished = match consumer_task.await {
        Ok(capture) => capture,
        Err(_) => BoundedCapture::new().finish(),
    };
    Ok(build_run_output(termination, started, finished))
}

async fn await_child_or_interrupt(
    child: &mut Child,
    interrupt: &mut InterruptGuard,
    label: &str,
) -> Result<ProcessTermination, Error> {
    tokio::select! {
        wait_result = child.wait() => {
            let status = wait_result.map_err(|source| {
                Error::with_source(format!("failed while waiting for `{label}`"), source)
            })?;
            Ok(pending_signal().map_or_else(
                || termination_from_status(status),
                ProcessTermination::Interrupted,
            ))
        }
        signal_result = interrupt.recv() => {
            if let Some(sig) = signal_result {
                let _ = child.start_kill();
                let _ = tokio::time::timeout(PIPE_DRAIN_TIMEOUT, child.wait()).await;
                Ok(ProcessTermination::Interrupted(sig))
            } else {
                let status = child.wait().await.map_err(|source| {
                    Error::with_source(format!("failed while waiting for `{label}`"), source)
                })?;
                Ok(termination_from_status(status))
            }
        }
    }
}

async fn drain_stream_task(deadline: tokio::time::Instant, task: &mut JoinHandle<()>) {
    if tokio::time::timeout_at(deadline, &mut *task).await.is_err() {
        task.abort();
        let _ = task.await;
    }
}

fn build_run_output(
    termination: ProcessTermination,
    started: Instant,
    finished: FinishedCapture,
) -> RunOutput {
    let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    RunOutput {
        termination,
        duration_ms,
        captured_text: finished.captured_text,
        total_bytes: finished.total_bytes,
        stdout_bytes: finished.stdout_bytes,
        stderr_bytes: finished.stderr_bytes,
        truncated: finished.truncated,
        sha256: finished.sha256,
        failing_tests: finished.failing_tests,
    }
}

async fn pump_stream<R>(
    mut reader: Option<R>,
    stream: OutputStream,
    tx: mpsc::Sender<(OutputStream, Vec<u8>)>,
) where
    R: AsyncRead + Unpin,
{
    let Some(pipe) = reader.as_mut() else {
        return;
    };
    let mut buf = vec![0_u8; READ_CHUNK_BYTES];
    loop {
        match pipe.read(&mut buf).await {
            Ok(0) | Err(_) => break,
            Ok(count) => {
                if let Some(slice) = buf.get(..count)
                    && tx.send((stream, slice.to_vec())).await.is_err()
                {
                    break;
                }
            }
        }
    }
}

fn write_live(stream: OutputStream, bytes: &[u8]) {
    match stream {
        OutputStream::Stdout => {
            let mut handle = io::stdout().lock();
            let _ = handle.write_all(bytes);
            let _ = handle.flush();
        }
        OutputStream::Stderr => {
            let mut handle = io::stderr().lock();
            let _ = handle.write_all(bytes);
            let _ = handle.flush();
        }
    }
}

fn termination_from_status(status: ExitStatus) -> ProcessTermination {
    if let Some(code) = status.code() {
        return ProcessTermination::Exited(code);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        ProcessTermination::Signaled(status.signal())
    }
    #[cfg(not(unix))]
    {
        ProcessTermination::Signaled(None)
    }
}
