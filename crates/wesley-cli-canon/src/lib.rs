//! `wesley.cli.canon/v1` wire model, strict decoder, validator, RFC 8785 JCS
//! canonicalizer, and domain-separated SHA-256 fingerprint.
//!
//! Implements RFC 0001 §5 and ADR 0001 Gate G1.
//!
//! # Example
//!
//! ```
//! use wesley_cli_canon::{decode_strict_json, fingerprint_v1};
//!
//! let json = include_str!("../../../test/fixtures/cli-canon/qw.canon.json");
//! let canon = decode_strict_json(json).expect("valid qw canon fixture");
//! let digest = fingerprint_v1(&canon).expect("fingerprint");
//! assert_eq!(digest.len(), 64);
//! ```

#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout,
    clippy::print_stderr
)]

mod canon;
mod command_fields;
mod decoder;
mod error;
mod identifiers;
mod jcs;
mod type_graph;
mod validator;

pub use canon::{
    ArgType, ArgTypeKind, CanonV1, CommandSpec, EnumDef, EnumValueDef, ExclusiveGroupSpec,
    FORMAT_V1, FlagDefault, FlagSpec, ObjectDef, ObjectFieldDef, PROFILE_V1, PositionalSpec,
    ResultRef, ResultSpec, ScalarKind, ToolSpec, TypeDef, TypeRef,
};
pub use decoder::decode_strict_json;
pub use error::CanonError;
pub use jcs::{canonicalize_jcs, canonicalize_value_jcs, fingerprint_v1};
pub use validator::validate_canon;
