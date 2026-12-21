//! `wesley.target-response/v1`, `wesley.target-artifact-manifest/v1`, and
//! `wesley.target-diagnostic/v1` decoding and validation.

use crate::target_protocol::TargetProtocolError;
use crate::target_protocol::path_safety::{
    is_no_nul_non_empty, is_valid_diagnostic_code, is_valid_sha256_digest, is_within_allowed_dir,
    normalize_workspace_relative_path,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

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

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawDiagnostic {
    severity: DiagnosticSeverity,
    code: String,
    message: String,
    subject: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawArtifact {
    path: String,
    kind: String,
    sha256: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawArtifactManifest {
    api_version: String,
    items: Vec<RawArtifact>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawResponse {
    api_version: String,
    request_id: String,
    status: TargetResponseStatus,
    diagnostics: Vec<RawDiagnostic>,
    artifacts: Option<RawArtifactManifest>,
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
    json: &str,
) -> Result<TargetDiagnosticV1, TargetProtocolError> {
    let raw: RawDiagnostic =
        serde_json::from_str(json).map_err(|source| TargetProtocolError::Json {
            context: "target diagnostic",
            source,
        })?;
    validate_diagnostic(raw)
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
    json: &str,
    allowed_output_dirs: &[String],
) -> Result<TargetArtifactManifestV1, TargetProtocolError> {
    let raw: RawArtifactManifest =
        serde_json::from_str(json).map_err(|source| TargetProtocolError::Json {
            context: "target artifact manifest",
            source,
        })?;
    validate_artifact_manifest(raw, allowed_output_dirs)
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
    json: &str,
    expected_request_id: &str,
    allowed_output_dirs: &[String],
) -> Result<TargetResponseV1, TargetProtocolError> {
    let raw: RawResponse =
        serde_json::from_str(json).map_err(|source| TargetProtocolError::Json {
            context: "target response",
            source,
        })?;

    if raw.api_version != TARGET_RESPONSE_API_VERSION {
        return Err(TargetProtocolError::UnsupportedApiVersion {
            expected: TARGET_RESPONSE_API_VERSION,
            observed: raw.api_version,
        });
    }
    if !is_no_nul_non_empty(&raw.request_id) {
        return Err(TargetProtocolError::InvalidField {
            field: "requestId",
            reason: "must be non-empty and contain no NUL bytes",
        });
    }
    if raw.request_id != expected_request_id {
        return Err(TargetProtocolError::RequestIdMismatch {
            expected: expected_request_id.to_owned(),
            observed: raw.request_id,
        });
    }

    let mut diagnostics = Vec::with_capacity(raw.diagnostics.len());
    for entry in raw.diagnostics {
        diagnostics.push(validate_diagnostic(entry)?);
    }

    let artifacts = match (raw.status, raw.artifacts) {
        (TargetResponseStatus::Ok, None) => {
            return Err(TargetProtocolError::MissingArtifactManifest);
        }
        (_, Some(manifest)) => Some(validate_artifact_manifest(manifest, allowed_output_dirs)?),
        (TargetResponseStatus::Error, None) => None,
    };

    Ok(TargetResponseV1 {
        api_version: raw.api_version,
        request_id: raw.request_id,
        status: raw.status,
        diagnostics,
        artifacts,
    })
}

fn validate_diagnostic(raw: RawDiagnostic) -> Result<TargetDiagnosticV1, TargetProtocolError> {
    if !is_valid_diagnostic_code(&raw.code) {
        return Err(TargetProtocolError::InvalidDiagnosticCode { observed: raw.code });
    }
    if !is_no_nul_non_empty(&raw.message) {
        return Err(TargetProtocolError::InvalidField {
            field: "diagnostic.message",
            reason: "must be non-empty and contain no NUL bytes",
        });
    }
    if let Some(ref subject) = raw.subject
        && !is_no_nul_non_empty(subject)
    {
        return Err(TargetProtocolError::InvalidField {
            field: "diagnostic.subject",
            reason: "must be non-empty and contain no NUL bytes",
        });
    }

    Ok(TargetDiagnosticV1 {
        severity: raw.severity,
        code: raw.code,
        message: raw.message,
        subject: raw.subject,
    })
}

fn validate_artifact_manifest(
    raw: RawArtifactManifest,
    allowed_output_dirs: &[String],
) -> Result<TargetArtifactManifestV1, TargetProtocolError> {
    if raw.api_version != TARGET_ARTIFACT_MANIFEST_API_VERSION {
        return Err(TargetProtocolError::UnsupportedApiVersion {
            expected: TARGET_ARTIFACT_MANIFEST_API_VERSION,
            observed: raw.api_version,
        });
    }

    let normalized_allowed: Vec<Vec<&str>> = allowed_output_dirs
        .iter()
        .filter_map(|dir| normalize_workspace_relative_path(dir))
        .collect();

    let mut seen_paths = BTreeSet::new();
    let mut items = Vec::with_capacity(raw.items.len());
    for entry in raw.items {
        items.push(validate_artifact(
            entry,
            &normalized_allowed,
            &mut seen_paths,
        )?);
    }

    Ok(TargetArtifactManifestV1 {
        api_version: raw.api_version,
        items,
    })
}

fn validate_artifact(
    raw: RawArtifact,
    normalized_allowed: &[Vec<&str>],
    seen_paths: &mut BTreeSet<String>,
) -> Result<TargetArtifactV1, TargetProtocolError> {
    let Some(segments) = normalize_workspace_relative_path(&raw.path) else {
        return Err(TargetProtocolError::UnsafeArtifactPath { path: raw.path });
    };

    let within_allowed = normalized_allowed
        .iter()
        .any(|allowed_dir| is_within_allowed_dir(&segments, allowed_dir));
    if !within_allowed {
        return Err(TargetProtocolError::ArtifactPathOutsideAllowedDirs { path: raw.path });
    }

    let normalized_path = segments.join("/");
    if !seen_paths.insert(normalized_path.clone()) {
        return Err(TargetProtocolError::DuplicateArtifactPath {
            path: normalized_path,
        });
    }

    if !is_no_nul_non_empty(&raw.kind) {
        return Err(TargetProtocolError::InvalidField {
            field: "artifact.kind",
            reason: "must be non-empty and contain no NUL bytes",
        });
    }
    if !is_valid_sha256_digest(&raw.sha256) {
        return Err(TargetProtocolError::InvalidDigestFormat {
            field: "artifact.sha256",
            observed: raw.sha256,
        });
    }

    Ok(TargetArtifactV1 {
        path: raw.path,
        kind: raw.kind,
        sha256: raw.sha256,
    })
}
