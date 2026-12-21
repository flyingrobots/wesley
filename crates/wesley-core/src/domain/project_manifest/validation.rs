//! Validation of parsed Wesley project manifests.

use std::collections::{BTreeMap, BTreeSet};

use super::path_matching::normalize_path;
use super::{PROJECT_MANIFEST_API_VERSION, ProjectManifest, ProjectManifestError};

/// Validate a parsed Wesley project manifest.
///
/// # Errors
///
/// Returns [`ProjectManifestError::UnsupportedApiVersion`] for an unrecognized version.
/// Validation collects invalid or duplicate schema IDs and paths, a blank bundle
/// directory, and invalid target names, defaults, exclusive groups or conflicts into one
/// diagnostic list.
pub fn validate_project_manifest(manifest: &ProjectManifest) -> Result<(), ProjectManifestError> {
    if manifest.api_version != PROJECT_MANIFEST_API_VERSION {
        return Err(ProjectManifestError::UnsupportedApiVersion(
            manifest.api_version.clone(),
        ));
    }

    let mut diagnostics = Vec::new();
    let schemas = manifest.resolved_schema_paths();
    let mut schema_ids = BTreeSet::new();
    let mut schema_paths = BTreeSet::new();
    for schema in &schemas {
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
        if !schema_ids.insert(schema.id.clone()) {
            diagnostics.push(format!("duplicate schemaPath id '{}'", schema.id));
        }
        if !schema_paths.insert(normalize_path(&schema.path)) {
            diagnostics.push(format!("duplicate schemaPath path '{}'", schema.path));
        }
    }

    if manifest.bundle_dir.trim().is_empty() {
        diagnostics.push("bundleDir must not be blank".to_owned());
    }

    let mut target_names = BTreeSet::new();
    let mut default_targets = Vec::new();
    let mut exclusive_groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for target in &manifest.targets {
        if target.name.trim().is_empty() {
            diagnostics.push("targets contains a blank name".to_owned());
            continue;
        }
        if !target_names.insert(target.name.clone()) {
            diagnostics.push(format!("duplicate target '{}'", target.name));
        }
        if target.is_default {
            default_targets.push(target.name.clone());
        }
        if let Some(group) = target.exclusive_group.as_deref() {
            if group.trim().is_empty() {
                diagnostics.push(format!(
                    "target '{}' has a blank exclusiveGroup",
                    target.name
                ));
            } else {
                exclusive_groups
                    .entry(group.to_owned())
                    .or_default()
                    .push(target.name.clone());
            }
        }
    }

    if default_targets.len() > 1 {
        diagnostics.push(format!(
            "multiple default targets selected: {}",
            default_targets.join(", ")
        ));
    }

    for (group, targets) in exclusive_groups {
        if targets.len() > 1 {
            diagnostics.push(format!(
                "exclusive group '{group}' selects multiple targets: {}",
                targets.join(", ")
            ));
        }
    }

    for target in &manifest.targets {
        for conflict in &target.conflicts_with {
            if target_names.contains(conflict) {
                diagnostics.push(format!(
                    "target '{}' conflicts with selected target '{}'",
                    target.name, conflict
                ));
            }
        }
    }

    if diagnostics.is_empty() {
        Ok(())
    } else {
        Err(ProjectManifestError::Validation(diagnostics))
    }
}

fn schema_id_is_path_safe(id: &str) -> bool {
    id.chars()
        .all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-'))
}

fn schema_id_is_dot_only(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|character| character == '.')
}
