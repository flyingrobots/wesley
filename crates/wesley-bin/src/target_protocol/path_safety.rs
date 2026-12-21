//! Pure path-safety, string, diagnostic-code, and SHA-256 format validators
//! for `wesley-target-v1`.

use std::path::Path;

/// Returns `true` when `value` is non-empty and contains no NUL bytes.
pub(crate) fn is_no_nul_non_empty(value: &str) -> bool {
    !value.is_empty() && !value.contains('\0')
}

/// Returns `true` when `value` satisfies `pathSafeName` in the target protocol schemas.
pub(crate) fn is_path_safe_name(value: &str) -> bool {
    let trimmed = value.trim();
    !trimmed.is_empty()
        && trimmed == value
        && trimmed != "."
        && trimmed != ".."
        && !trimmed.contains("..")
        && !trimmed.contains('/')
        && !trimmed.contains('\\')
        && !trimmed.contains(':')
        && !trimmed.contains('\0')
}

/// Validates a `workspaceRelativePath` and returns its normalized logical segments.
///
/// Rejects empty strings, leading `/`, `..` segments, `\`, `:`, NUL bytes,
/// platform-absolute paths, and dot-only paths (such as `.` or `./.`).
pub(crate) fn normalize_workspace_relative_path(value: &str) -> Option<Vec<&str>> {
    if value.is_empty()
        || value.starts_with('/')
        || value.contains('\\')
        || value.contains(':')
        || value.contains('\0')
        || Path::new(value).is_absolute()
    {
        return None;
    }

    let mut segments = Vec::new();
    for segment in value.split('/') {
        match segment {
            "" | "." => {}
            ".." => return None,
            normal => segments.push(normal),
        }
    }

    if segments.is_empty() {
        return None;
    }

    Some(segments)
}

/// Returns `true` when `artifact_segments` refers to a path strictly inside `allowed_dir_segments`.
pub(crate) fn is_within_allowed_dir(
    artifact_segments: &[&str],
    allowed_dir_segments: &[&str],
) -> bool {
    artifact_segments.len() > allowed_dir_segments.len()
        && artifact_segments.starts_with(allowed_dir_segments)
}

/// Returns `true` when `value` matches `^sha256:[0-9a-f]{64}$`.
pub(crate) fn is_valid_sha256_digest(value: &str) -> bool {
    value.strip_prefix("sha256:").is_some_and(|hex_part| {
        hex_part.len() == 64
            && hex_part
                .bytes()
                .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
    })
}

/// Returns `true` when `value` matches `^[a-z][a-z0-9]*(\.[a-z][a-z0-9_]*)+$`.
pub(crate) fn is_valid_diagnostic_code(value: &str) -> bool {
    let mut parts = value.split('.');
    let Some(first) = parts.next() else {
        return false;
    };
    if !is_first_code_segment(first) {
        return false;
    }

    let mut count = 0_usize;
    for segment in parts {
        if !is_subsequent_code_segment(segment) {
            return false;
        }
        count = count.saturating_add(1);
    }

    count > 0
}

fn is_first_code_segment(segment: &str) -> bool {
    let mut bytes = segment.bytes();
    let Some(head) = bytes.next() else {
        return false;
    };
    head.is_ascii_lowercase()
        && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
}

fn is_subsequent_code_segment(segment: &str) -> bool {
    let mut bytes = segment.bytes();
    let Some(head) = bytes.next() else {
        return false;
    };
    head.is_ascii_lowercase()
        && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
}
