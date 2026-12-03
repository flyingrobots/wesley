#![deny(clippy::indexing_slicing)]
//! Normalizes manifest path strings and matches rebuild globs against them.

pub(super) fn normalize_path(path: &str) -> String {
    let path = path.trim().replace('\\', "/");
    let is_absolute = path.starts_with('/');
    let is_current = path == "." || path == "./";
    let normalized = path
        .split('/')
        .filter(|segment| !segment.is_empty() && *segment != ".")
        .collect::<Vec<_>>()
        .join("/");

    if normalized.is_empty() {
        if is_absolute {
            "/".to_owned()
        } else if is_current {
            ".".to_owned()
        } else {
            String::new()
        }
    } else if is_absolute {
        format!("/{normalized}")
    } else {
        normalized
    }
}

pub(super) fn glob_matches(pattern: &str, path: &str) -> bool {
    let pattern = normalize_path(pattern);
    let path = normalize_path(path);
    if pattern.is_empty() {
        return false;
    }
    if !pattern.contains('*') && !pattern.contains('?') {
        return pattern == path;
    }

    let pattern_segments = pattern.split('/').collect::<Vec<_>>();
    let path_segments = path.split('/').collect::<Vec<_>>();
    match_glob_segments(&pattern_segments, &path_segments)
}

fn match_glob_segments(pattern: &[&str], path: &[&str]) -> bool {
    match pattern.split_first() {
        None => path.is_empty(),
        Some((&"**", rest)) => {
            match_glob_segments(rest, path)
                || path
                    .split_first()
                    .is_some_and(|(_, tail)| match_glob_segments(pattern, tail))
        }
        Some((segment_pattern, rest)) => {
            if let Some((path_segment, path_rest)) = path.split_first() {
                segment_matches(segment_pattern, path_segment)
                    && match_glob_segments(rest, path_rest)
            } else {
                false
            }
        }
    }
}

fn segment_matches(pattern: &str, value: &str) -> bool {
    let pattern = pattern.as_bytes();
    let value = value.as_bytes();
    let mut pattern_index = 0;
    let mut value_index = 0;
    let mut star_index = None;
    let mut star_value_index = 0;

    while let Some(value_byte) = value.get(value_index) {
        let pattern_byte = pattern.get(pattern_index);
        if pattern_byte == Some(&b'?') || pattern_byte == Some(value_byte) {
            pattern_index += 1;
            value_index += 1;
        } else if pattern.get(pattern_index) == Some(&b'*') {
            star_index = Some(pattern_index);
            star_value_index = value_index;
            pattern_index += 1;
        } else if let Some(star) = star_index {
            pattern_index = star + 1;
            star_value_index += 1;
            value_index = star_value_index;
        } else {
            return false;
        }
    }

    while pattern.get(pattern_index) == Some(&b'*') {
        pattern_index += 1;
    }

    pattern_index == pattern.len()
}
