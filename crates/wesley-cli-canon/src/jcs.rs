//! RFC 8785 JSON Canonicalization Scheme (JCS) and domain-separated SHA-256 fingerprint.

use crate::{CanonError, CanonV1, FORMAT_V1, validate_canon};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fmt::Write as _;

/// Serializes a validated [`CanonV1`] artifact to RFC 8785 JCS canonical UTF-8 bytes
/// (no BOM, no trailing newline).
///
/// # Errors
///
/// Returns [`CanonError`] if validation or JCS serialization fails.
///
/// # Panics
///
/// This function does not intentionally panic.
pub fn canonicalize_jcs(canon: &CanonV1) -> Result<Vec<u8>, CanonError> {
    let normalized = validate_canon(canon)?;
    let value = serde_json::to_value(&normalized).map_err(|err| CanonError::InvalidJson {
        detail: err.to_string(),
    })?;
    canonicalize_value_jcs(&value)
}

/// Serializes an arbitrary JSON [`Value`] to RFC 8785 JCS canonical UTF-8 bytes.
///
/// Object keys are sorted by UTF-16 code-unit order per RFC 8785 §3.2.3.
/// Nonfinite numbers and NUL characters are rejected.
///
/// # Errors
///
/// Returns [`CanonError`] if the value contains nonfinite numbers or NUL characters.
///
/// # Panics
///
/// This function does not intentionally panic.
pub fn canonicalize_value_jcs(value: &Value) -> Result<Vec<u8>, CanonError> {
    let mut out = String::new();
    write_jcs_value(value, &mut out, "$")?;
    Ok(out.into_bytes())
}

/// Computes the domain-separated lowercase hex SHA-256 fingerprint of a [`CanonV1`]:
/// `SHA256(UTF8("wesley.cli.canon/v1") || 0x00 || canonical_bytes)`.
///
/// # Errors
///
/// Returns [`CanonError`] if validation or JCS serialization fails.
///
/// # Panics
///
/// This function does not intentionally panic.
pub fn fingerprint_v1(canon: &CanonV1) -> Result<String, CanonError> {
    let canonical = canonicalize_jcs(canon)?;
    let mut hasher = Sha256::new();
    hasher.update(FORMAT_V1.as_bytes());
    hasher.update([0x00]);
    hasher.update(&canonical);
    Ok(hex::encode(hasher.finalize()))
}

fn write_jcs_value(value: &Value, out: &mut String, path: &str) -> Result<(), CanonError> {
    match value {
        Value::Null => {
            out.push_str("null");
            Ok(())
        }
        Value::Bool(b) => {
            out.push_str(if *b { "true" } else { "false" });
            Ok(())
        }
        Value::Number(num) => write_jcs_number(num, out, path),
        Value::String(s) => write_jcs_string(s, out, path),
        Value::Array(items) => {
            out.push('[');
            for (idx, item) in items.iter().enumerate() {
                if idx > 0 {
                    out.push(',');
                }
                write_jcs_value(item, out, &format!("{path}[{idx}]"))?;
            }
            out.push(']');
            Ok(())
        }
        Value::Object(map) => {
            let mut entries: Vec<(&String, &Value)> = map.iter().collect();
            entries.sort_by(|(a, _), (b, _)| a.encode_utf16().cmp(b.encode_utf16()));
            out.push('{');
            for (idx, (key, val)) in entries.into_iter().enumerate() {
                if idx > 0 {
                    out.push(',');
                }
                let child_path = format!("{path}.{key}");
                write_jcs_string(key, out, &child_path)?;
                out.push(':');
                write_jcs_value(val, out, &child_path)?;
            }
            out.push('}');
            Ok(())
        }
    }
}

fn write_jcs_number(
    num: &serde_json::Number,
    out: &mut String,
    path: &str,
) -> Result<(), CanonError> {
    if let Some(i) = num.as_i64() {
        let _ = write!(out, "{i}");
        return Ok(());
    }
    if let Some(u) = num.as_u64() {
        let _ = write!(out, "{u}");
        return Ok(());
    }
    if let Some(f) = num.as_f64() {
        if !f.is_finite() {
            return Err(CanonError::InvalidNumber {
                path: path.to_owned(),
                detail: format!("nonfinite number `{f}`"),
            });
        }
        if f == 0.0 {
            out.push('0');
            return Ok(());
        }
        // In wesley.cli.canon/v1, only exact integer constants are admitted.
        return Err(CanonError::InvalidNumber {
            path: path.to_owned(),
            detail: format!("non-integer number `{f}`"),
        });
    }
    Err(CanonError::InvalidNumber {
        path: path.to_owned(),
        detail: "unsupported JSON number".to_owned(),
    })
}

fn write_jcs_string(s: &str, out: &mut String, path: &str) -> Result<(), CanonError> {
    if s.contains('\0') {
        return Err(CanonError::InvalidString {
            path: path.to_owned(),
            detail: "string contains NUL byte".to_owned(),
        });
    }
    out.push('"');
    for ch in s.chars() {
        match ch {
            '\u{0008}' => out.push_str("\\b"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\u{000C}' => out.push_str("\\f"),
            '\r' => out.push_str("\\r"),
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    Ok(())
}
