//! Assign one identity to every copy of a record.
use serde_json::{Value, json};
use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) fn time() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

pub(super) fn identity() -> io::Result<String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|e| io::Error::other(e.to_string()))?;
    bytes[..6].copy_from_slice(&time().to_be_bytes()[2..]);
    let mut n = u128::from_be_bytes(bytes);
    const ALPHABET: &[u8] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
    let mut id = [0u8; 26];
    for digit in id.iter_mut().rev() {
        let index = usize::try_from(n & 31).map_err(io::Error::other)?;
        *digit = ALPHABET[index];
        n >>= 5;
    }
    String::from_utf8(id.to_vec()).map_err(io::Error::other)
}

pub(super) fn envelope(run: &str, seq: u64, event: &str, id: &str, mut fields: Value) -> Value {
    fields["event"] = json!(event);
    fields["run"] = json!(run);
    fields["seq"] = json!(seq);
    fields["t"] = json!(time());
    fields["_schema"] = json!({"id":id,"version":"1.0.0"});
    fields
}

pub(super) fn write_json(dst: &mut impl Write, value: &Value) -> io::Result<()> {
    let mut bytes = serde_json::to_vec(value)?;
    bytes.push(b'\n');
    dst.write_all(&bytes)?;
    dst.flush()
}

/// Rust's global stdout/stderr adapters intentionally ignore EBADF. A protocol
/// producer must observe it, even when a caller supplied a read-only descriptor.
#[cfg(unix)]
pub(super) fn stdout() -> io::Result<impl Write> {
    use std::os::fd::AsFd;
    Ok(std::fs::File::from(
        io::stdout().as_fd().try_clone_to_owned()?,
    ))
}
#[cfg(unix)]
pub(super) fn stderr() -> io::Result<impl Write> {
    use std::os::fd::AsFd;
    Ok(std::fs::File::from(
        io::stderr().as_fd().try_clone_to_owned()?,
    ))
}
#[cfg(not(unix))]
pub(super) fn stdout() -> io::Result<impl Write> {
    Ok(io::stdout())
}
#[cfg(not(unix))]
pub(super) fn stderr() -> io::Result<impl Write> {
    Ok(io::stderr())
}
