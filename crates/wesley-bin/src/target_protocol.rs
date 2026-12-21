//! Typed codecs, validators, and staged-artifact verification for the
//! `wesley-target-v1` external-target process protocol.
//!
//! This module implements the pure serialization, deserialization, path-safety
//! validation, and staged-file SHA-256 verification contracts defined by:
//!
//! - `schemas/wesley-target-request-v1.schema.json`
//! - `schemas/wesley-target-response-v1.schema.json`
//! - `schemas/wesley-target-artifact-manifest-v1.schema.json`
//! - `schemas/wesley-target-diagnostic-v1.schema.json`
//!
//! # Example
//!
//! ```
//! use wesley_bin::target_protocol::{
//!     TargetCapabilityContextInput, TargetRequestInput, TargetRequestIr,
//!     TargetRequestOperations, TargetRequestSchemaInput, TargetRequestTargetInput,
//!     TargetRequestV1, TargetResponseStatus, parse_and_validate_response,
//! };
//! use wesley_core::{list_schema_operations_sdl, lower_schema_sdl};
//!
//! let sdl = "type Query { hello: String! }";
//! let ir = lower_schema_sdl(sdl)?;
//! let operations = list_schema_operations_sdl(sdl)?;
//!
//! let request = TargetRequestV1::new(TargetRequestInput {
//!     request_id: "req-1".to_owned(),
//!     workspace_root: "/workspace".to_owned(),
//!     schema: TargetRequestSchemaInput::from_ir("hello", "schema.graphql", &ir)?,
//!     ir: TargetRequestIr::from_ir(&ir)?,
//!     operations: TargetRequestOperations::from_operations(&operations)?,
//!     target: TargetRequestTargetInput {
//!         name: "sample".to_owned(),
//!         module: None,
//!         output_dir: "generated/sample".to_owned(),
//!     },
//!     capability_context: TargetCapabilityContextInput {
//!         allowed_output_dirs: vec!["generated/sample".to_owned()],
//!         staging_output_root: "/tmp/staging/req-1".to_owned(),
//!     },
//! })?;
//!
//! let response_json = r#"{
//!     "apiVersion": "wesley.target-response/v1",
//!     "requestId": "req-1",
//!     "status": "error",
//!     "diagnostics": []
//! }"#;
//! let response = parse_and_validate_response(
//!     response_json,
//!     request.request_id(),
//!     request.capability_context().allowed_output_dirs(),
//! )?;
//! assert_eq!(response.status(), TargetResponseStatus::Error);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod error;
mod path_safety;
mod request;
mod response;
mod staging;

pub use error::TargetProtocolError;
pub use request::{
    CapabilityPolicy, TARGET_IR_API_VERSION, TARGET_OPERATIONS_API_VERSION,
    TARGET_REQUEST_API_VERSION, TargetCapabilityContext, TargetCapabilityContextInput,
    TargetRequestInput, TargetRequestIr, TargetRequestOperations, TargetRequestSchema,
    TargetRequestSchemaInput, TargetRequestTarget, TargetRequestTargetInput, TargetRequestV1,
};
pub use response::{
    DiagnosticSeverity, TARGET_ARTIFACT_MANIFEST_API_VERSION, TARGET_RESPONSE_API_VERSION,
    TargetArtifactManifestV1, TargetArtifactV1, TargetDiagnosticV1, TargetResponseStatus,
    TargetResponseV1, parse_and_validate_artifact_manifest, parse_and_validate_diagnostic,
    parse_and_validate_response,
};
pub use staging::{VerifiedStagedArtifact, verify_staged_artifact, verify_staged_manifest};
