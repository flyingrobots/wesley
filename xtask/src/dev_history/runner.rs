//! Live-streaming subprocess runner with bounded diagnostic capture and SIGINT flushing.

use crate::{EXIT_FAILURE, Error};
use sha2::{Digest, Sha256};
use std::collections::{BTreeSet, VecDeque};
use std::fmt::Write as _;
use std::io::{self, Write};
use std::process::{ExitStatus, Stdio};
use std::time::{Duration, Instant};
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::Command;
use tokio::sync::mpsc;

/// Maximum diagnostic bytes retained in memory per failing check (512 KiB).
const MAX_CAPTURED_BYTES: usize = 512 * 1024;

/// Bytes preserved from the start of output when a check exceeds [`MAX_CAPTURED_BYTES`].
const HEAD_RETENTION_BYTES: usize = 128 * 1024;

/// Bytes preserved from the end of output when a check exceeds [`MAX_CAPTURED_BYTES`].
const TAIL_RETENTION_BYTES: usize = MAX_CAPTURED_BYTES - HEAD_RETENTION_BYTES;

/// Bounded stream chunk size read per pipe operation.
const READ_CHUNK_BYTES: usize = 8 * 1024;

/// Bounded channel depth between pipe reader tasks and the terminal/capture consumer.
const STREAM_CHANNEL_CAPACITY: usize = 64;

/// Maximum number of failing test identifiers extracted into a single receipt record.
const MAX_FAILING_TESTS: usize = 256;

/// Grace period while draining pipes after an interruption signal.
const INTERRUPT_DRAIN_TIMEOUT: Duration = Duration::from_secs(2);

/// Exit code conventionally used for `SIGINT` (128 + 2).
pub(super) const SIGINT_EXIT_CODE: i32 = 130;

#[derive(Debug, Clone, Copy)]
enum OutputStream {
    Stdout,
    Stderr,
}

/// How the child subprocess terminated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ProcessTermination {
    Exited(i32),
    Signaled(Option<i32>),
    Interrupted,
}

impl ProcessTermination {
    pub(super) const fn is_success(self) -> bool {
        matches!(self, Self::Exited(0))
    }

    pub(super) const fn outcome_label(self) -> &'static str {
        match self {
            Self::Exited(0) => "pass",
            Self::Interrupted => "interrupted",
            Self::Exited(_) | Self::Signaled(_) => "fail",
        }
    }

    pub(super) fn exit_code(self) -> i32 {
        match self {
            Self::Exited(code) => code,
            Self::Interrupted => SIGINT_EXIT_CODE,
            Self::Signaled(Some(signal)) => 128_i32.saturating_add(signal),
            Self::Signaled(None) => i32::from(EXIT_FAILURE),
        }
    }

    pub(super) const fn signal(self) -> Option<i32> {
        match self {
            Self::Signaled(signal) => signal,
            Self::Interrupted => Some(2),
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

struct BoundedCapture {
    hasher: Sha256,
    head: Vec<u8>,
    tail: VecDeque<u8>,
    total_bytes: u64,
    stdout_bytes: u64,
    stderr_bytes: u64,
    truncated: bool,
}

impl BoundedCapture {
    fn new() -> Self {
        Self {
            hasher: Sha256::new(),
            head: Vec::new(),
            tail: VecDeque::new(),
            total_bytes: 0,
            stdout_bytes: 0,
            stderr_bytes: 0,
            truncated: false,
        }
    }

    fn push(&mut self, stream: OutputStream, bytes: &[u8]) {
        self.hasher.update(bytes);
        let len_u64 = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        self.total_bytes = self.total_bytes.saturating_add(len_u64);
        match stream {
            OutputStream::Stdout => {
                self.stdout_bytes = self.stdout_bytes.saturating_add(len_u64);
            }
            OutputStream::Stderr => {
                self.stderr_bytes = self.stderr_bytes.saturating_add(len_u64);
            }
        }

        if !self.truncated {
            let next_len = self.head.len().saturating_add(bytes.len());
            if next_len <= MAX_CAPTURED_BYTES {
                self.head.extend_from_slice(bytes);
                return;
            }
            self.transition_to_head_tail(bytes);
            return;
        }
        self.push_tail(bytes);
    }

    fn transition_to_head_tail(&mut self, incoming: &[u8]) {
        self.truncated = true;
        if self.head.len() > HEAD_RETENTION_BYTES {
            let overflow = self.head.split_off(HEAD_RETENTION_BYTES);
            self.push_tail(&overflow);
        }
        let head_room = HEAD_RETENTION_BYTES.saturating_sub(self.head.len());
        if head_room > 0 {
            let split = head_room.min(incoming.len());
            if let Some(prefix) = incoming.get(..split) {
                self.head.extend_from_slice(prefix);
            }
            if let Some(rest) = incoming.get(split..) {
                self.push_tail(rest);
            }
        } else {
            self.push_tail(incoming);
        }
    }

    fn push_tail(&mut self, bytes: &[u8]) {
        let slice = if bytes.len() > TAIL_RETENTION_BYTES {
            let skip = bytes.len().saturating_sub(TAIL_RETENTION_BYTES);
            bytes.get(skip..).unwrap_or(bytes)
        } else {
            bytes
        };
        let excess = self
            .tail
            .len()
            .saturating_add(slice.len())
            .saturating_sub(TAIL_RETENTION_BYTES);
        for _ in 0..excess {
            let _ = self.tail.pop_front();
        }
        self.tail.extend(slice.iter().copied());
    }

    fn finish(self) -> FinishedCapture {
        let digest = self.hasher.finalize();
        let sha256 = encode_hex(&digest);
        let captured_text = if !self.truncated {
            String::from_utf8_lossy(&self.head).into_owned()
        } else {
            let retained =
                u64::try_from(self.head.len().saturating_add(self.tail.len())).unwrap_or(u64::MAX);
            let omitted = self.total_bytes.saturating_sub(retained);
            let mut text = String::from_utf8_lossy(&self.head).into_owned();
            let _ = write!(
                text,
                "\n... [dev-history truncated {omitted} of {} bytes] ...\n",
                self.total_bytes
            );
            let (first, second) = self.tail.as_slices();
            text.push_str(&String::from_utf8_lossy(first));
            text.push_str(&String::from_utf8_lossy(second));
            text
        };
        let failing_tests = extract_failing_tests(&captured_text);
        FinishedCapture {
            captured_text,
            total_bytes: self.total_bytes,
            stdout_bytes: self.stdout_bytes,
            stderr_bytes: self.stderr_bytes,
            truncated: self.truncated,
            sha256,
            failing_tests,
        }
    }
}

struct FinishedCapture {
    captured_text: String,
    total_bytes: u64,
    stdout_bytes: u64,
    stderr_bytes: u64,
    truncated: bool,
    sha256: String,
    failing_tests: Vec<String>,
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
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|source| Error::Usage(format!("failed to spawn `{label}`: {source}")))?;

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let (tx, mut rx) = mpsc::channel::<(OutputStream, Vec<u8>)>(STREAM_CHANNEL_CAPACITY);

    let mut out_task = tokio::spawn(pump_stream(stdout, OutputStream::Stdout, tx.clone()));
    let mut err_task = tokio::spawn(pump_stream(stderr, OutputStream::Stderr, tx));

    let consumer_task = tokio::spawn(async move {
        let mut capture = BoundedCapture::new();
        while let Some((stream, chunk)) = rx.recv().await {
            write_live(stream, &chunk);
            capture.push(stream, &chunk);
        }
        capture.finish()
    });

    let termination = tokio::select! {
        wait_result = child.wait() => {
            let status = wait_result.map_err(|source| {
                Error::with_source(format!("failed while waiting for `{label}`"), source)
            })?;
            termination_from_status(status)
        }
        signal_result = tokio::signal::ctrl_c() => {
            if signal_result.is_ok() {
                let _ = child.start_kill();
                let _ = tokio::time::timeout(INTERRUPT_DRAIN_TIMEOUT, child.wait()).await;
                ProcessTermination::Interrupted
            } else {
                let status = child.wait().await.map_err(|source| {
                    Error::with_source(format!("failed while waiting for `{label}`"), source)
                })?;
                termination_from_status(status)
            }
        }
    };

    if matches!(termination, ProcessTermination::Interrupted) {
        let deadline = tokio::time::Instant::now() + INTERRUPT_DRAIN_TIMEOUT;
        if tokio::time::timeout_at(deadline, &mut out_task)
            .await
            .is_err()
        {
            out_task.abort();
            let _ = out_task.await;
        }
        if tokio::time::timeout_at(deadline, &mut err_task)
            .await
            .is_err()
        {
            err_task.abort();
            let _ = err_task.await;
        }
    } else {
        let _ = out_task.await;
        let _ = err_task.await;
    }

    let finished = match consumer_task.await {
        Ok(capture) => capture,
        Err(_) => BoundedCapture::new().finish(),
    };

    let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    Ok(RunOutput {
        termination,
        duration_ms,
        captured_text: finished.captured_text,
        total_bytes: finished.total_bytes,
        stdout_bytes: finished.stdout_bytes,
        stderr_bytes: finished.stderr_bytes,
        truncated: finished.truncated,
        sha256: finished.sha256,
        failing_tests: finished.failing_tests,
    })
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

fn encode_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().saturating_mul(2));
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// Extracts failing test identifiers from Rust `cargo test`, Node `node --test`, and TAP/Bats output.
pub(super) fn extract_failing_tests(output: &str) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut found = Vec::new();
    for raw_line in output.lines() {
        let line = raw_line.trim();
        let candidate = parse_cargo_test_failure(line)
            .or_else(|| parse_node_test_failure(line))
            .or_else(|| parse_tap_failure(line));
        if let Some(name) = candidate
            && !name.is_empty()
            && seen.insert(name.clone())
        {
            found.push(name);
            if found.len() >= MAX_FAILING_TESTS {
                break;
            }
        }
    }
    found
}

fn parse_cargo_test_failure(line: &str) -> Option<String> {
    let rest = line.strip_prefix("test ")?;
    let name = rest.strip_suffix(" ... FAILED")?;
    let trimmed = name.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

fn parse_node_test_failure(line: &str) -> Option<String> {
    let rest = line.strip_prefix("✖ ")?;
    let trimmed = rest.trim();
    if trimmed == "failing tests:" || trimmed.is_empty() {
        return None;
    }
    let without_timing = trimmed
        .rsplit_once(" (")
        .filter(|(_, suffix)| suffix.ends_with("ms)"))
        .map_or(trimmed, |(name, _)| name)
        .trim();
    (!without_timing.is_empty()).then(|| without_timing.to_owned())
}

fn parse_tap_failure(line: &str) -> Option<String> {
    let rest = line.strip_prefix("not ok ")?.trim();
    let after_num = rest
        .split_once(char::is_whitespace)
        .map_or(rest, |(_, tail)| tail.trim());
    let cleaned = after_num.strip_prefix("- ").unwrap_or(after_num).trim();
    (!cleaned.is_empty()).then(|| cleaned.to_owned())
}
