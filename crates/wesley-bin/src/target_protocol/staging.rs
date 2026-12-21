//! Filesystem SHA-256 verification for staged target artifacts.

use crate::target_protocol::path_safety::normalize_workspace_relative_path;
use crate::target_protocol::{TargetArtifactManifestV1, TargetArtifactV1, TargetProtocolError};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{self, Read};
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
    staging_output_root: &Path,
    artifact: &TargetArtifactV1,
) -> Result<VerifiedStagedArtifact, TargetProtocolError> {
    let canonical_root = canonical_staging_root(staging_output_root)?;
    verify_with_canonical_root(&canonical_root, artifact)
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
    staging_output_root: &Path,
    manifest: &TargetArtifactManifestV1,
) -> Result<Vec<VerifiedStagedArtifact>, TargetProtocolError> {
    let canonical_root = canonical_staging_root(staging_output_root)?;
    let mut verified = Vec::with_capacity(manifest.items().len());
    for artifact in manifest.items() {
        verified.push(verify_with_canonical_root(&canonical_root, artifact)?);
    }
    Ok(verified)
}

fn verify_with_canonical_root(
    canonical_root: &Path,
    artifact: &TargetArtifactV1,
) -> Result<VerifiedStagedArtifact, TargetProtocolError> {
    let canonical_staged = resolve_staged_regular_file(canonical_root, artifact.path())?;
    let (actual_sha256, size_bytes) = hash_staged_file(&canonical_staged, artifact.path())?;

    if actual_sha256 != artifact.sha256() {
        return Err(TargetProtocolError::ArtifactDigestMismatch {
            artifact_path: artifact.path().to_owned(),
            expected: artifact.sha256().to_owned(),
            actual: actual_sha256,
        });
    }

    Ok(VerifiedStagedArtifact {
        artifact_path: artifact.path().to_owned(),
        staged_path: canonical_staged,
        size_bytes,
        sha256: actual_sha256,
    })
}

fn canonical_staging_root(staging_output_root: &Path) -> Result<PathBuf, TargetProtocolError> {
    let canonical_root = fs::canonicalize(staging_output_root).map_err(|source| {
        TargetProtocolError::InvalidStagingRoot {
            path: staging_output_root.to_path_buf(),
            source: Some(source),
        }
    })?;
    if !canonical_root.is_dir() {
        return Err(TargetProtocolError::InvalidStagingRoot {
            path: staging_output_root.to_path_buf(),
            source: None,
        });
    }
    Ok(canonical_root)
}

fn resolve_staged_regular_file(
    canonical_root: &Path,
    artifact_path: &str,
) -> Result<PathBuf, TargetProtocolError> {
    let Some(segments) = normalize_workspace_relative_path(artifact_path) else {
        return Err(TargetProtocolError::UnsafeArtifactPath {
            path: artifact_path.to_owned(),
        });
    };

    let mut current = canonical_root.to_path_buf();
    for (index, segment) in segments.iter().enumerate() {
        current.push(segment);
        let is_leaf = index.saturating_add(1) == segments.len();
        let metadata = fs::symlink_metadata(&current).map_err(|source| {
            if source.kind() == io::ErrorKind::NotFound {
                TargetProtocolError::StagedArtifactMissing {
                    artifact_path: artifact_path.to_owned(),
                }
            } else {
                TargetProtocolError::Io {
                    artifact_path: artifact_path.to_owned(),
                    source,
                }
            }
        })?;

        if metadata.file_type().is_symlink() {
            let resolved = fs::canonicalize(&current).map_err(|_| {
                TargetProtocolError::StagedArtifactSymlinkEscape {
                    artifact_path: artifact_path.to_owned(),
                }
            })?;
            if !resolved.starts_with(canonical_root) {
                return Err(TargetProtocolError::StagedArtifactSymlinkEscape {
                    artifact_path: artifact_path.to_owned(),
                });
            }
            if is_leaf {
                return Err(TargetProtocolError::StagedArtifactNotRegularFile {
                    artifact_path: artifact_path.to_owned(),
                });
            }
        } else if is_leaf && !metadata.is_file() {
            return Err(TargetProtocolError::StagedArtifactNotRegularFile {
                artifact_path: artifact_path.to_owned(),
            });
        }
    }

    let canonical_staged =
        fs::canonicalize(&current).map_err(|source| TargetProtocolError::Io {
            artifact_path: artifact_path.to_owned(),
            source,
        })?;
    if !canonical_staged.starts_with(canonical_root) {
        return Err(TargetProtocolError::StagedArtifactSymlinkEscape {
            artifact_path: artifact_path.to_owned(),
        });
    }

    Ok(canonical_staged)
}

fn hash_staged_file(
    canonical_staged: &Path,
    artifact_path: &str,
) -> Result<(String, u64), TargetProtocolError> {
    let mut file = File::open(canonical_staged).map_err(|source| TargetProtocolError::Io {
        artifact_path: artifact_path.to_owned(),
        source,
    })?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 8192];
    let mut total_bytes: u64 = 0;

    loop {
        let bytes_read = file
            .read(&mut buffer)
            .map_err(|source| TargetProtocolError::Io {
                artifact_path: artifact_path.to_owned(),
                source,
            })?;
        if bytes_read == 0 {
            break;
        }
        let Some(chunk) = buffer.get(..bytes_read) else {
            return Err(TargetProtocolError::Io {
                artifact_path: artifact_path.to_owned(),
                source: io::Error::other("read length exceeded buffer size"),
            });
        };
        hasher.update(chunk);
        let chunk_len = u64::try_from(bytes_read).map_err(|_| TargetProtocolError::Io {
            artifact_path: artifact_path.to_owned(),
            source: io::Error::other("staged artifact byte count overflow"),
        })?;
        total_bytes =
            total_bytes
                .checked_add(chunk_len)
                .ok_or_else(|| TargetProtocolError::Io {
                    artifact_path: artifact_path.to_owned(),
                    source: io::Error::other("staged artifact byte count overflow"),
                })?;
    }

    let digest = format!("sha256:{}", hex::encode(hasher.finalize()));
    Ok((digest, total_bytes))
}
