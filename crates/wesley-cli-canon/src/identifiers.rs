//! Lexical identifier, SemVer 2.0.0, and string safety predicates for `cli/v1`.

use crate::CanonError;

pub(crate) fn check_no_nul(path: &str, value: &str) -> Result<(), CanonError> {
    if value.contains('\0') {
        return Err(CanonError::InvalidString {
            path: path.to_owned(),
            detail: "string contains NUL byte".to_owned(),
        });
    }
    Ok(())
}

pub(crate) fn invalid(subject: &str, detail: String) -> CanonError {
    CanonError::InvalidContract {
        subject: subject.to_owned(),
        detail,
    }
}

pub(crate) fn is_segment(s: &str) -> bool {
    let mut chars = s.bytes();
    let Some(first) = chars.next() else {
        return false;
    };
    if !first.is_ascii_lowercase() {
        return false;
    }
    let mut prev_hyphen = false;
    for b in chars {
        if b == b'-' {
            if prev_hyphen {
                return false;
            }
            prev_hyphen = true;
        } else if b.is_ascii_lowercase() || b.is_ascii_digit() {
            prev_hyphen = false;
        } else {
            return false;
        }
    }
    !prev_hyphen
}

pub(crate) fn is_dotted_command_id(s: &str) -> bool {
    !s.is_empty() && s.split('.').all(is_segment)
}

pub(crate) fn is_long_flag(s: &str) -> bool {
    s.strip_prefix("--").is_some_and(is_segment)
}

pub(crate) fn is_short_flag(s: &str) -> bool {
    matches!(s.as_bytes(), [b'-', c] if c.is_ascii_alphabetic())
}

pub(crate) fn is_graphql_name(s: &str) -> bool {
    let mut bytes = s.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    (first == b'_' || first.is_ascii_alphabetic())
        && bytes.all(|b| b == b'_' || b.is_ascii_alphanumeric())
}

pub(crate) fn is_result_id(s: &str) -> bool {
    !s.is_empty()
        && s.split('.').all(|seg| {
            let mut bytes = seg.bytes();
            let Some(first) = bytes.next() else {
                return false;
            };
            first.is_ascii_alphabetic()
                && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        })
}

pub(crate) fn is_strict_semver(s: &str) -> bool {
    let (core_and_pre, build) = match s.split_once('+') {
        Some((left, right)) => (left, Some(right)),
        None => (s, None),
    };
    if let Some(b) = build
        && (b.is_empty()
            || !b.split('.').all(|id| {
                !id.is_empty() && id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
            }))
    {
        return false;
    }
    let (core, pre) = match core_and_pre.split_once('-') {
        Some((left, right)) => (left, Some(right)),
        None => (core_and_pre, None),
    };
    let mut parts = core.split('.');
    let (Some(maj), Some(min), Some(pat), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    if !is_semver_num(maj) || !is_semver_num(min) || !is_semver_num(pat) {
        return false;
    }
    if let Some(p) = pre {
        return !p.is_empty() && p.split('.').all(is_semver_prerelease_id);
    }
    true
}

fn is_semver_num(s: &str) -> bool {
    s == "0" || (!s.is_empty() && !s.starts_with('0') && s.bytes().all(|b| b.is_ascii_digit()))
}

fn is_semver_prerelease_id(s: &str) -> bool {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        return false;
    }
    if s.bytes().all(|b| b.is_ascii_digit()) {
        return is_semver_num(s);
    }
    true
}
