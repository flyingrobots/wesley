//! Verify the retirement ledger and detect changes to legacy package authority.

use crate::{EXIT_FAILURE, Error, display_path};
use std::env;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

const NODE_RETIREMENT_LEDGER: &str = "xtask/node-retirement-ledger.json";

pub(super) fn check_node_retirement_ledger() -> Result<(), Error> {
    let root = env::current_dir()
        .map_err(|source| Error::Usage(format!("failed to resolve current directory: {source}")))?;
    let ledger_path = root.join(NODE_RETIREMENT_LEDGER);
    let ledger_text = fs::read_to_string(&ledger_path).map_err(|source| Error::CheckFailed {
        check: "node retirement ledger".to_string(),
        failures: vec![format!(
            "missing or unreadable ledger `{}`: {source}",
            display_path(&root, &ledger_path)
        )],
    })?;
    let ledger: serde_json::Value =
        serde_json::from_str(&ledger_text).map_err(|source| Error::CheckFailed {
            check: "node retirement ledger".to_string(),
            failures: vec![format!("ledger is not valid JSON: {source}")],
        })?;

    let mut failures = Vec::new();
    check_node_package_dispositions(&root, &ledger, &mut failures)?;
    check_retired_node_packages_absent(&root, &ledger, &mut failures);
    check_legacy_package_metadata(&root, &ledger, &mut failures)?;
    check_legacy_core_authority_changes(&root, &ledger, &mut failures)?;

    if failures.is_empty() {
        println!("✅ Node retirement ledger guard passed");
        Ok(())
    } else {
        Err(Error::CheckFailed {
            check: "node retirement ledger".to_string(),
            failures,
        })
    }
}

fn check_node_package_dispositions(
    root: &Path,
    ledger: &serde_json::Value,
    failures: &mut Vec<String>,
) -> Result<(), Error> {
    let package_entries = ledger_array(ledger, "packages", failures);
    let mut ledger_paths = package_entries
        .iter()
        .filter_map(|entry| entry.get("path").and_then(serde_json::Value::as_str))
        .map(ToOwned::to_owned)
        .collect::<Vec<_>>();
    ledger_paths.sort();

    for package_dir in node_package_dirs(root)? {
        if !ledger_paths.iter().any(|path| path == &package_dir) {
            failures.push(format!(
                "{package_dir} has a package.json but no retirement ledger disposition"
            ));
        }
    }

    for entry in package_entries {
        let Some(path) = entry.get("path").and_then(serde_json::Value::as_str) else {
            failures.push("node retirement package entry is missing path".to_string());
            continue;
        };
        if entry
            .get("disposition")
            .and_then(serde_json::Value::as_str)
            .is_none_or(str::is_empty)
        {
            failures.push(format!("{path} is missing a non-empty disposition"));
        }
        if !root.join(path).join("package.json").is_file() {
            failures.push(format!(
                "{path} ledger entry does not point at a package.json"
            ));
        }
    }

    Ok(())
}

fn check_retired_node_packages_absent(
    root: &Path,
    ledger: &serde_json::Value,
    failures: &mut Vec<String>,
) {
    for entry in ledger_array(ledger, "retiredPackages", failures) {
        let Some(path) = entry.get("path").and_then(serde_json::Value::as_str) else {
            failures.push("node retirement retiredPackages entry is missing path".to_string());
            continue;
        };
        if root.join(path).join("package.json").is_file() {
            failures.push(format!(
                "{path} is listed in retiredPackages but package.json exists; restore requires a new ledger disposition and explicit review"
            ));
        }
    }
}

fn check_legacy_package_metadata(
    root: &Path,
    ledger: &serde_json::Value,
    failures: &mut Vec<String>,
) -> Result<(), Error> {
    for entry in ledger_array(ledger, "packages", failures) {
        let Some(path) = entry.get("path").and_then(serde_json::Value::as_str) else {
            continue;
        };
        let package_json_path = root.join(path).join("package.json");
        let package_json_text =
            fs::read_to_string(&package_json_path).map_err(|source| Error::CheckFailed {
                check: "node retirement ledger".to_string(),
                failures: vec![format!(
                    "legacy package `{}` is missing or unreadable: {source}",
                    display_path(root, &package_json_path)
                )],
            })?;
        let package_json: serde_json::Value =
            serde_json::from_str(&package_json_text).map_err(|source| Error::CheckFailed {
                check: "node retirement ledger".to_string(),
                failures: vec![format!(
                    "legacy package `{}` is not valid JSON: {source}",
                    display_path(root, &package_json_path)
                )],
            })?;

        check_retirement_metadata(&package_json, path, failures);
    }

    Ok(())
}

fn check_retirement_metadata(
    package_json: &serde_json::Value,
    path: &str,
    failures: &mut Vec<String>,
) {
    if package_json
        .get("private")
        .and_then(serde_json::Value::as_bool)
        != Some(true)
    {
        failures.push(format!(
            "{path}/package.json must set `private: true` while it remains in the legacy Node retirement ledger"
        ));
    }

    let retirement = package_json
        .get("wesley")
        .and_then(|value| value.get("retirement"));
    if retirement
        .and_then(|value| value.get("status"))
        .and_then(serde_json::Value::as_str)
        != Some("legacy-compatibility")
    {
        failures.push(format!(
            "{path}/package.json must set `wesley.retirement.status` to `legacy-compatibility`"
        ));
    }
    if retirement
        .and_then(|value| value.get("ledger"))
        .and_then(serde_json::Value::as_str)
        .is_none_or(str::is_empty)
    {
        failures.push(format!(
            "{path}/package.json must include `wesley.retirement.ledger`"
        ));
    }
    if retirement
        .and_then(|value| value.get("disposition"))
        .and_then(serde_json::Value::as_str)
        .is_none_or(str::is_empty)
    {
        failures.push(format!(
            "{path}/package.json must include `wesley.retirement.disposition`"
        ));
    }
}

fn node_package_dirs(root: &Path) -> Result<Vec<String>, Error> {
    let packages_dir = root.join("packages");
    let read_error = |source| Error::Usage(format!("failed to read `packages`: {source}"));
    let entries = match fs::read_dir(packages_dir) {
        Ok(entries) => entries,
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(source) => return Err(read_error(source)),
    };
    let mut dirs = Vec::new();
    for entry in entries {
        let entry = entry.map_err(read_error)?;
        let path = entry.path();
        if path.join("package.json").is_file() {
            dirs.push(display_path(root, &path));
        }
    }

    dirs.sort();
    Ok(dirs)
}

fn check_legacy_core_authority_changes(
    root: &Path,
    ledger: &serde_json::Value,
    failures: &mut Vec<String>,
) -> Result<(), Error> {
    let base = env::var("WESLEY_NODE_RETIREMENT_BASE")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "origin/main".to_string());
    if !git_revision_exists(&base)? {
        return Ok(());
    }

    let changed_paths = git_changed_paths_against(&base)?;
    let authority_paths = ledger_strings(ledger, "legacyCoreAuthorityPaths", failures);
    let allowed_changes = ledger_strings(ledger, "legacyCoreAuthorityAllowedChanges", failures);

    for path in changed_paths {
        if authority_paths
            .iter()
            .any(|prefix| path.starts_with(prefix))
            && !allowed_changes.iter().any(|allowed| allowed == &path)
            && !legacy_core_package_metadata_only_change(&base, root, &path)?
        {
            failures.push(format!(
                "{path} changes legacy JS core authority; move behavior to Rust or list an explicit temporary allowance in {NODE_RETIREMENT_LEDGER}"
            ));
        }
    }

    Ok(())
}

fn legacy_core_package_metadata_only_change(
    base: &str,
    root: &Path,
    path: &str,
) -> Result<bool, Error> {
    if path != "packages/wesley-core/package.json" {
        return Ok(false);
    }

    let Some(old_text) = git_file_text(base, path)? else {
        return Ok(false);
    };
    let current_path = root.join(path);
    let current_text = fs::read_to_string(&current_path).map_err(|source| Error::CheckFailed {
        check: "node retirement ledger".to_string(),
        failures: vec![format!(
            "legacy package `{}` is missing or unreadable: {source}",
            display_path(root, &current_path)
        )],
    })?;
    let old_json: serde_json::Value =
        serde_json::from_str(&old_text).map_err(|source| Error::CheckFailed {
            check: "node retirement ledger".to_string(),
            failures: vec![format!("{base}:{path} is not valid JSON: {source}")],
        })?;
    let current_json: serde_json::Value =
        serde_json::from_str(&current_text).map_err(|source| Error::CheckFailed {
            check: "node retirement ledger".to_string(),
            failures: vec![format!("{path} is not valid JSON: {source}")],
        })?;

    Ok(package_json_without_retirement_metadata(&old_json)
        == package_json_without_retirement_metadata(&current_json))
}

fn package_json_without_retirement_metadata(value: &serde_json::Value) -> serde_json::Value {
    let mut normalized = value.clone();
    if let Some(object) = normalized.as_object_mut() {
        object.remove("description");
        object.remove("private");
        object.remove("wesley");
    }
    normalized
}

fn ledger_array<'a>(
    ledger: &'a serde_json::Value,
    key: &str,
    failures: &mut Vec<String>,
) -> Vec<&'a serde_json::Value> {
    match ledger.get(key).and_then(serde_json::Value::as_array) {
        Some(values) => values.iter().collect(),
        None => {
            failures.push(format!("node retirement ledger is missing array `{key}`"));
            Vec::new()
        }
    }
}

fn ledger_strings(
    ledger: &serde_json::Value,
    key: &str,
    failures: &mut Vec<String>,
) -> Vec<String> {
    ledger_array(ledger, key, failures)
        .into_iter()
        .filter_map(|value| value.as_str().map(ToOwned::to_owned))
        .collect()
}

fn git_revision_exists(revision: &str) -> Result<bool, Error> {
    let commit_revision = format!("{revision}^{{commit}}");
    let status = Command::new("git")
        .args(["rev-parse", "--verify", "--quiet", &commit_revision])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|source| Error::Usage(format!("failed to spawn `git rev-parse`: {source}")))?;
    Ok(status.success())
}

fn git_changed_paths_against(base: &str) -> Result<Vec<String>, Error> {
    let label = format!("git diff --name-only --diff-filter=ACMR {base}...HEAD");
    let output = Command::new("git")
        .args(["diff", "--name-only", "--diff-filter=ACMR"])
        .arg(format!("{base}...HEAD"))
        .output()
        .map_err(|source| Error::Usage(format!("failed to spawn `{label}`: {source}")))?;

    if !output.status.success() {
        return Err(Error::CommandFailed {
            command: label,
            code: output.status.code().unwrap_or(i32::from(EXIT_FAILURE)),
        });
    }

    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(ToOwned::to_owned)
        .collect())
}

fn git_file_text(base: &str, path: &str) -> Result<Option<String>, Error> {
    let revision_path = format!("{base}:{path}");
    let label = format!("git show {revision_path}");
    let output = Command::new("git")
        .args(["show", &revision_path])
        .output()
        .map_err(|source| Error::Usage(format!("failed to spawn `{label}`: {source}")))?;

    if !output.status.success() {
        return Ok(None);
    }

    Ok(Some(String::from_utf8_lossy(&output.stdout).to_string()))
}

#[cfg(test)]
mod tests;
