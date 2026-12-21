//! Filesystem SHA-256 verification for staged target artifacts.

use crate::target_protocol::{TargetArtifactManifestV1, TargetArtifactV1, TargetProtocolError};
use std::path::{Path, PathBuf};

/// Metadata proving a staged artifact exists as a regular file inside
/// `stagingOutputRoot` with bytes matching its declared `sha256` digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedStagedArtifact {
    artifact_path: String,
    staged_path: PathBuf,
    size_bytes: u64,
    sha256: String,
}

impl VerifiedStagedArtifact {
    /// Returns the workspace-relative artifact path declared in the manifest.
    pub fn artifact_path(&self) -> &str {
        &self.artifact_path
    }

    /// Returns the canonical path to the verified file inside `stagingOutputRoot`.
    pub fn staged_path(&self) -> &Path {
        &self.staged_path
    }

    /// Returns the byte length of the verified file.
    pub fn size_bytes(&self) -> u64 {
        self.size_bytes
    }

    /// Returns the verified `sha256:<64 lowercase hex>` digest.
    pub fn sha256(&self) -> &str {
        &self.sha256
    }
}

/// Verifies a single staged artifact inside `staging_output_root`.
///
/// Performs filesystem I/O to verify that the artifact exists as a regular file
/// without traversing any symlink escaping `staging_output_root`, and streams its
/// bytes to verify its SHA-256 digest matches `artifact.sha256()`.
///
/// # Errors
///
/// Returns [`TargetProtocolError`] if `staging_output_root` is invalid, the artifact
/// is missing, traverses a symlink escaping `staging_output_root`, is not a regular
/// file, fails to read, or has a mismatched SHA-256 digest.
///
/// # Panics
///
/// This function does not intentionally panic.
pub fn verify_staged_artifact(
    _staging_output_root: &Path,
    _artifact: &TargetArtifactV1,
) -> Result<VerifiedStagedArtifact, TargetProtocolError> {
    Err(TargetProtocolError::InvalidField {
        field: "stagingOutputRoot",
        reason: "not implemented",
    })
}

/// Verifies every artifact in `manifest` inside `staging_output_root` in declared order.
///
/// Performs filesystem I/O for each artifact. Allocates one [`VerifiedStagedArtifact`]
/// per manifest entry.
///
/// # Errors
///
/// Returns the first [`TargetProtocolError`] encountered while verifying the manifest.
///
/// # Panics
///
/// This function does not intentionally panic.
pub fn verify_staged_manifest(
    _staging_output_root: &Path,
    _manifest: &TargetArtifactManifestV1,
) -> Result<Vec<VerifiedStagedArtifact>, TargetProtocolError> {
    Err(TargetProtocolError::InvalidField {
        field: "stagingOutputRoot",
        reason: "not implemented",
    })
}
