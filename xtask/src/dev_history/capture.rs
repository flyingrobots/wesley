//! Bounded diagnostic stream capture with UTF-8 boundary preservation and live failing-test extraction.

use sha2::{Digest, Sha256};
use std::collections::{BTreeSet, VecDeque};
use std::fmt::Write as _;

/// Maximum diagnostic bytes retained in memory per failing check (512 KiB).
const MAX_CAPTURED_BYTES: usize = 512 * 1024;

/// Bytes preserved from the start of output when a check exceeds [`MAX_CAPTURED_BYTES`].
const HEAD_RETENTION_BYTES: usize = 128 * 1024;

/// Bytes preserved from the end of output when a check exceeds [`MAX_CAPTURED_BYTES`].
const TAIL_RETENTION_BYTES: usize = MAX_CAPTURED_BYTES - HEAD_RETENTION_BYTES;

/// Maximum number of failing test identifiers extracted into a single receipt record.
const MAX_FAILING_TESTS: usize = 256;

/// Maximum bytes buffered for one incomplete line during live failing-test extraction.
const MAX_LINE_BYTES: usize = 4 * 1024;

#[derive(Debug, Clone, Copy)]
pub(super) enum OutputStream {
    Stdout,
    Stderr,
}

pub(super) struct FinishedCapture {
    pub(super) captured_text: String,
    pub(super) total_bytes: u64,
    pub(super) stdout_bytes: u64,
    pub(super) stderr_bytes: u64,
    pub(super) truncated: bool,
    pub(super) sha256: String,
    pub(super) failing_tests: Vec<String>,
}

pub(super) struct BoundedCapture {
    hasher: Sha256,
    head: Vec<u8>,
    tail: VecDeque<u8>,
    total_bytes: u64,
    stdout_bytes: u64,
    stderr_bytes: u64,
    truncated: bool,
    failing_tests: FailingTestExtractor,
}

impl BoundedCapture {
    pub(super) fn new() -> Self {
        Self {
            hasher: Sha256::new(),
            head: Vec::new(),
            tail: VecDeque::new(),
            total_bytes: 0,
            stdout_bytes: 0,
            stderr_bytes: 0,
            truncated: false,
            failing_tests: FailingTestExtractor::new(),
        }
    }

    pub(super) fn push(&mut self, stream: OutputStream, bytes: &[u8]) {
        self.hasher.update(bytes);
        self.failing_tests.push(stream, bytes);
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

    pub(super) fn finish(mut self) -> FinishedCapture {
        let digest = self.hasher.finalize();
        let sha256 = encode_hex(&digest);
        let captured_text = if !self.truncated {
            String::from_utf8_lossy(&self.head).into_owned()
        } else {
            let head_valid = trim_trailing_incomplete_utf8(&self.head);
            let tail_valid = trim_leading_utf8_continuations(self.tail.make_contiguous());
            let retained = u64::try_from(head_valid.len().saturating_add(tail_valid.len()))
                .unwrap_or(u64::MAX);
            let omitted = self.total_bytes.saturating_sub(retained);
            let mut text = String::from_utf8_lossy(head_valid).into_owned();
            let _ = write!(
                text,
                "\n... [dev-history truncated {omitted} of {} bytes] ...\n",
                self.total_bytes
            );
            text.push_str(&String::from_utf8_lossy(tail_valid));
            text
        };
        let failing_tests = self.failing_tests.finish();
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

#[derive(Default)]
struct LineAccumulator {
    buf: Vec<u8>,
    overflowed: bool,
}

impl LineAccumulator {
    fn push_byte(&mut self, byte: u8) {
        if self.overflowed {
            return;
        }
        if self.buf.len() < MAX_LINE_BYTES {
            self.buf.push(byte);
        } else {
            self.buf.clear();
            self.overflowed = true;
        }
    }

    fn take_line(&mut self) -> Option<String> {
        let overflowed = self.overflowed;
        self.overflowed = false;
        if overflowed || self.buf.is_empty() {
            self.buf.clear();
            return None;
        }
        let line = String::from_utf8_lossy(&self.buf).into_owned();
        self.buf.clear();
        Some(line)
    }
}

struct FailingTestExtractor {
    stdout: LineAccumulator,
    stderr: LineAccumulator,
    seen: BTreeSet<String>,
    found: Vec<String>,
}

impl FailingTestExtractor {
    fn new() -> Self {
        Self {
            stdout: LineAccumulator::default(),
            stderr: LineAccumulator::default(),
            seen: BTreeSet::new(),
            found: Vec::new(),
        }
    }

    fn push(&mut self, stream: OutputStream, bytes: &[u8]) {
        if self.found.len() >= MAX_FAILING_TESTS {
            return;
        }
        for &byte in bytes {
            let acc = match stream {
                OutputStream::Stdout => &mut self.stdout,
                OutputStream::Stderr => &mut self.stderr,
            };
            if byte == b'\n' {
                if let Some(line) = acc.take_line() {
                    self.consider_line(&line);
                }
            } else {
                acc.push_byte(byte);
            }
        }
    }

    fn finish(mut self) -> Vec<String> {
        if let Some(line) = self.stdout.take_line() {
            self.consider_line(&line);
        }
        if let Some(line) = self.stderr.take_line() {
            self.consider_line(&line);
        }
        self.found
    }

    fn consider_line(&mut self, raw_line: &str) {
        if self.found.len() >= MAX_FAILING_TESTS {
            return;
        }
        let line = raw_line.trim_end_matches('\r').trim();
        let candidate = parse_cargo_test_failure(line)
            .or_else(|| parse_node_test_failure(line))
            .or_else(|| parse_tap_failure(line));
        if let Some(name) = candidate
            && !name.is_empty()
            && self.seen.insert(name.clone())
        {
            self.found.push(name);
        }
    }
}

fn trim_leading_utf8_continuations(bytes: &[u8]) -> &[u8] {
    let skip = bytes
        .iter()
        .take_while(|byte| (**byte & 0xC0) == 0x80)
        .count();
    bytes.get(skip..).unwrap_or_default()
}

fn trim_trailing_incomplete_utf8(bytes: &[u8]) -> &[u8] {
    let len = bytes.len();
    if len == 0 {
        return bytes;
    }
    let mut start = len;
    let mut continuations = 0_usize;
    while start > 0 && continuations < 3 {
        let prev = start.saturating_sub(1);
        let Some(&byte) = bytes.get(prev) else {
            break;
        };
        if (byte & 0xC0) == 0x80 {
            start = prev;
            continuations = continuations.saturating_add(1);
        } else {
            let expected = utf8_sequence_len(byte);
            let actual = continuations.saturating_add(1);
            if expected > actual {
                return bytes.get(..prev).unwrap_or_default();
            }
            return bytes;
        }
    }
    bytes
}

const fn utf8_sequence_len(lead: u8) -> usize {
    if lead < 0x80 {
        1
    } else if (lead & 0xE0) == 0xC0 {
        2
    } else if (lead & 0xF0) == 0xE0 {
        3
    } else if (lead & 0xF8) == 0xF0 {
        4
    } else {
        1
    }
}

fn encode_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().saturating_mul(2));
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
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
