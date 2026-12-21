//! The locked Rust parser accepts a wider grammar than CPython 3.11–3.14.
//! After a successful parse, locate v1 exclusions without rewriting any tokens.
//! Delimiters are balanced by construction and bounded by the document cap.
#![deny(clippy::arithmetic_side_effects)]

use std::{ops::Range, str::CharIndices};

pub(super) fn extension(text: &str) -> Option<Range<usize>> {
    let mut cursor = text.char_indices();
    let mut containers = Vec::new();
    let mut previous = None;
    while let Some((start, ch)) = cursor.next() {
        match ch {
            '\u{feff}' if start == 0 => return Some(start..cursor.offset()),
            ' ' | '\t' | '\r' => continue,
            '#' => {
                if containers.last() == Some(&'{') {
                    return Some(start..cursor.offset());
                }
                cursor.find(|(_, c)| *c == '\n');
                continue;
            }
            '\n' if containers.last() == Some(&'{') => return Some(start..cursor.offset()),
            '}' if previous == Some(',') => return Some(start..cursor.offset()),
            '{' | '[' => containers.push(ch),
            '}' | ']' => {
                containers.pop();
            }
            '"' | '\'' => {
                if let Some(span) = quoted(&mut cursor, ch) {
                    return Some(span);
                }
            }
            _ => {}
        }
        previous = Some(ch);
    }
    None
}

// Escape pairs protect a literal backslash. Only basic strings interpret
// escapes. In a multiline string a run of 3–5 quotes ends the string.
fn quoted(cursor: &mut CharIndices<'_>, quote: char) -> Option<Range<usize>> {
    let pair = if quote == '"' { "\"\"" } else { "''" };
    let multiline = cursor.as_str().starts_with(pair);
    if multiline {
        cursor.nth(1);
    }
    while let Some((start, ch)) = cursor.next() {
        if quote == '"' && ch == '\\' {
            if matches!(cursor.next(), Some((_, 'x' | 'e'))) {
                return Some(start..cursor.offset());
            }
        } else if ch == quote {
            if !multiline {
                break;
            }
            if cursor.as_str().starts_with(pair) {
                while cursor.as_str().starts_with(quote) {
                    cursor.next();
                }
                break;
            }
        }
    }
    None
}
