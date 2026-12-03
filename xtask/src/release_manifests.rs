//! Verify published crate versions, sibling requirements and root package metadata.

use crate::release_crates::{PUBLISH_CRATES, PublishCrate};
use crate::{Error, finish_check};
use std::env;
use std::fs;
use std::path::Path;

pub(super) fn check_publish_manifest_versions(version: &str) -> Result<(), Error> {
    let root = env::current_dir()
        .map_err(|source| Error::Usage(format!("failed to resolve current directory: {source}")))?;
    check_publish_manifest_versions_at(&root, version)
}

fn check_publish_manifest_versions_at(root: &Path, version: &str) -> Result<(), Error> {
    let publish_crate_names = PUBLISH_CRATES
        .iter()
        .map(|publish_crate| publish_crate.name)
        .collect::<Vec<_>>();
    let mut failures = Vec::new();

    check_root_package_version(root, version, &mut failures);

    for publish_crate in PUBLISH_CRATES {
        let manifest_path = root.join(publish_crate.path).join("Cargo.toml");
        let manifest = match read_toml_manifest(&manifest_path) {
            Ok(manifest) => manifest,
            Err(failure) => {
                failures.push(failure);
                continue;
            }
        };

        let Some(package) = manifest.get("package").and_then(toml::Value::as_table) else {
            failures.push(format!("{} is missing [package]", publish_crate.path));
            continue;
        };

        let name = package
            .get("name")
            .and_then(toml::Value::as_str)
            .unwrap_or_default();
        if name != publish_crate.name {
            failures.push(format!(
                "{} package.name is `{name}`, expected `{}`",
                publish_crate.path, publish_crate.name
            ));
        }

        let manifest_version = package
            .get("version")
            .and_then(toml::Value::as_str)
            .unwrap_or_default();
        if manifest_version != version {
            failures.push(format!(
                "{} version is `{manifest_version}`, expected `{version}`",
                publish_crate.path
            ));
        }

        if package
            .get("publish")
            .and_then(toml::Value::as_bool)
            .is_some_and(|publish| !publish)
        {
            failures.push(format!("{} has publish = false", publish_crate.path));
        }

        check_dependency_hygiene(
            publish_crate,
            &manifest,
            version,
            &publish_crate_names,
            &mut failures,
        );
    }

    finish_check("release manifest versions", failures)
}

fn check_root_package_version(root: &Path, version: &str, failures: &mut Vec<String>) {
    let path = root.join("package.json");
    let content = match fs::read_to_string(&path) {
        Ok(content) => content,
        Err(source) => {
            failures.push(format!("package.json is missing or unreadable: {source}"));
            return;
        }
    };

    let manifest: serde_json::Value = match serde_json::from_str(&content) {
        Ok(manifest) => manifest,
        Err(source) => {
            failures.push(format!("package.json is malformed JSON: {source}"));
            return;
        }
    };

    let manifest_version = manifest
        .get("version")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    if manifest_version != version {
        failures.push(format!(
            "package.json version is `{manifest_version}`, expected `{version}`"
        ));
    }
}

const DEPENDENCY_SECTIONS: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];

/// The dependency sections declared directly in `scope`, which is a manifest or
/// one `[target.<spec>]` table. `prefix` labels them for reporting.
fn dependency_sections_of<'a>(
    scope: &'a toml::Value,
    prefix: &str,
) -> Vec<(String, &'a toml::value::Table)> {
    DEPENDENCY_SECTIONS
        .iter()
        .filter_map(|section_name| {
            let table = scope.get(section_name)?.as_table()?;
            Some((format!("{prefix}{section_name}"), table))
        })
        .collect()
}

/// Every dependency table a manifest can declare, with the label used to report
/// it: the three top-level sections, and the same three under each
/// `[target.<spec>]`.
fn dependency_tables(manifest: &toml::Value) -> Vec<(String, &toml::value::Table)> {
    let mut tables = dependency_sections_of(manifest, "");
    if let Some(targets) = manifest.get("target").and_then(toml::Value::as_table) {
        for (target_spec, target) in targets {
            tables.extend(dependency_sections_of(
                target,
                &format!("target.{target_spec}."),
            ));
        }
    }
    tables
}

fn check_dependency_hygiene(
    publish_crate: &PublishCrate,
    manifest: &toml::Value,
    version: &str,
    publish_crate_names: &[&str],
    failures: &mut Vec<String>,
) {
    // Published crates are versioned in lockstep, so a sibling is pinned
    // exactly. A bare `"X.Y.Z"` is a caret requirement: for a pre-release it
    // admits every later `X.Y` release, and an unlocked install of an older
    // release would then resolve newer siblings.
    let sibling_requirement = format!("={version}");
    for (section_name, dependencies) in dependency_tables(manifest) {
        for (dependency_name, dependency) in dependencies {
            // A dependency's key may be an alias; `package` names the crate
            // Cargo resolves, so sibling identity comes from there.
            let package_name = dependency
                .get("package")
                .and_then(toml::Value::as_str)
                .unwrap_or(dependency_name);
            let is_sibling = publish_crate_names.contains(&package_name);
            // Cargo accepts a requirement as a bare string or as the `version`
            // key of a table; both forms are read so neither escapes the check.
            let requirement = dependency
                .as_str()
                .or_else(|| dependency.get("version").and_then(toml::Value::as_str))
                .unwrap_or_default();

            if let Some(dependency_table) = dependency.as_table() {
                if dependency_table.contains_key("git") {
                    failures.push(format!(
                        "{} {section_name}.{dependency_name} uses a git dependency",
                        publish_crate.path
                    ));
                }
                if dependency_table.contains_key("workspace") {
                    failures.push(format!(
                        "{} {section_name}.{dependency_name} uses a workspace dependency",
                        publish_crate.path
                    ));
                }
                if dependency_table.contains_key("path")
                    && (!is_sibling || requirement != sibling_requirement)
                {
                    failures.push(format!(
                        "{} {section_name}.{dependency_name} has registry-incompatible path dependency",
                        publish_crate.path
                    ));
                }
            }

            if is_sibling && requirement != sibling_requirement {
                failures.push(format!(
                    "{} {section_name}.{dependency_name} version requirement is `{requirement}`, expected `{sibling_requirement}`",
                    publish_crate.path
                ));
            }
        }
    }
}

pub(super) fn read_toml_manifest(path: &Path) -> Result<toml::Value, String> {
    let content = fs::read_to_string(path)
        .map_err(|source| format!("failed to read `{}`: {source}", path.display()))?;
    toml::from_str(&content)
        .map_err(|source| format!("failed to parse `{}`: {source}", path.display()))
}

#[cfg(test)]
mod tests;
