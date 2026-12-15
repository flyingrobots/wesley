//! Regression tests for the gaps found in review of PR #1105: kind changes, deleted root types,
//! graphql-profile description changes, and the version directive's other arguments.

use wesley_core::{DiffProfile, SemverBump, check_schema_sdl_versions};

fn entry<'a>(
    check: &'a wesley_core::SchemaVersionCheck,
    name: &str,
) -> &'a wesley_core::RootVersionCheck {
    check
        .root_types
        .iter()
        .find(|root| root.name == name)
        .unwrap_or_else(|| panic!("no version check entry for {name}: {check:?}"))
}

#[test]
fn object_becoming_interface_with_same_version_requires_major() {
    let old_sdl = r#"
        directive @contract(version: String!) on OBJECT
        type User @contract(version: "1.0.0") { id: ID! }
    "#;
    let new_sdl = r#"
        interface User { id: ID! }
    "#;

    let check = check_schema_sdl_versions(old_sdl, new_sdl, DiffProfile::JsonWire, "contract")
        .expect("version check should produce a report");

    let user = entry(&check, "User");
    assert!(!user.passed, "a kind change must not pass: {user:?}");
    assert_eq!(user.required_bump, SemverBump::Major);
}

#[test]
fn deleting_a_versioned_root_type_requires_major_and_fails() {
    let old_sdl = r#"
        directive @contract(version: String!) on OBJECT
        type User @contract(version: "1.0.0") { id: ID! }
        type Post @contract(version: "1.0.0") { id: ID! }
    "#;
    let new_sdl = r#"
        directive @contract(version: String!) on OBJECT
        type Post @contract(version: "1.0.0") { id: ID! }
    "#;

    let check = check_schema_sdl_versions(old_sdl, new_sdl, DiffProfile::JsonWire, "contract")
        .expect("version check should produce a report");

    let user = entry(&check, "User");
    assert!(
        !user.passed,
        "deleting a versioned root type must fail: {user:?}"
    );
    assert_eq!(user.required_bump, SemverBump::Major);
}

#[test]
fn graphql_field_description_only_change_with_patch_bump_passes() {
    let old_sdl = r#"
        directive @contract(version: String!) on OBJECT
        type User @contract(version: "1.0.0") { id: ID! }
    "#;
    let new_sdl = r#"
        directive @contract(version: String!) on OBJECT
        type User @contract(version: "1.0.1") { "The identifier." id: ID! }
    "#;

    let check = check_schema_sdl_versions(old_sdl, new_sdl, DiffProfile::Graphql, "contract")
        .expect("version check should produce a report");

    let user = entry(&check, "User");
    assert_eq!(user.required_bump, SemverBump::Patch, "{user:?}");
    assert!(user.passed, "{user:?}");
}

#[test]
fn change_to_another_version_directive_argument_is_not_invisible() {
    let old_sdl = r#"
        directive @contract(version: String!, wire: String) on OBJECT
        type User @contract(version: "1.0.0", wire: "v1") { id: ID! }
    "#;
    let new_sdl = r#"
        directive @contract(version: String!, wire: String) on OBJECT
        type User @contract(version: "1.0.0", wire: "v2") { id: ID! }
    "#;

    let check = check_schema_sdl_versions(old_sdl, new_sdl, DiffProfile::JsonWire, "contract")
        .expect("version check should produce a report");

    let user = entry(&check, "User");
    assert!(
        !user.passed,
        "a changed wire argument must not be invisible: {user:?}"
    );
    assert_eq!(user.required_bump, SemverBump::Major);
}

#[test]
fn non_semver_declared_version_is_an_error_not_a_pass() {
    let old_sdl = r#"
        directive @contract(version: String!) on OBJECT
        type User @contract(version: "1.0") { id: ID! }
    "#;
    let new_sdl = r#"
        directive @contract(version: String!) on OBJECT
        type User @contract(version: "1.0") { id: ID! }
    "#;

    let error = check_schema_sdl_versions(old_sdl, new_sdl, DiffProfile::JsonWire, "contract")
        .expect_err("a two-part version must be rejected");
    assert!(
        error.to_string().contains("invalid SemVer"),
        "expected an invalid SemVer error, got {error}"
    );
}
