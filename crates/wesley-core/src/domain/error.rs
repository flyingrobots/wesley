//! Domain error types.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Core error types for Wesley.
#[derive(Error, Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum WesleyError {
    /// Error during parsing of GraphQL SDL.
    ///
    /// When line and column are known, [`Display`](std::fmt::Display) is
    /// `{line}:{column}: {message}` so a caller can prefix a path and get a
    /// `path:line:column: message` diagnostic. Without a location it stays
    /// `Parse error: {message}`.
    #[error("{}", format_parse_error(.message, .line, .column))]
    ParseError {
        /// Human-readable error message.
        message: String,
        /// Line number (if available).
        line: Option<u32>,
        /// Column number (if available).
        column: Option<u32>,
    },
    /// Error during lowering from AST to IR.
    #[error("Lowering error: {message} in {area}")]
    LoweringError {
        /// Human-readable error message.
        message: String,
        /// The area of the compiler where the error occurred (e.g. "table", "field").
        area: String,
    },
    /// Error from a resilience policy (e.g. timeout, max retries).
    #[error("Resilience error: {0}")]
    ResilienceError(String),
}

fn format_parse_error(message: &str, line: &Option<u32>, column: &Option<u32>) -> String {
    match (line, column) {
        (Some(line), Some(column)) => format!("{line}:{column}: {message}"),
        _ => format!("Parse error: {message}"),
    }
}

impl WesleyError {
    /// Returns the stable diagnostic contract for this error.
    pub fn diagnostic(&self) -> WesleyDiagnostic {
        match self {
            Self::ParseError {
                message,
                line,
                column,
            } => WesleyDiagnostic {
                code: "WESLEY_PARSE_ERROR".to_string(),
                message: message.clone(),
                severity: "ERROR".to_string(),
                line: *line,
                column: *column,
            },
            Self::LoweringError { message, .. } => WesleyDiagnostic {
                code: "WESLEY_LOWERING_ERROR".to_string(),
                message: message.clone(),
                severity: "ERROR".to_string(),
                line: None,
                column: None,
            },
            Self::ResilienceError(message) => WesleyDiagnostic {
                code: "WESLEY_RESILIENCE_ERROR".to_string(),
                message: message.clone(),
                severity: "ERROR".to_string(),
                line: None,
                column: None,
            },
        }
    }
}

/// A diagnostic message emitted by the compiler.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct WesleyDiagnostic {
    /// Machine-readable error code.
    pub code: String,
    /// Human-readable error message.
    pub message: String,
    /// Severity level (e.g. "ERROR", "WARNING").
    pub severity: String,
    /// Line number (if available).
    pub line: Option<u32>,
    /// Column number (if available).
    pub column: Option<u32>,
}

#[cfg(test)]
mod tests {
    use super::WesleyError;

    #[test]
    fn parse_error_display_includes_line_and_column() {
        let error = WesleyError::ParseError {
            message: "expected a type".to_string(),
            line: Some(7),
            column: Some(5),
        };

        assert_eq!(error.to_string(), "7:5: expected a type");
    }

    #[test]
    fn parse_error_display_without_location_keeps_prefix() {
        let error = WesleyError::ParseError {
            message: "expected a type".to_string(),
            line: None,
            column: None,
        };

        assert_eq!(error.to_string(), "Parse error: expected a type");
    }
}
