use super::*;
use crate::git_output;

#[test]
fn node_retirement_package_metadata_requires_private_compatibility_warning() {
    let scratch = tempfile::tempdir().expect("create an owned test directory");
    let root = scratch.path();
    let package_dir = root.join("packages/wesley-cli");
    fs::create_dir_all(&package_dir).expect("temp package dir should be created");
    fs::write(
        package_dir.join("package.json"),
        serde_json::json!({
            "name": "@wesley/cli",
            "version": "0.1.0",
            "type": "module"
        })
        .to_string(),
    )
    .expect("temp package json should be written");
    let ledger = serde_json::json!({
        "packages": [
            {
                "path": "packages/wesley-cli",
                "disposition": "delete-after-command-migration"
            }
        ]
    });
    let mut failures = Vec::new();

    check_legacy_package_metadata(root, &ledger, &mut failures)
        .expect("metadata check should complete");

    assert_eq!(
        failures,
        vec![
            "packages/wesley-cli/package.json must set `private: true` while it remains in the legacy Node retirement ledger",
            "packages/wesley-cli/package.json must set `wesley.retirement.status` to `legacy-compatibility`",
            "packages/wesley-cli/package.json must include `wesley.retirement.ledger`",
            "packages/wesley-cli/package.json must include `wesley.retirement.disposition`",
        ]
    );
}

#[test]
fn node_retirement_retired_packages_must_stay_absent() {
    let scratch = tempfile::tempdir().expect("create an owned test directory");
    let root = scratch.path();
    let package_dir = root.join("packages/wesley-cli");
    fs::create_dir_all(&package_dir).expect("temp package dir should be created");
    fs::write(
        package_dir.join("package.json"),
        serde_json::json!({
            "name": "@wesley/cli",
            "version": "0.1.0",
            "type": "module"
        })
        .to_string(),
    )
    .expect("temp package json should be written");
    let ledger = serde_json::json!({
        "retiredPackages": [
            {
                "path": "packages/wesley-cli",
                "disposition": "deleted"
            }
        ]
    });
    let mut failures = Vec::new();

    check_retired_node_packages_absent(root, &ledger, &mut failures);

    assert_eq!(
        failures,
        vec![
            "packages/wesley-cli is listed in retiredPackages but package.json exists; restore requires a new ledger disposition and explicit review",
        ]
    );
}

#[test]
fn legacy_core_package_metadata_changes_do_not_count_as_authority() {
    let old = serde_json::json!({
        "name": "@wesley/core",
        "version": "0.1.0",
        "type": "module",
        "description": "old description",
        "exports": {
            ".": "./src/index.mjs"
        },
        "dependencies": {
            "graphql": "^16.11.0"
        }
    });
    let current = serde_json::json!({
        "name": "@wesley/core",
        "version": "0.1.0",
        "private": true,
        "type": "module",
        "description": "Legacy compatibility JS core",
        "wesley": {
            "retirement": {
                "status": "legacy-compatibility"
            }
        },
        "exports": {
            ".": "./src/index.mjs"
        },
        "dependencies": {
            "graphql": "^16.11.0"
        }
    });
    let authority_change = serde_json::json!({
        "name": "@wesley/core",
        "version": "0.1.0",
        "private": true,
        "type": "module",
        "description": "Legacy compatibility JS core",
        "wesley": {
            "retirement": {
                "status": "legacy-compatibility"
            }
        },
        "exports": {
            ".": "./src/index.mjs",
            "./new-authority": "./src/new-authority.mjs"
        },
        "dependencies": {
            "graphql": "^16.11.0"
        }
    });

    assert_eq!(
        package_json_without_retirement_metadata(&old),
        package_json_without_retirement_metadata(&current)
    );
    assert_ne!(
        package_json_without_retirement_metadata(&old),
        package_json_without_retirement_metadata(&authority_change)
    );
}

#[test]
fn git_revision_exists_requires_commit_objects() {
    let head_tree = git_output(&["rev-parse", "HEAD^{tree}"]).unwrap();

    assert!(git_revision_exists("HEAD").unwrap());
    assert!(!git_revision_exists(&head_tree).unwrap());
}
