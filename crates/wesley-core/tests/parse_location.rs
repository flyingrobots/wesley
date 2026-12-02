//! Parse-error line/column through the crate-root `lower_schema_sdl` contract.

use wesley_core::{lower_schema_sdl, WesleyError};

#[test]
fn missing_field_colon_parse_error_keeps_line_and_column() {
    let sdl = "\
type A {
  a: String!
}

type B {
  b: String!
  c String!
}
";
    let error = lower_schema_sdl(sdl).expect_err("missing colon must fail parse");
    match &error {
        WesleyError::ParseError {
            message,
            line,
            column,
        } => {
            assert!(
                message.to_ascii_lowercase().contains("type"),
                "message should mention the missing type: {message}"
            );
            assert_eq!(*line, Some(7));
            assert_eq!(*column, Some(5));
            assert_eq!(error.to_string(), format!("7:5: {message}"));
        }
        other => panic!("expected ParseError, got {other:?}"),
    }
}

#[test]
fn parse_error_column_counts_utf8_characters_not_bytes() {
    // "café" is four Unicode scalar values but five UTF-8 bytes. The missing
    // colon on `y` sits after that string; character counting yields column 51,
    // while a byte counter would report 52.
    let sdl = "type Q { x: String! @deprecated(reason: \"café\") y String! }\n";
    let error = lower_schema_sdl(sdl).expect_err("missing colon must fail parse");
    match &error {
        WesleyError::ParseError { line, column, .. } => {
            assert_eq!(*line, Some(1));
            assert_eq!(*column, Some(51));
        }
        other => panic!("expected ParseError, got {other:?}"),
    }
}

#[test]
fn parse_error_line_advances_past_blank_lines() {
    let sdl = "type Q {\n  ok: String!\n}\n\n\ntype Broken {\n  x String!\n}\n";
    let error = lower_schema_sdl(sdl).expect_err("missing colon must fail parse");
    match &error {
        WesleyError::ParseError { line, column, .. } => {
            assert_eq!(*line, Some(7));
            assert_eq!(*column, Some(5));
        }
        other => panic!("expected ParseError, got {other:?}"),
    }
}
