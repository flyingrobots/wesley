//! Domain models and core logic.

pub mod capability;
pub mod error;
pub mod extension_generation;
pub mod ir;
pub(crate) mod normalized_literal;
pub(crate) mod normalized_schema_definition;
pub(crate) mod normalized_sdl;
pub mod operation;
pub mod operation_artifact;
pub mod project_manifest;
pub mod schema_delta;
pub mod schema_directive;
