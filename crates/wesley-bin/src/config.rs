//! Inspect project manifests and select changed schemas.

use crate::error::CliError;
use crate::help::print_config_help;
use crate::parley::Output;
use crate::{EXIT_OK, ParsedOptions, command_and_args, parse_options, read_file, wants_help};
use std::env;
use std::path::{Path, PathBuf};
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
    let report = ConfigInspectReport {
        valid: true,
        manifest_path: manifest_path.display().to_string(),
        resolved_schema_paths: manifest.resolved_schema_paths(),
        manifest,
    };

    if options.json || output.machine {
        output.json(&report)?;
    } else {
        output.text(format!("Manifest valid: {}", report.manifest_path));
    }
    Ok(EXIT_OK)
}

fn inspect(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let options = parse_options(args, "config inspect")?;
    let (manifest_path, manifest) = load_manifest_from_options(output, &options)?;
    let report = ConfigInspectReport {
        valid: true,
        manifest_path: manifest_path.display().to_string(),
        resolved_schema_paths: manifest.resolved_schema_paths(),
        manifest,
    };

    if options.json || output.machine {
        output.json(&report)?;
    } else {
        output.text(format!("Manifest: {}", report.manifest_path));
        output.text(format!("Bundle dir: {}", report.manifest.bundle_dir));
        for schema in &report.resolved_schema_paths {
            output.text(format!("Schema {}: {}", schema.id, schema.path));
        }
        for target in &report.manifest.targets {
            output.text(format!("Target: {}", target.name));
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

fn load_manifest_from_options(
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

fn resolve_manifest_relative_path(manifest_path: &Path, path: &str) -> PathBuf {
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

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ConfigInspectReport {
    valid: bool,
    manifest_path: String,
    resolved_schema_paths: Vec<ResolvedSchemaPath>,
    manifest: ProjectManifest,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ConfigChangedSchemasReport {
    manifest_path: String,
    changed_files: Vec<String>,
    selected_schema_paths: Vec<SelectedSchemaPath>,
}
