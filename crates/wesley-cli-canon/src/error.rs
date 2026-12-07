//! Typed errors for `wesley.cli.canon/v1` decoding, validation, and canonicalization.

use thiserror::Error;

/// Errors returned by `wesley-cli-canon` operations.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CanonError {
    /// Input exceeded the configured byte or nesting limit.
    #[error("input limit exceeded: {detail}")]
    InputLimit {
        /// Description of the exceeded limit.
        detail: String,
    },

    /// JSON syntax or strict structural decoding failed.
    #[error("invalid JSON: {detail}")]
    InvalidJson {
        /// Description of the JSON error.
        detail: String,
    },

    /// A JSON object contained a duplicate key before map conversion.
    #[error("duplicate JSON key `{key}` at path `{path}`")]
    DuplicateJsonKey {
        /// The duplicated key.
        key: String,
        /// The JSON pointer-like path where the duplicate occurred.
        path: String,
    },

    /// A JSON value contained a nonfinite or non-integer number.
    #[error("nonfinite or unsupported JSON number at `{path}`: {detail}")]
    InvalidNumber {
        /// The JSON path where the number appeared.
        path: String,
        /// Description of why the number was rejected.
        detail: String,
    },

    /// A string contained a NUL character or invalid control/scalar sequence.
    #[error("invalid string at `{path}`: {detail}")]
    InvalidString {
        /// The JSON path or field where the string appeared.
        path: String,
        /// Description of the string violation.
        detail: String,
    },

    /// An object contained an unknown field.
    #[error("unknown field `{field}` at `{path}`")]
    UnknownField {
        /// The unexpected field name.
        field: String,
        /// The JSON path of the enclosing object.
        path: String,
    },

    /// The artifact `format` is not `wesley.cli.canon/v1`.
    #[error("unsupported format `{found}`; expected `wesley.cli.canon/v1`")]
    UnsupportedFormat {
        /// The observed `format` value.
        found: String,
    },

    /// The artifact `profile` is not `cli/v1`.
    #[error("unsupported profile `{found}`; expected `cli/v1`")]
    UnsupportedProfile {
        /// The observed `profile` value.
        found: String,
    },

    /// A semantic or structural invariant of `cli/v1` was violated.
    #[error("invalid canon {subject}: {detail}")]
    InvalidContract {
        /// The named subject (command, field, result, type, or tool).
        subject: String,
        /// What was expected vs observed.
        detail: String,
    },

    /// A reference to a result or type did not resolve.
    #[error("unresolved {kind} reference `{reference}` from `{from}`")]
    UnresolvedReference {
        /// The kind of reference (`result`, `enum`, `object`, or `field`).
        kind: String,
        /// The referenced identifier or type name.
        reference: String,
        /// The referring command, result, or type.
        from: String,
    },

    /// An implementation stub was reached before implementation.
    #[error("not implemented: {operation}")]
    NotImplemented {
        /// The unimplemented operation name.
        operation: &'static str,
    },
}
