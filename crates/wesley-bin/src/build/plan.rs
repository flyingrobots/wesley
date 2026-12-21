//! Reusable Stages 1–4 build planner and Stage 5 publisher.
//!
//! Lowers each selected schema once, executes built-in emitters and external
//! targets into staging, verifies zero cross-target output path collisions, and
//! exposes [`StagedBuildPlan::publish`] for prevalidated, per-file atomic
//! publication (and staged bytes for `wesley build --check`).

use super::resolve::{
    BuildFilter, PreparedTarget, manifest_workspace_root, normalize_workspace_path,
    prevalidate_selected_targets, resolve_selected_matrix,
};
use crate::artifact::write_bytes;
use crate::config::{load_manifest_from_options, resolve_manifest_relative_path};
use crate::error::{CliError, at_input_path};
use crate::parley::Output;
use crate::target::TargetVerifyDiagnostic;
use crate::target_descriptor::{is_path_safe_name, push_target_diagnostic};
use crate::target_executor::{
    ExternalTargetRunSpec, StagedTargetExecution, execute_external_target_with_ir,
};
use crate::{ParsedOptions, read_file};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use wesley_core::{
    ResolvedSchemaPath, SchemaOperation, WesleyIR, compute_registry_hash,
    list_schema_operations_sdl, lower_schema_sdl,
};

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BuiltSchemaSummary {
    pub(crate) id: String,
    pub(crate) path: String,
    pub(crate) hash: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BuiltTargetSummary {
    pub(crate) schema_id: String,
    pub(crate) schema_path: String,
    pub(crate) target: String,
    pub(crate) kind: &'static str,
    pub(crate) output_dir: String,
    pub(crate) artifact_count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) request_id: Option<String>,
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BuildArtifactSummary {
    pub(crate) schema_id: String,
    pub(crate) target: String,
    pub(crate) path: String,
    pub(crate) kind: String,
    pub(crate) sha256: String,
}

pub(crate) enum StagedContent {
    Bytes(Vec<u8>),
    File(PathBuf),
}

pub(crate) struct StagedBuildArtifact {
    pub(crate) summary: BuildArtifactSummary,
    content: StagedContent,
}

impl StagedBuildArtifact {
    pub(crate) fn read_bytes(&self) -> Result<Vec<u8>, CliError> {
        match &self.content {
            StagedContent::Bytes(bytes) => Ok(bytes.clone()),
            StagedContent::File(path) => fs::read(path).map_err(|source| CliError::Io {
                label: "staged build artifact".to_string(),
                path: path.clone(),
                source: source.to_string(),
            }),
        }
    }
}

pub(crate) struct StagedBuildPlan {
    pub(crate) manifest_path: String,
    pub(crate) workspace_root: PathBuf,
    pub(crate) schemas: Vec<BuiltSchemaSummary>,
    pub(crate) targets: Vec<BuiltTargetSummary>,
    pub(crate) artifacts: Vec<StagedBuildArtifact>,
    _external_stages: Vec<StagedTargetExecution>,
}

impl StagedBuildPlan {
    /// Stage 5: atomically publishes every staged artifact into `workspace_root`.
    pub(crate) fn publish(&self) -> Result<(), CliError> {
        for artifact in &self.artifacts {
            let destination = workspace_destination(&self.workspace_root, &artifact.summary.path);
            let bytes = artifact.read_bytes()?;
            write_bytes(&destination, &bytes, "build artifact")?;
        }
        Ok(())
    }
}

pub(crate) struct BuildPlanFailure {
    pub(crate) manifest_path: String,
    pub(crate) diagnostics: Vec<TargetVerifyDiagnostic>,
}

struct LoweredSchema {
    id: String,
    path: String,
    hash: String,
    ir: WesleyIR,
    operations: Vec<SchemaOperation>,
}

/// Runs Stages 1–4 of `wesley build` without mutating the workspace.
pub(crate) fn stage_build(
    output: &mut Output,
    config_path: Option<PathBuf>,
    filter: &BuildFilter,
) -> Result<Result<StagedBuildPlan, BuildPlanFailure>, CliError> {
    let options = ParsedOptions {
        config: config_path,
        ..Default::default()
    };
    let (manifest_path, manifest) = load_manifest_from_options(output, &options)?;
    let manifest_display = manifest_path.display().to_string();
    let workspace_root = manifest_workspace_root(&manifest_path)?;

    let matrix = resolve_selected_matrix(&manifest_path, &manifest, filter)?;
    let prepared_targets =
        match prevalidate_selected_targets(output, &manifest_path, &manifest, &matrix)? {
            Ok(targets) => targets,
            Err(diagnostics) => {
                return Ok(Err(BuildPlanFailure {
                    manifest_path: manifest_display,
                    diagnostics,
                }));
            }
        };

    let lowered_schemas = lower_unique_schemas(output, &manifest_path, &matrix)?;
    execute_staged_matrix(
        manifest_display,
        workspace_root,
        &matrix,
        &prepared_targets,
        &lowered_schemas,
    )
}

fn lower_unique_schemas(
    output: &mut Output,
    manifest_path: &Path,
    matrix: &[(ResolvedSchemaPath, String)],
) -> Result<BTreeMap<String, LoweredSchema>, CliError> {
    let mut lowered = BTreeMap::new();
    for (schema, _) in matrix {
        if lowered.contains_key(&schema.id) {
            continue;
        }
        if !is_path_safe_name(&schema.id) {
            return Err(CliError::usage(format!(
                "schema id '{}' must be non-empty and path-safe",
                schema.id
            )));
        }
        let resolved_path = resolve_manifest_relative_path(manifest_path, &schema.path);
        let sdl = read_file(output, &resolved_path, "schema")?;
        let ir = lower_schema_sdl(&sdl).map_err(|error| at_input_path(&resolved_path, error))?;
        let hash = format!("sha256:{}", compute_registry_hash(&ir)?);
        let operations = list_schema_operations_sdl(&sdl)
            .map_err(|error| at_input_path(&resolved_path, error))?;
        lowered.insert(
            schema.id.clone(),
            LoweredSchema {
                id: schema.id.clone(),
                path: normalize_workspace_path(&schema.path),
                hash,
                ir,
                operations,
            },
        );
    }
    Ok(lowered)
}

fn execute_staged_matrix(
    manifest_path: String,
    workspace_root: PathBuf,
    matrix: &[(ResolvedSchemaPath, String)],
    prepared_targets: &BTreeMap<String, PreparedTarget>,
    lowered_schemas: &BTreeMap<String, LoweredSchema>,
) -> Result<Result<StagedBuildPlan, BuildPlanFailure>, CliError> {
    let mut schema_summaries = Vec::new();
    let mut seen_schema_ids = BTreeSet::new();
    let mut target_summaries = Vec::new();
    let mut artifacts = Vec::new();
    let mut external_stages = Vec::new();

    for (schema, target_name) in matrix {
        let Some(lowered) = lowered_schemas.get(&schema.id) else {
            continue;
        };
        if seen_schema_ids.insert(lowered.id.clone()) {
            schema_summaries.push(BuiltSchemaSummary {
                id: lowered.id.clone(),
                path: lowered.path.clone(),
                hash: lowered.hash.clone(),
            });
        }
        let Some(prepared) = prepared_targets.get(target_name) else {
            continue;
        };

        match prepared {
            PreparedTarget::Builtin {
                emitter,
                output_dir,
            } => {
                let (artifact, summary) =
                    stage_builtin_target(*emitter, output_dir, target_name, lowered);
                artifacts.push(artifact);
                target_summaries.push(summary);
            }
            PreparedTarget::External {
                descriptor_path,
                descriptor,
                output_dir,
                module,
            } => {
                let spec = ExternalTargetRunSpec {
                    descriptor_path: descriptor_path.clone(),
                    expected_target_name: Some(target_name.clone()),
                    workspace_root: workspace_root.clone(),
                    schema_id: lowered.id.clone(),
                    schema_path: lowered.path.clone(),
                    schema_sdl: String::new(),
                    output_dir_override: output_dir.clone(),
                    target_module: module.clone(),
                };
                match execute_external_target_with_ir(
                    descriptor,
                    &spec,
                    &lowered.ir,
                    &lowered.operations,
                ) {
                    Ok(staged) => {
                        collect_external_artifacts(
                            &staged,
                            lowered,
                            target_name,
                            &mut artifacts,
                            &mut target_summaries,
                        );
                        external_stages.push(staged);
                    }
                    Err(failure) => {
                        return Ok(Err(BuildPlanFailure {
                            manifest_path,
                            diagnostics: failure.diagnostics,
                        }));
                    }
                }
            }
        }
    }

    let collision_diagnostics = detect_output_collisions(&artifacts);
    if !collision_diagnostics.is_empty() {
        return Ok(Err(BuildPlanFailure {
            manifest_path,
            diagnostics: collision_diagnostics,
        }));
    }

    Ok(Ok(StagedBuildPlan {
        manifest_path,
        workspace_root,
        schemas: schema_summaries,
        targets: target_summaries,
        artifacts,
        _external_stages: external_stages,
    }))
}

fn stage_builtin_target(
    emitter: super::resolve::BuiltinEmitter,
    output_dir: &str,
    target_name: &str,
    lowered: &LoweredSchema,
) -> (StagedBuildArtifact, BuiltTargetSummary) {
    let bytes = emitter.emit(&lowered.ir, &lowered.operations).into_bytes();
    let digest = format!("sha256:{}", hex::encode(Sha256::digest(&bytes)));
    let normalized_dir = normalize_workspace_path(output_dir);
    let path = format!("{normalized_dir}/{}.{}", lowered.id, emitter.extension());
    let artifact = StagedBuildArtifact {
        summary: BuildArtifactSummary {
            schema_id: lowered.id.clone(),
            target: target_name.to_owned(),
            path,
            kind: emitter.kind().to_owned(),
            sha256: digest,
        },
        content: StagedContent::Bytes(bytes),
    };
    let summary = BuiltTargetSummary {
        schema_id: lowered.id.clone(),
        schema_path: lowered.path.clone(),
        target: target_name.to_owned(),
        kind: "builtin",
        output_dir: normalized_dir,
        artifact_count: 1,
        request_id: None,
    };
    (artifact, summary)
}

fn collect_external_artifacts(
    staged: &StagedTargetExecution,
    lowered: &LoweredSchema,
    target_name: &str,
    artifacts: &mut Vec<StagedBuildArtifact>,
    target_summaries: &mut Vec<BuiltTargetSummary>,
) {
    let kinds_by_path: BTreeMap<&str, &str> = staged
        .response()
        .artifacts()
        .map(|manifest| {
            manifest
                .items()
                .iter()
                .map(|item| (item.path(), item.kind()))
                .collect()
        })
        .unwrap_or_default();
    let count = staged.verified_artifacts().len();
    for verified in staged.verified_artifacts() {
        let normalized = normalize_workspace_path(verified.artifact_path());
        let kind = kinds_by_path
            .get(verified.artifact_path())
            .copied()
            .unwrap_or("artifact")
            .to_owned();
        artifacts.push(StagedBuildArtifact {
            summary: BuildArtifactSummary {
                schema_id: lowered.id.clone(),
                target: target_name.to_owned(),
                path: normalized,
                kind,
                sha256: verified.sha256().to_owned(),
            },
            content: StagedContent::File(verified.staged_path().to_path_buf()),
        });
    }
    target_summaries.push(BuiltTargetSummary {
        schema_id: lowered.id.clone(),
        schema_path: lowered.path.clone(),
        target: target_name.to_owned(),
        kind: "external",
        output_dir: normalize_workspace_path(staged.output_dir()),
        artifact_count: count,
        request_id: Some(staged.request_id().to_owned()),
    });
}

fn detect_output_collisions(artifacts: &[StagedBuildArtifact]) -> Vec<TargetVerifyDiagnostic> {
    let mut owners: BTreeMap<&str, (&str, &str)> = BTreeMap::new();
    let mut diagnostics = Vec::new();
    for artifact in artifacts {
        let path = artifact.summary.path.as_str();
        let owner = (
            artifact.summary.schema_id.as_str(),
            artifact.summary.target.as_str(),
        );
        if let Some((first_schema, first_target)) = owners.get(path) {
            push_target_diagnostic(
                &mut diagnostics,
                "build.output.collision",
                &format!(
                    "output path '{path}' is emitted by both '{first_schema}:{first_target}' and '{}:{}'",
                    owner.0, owner.1
                ),
                Some(path),
            );
        } else {
            owners.insert(path, owner);
        }
    }
    diagnostics
}

pub(super) fn workspace_destination(workspace_root: &Path, artifact_path: &str) -> PathBuf {
    let mut path = workspace_root.to_path_buf();
    for segment in artifact_path.split('/') {
        if !segment.is_empty() && segment != "." {
            path.push(segment);
        }
    }
    path
}
