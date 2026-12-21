//! Validation of parsed Wesley project manifests.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path};

use super::path_matching::normalize_path;
use super::{
    DetailedSchemaPathConfig, ManifestTargetConfig, PROJECT_MANIFEST_API_VERSION, ProjectManifest,
    ProjectManifestError, ResolvedSchemaPath, SchemaPathConfig,
};

struct ValidatedTargets<'a> {
    names: BTreeSet<&'a str>,
    by_name: BTreeMap<&'a str, &'a ManifestTargetConfig>,
    exclusive_groups: BTreeMap<&'a str, Vec<&'a str>>,
}

/// Validate a parsed Wesley project manifest.
///
/// # Errors
///
/// Returns [`ProjectManifestError::UnsupportedApiVersion`] for an unrecognized version.
/// Validation collects invalid or duplicate schema IDs and paths, a blank bundle
/// directory, invalid per-schema target bindings, unsafe descriptor paths, and invalid
/// target names, defaults, exclusive groups or conflicts into one diagnostic list.
pub fn validate_project_manifest(manifest: &ProjectManifest) -> Result<(), ProjectManifestError> {
    if manifest.api_version != PROJECT_MANIFEST_API_VERSION {
        return Err(ProjectManifestError::UnsupportedApiVersion(
            manifest.api_version.clone(),
        ));
    }

    let mut diagnostics = Vec::new();
    let schemas = manifest.resolved_schema_paths();
    validate_schema_paths(&schemas, &mut diagnostics);

    if manifest.bundle_dir.trim().is_empty() {
        diagnostics.push("bundleDir must not be blank".to_owned());
    }

    let validated_targets = validate_targets(&manifest.targets, &mut diagnostics);
    let has_explicit_schema_targets = validate_schema_target_bindings(
        manifest,
        &schemas,
        &validated_targets.names,
        &mut diagnostics,
    );

    if has_explicit_schema_targets {
        validate_per_schema_exclusivity(&schemas, &validated_targets.by_name, &mut diagnostics);
    } else {
        validate_manifest_wide_exclusivity(manifest, &validated_targets, &mut diagnostics);
    }

    if diagnostics.is_empty() {
        Ok(())
    } else {
        Err(ProjectManifestError::Validation(diagnostics))
    }
}

fn validate_schema_paths(schemas: &[ResolvedSchemaPath], diagnostics: &mut Vec<String>) {
    let mut schema_ids = BTreeSet::new();
    let mut schema_paths = BTreeSet::new();
    for schema in schemas {
        if schema.id.trim().is_empty() {
            diagnostics.push("schemaPaths contains a blank id".to_owned());
        }
        if schema_id_is_dot_only(&schema.id) {
            diagnostics.push(format!(
                "schemaPath id '{}' must not be '.', '..', or only dots",
                schema.id
            ));
        } else if !schema_id_is_path_safe(&schema.id) {
            diagnostics.push(format!(
                "schemaPath id '{}' must contain only ASCII letters, digits, '.', '_', or '-'",
                schema.id
            ));
        }
        if schema.path.trim().is_empty() {
            diagnostics.push(format!("schemaPath `{}` has a blank path", schema.id));
        }
        if !schema_ids.insert(schema.id.as_str()) {
            diagnostics.push(format!("duplicate schemaPath id '{}'", schema.id));
        }
        if !schema_paths.insert(normalize_path(&schema.path)) {
            diagnostics.push(format!("duplicate schemaPath path '{}'", schema.path));
        }
    }
}

fn validate_targets<'a>(
    targets: &'a [ManifestTargetConfig],
    diagnostics: &mut Vec<String>,
) -> ValidatedTargets<'a> {
    let mut names = BTreeSet::new();
    let mut by_name = BTreeMap::new();
    let mut default_targets = Vec::new();
    let mut exclusive_groups: BTreeMap<&'a str, Vec<&'a str>> = BTreeMap::new();

    for target in targets {
        if target.name.trim().is_empty() {
            diagnostics.push("targets contains a blank name".to_owned());
            continue;
        }
        if !names.insert(target.name.as_str()) {
            diagnostics.push(format!("duplicate target '{}'", target.name));
        } else {
            by_name.insert(target.name.as_str(), target);
        }
        if target.is_default {
            default_targets.push(target.name.as_str());
        }
        if let Some(descriptor) = target.descriptor.as_deref()
            && !is_safe_descriptor_path(descriptor)
        {
            diagnostics.push(format!(
                "target '{}' has unsafe descriptor path '{descriptor}'; must be a non-empty relative path without '..', leading '/', '\\', ':', or NUL",
                target.name
            ));
        }
        if let Some(group) = target.exclusive_group.as_deref() {
            if group.trim().is_empty() {
                diagnostics.push(format!(
                    "target '{}' has a blank exclusiveGroup",
                    target.name
                ));
            } else {
                exclusive_groups
                    .entry(group)
                    .or_default()
                    .push(target.name.as_str());
            }
        }
    }

    if default_targets.len() > 1 {
        diagnostics.push(format!(
            "multiple default targets selected: {}",
            default_targets.join(", ")
        ));
    }

    ValidatedTargets {
        names,
        by_name,
        exclusive_groups,
    }
}

fn validate_schema_target_bindings(
    manifest: &ProjectManifest,
    schemas: &[ResolvedSchemaPath],
    declared_targets: &BTreeSet<&str>,
    diagnostics: &mut Vec<String>,
) -> bool {
    let mut has_explicit_schema_targets = false;

    for (entry, schema) in manifest.schema_paths.iter().zip(schemas.iter()) {
        let SchemaPathConfig::Detailed(DetailedSchemaPathConfig {
            targets: Some(explicit_targets),
            ..
        }) = entry
        else {
            continue;
        };

        has_explicit_schema_targets = true;
        let mut seen = BTreeSet::new();
        for target_name in explicit_targets {
            if target_name.trim().is_empty() {
                diagnostics.push(format!(
                    "schemaPath '{}' targets contains a blank target name",
                    schema.id
                ));
                continue;
            }
            if !seen.insert(target_name.as_str()) {
                diagnostics.push(format!(
                    "schemaPath '{}' references duplicate target '{target_name}'",
                    schema.id
                ));
            }
            if !declared_targets.contains(target_name.as_str()) {
                diagnostics.push(format!(
                    "schemaPath '{}' references unknown target '{target_name}'",
                    schema.id
                ));
            }
        }
    }

    has_explicit_schema_targets
}

fn validate_per_schema_exclusivity(
    schemas: &[ResolvedSchemaPath],
    targets_by_name: &BTreeMap<&str, &ManifestTargetConfig>,
    diagnostics: &mut Vec<String>,
) {
    for schema in schemas {
        let mut unique_targets = Vec::new();
        let mut seen = BTreeSet::new();
        for target_name in &schema.targets {
            if seen.insert(target_name.as_str()) {
                unique_targets.push(target_name.as_str());
            }
        }

        let mut schema_groups: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for target_name in &unique_targets {
            if let Some(target) = targets_by_name.get(target_name)
                && let Some(group) = target.exclusive_group.as_deref()
                && !group.trim().is_empty()
            {
                schema_groups.entry(group).or_default().push(*target_name);
            }
        }
        for (group, group_targets) in schema_groups {
            if group_targets.len() > 1 {
                diagnostics.push(format!(
                    "schemaPath '{}' exclusive group '{group}' selects multiple targets: {}",
                    schema.id,
                    group_targets.join(", ")
                ));
            }
        }

        for target_name in &unique_targets {
            let Some(target) = targets_by_name.get(target_name) else {
                continue;
            };
            for conflict in &target.conflicts_with {
                if seen.contains(conflict.as_str()) {
                    diagnostics.push(format!(
                        "schemaPath '{}' target '{}' conflicts with selected target '{conflict}'",
                        schema.id, target.name
                    ));
                }
            }
        }
    }
}

fn validate_manifest_wide_exclusivity(
    manifest: &ProjectManifest,
    validated: &ValidatedTargets<'_>,
    diagnostics: &mut Vec<String>,
) {
    for (group, targets) in &validated.exclusive_groups {
        if targets.len() > 1 {
            diagnostics.push(format!(
                "exclusive group '{group}' selects multiple targets: {}",
                targets.join(", ")
            ));
        }
    }

    for target in &manifest.targets {
        for conflict in &target.conflicts_with {
            if validated.names.contains(conflict.as_str()) {
                diagnostics.push(format!(
                    "target '{}' conflicts with selected target '{conflict}'",
                    target.name
                ));
            }
        }
    }
}

fn is_safe_descriptor_path(value: &str) -> bool {
    if value.trim().is_empty()
        || value.starts_with('/')
        || value.contains('\\')
        || value.contains(':')
        || value.contains('\0')
    {
        return false;
    }

    let path = Path::new(value);
    if path.is_absolute() {
        return false;
    }

    let mut has_normal_component = false;
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::Normal(_) => has_normal_component = true,
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return false,
        }
    }

    has_normal_component
}

fn schema_id_is_path_safe(id: &str) -> bool {
    id.chars()
        .all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-'))
}

fn schema_id_is_dot_only(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|character| character == '.')
}
