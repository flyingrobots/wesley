//! Matrix resolution, CLI filtering, and pre-execution target validation for `wesley build`.

use crate::config::resolve_manifest_relative_path;
use crate::error::CliError;
use crate::parley::Output;
use crate::target::{TargetVerifyDiagnostic, load_and_validate_target_descriptor};
use crate::target_descriptor::{
    ExternalTargetDescriptor, is_safe_relative_path, push_target_diagnostic,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use wesley_core::{
    ManifestTargetConfig, ProjectManifest, ResolvedSchemaPath, SchemaOperation, WesleyIR,
};
use wesley_emit_rust::{
    LE_BINARY_RUST_DEFAULT_CODEC_IMPORT, emit_le_binary_rust, emit_rust_with_operations,
};
use wesley_emit_typescript::{
    DEFAULT_CODEC_IMPORT, emit_le_binary_typescript, emit_typescript_with_operations,
};

pub(crate) struct BuildFilter {
    pub(crate) schemas: Vec<String>,
    pub(crate) targets: Vec<String>,
}

#[derive(Clone, Copy)]
pub(super) enum BuiltinEmitter {
    Rust,
    TypeScript,
    LeBinaryRust,
    LeBinaryTypeScript,
}

impl BuiltinEmitter {
    fn from_name(name: &str) -> Option<Self> {
        match name {
            "rust" => Some(Self::Rust),
            "typescript" => Some(Self::TypeScript),
            "le-binary-rust" => Some(Self::LeBinaryRust),
            "le-binary-typescript" => Some(Self::LeBinaryTypeScript),
            _ => None,
        }
    }

    fn default_output_dir(self) -> &'static str {
        match self {
            Self::Rust => "generated/rust",
            Self::TypeScript => "generated/typescript",
            Self::LeBinaryRust => "generated/le-binary-rust",
            Self::LeBinaryTypeScript => "generated/le-binary-typescript",
        }
    }

    pub(super) fn extension(self) -> &'static str {
        match self {
            Self::Rust | Self::LeBinaryRust => "rs",
            Self::TypeScript | Self::LeBinaryTypeScript => "ts",
        }
    }

    pub(super) fn kind(self) -> &'static str {
        match self {
            Self::Rust | Self::LeBinaryRust => "rust",
            Self::TypeScript | Self::LeBinaryTypeScript => "typescript",
        }
    }

    pub(super) fn emit(self, ir: &WesleyIR, operations: &[SchemaOperation]) -> String {
        match self {
            Self::Rust => emit_rust_with_operations(ir, operations),
            Self::TypeScript => emit_typescript_with_operations(ir, operations),
            Self::LeBinaryRust => {
                emit_le_binary_rust(ir, operations, LE_BINARY_RUST_DEFAULT_CODEC_IMPORT)
            }
            Self::LeBinaryTypeScript => {
                emit_le_binary_typescript(ir, operations, DEFAULT_CODEC_IMPORT)
            }
        }
    }
}

pub(super) enum PreparedTarget {
    Builtin {
        emitter: BuiltinEmitter,
        output_dir: String,
    },
    External {
        descriptor_path: PathBuf,
        descriptor: Box<ExternalTargetDescriptor>,
        output_dir: Option<String>,
        module: Option<String>,
    },
}

pub(super) fn manifest_workspace_root(manifest_path: &Path) -> Result<PathBuf, CliError> {
    let parent = manifest_path
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    if parent.is_absolute() {
        Ok(parent.to_path_buf())
    } else {
        let cwd = std::env::current_dir().map_err(|source| CliError::Io {
            label: "working directory".to_string(),
            path: PathBuf::from("."),
            source: source.to_string(),
        })?;
        Ok(cwd.join(parent))
    }
}

pub(super) fn resolve_selected_matrix(
    manifest_path: &Path,
    manifest: &ProjectManifest,
    filter: &BuildFilter,
) -> Result<Vec<(ResolvedSchemaPath, String)>, CliError> {
    let declared_targets: BTreeSet<&str> = manifest
        .targets
        .iter()
        .map(|target| target.name.as_str())
        .collect();
    for requested in &filter.targets {
        if !declared_targets.contains(requested.as_str()) {
            return Err(CliError::usage(format!(
                "unknown target '{requested}' in project manifest"
            )));
        }
    }

    let resolved_schemas = manifest.resolved_schema_paths();
    let selected_schema_ids = select_schema_ids(manifest_path, &resolved_schemas, &filter.schemas)?;
    let target_filter: BTreeSet<&str> = filter.targets.iter().map(String::as_str).collect();

    let mut matrix = Vec::new();
    for schema in resolved_schemas {
        if let Some(allowed) = &selected_schema_ids
            && !allowed.contains(schema.id.as_str())
        {
            continue;
        }
        for target_name in &schema.targets {
            if !target_filter.is_empty() && !target_filter.contains(target_name.as_str()) {
                continue;
            }
            matrix.push((schema.clone(), target_name.clone()));
        }
    }
    Ok(matrix)
}

pub(super) fn prevalidate_selected_targets(
    output: &mut Output,
    manifest_path: &Path,
    manifest: &ProjectManifest,
    matrix: &[(ResolvedSchemaPath, String)],
) -> Result<Result<BTreeMap<String, PreparedTarget>, Vec<TargetVerifyDiagnostic>>, CliError> {
    let targets_by_name: BTreeMap<&str, &ManifestTargetConfig> = manifest
        .targets
        .iter()
        .map(|target| (target.name.as_str(), target))
        .collect();

    let mut seen_targets = BTreeSet::new();
    let mut prepared = BTreeMap::new();
    let mut diagnostics = Vec::new();

    for (_, target_name) in matrix {
        if !seen_targets.insert(target_name.as_str()) {
            continue;
        }
        let Some(target) = targets_by_name.get(target_name.as_str()) else {
            push_target_diagnostic(
                &mut diagnostics,
                "target.unknown",
                &format!("target '{target_name}' is not declared in manifest"),
                Some(target_name),
            );
            continue;
        };

        if let Some(out_dir) = target.output_dir.as_deref()
            && !is_safe_relative_path(out_dir, false)
        {
            push_target_diagnostic(
                &mut diagnostics,
                "target.output.dir_unsafe",
                "target outputDir must be workspace-relative without traversal",
                Some(out_dir),
            );
            continue;
        }

        if let Some(descriptor_rel) = target.descriptor.as_deref() {
            match validate_external_binding(output, manifest_path, target, descriptor_rel)? {
                Ok(entry) => {
                    prepared.insert(target.name.clone(), entry);
                }
                Err(verify_diagnostics) => diagnostics.extend(verify_diagnostics),
            }
        } else if let Some(emitter) = BuiltinEmitter::from_name(&target.name) {
            let output_dir = target
                .output_dir
                .clone()
                .unwrap_or_else(|| emitter.default_output_dir().to_owned());
            prepared.insert(
                target.name.clone(),
                PreparedTarget::Builtin {
                    emitter,
                    output_dir,
                },
            );
        } else {
            push_target_diagnostic(
                &mut diagnostics,
                "target.unsupported",
                &format!(
                    "target '{}' is neither a built-in emitter (rust, typescript, le-binary-rust, le-binary-typescript) nor bound to an external descriptor",
                    target.name
                ),
                Some(&target.name),
            );
        }
    }

    if diagnostics.is_empty() {
        Ok(Ok(prepared))
    } else {
        Ok(Err(diagnostics))
    }
}

fn validate_external_binding(
    output: &mut Output,
    manifest_path: &Path,
    target: &ManifestTargetConfig,
    descriptor_rel: &str,
) -> Result<Result<PreparedTarget, Vec<TargetVerifyDiagnostic>>, CliError> {
    let descriptor_path = resolve_manifest_relative_path(manifest_path, descriptor_rel);
    let (descriptor, mut verify_diagnostics) =
        load_and_validate_target_descriptor(output, &descriptor_path)?;
    if descriptor.name != target.name {
        push_target_diagnostic(
            &mut verify_diagnostics,
            "target.name.mismatch",
            &format!(
                "target descriptor name '{}' does not match manifest target '{}'",
                descriptor.name, target.name
            ),
            Some(&descriptor.name),
        );
    }
    if verify_diagnostics.is_empty() {
        Ok(Ok(PreparedTarget::External {
            descriptor_path,
            descriptor: Box::new(descriptor),
            output_dir: target.output_dir.clone(),
            module: target.module.clone(),
        }))
    } else {
        Ok(Err(verify_diagnostics))
    }
}

fn select_schema_ids(
    manifest_path: &Path,
    schemas: &[ResolvedSchemaPath],
    selectors: &[String],
) -> Result<Option<BTreeSet<String>>, CliError> {
    if selectors.is_empty() {
        return Ok(None);
    }

    let mut selected = BTreeSet::new();
    for selector in selectors {
        let normalized_selector = normalize_workspace_path(selector);
        let matched: Vec<&ResolvedSchemaPath> = schemas
            .iter()
            .filter(|schema| {
                schema.id == *selector
                    || normalize_workspace_path(&schema.path) == normalized_selector
                    || matches_resolved_path(manifest_path, &schema.path, selector)
            })
            .collect();
        if matched.is_empty() {
            return Err(CliError::usage(format!(
                "unknown schema '{selector}' in project manifest"
            )));
        }
        for schema in matched {
            selected.insert(schema.id.clone());
        }
    }
    Ok(Some(selected))
}

fn matches_resolved_path(manifest_path: &Path, schema_path: &str, selector: &str) -> bool {
    let resolved = resolve_manifest_relative_path(manifest_path, schema_path);
    let selector_path = Path::new(selector);
    if resolved == selector_path {
        return true;
    }
    match (fs::canonicalize(&resolved), fs::canonicalize(selector_path)) {
        (Ok(left), Ok(right)) => left == right,
        _ => false,
    }
}

pub(super) fn normalize_workspace_path(raw: &str) -> String {
    let replaced = raw.replace('\\', "/");
    let normalized: PathBuf = Path::new(&replaced)
        .components()
        .filter(|component| !matches!(component, Component::CurDir))
        .collect();
    normalized.to_string_lossy().replace('\\', "/")
}
