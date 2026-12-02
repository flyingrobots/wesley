#![forbid(unsafe_code)]
#![deny(missing_docs, clippy::print_stdout, clippy::print_stderr, clippy::exit)]

//! Versioned GraphQL IR types for Wesley and external targets.

mod ir;
mod version;

pub use ir::{
    DirectiveDefinition, DirectiveLocation, Field, FieldArgument, Metadata, TypeDefinition,
    TypeKind, TypeListWrapper, TypeReference, UnitMeta, WesleyIR,
};
pub use version::{IR_SCHEMA_VERSION, UnsupportedIrVersion};
