#![forbid(unsafe_code)]
#![deny(missing_docs, clippy::print_stdout, clippy::print_stderr, clippy::exit)]

//! Versioned GraphQL IR types for Wesley and external targets.
//!
//! Check the document's wire version before consuming its types.
//!
//! ```
//! use wesley_ir::WesleyIR;
//!
//! let schema: WesleyIR = serde_json::from_str(r#"{"version":"1.0.0","types":[]}"#)?;
//! schema.ensure_supported_version().map_err(|error| error.to_string())?;
//! assert!(schema.types.is_empty());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod ir;
mod operation_roots;
mod semantic_ir;
mod version;

pub use ir::{
    DirectiveApplication, DirectiveDefinition, DirectiveLocation, EnumMemberDirectives, Field,
    FieldArgument, Metadata, TypeDefinition, TypeKind, TypeListWrapper, TypeReference, UnitMeta,
    WesleyIR,
};
pub use operation_roots::OperationRoots;
pub use semantic_ir::{
    InvalidSemanticProfileId, SemanticIrV1, SemanticProfileId, SemanticProfileMismatch,
    SemanticShapeError,
};
pub use version::{
    IR_SCHEMA_VERSION, IR_SCHEMA_VERSION_1_0, IR_SCHEMA_VERSION_1_1, UnsupportedIrVersion,
};
