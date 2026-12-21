//! Inspect project manifests and select changed schemas.

use crate::error::CliError;
use crate::help::print_config_help;
use crate::parley::Output;
use crate::target::{TargetVerifyDiagnostic, load_and_validate_target_descriptor};
use crate::{
    EXIT_FAILURE, EXIT_OK, ParsedOptions, command_and_args, parse_options, read_file, wants_help,
};
use std::collections::BTreeMap;
use std::env;
use std::path::{Component, Path, PathBuf};
use wesley_core::{
    DetailedSchemaPathConfig, ProjectManifest, ResolvedSchemaPath, SchemaPathConfig,
    SelectedSchemaPath, load_project_manifest, select_changed_schema_paths,
};

pub(super) fn run_config_command(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let (command, args) = command_and_args(args);
    match command {
        None | Some("--help") | Some("-h") => {
            output.text(print_config_help());
            Ok(EXIT_OK)
        }
        Some("validate" | "inspect" | "changed-schemas") if wants_help(args) => {
            output.text(print_config_help());
            Ok(EXIT_OK)
        }
        Some("validate") => validate(args, output),
        Some("inspect") => inspect(args, output),
        Some("changed-schemas") => changed_schemas(args, output),
        Some(command) => Err(CliError::usage(format!(
            "unknown config command '{command}'"
        ))),
    }
}

fn validate(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let options = parse_options(args, "config validate")?;
    let (manifest_path, manifest) = load_manifest_from_options(output, &options)?;
    let diagnostics = validate_manifest_target_descriptors(output, &manifest_path, &manifest)?;
    let valid = diagnostics.is_empty();
    let report = build_config_inspect_report(valid, &manifest_path, manifest, diagnostics);

    if options.json || output.machine {
        output.json(&report)?;
    } else if valid {
        output.text(format!("Manifest valid: {}", report.manifest_path));
    }
    for diagnostic in &report.diagnostics {
        let message = match &diagnostic.subject {
            Some(subject) => format!(
                "target '{}' descriptor '{}': {}: {} ({subject})",
                diagnostic.target, diagnostic.descriptor_path, diagnostic.code, diagnostic.message
            ),
            None => format!(
                "target '{}' descriptor '{}': {}: {}",
                diagnostic.target, diagnostic.descriptor_path, diagnostic.code, diagnostic.message
            ),
        };
        output.diagnostic(&diagnostic.code, message);
    }

    if valid { Ok(EXIT_OK) } else { Ok(EXIT_FAILURE) }
}

fn inspect(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let options = parse_options(args, "config inspect")?;
    let (manifest_path, manifest) = load_manifest_from_options(output, &options)?;
    let report = build_config_inspect_report(true, &manifest_path, manifest, Vec::new());

    if options.json || output.machine {
        output.json(&report)?;
    } else {
        output.text(format!("Manifest: {}", report.manifest_path));
        output.text(format!("Bundle dir: {}", report.manifest.bundle_dir));
        for schema in &report.resolved_schema_paths {
            if schema.targets.is_empty() {
                output.text(format!(
                    "Schema {}: {} (targets: none)",
                    schema.id, schema.path
                ));
            } else {
                output.text(format!(
                    "Schema {}: {} (targets: {})",
                    schema.id,
                    schema.path,
                    schema.targets.join(", ")
                ));
            }
        }
        for target in &report.resolved_targets {
            if let Some(descriptor) = &target.descriptor {
                output.text(format!("Target {}: descriptor={descriptor}", target.name));
            } else {
                output.text(format!("Target: {}", target.name));
            }
        }
    }
    Ok(EXIT_OK)
}

fn changed_schemas(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let options = parse_options(args, "config changed-schemas")?;
    let (manifest_path, manifest) = load_manifest_from_options(output, &options)?;
    let changed_files = changed_files_from_options(output, &options)?;
    let selection_manifest = manifest_with_paths_relative_to_cwd(&manifest_path, &manifest)?;
    let selected_schema_paths = select_changed_schema_paths(&selection_manifest, &changed_files);
    let report = ConfigChangedSchemasReport {
        manifest_path: manifest_path.display().to_string(),
        changed_files,
        selected_schema_paths,
    };

    if options.json || output.machine {
        output.json(&report)?;
    } else {
        for schema in &report.selected_schema_paths {
            output.text(format!("{} {} ({})", schema.id, schema.path, schema.reason));
        }
    }
    Ok(EXIT_OK)
}

pub(super) fn schema_path_or_manifest_default(
    output: &mut Output,
    options: &ParsedOptions,
    command: &str,
) -> Result<PathBuf, CliError> {
    if let Some(schema) = options.schema.clone() {
        return Ok(schema);
    }

    let (manifest_path, manifest) = load_manifest_from_options(output, options)?;
    let schemas = manifest.resolved_schema_paths();
    match schemas.as_slice() {
        [schema] => Ok(resolve_manifest_relative_path(&manifest_path, &schema.path)),
        [] => Err(CliError::usage(format!(
            "missing --schema for `{command}` and manifest has no schemaPaths"
        ))),
        _ => Err(CliError::usage(format!(
            "missing --schema for `{command}` and manifest has multiple schemaPaths; pass --schema explicitly"
        ))),
    }
}

pub(crate) fn load_manifest_from_options(
    output: &mut Output,
    options: &ParsedOptions,
) -> Result<(PathBuf, ProjectManifest), CliError> {
    let manifest_path = if let Some(config) = options.config.clone() {
        config
    } else {
        discover_manifest_path()?
    };
    let source = read_file(output, &manifest_path, "project manifest")?;
    let manifest = load_project_manifest(&source)?;
    Ok((manifest_path, manifest))
}

fn discover_manifest_path() -> Result<PathBuf, CliError> {
    const CANDIDATES: &[&str] = &[
        "wesley.config.json",
        "wesley.config.yaml",
        "wesley.config.yml",
        ".wesley/config.json",
    ];

    let mut dir = env::current_dir()
        .map_err(|source| CliError::Git(format!("failed to read current directory: {source}")))?;
    loop {
        for candidate in CANDIDATES {
            let path = dir.join(candidate);
            if path.is_file() {
                return Ok(path);
            }
        }

        if !dir.pop() {
            break;
        }
    }

    Err(CliError::usage(
        "no Wesley manifest found; pass --config or create wesley.config.json",
    ))
}

pub(crate) fn resolve_manifest_relative_path(manifest_path: &Path, path: &str) -> PathBuf {
    let path = PathBuf::from(path);
    if path.is_absolute() {
        path
    } else {
        manifest_path
            .parent()
            .unwrap_or_else(|| Path::new(""))
            .join(path)
    }
}

fn manifest_with_paths_relative_to_cwd(
    manifest_path: &Path,
    manifest: &ProjectManifest,
) -> Result<ProjectManifest, CliError> {
    let mut projected = manifest.clone();
    projected.bundle_dir = manifest_path_relative_string(manifest_path, &manifest.bundle_dir)?;
    projected.rebuild_on_globs = manifest
        .rebuild_on_globs
        .iter()
        .map(|glob| manifest_path_relative_string(manifest_path, glob))
        .collect::<Result<Vec<_>, _>>()?;
    projected.schema_paths = manifest
        .schema_paths
        .iter()
        .map(|schema| match schema {
            SchemaPathConfig::Path(path) => {
                manifest_path_relative_string(manifest_path, path).map(SchemaPathConfig::Path)
            }
            SchemaPathConfig::Detailed(config) => {
                Ok(SchemaPathConfig::Detailed(DetailedSchemaPathConfig {
                    id: config.id.clone(),
                    path: manifest_path_relative_string(manifest_path, &config.path)?,
                    rebuild_on_globs: config
                        .rebuild_on_globs
                        .iter()
                        .map(|glob| manifest_path_relative_string(manifest_path, glob))
                        .collect::<Result<Vec<_>, _>>()?,
                    targets: config.targets.clone(),
                }))
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(projected)
}

fn manifest_path_relative_string(manifest_path: &Path, path: &str) -> Result<String, CliError> {
    let resolved = resolve_manifest_relative_path(manifest_path, path);
    let path = cwd_relative_path(&resolved)?;
    Ok(path.to_string_lossy().replace('\\', "/"))
}

fn cwd_relative_path(path: &Path) -> Result<PathBuf, CliError> {
    if path.is_absolute() {
        let cwd = env::current_dir().map_err(|source| {
            CliError::Git(format!("failed to read current directory: {source}"))
        })?;
        if let Ok(relative_path) = path.strip_prefix(cwd) {
            return Ok(relative_path.to_path_buf());
        }
    }
    Ok(path.to_path_buf())
}

fn changed_files_from_options(
    output: &mut Output,
    options: &ParsedOptions,
) -> Result<Vec<String>, CliError> {
    let mut changed = options.changed.clone();
    if let Some(path) = &options.changed_file {
        let content = read_file(output, path, "changed-file list")?;
        changed.extend(
            content
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(str::to_owned),
        );
    }
    Ok(changed)
}

fn validate_manifest_target_descriptors(
    output: &mut Output,
    manifest_path: &Path,
    manifest: &ProjectManifest,
) -> Result<Vec<ConfigTargetDiagnostic>, CliError> {
    let mut diagnostics = Vec::new();
    for target in &manifest.targets {
        let Some(descriptor_rel) = &target.descriptor else {
            continue;
        };
        let resolved_path = resolve_manifest_relative_path(manifest_path, descriptor_rel);
        let display_path = normalize_display_path(&resolved_path);
        let (descriptor, target_diagnostics) =
            load_and_validate_target_descriptor(output, &resolved_path)?;
        for diagnostic in target_diagnostics {
            diagnostics.push(ConfigTargetDiagnostic::from_verify(
                &target.name,
                &display_path,
                diagnostic,
            ));
        }
        if descriptor.name != target.name {
            diagnostics.push(ConfigTargetDiagnostic {
                target: target.name.clone(),
                descriptor_path: display_path,
                severity: "error".to_string(),
                code: "target.name.mismatch".to_string(),
                message: format!(
                    "target descriptor name '{}' does not match manifest target '{}'",
                    descriptor.name, target.name
                ),
                subject: Some(descriptor.name),
            });
        }
    }
    Ok(diagnostics)
}

fn build_config_inspect_report(
    valid: bool,
    manifest_path: &Path,
    manifest: ProjectManifest,
    diagnostics: Vec<ConfigTargetDiagnostic>,
) -> ConfigInspectReport {
    let resolved_schema_paths = manifest.resolved_schema_paths();
    let resolved_targets: Vec<ResolvedManifestTarget> = manifest
        .targets
        .iter()
        .map(|target| ResolvedManifestTarget {
            name: target.name.clone(),
            module: target.module.clone(),
            descriptor: target.descriptor.as_deref().map(|path| {
                normalize_display_path(&resolve_manifest_relative_path(manifest_path, path))
            }),
            output_dir: target.output_dir.clone(),
            is_default: target.is_default,
        })
        .collect();
    let targets_by_name: BTreeMap<&str, &ResolvedManifestTarget> = resolved_targets
        .iter()
        .map(|target| (target.name.as_str(), target))
        .collect();
    let schema_target_bindings = resolved_schema_paths
        .iter()
        .map(|schema| ResolvedSchemaTargetBinding {
            schema_id: schema.id.clone(),
            schema_path: schema.path.clone(),
            targets: schema
                .targets
                .iter()
                .map(|target_name| {
                    let target = targets_by_name.get(target_name.as_str());
                    ResolvedBoundTarget {
                        name: target_name.clone(),
                        descriptor: target.and_then(|entry| entry.descriptor.clone()),
                        output_dir: target.and_then(|entry| entry.output_dir.clone()),
                    }
                })
                .collect(),
        })
        .collect();

    ConfigInspectReport {
        valid,
        manifest_path: manifest_path.display().to_string(),
        resolved_schema_paths,
        resolved_targets,
        schema_target_bindings,
        diagnostics,
        manifest,
    }
}

fn normalize_display_path(path: &Path) -> String {
    let normalized: PathBuf = path
        .components()
        .filter(|component| !matches!(component, Component::CurDir))
        .collect();
    if normalized.as_os_str().is_empty() {
        ".".to_string()
    } else {
        normalized.to_string_lossy().replace('\\', "/")
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ConfigInspectReport {
    valid: bool,
    manifest_path: String,
    resolved_schema_paths: Vec<ResolvedSchemaPath>,
    resolved_targets: Vec<ResolvedManifestTarget>,
    schema_target_bindings: Vec<ResolvedSchemaTargetBinding>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    diagnostics: Vec<ConfigTargetDiagnostic>,
    manifest: ProjectManifest,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ResolvedManifestTarget {
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    module: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    descriptor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    output_dir: Option<String>,
    #[serde(rename = "default")]
    is_default: bool,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ResolvedSchemaTargetBinding {
    schema_id: String,
    schema_path: String,
    targets: Vec<ResolvedBoundTarget>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ResolvedBoundTarget {
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    descriptor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    output_dir: Option<String>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ConfigTargetDiagnostic {
    target: String,
    descriptor_path: String,
    severity: String,
    code: String,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    subject: Option<String>,
}

impl ConfigTargetDiagnostic {
    fn from_verify(
        target: &str,
        descriptor_path: &str,
        diagnostic: TargetVerifyDiagnostic,
    ) -> Self {
        Self {
            target: target.to_string(),
            descriptor_path: descriptor_path.to_string(),
            severity: diagnostic.severity,
            code: diagnostic.code,
            message: diagnostic.message,
            subject: diagnostic.subject,
        }
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ConfigChangedSchemasReport {
    manifest_path: String,
    changed_files: Vec<String>,
    selected_schema_paths: Vec<SelectedSchemaPath>,
}
