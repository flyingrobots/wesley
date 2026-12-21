//! Domain errors for `wesley-target-v1` request/response codecs and staged
//! artifact verification.

use std::fmt;
use std::path::PathBuf;

/// Failure while constructing a `wesley-target-v1` request, validating a target
/// response or artifact manifest, or verifying staged artifact bytes.
#[derive(Debug)]
#[non_exhaustive]
pub enum TargetProtocolError {
    /// Failed to parse or serialize JSON.
    Json {
        /// Human-readable description of the JSON payload being processed.
        context: &'static str,
        /// Underlying `serde_json` error.
        source: serde_json::Error,
    },
    /// Failed to compute a registry hash from a `WesleyIR`.
    Core(wesley_core::WesleyError),
    /// A serialized IR or operation payload was not a JSON object as required by schema.
    ExpectedJsonObject {
        /// Field or payload name expected to be a JSON object.
        field: &'static str,
    },
    /// An envelope carried an unsupported `apiVersion`.
    UnsupportedApiVersion {
        /// Expected protocol `apiVersion`.
        expected: &'static str,
        /// Observed `apiVersion`.
        observed: String,
    },
    /// Response `requestId` did not match the request that produced it.
    RequestIdMismatch {
        /// Expected `requestId`.
        expected: String,
        /// Observed `requestId`.
        observed: String,
    },
    /// A field failed a schema or protocol validation rule.
    InvalidField {
        /// Dotted field path that failed validation.
        field: &'static str,
        /// Concise lowercase reason for the rejection.
        reason: &'static str,
    },
    /// A SHA-256 digest did not match `^sha256:[0-9a-f]{64}$`.
    InvalidDigestFormat {
        /// Field containing the malformed digest.
        field: &'static str,
        /// Observed digest string.
        observed: String,
    },
    /// A diagnostic code did not match `^[a-z][a-z0-9]*(\.[a-z][a-z0-9_]*)+$`.
    InvalidDiagnosticCode {
        /// Observed diagnostic code.
        observed: String,
    },
    /// A response with `status: "ok"` omitted its required `artifacts` manifest.
    MissingArtifactManifest,
    /// Two or more allowed output directories normalized to the same path.
    DuplicateAllowedOutputDir {
        /// Normalized path that appeared more than once.
        path: String,
    },
    /// An artifact path was not a safe workspace-relative path.
    UnsafeArtifactPath {
        /// Observed artifact path.
        path: String,
    },
    /// An artifact path escaped all declared `allowedOutputDirs`.
    ArtifactPathOutsideAllowedDirs {
        /// Observed artifact path.
        path: String,
    },
    /// Two artifact entries targeted the same normalized path (even with different metadata).
    DuplicateArtifactPath {
        /// Normalized artifact path that appeared more than once.
        path: String,
    },
    /// The staging output root did not exist or was not a directory.
    InvalidStagingRoot {
        /// Path of the staging output root.
        path: PathBuf,
        /// Underlying filesystem error, if any.
        source: Option<std::io::Error>,
    },
    /// A declared artifact file was missing from `stagingOutputRoot`.
    StagedArtifactMissing {
        /// Artifact path declared in the manifest.
        artifact_path: String,
    },
    /// A symlink inside `stagingOutputRoot` escaped the staging root.
    StagedArtifactSymlinkEscape {
        /// Artifact path declared in the manifest.
        artifact_path: String,
    },
    /// The staged artifact path existed but was not a regular file.
    StagedArtifactNotRegularFile {
        /// Artifact path declared in the manifest.
        artifact_path: String,
    },
    /// The SHA-256 digest of the staged file bytes did not match `artifact.sha256`.
    ArtifactDigestMismatch {
        /// Artifact path declared in the manifest.
        artifact_path: String,
        /// Expected digest declared in the manifest.
        expected: String,
        /// Actual digest computed from the staged file bytes.
        actual: String,
    },
    /// Unexpected I/O error while reading a staged artifact.
    Io {
        /// Artifact path being verified.
        artifact_path: String,
        /// Underlying filesystem error.
        source: std::io::Error,
    },
}

impl fmt::Display for TargetProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json { context, source } => write!(f, "failed to process {context}: {source}"),
            Self::Core(source) => write!(f, "core lowering or hashing failed: {source}"),
            Self::ExpectedJsonObject { field } => {
                write!(f, "expected JSON object for `{field}`")
            }
            Self::UnsupportedApiVersion { expected, observed } => write!(
                f,
                "unsupported apiVersion `{observed}` (expected `{expected}`)"
            ),
            Self::RequestIdMismatch { expected, observed } => write!(
                f,
                "response requestId `{observed}` does not match expected `{expected}`"
            ),
            Self::InvalidField { field, reason } => write!(f, "invalid `{field}`: {reason}"),
            Self::InvalidDigestFormat { field, observed } => {
                write!(
                    f,
                    "invalid sha256 digest in `{field}`: `{observed}` (expected `sha256:<64 lowercase hex>`)"
                )
            }
            Self::InvalidDiagnosticCode { observed } => {
                write!(f, "invalid diagnostic code `{observed}`")
            }
            Self::MissingArtifactManifest => {
                write!(f, "response with status `ok` must include `artifacts`")
            }
            Self::DuplicateAllowedOutputDir { path } => {
                write!(f, "duplicate allowedOutputDirs entry `{path}`")
            }
            Self::UnsafeArtifactPath { path } => {
                write!(
                    f,
                    "artifact path `{path}` is not a safe workspace-relative path"
                )
            }
            Self::ArtifactPathOutsideAllowedDirs { path } => {
                write!(f, "artifact path `{path}` escapes allowedOutputDirs")
            }
            Self::DuplicateArtifactPath { path } => {
                write!(f, "duplicate artifact path `{path}` in artifact manifest")
            }
            Self::InvalidStagingRoot { path, source } => match source {
                Some(error) => write!(
                    f,
                    "invalid staging output root `{}`: {error}",
                    path.display()
                ),
                None => write!(
                    f,
                    "staging output root `{}` is not a directory",
                    path.display()
                ),
            },
            Self::StagedArtifactMissing { artifact_path } => {
                write!(f, "staged artifact `{artifact_path}` does not exist")
            }
            Self::StagedArtifactSymlinkEscape { artifact_path } => {
                write!(
                    f,
                    "staged artifact `{artifact_path}` traverses a symlink escaping stagingOutputRoot"
                )
            }
            Self::StagedArtifactNotRegularFile { artifact_path } => {
                write!(f, "staged artifact `{artifact_path}` is not a regular file")
            }
            Self::ArtifactDigestMismatch {
                artifact_path,
                expected,
                actual,
            } => write!(
                f,
                "staged artifact `{artifact_path}` sha256 mismatch (expected `{expected}`, actual `{actual}`)"
            ),
            Self::Io {
                artifact_path,
                source,
            } => write!(
                f,
                "failed to read staged artifact `{artifact_path}`: {source}"
            ),
        }
    }
}

impl std::error::Error for TargetProtocolError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json { source, .. } => Some(source),
            Self::Core(source) => Some(source),
            Self::InvalidStagingRoot {
                source: Some(source),
                ..
            } => Some(source),
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}
