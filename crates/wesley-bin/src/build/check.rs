//! Read-only drift verification for `wesley build --check`.
//!
//! Compares every artifact in a [`StagedBuildPlan`] byte-for-byte against its
//! destination under `workspace_root` without mutating the workspace.

use super::plan::{StagedBuildPlan, workspace_destination};
use crate::error::CliError;
use crate::target::TargetVerifyDiagnostic;
use crate::target_descriptor::push_target_diagnostic;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::ErrorKind;

#[derive(Clone, Copy, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum DriftStatus {
    Missing,
    Modified,
    NotRegularFile,
}

impl DriftStatus {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::Modified => "modified",
            Self::NotRegularFile => "not_regular_file",
        }
    }

    fn diagnostic_code(self) -> &'static str {
        match self {
            Self::Missing => "build.check.missing",
            Self::Modified => "build.check.modified",
            Self::NotRegularFile => "build.check.not_regular_file",
        }
    }

    fn diagnostic_message(self, path: &str) -> String {
        match self {
            Self::Missing => format!("artifact '{path}' is missing on disk"),
            Self::Modified => format!("artifact '{path}' differs from staged build output"),
            Self::NotRegularFile => format!("artifact '{path}' is not a regular file on disk"),
        }
    }
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DriftedArtifact {
    pub(crate) schema_id: String,
    pub(crate) target: String,
    pub(crate) path: String,
    pub(crate) status: DriftStatus,
    pub(crate) expected_sha256: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) actual_sha256: Option<String>,
}

/// Compares every staged artifact against `workspace_root/<artifact.path>`
/// without writing to disk.
pub(crate) fn check_staged_build(
    staged: &StagedBuildPlan,
) -> Result<Vec<DriftedArtifact>, CliError> {
    let mut drifted = Vec::new();
    for artifact in &staged.artifacts {
        let destination = workspace_destination(&staged.workspace_root, &artifact.summary.path);
        let metadata = match fs::symlink_metadata(&destination) {
            Ok(meta) => meta,
            Err(source) if source.kind() == ErrorKind::NotFound => {
                drifted.push(DriftedArtifact {
                    schema_id: artifact.summary.schema_id.clone(),
                    target: artifact.summary.target.clone(),
                    path: artifact.summary.path.clone(),
                    status: DriftStatus::Missing,
                    expected_sha256: artifact.summary.sha256.clone(),
                    actual_sha256: None,
                });
                continue;
            }
            Err(source) => {
                return Err(CliError::Io {
                    label: "workspace build artifact".to_string(),
                    path: destination,
                    source: source.to_string(),
                });
            }
        };

        if !metadata.file_type().is_file() {
            drifted.push(DriftedArtifact {
                schema_id: artifact.summary.schema_id.clone(),
                target: artifact.summary.target.clone(),
                path: artifact.summary.path.clone(),
                status: DriftStatus::NotRegularFile,
                expected_sha256: artifact.summary.sha256.clone(),
                actual_sha256: None,
            });
            continue;
        }

        let actual_bytes = fs::read(&destination).map_err(|source| CliError::Io {
            label: "workspace build artifact".to_string(),
            path: destination,
            source: source.to_string(),
        })?;
        let staged_bytes = artifact.read_bytes()?;
        if actual_bytes != staged_bytes {
            let actual_sha256 = format!("sha256:{}", hex::encode(Sha256::digest(&actual_bytes)));
            drifted.push(DriftedArtifact {
                schema_id: artifact.summary.schema_id.clone(),
                target: artifact.summary.target.clone(),
                path: artifact.summary.path.clone(),
                status: DriftStatus::Modified,
                expected_sha256: artifact.summary.sha256.clone(),
                actual_sha256: Some(actual_sha256),
            });
        }
    }
    Ok(drifted)
}

pub(crate) fn drift_diagnostics(drifted: &[DriftedArtifact]) -> Vec<TargetVerifyDiagnostic> {
    let mut diagnostics = Vec::new();
    for entry in drifted {
        push_target_diagnostic(
            &mut diagnostics,
            entry.status.diagnostic_code(),
            &entry.status.diagnostic_message(&entry.path),
            Some(&entry.path),
        );
    }
    diagnostics
}

pub(crate) fn format_drift_summary(drifted: &[DriftedArtifact]) -> String {
    let mut lines = Vec::with_capacity(drifted.len().saturating_add(1));
    lines.push(format!(
        "Build drift detected in {} artifact(s):",
        drifted.len()
    ));
    for entry in drifted {
        lines.push(format!("  {}: {}", entry.status.label(), entry.path));
    }
    lines.join("\n")
}
