//! `wesley.target-response/v1`, `wesley.target-artifact-manifest/v1`, and
//! `wesley.target-diagnostic/v1` decoding and validation.

use crate::target_protocol::TargetProtocolError;
use serde::{Deserialize, Serialize};

/// Wire `apiVersion` for `wesley.target-response/v1`.
pub const TARGET_RESPONSE_API_VERSION: &str = "wesley.target-response/v1";

/// Wire `apiVersion` for `wesley.target-artifact-manifest/v1`.
pub const TARGET_ARTIFACT_MANIFEST_API_VERSION: &str = "wesley.target-artifact-manifest/v1";

/// Frozen wire severity values for `wesley.target-diagnostic/v1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DiagnosticSeverity {
    /// Fatal diagnostic preventing publication.
    Error,
    /// Non-fatal warning diagnostic.
    Warning,
    /// Informational diagnostic.
    Info,
}

/// Frozen wire status values for `wesley.target-response/v1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TargetResponseStatus {
    /// Target execution succeeded and produced an artifact manifest.
    Ok,
    /// Target execution failed; nothing may be published.
    Error,
}

/// Validated `wesley.target-diagnostic/v1` entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetDiagnosticV1 {
    severity: DiagnosticSeverity,
    code: String,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    subject: Option<String>,
}

impl TargetDiagnosticV1 {
    /// Returns the diagnostic severity.
    pub fn severity(&self) -> DiagnosticSeverity {
        self.severity
    }

    /// Returns the dotted machine-readable diagnostic code.
    pub fn code(&self) -> &str {
        &self.code
    }

    /// Returns the human-readable diagnostic message.
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Returns the optional diagnostic subject.
    pub fn subject(&self) -> Option<&str> {
        self.subject.as_deref()
    }
}

/// Validated artifact entry inside `wesley.target-artifact-manifest/v1`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetArtifactV1 {
    path: String,
    kind: String,
    sha256: String,
}

impl TargetArtifactV1 {
    /// Returns the validated workspace-relative artifact path.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Returns the validated artifact kind.
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// Returns the validated `sha256:<64 lowercase hex>` artifact digest.
    pub fn sha256(&self) -> &str {
        &self.sha256
    }
}

/// Validated `wesley.target-artifact-manifest/v1` document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetArtifactManifestV1 {
    api_version: String,
    items: Vec<TargetArtifactV1>,
}

impl TargetArtifactManifestV1 {
    /// Returns the manifest `apiVersion`.
    pub fn api_version(&self) -> &str {
        &self.api_version
    }

    /// Returns the validated artifact entries in declared order.
    pub fn items(&self) -> &[TargetArtifactV1] {
        &self.items
    }
}

/// Validated `wesley.target-response/v1` envelope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetResponseV1 {
    api_version: String,
    request_id: String,
    status: TargetResponseStatus,
    diagnostics: Vec<TargetDiagnosticV1>,
    #[serde(skip_serializing_if = "Option::is_none")]
    artifacts: Option<TargetArtifactManifestV1>,
}

impl TargetResponseV1 {
    /// Returns the response `apiVersion`.
    pub fn api_version(&self) -> &str {
        &self.api_version
    }

    /// Returns the validated response `requestId`.
    pub fn request_id(&self) -> &str {
        &self.request_id
    }

    /// Returns the response status.
    pub fn status(&self) -> TargetResponseStatus {
        self.status
    }

    /// Returns the validated diagnostics in declared order.
    pub fn diagnostics(&self) -> &[TargetDiagnosticV1] {
        &self.diagnostics
    }

    /// Returns the validated artifact manifest when present.
    pub fn artifacts(&self) -> Option<&TargetArtifactManifestV1> {
        self.artifacts.as_ref()
    }
}

/// Parses and validates a standalone `wesley.target-diagnostic/v1` JSON document.
///
/// Allocates in proportion to input size. Performs no I/O.
///
/// # Errors
///
/// Returns [`TargetProtocolError`] if JSON is malformed, contains unknown fields,
/// or violates diagnostic code, message, or subject invariants.
///
/// # Panics
///
/// This function does not intentionally panic.
pub fn parse_and_validate_diagnostic(
    _json: &str,
) -> Result<TargetDiagnosticV1, TargetProtocolError> {
    Err(TargetProtocolError::InvalidField {
        field: "diagnostic",
        reason: "not implemented",
    })
}

/// Parses and validates a standalone `wesley.target-artifact-manifest/v1` JSON document
/// against `allowed_output_dirs`.
///
/// Allocates in proportion to input size. Performs no I/O.
///
/// # Errors
///
/// Returns [`TargetProtocolError`] if JSON is malformed, contains unknown fields,
/// carries an unsupported `apiVersion`, contains unsafe, out-of-scope, or duplicate
/// artifact paths, or has malformed `kind` or `sha256` fields.
///
/// # Panics
///
/// This function does not intentionally panic.
pub fn parse_and_validate_artifact_manifest(
    _json: &str,
    _allowed_output_dirs: &[String],
) -> Result<TargetArtifactManifestV1, TargetProtocolError> {
    Err(TargetProtocolError::InvalidField {
        field: "artifacts",
        reason: "not implemented",
    })
}

/// Parses and validates a `wesley.target-response/v1` JSON document against the
/// expected `request_id` and `allowed_output_dirs`.
///
/// Allocates in proportion to input size. Performs no I/O.
///
/// # Errors
///
/// Returns [`TargetProtocolError`] if JSON is malformed, contains unknown fields,
/// has an unsupported `apiVersion`, mismatches `expected_request_id`, omits `artifacts`
/// when `status == "ok"`, or fails any diagnostic or artifact-manifest check.
///
/// # Panics
///
/// This function does not intentionally panic.
pub fn parse_and_validate_response(
    _json: &str,
    _expected_request_id: &str,
    _allowed_output_dirs: &[String],
) -> Result<TargetResponseV1, TargetProtocolError> {
    Err(TargetProtocolError::InvalidField {
        field: "response",
        reason: "not implemented",
    })
}
