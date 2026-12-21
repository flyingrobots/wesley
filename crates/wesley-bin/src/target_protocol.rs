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
