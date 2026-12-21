//! Changed-file schema selection for Wesley project manifests.

use super::path_matching::{glob_matches, normalize_path};
use super::{ProjectManifest, SelectedSchemaPath};

/// Select schema paths affected by a set of changed files.
pub fn select_changed_schema_paths(
    manifest: &ProjectManifest,
    changed_files: impl IntoIterator<Item = impl AsRef<str>>,
) -> Vec<SelectedSchemaPath> {
    let changed = changed_files
        .into_iter()
        .map(|path| normalize_path(path.as_ref()))
        .filter(|path| !path.is_empty())
        .collect::<Vec<_>>();
    let schemas = manifest.resolved_schema_paths();

    if changed.is_empty() {
        let schema_count = schemas.len();
        return schemas
            .into_iter()
            .map(|schema| SelectedSchemaPath {
                bundle_dir: schema_bundle_dir(&manifest.bundle_dir, &schema.id, schema_count),
                id: schema.id,
                path: schema.path,
                reason: "no changed files provided".to_owned(),
            })
            .collect();
    }

    for glob in &manifest.rebuild_on_globs {
        if changed.iter().any(|path| glob_matches(glob, path)) {
            let schema_count = schemas.len();
            return schemas
                .into_iter()
                .map(|schema| SelectedSchemaPath {
                    bundle_dir: schema_bundle_dir(&manifest.bundle_dir, &schema.id, schema_count),
                    id: schema.id,
                    path: schema.path,
                    reason: format!("matched global rebuild glob `{glob}`"),
                })
                .collect();
        }
    }

    let schema_count = schemas.len();
    schemas
        .into_iter()
        .filter_map(|schema| {
            let schema_path = normalize_path(&schema.path);
            let bundle_dir = schema_bundle_dir(&manifest.bundle_dir, &schema.id, schema_count);
            if changed.iter().any(|path| path == &schema_path) {
                return Some(SelectedSchemaPath {
                    bundle_dir,
                    id: schema.id,
                    path: schema.path,
                    reason: format!("matched schema path `{schema_path}`"),
                });
            }

            for glob in &schema.rebuild_on_globs {
                if changed.iter().any(|path| glob_matches(glob, path)) {
                    return Some(SelectedSchemaPath {
                        bundle_dir,
                        id: schema.id,
                        path: schema.path,
                        reason: format!("matched schema rebuild glob `{glob}`"),
                    });
                }
            }

            None
        })
        .collect()
}

fn schema_bundle_dir(base: &str, schema_id: &str, schema_count: usize) -> String {
    let base = normalize_path(base);
    if schema_count <= 1 {
        return base;
    }
    join_normalized_path(&base, schema_id)
}

fn join_normalized_path(base: &str, child: &str) -> String {
    match base {
        "." => format!("./{child}"),
        "/" => format!("/{child}"),
        _ => format!("{base}/{child}"),
    }
}
