//! Integration tests for declared per-root-type version checking in `wesley-core`.

use wesley_core::{
    DiffProfile, SemverBump, VersionCheckError, check_schema_sdl_versions, check_schema_versions,
    lower_schema_sdl,
};

#[test]
fn unbumped_or_underbumped_major_change_fails_version_check() {
    let old_sdl = r#"
        directive @contract(version: String!) on OBJECT
        type User @contract(version: "1.0.0") { id: ID! }
    "#;
    let same_ver_sdl = r#"
        directive @contract(version: String!) on OBJECT
        type User @contract(version: "1.0.0") { id: ID!, email: String! }
    "#;
    let minor_ver_sdl = r#"
        directive @contract(version: String!) on OBJECT
        type User @contract(version: "1.1.0") { id: ID!, email: String! }
    "#;

    let unbumped =
        check_schema_sdl_versions(old_sdl, same_ver_sdl, DiffProfile::JsonWire, "contract")
            .expect("version check should produce a report");
    assert!(!unbumped.passed);
    assert_eq!(unbumped.root_types[0].required_bump, SemverBump::Major);
    assert_eq!(unbumped.root_types[0].declared_bump, Some(SemverBump::None));
    assert!(!unbumped.root_types[0].passed);

    let underbumped =
        check_schema_sdl_versions(old_sdl, minor_ver_sdl, DiffProfile::JsonWire, "contract")
            .expect("version check should produce a report");
    assert!(!underbumped.passed);
    assert_eq!(underbumped.root_types[0].required_bump, SemverBump::Major);
    assert_eq!(
        underbumped.root_types[0].declared_bump,
        Some(SemverBump::Minor)
    );
    assert!(!underbumped.root_types[0].passed);
}

#[test]
fn matching_or_higher_declared_bump_satisfies_required_level() {
    let old_sdl = r#"
        directive @contract(version: String!) on OBJECT
        type User @contract(version: "1.0.0") { id: ID! }
    "#;
    let minor_sdl = r#"
        directive @contract(version: String!) on OBJECT
        type User @contract(version: "1.1.0") { id: ID!, bio: String }
    "#;
    let major_for_minor_sdl = r#"
        directive @contract(version: String!) on OBJECT
        type User @contract(version: "2.0.0") { id: ID!, bio: String }
    "#;
    let patch_sdl = r#"
        directive @contract(version: String!) on OBJECT
        "Updated doc"
        type User @contract(version: "1.0.1") { id: ID! }
    "#;

    for (new_sdl, expected_required, expected_declared) in [
        (minor_sdl, SemverBump::Minor, SemverBump::Minor),
        (major_for_minor_sdl, SemverBump::Minor, SemverBump::Major),
        (patch_sdl, SemverBump::Patch, SemverBump::Patch),
    ] {
        let report = check_schema_sdl_versions(old_sdl, new_sdl, DiffProfile::JsonWire, "contract")
            .expect("version check should succeed");
        assert!(report.passed, "expected pass for {expected_required:?}");
        assert_eq!(report.root_types.len(), 1);
        assert_eq!(report.root_types[0].required_bump, expected_required);
        assert_eq!(report.root_types[0].declared_bump, Some(expected_declared));
    }
}

#[test]
fn unchanged_versioned_type_passes_with_none_bump() {
    let sdl = r#"
        directive @contract(version: String!) on OBJECT
        type User @contract(version: "1.0.0") { id: ID! }
    "#;

    let report = check_schema_sdl_versions(sdl, sdl, DiffProfile::JsonWire, "contract")
        .expect("version check should succeed");
    assert!(report.passed);
    assert_eq!(report.root_types[0].required_bump, SemverBump::None);
    assert_eq!(report.root_types[0].declared_bump, Some(SemverBump::None));
}

#[test]
fn transitive_closure_change_propagates_to_versioned_root_type() {
    let old_sdl = r#"
        directive @contract(version: String!) on OBJECT
        type Address { street: String! }
        type User @contract(version: "1.0.0") { id: ID!, address: Address! }
    "#;
    let new_sdl = r#"
        directive @contract(version: String!) on OBJECT
        type Address { street: String!, zip: String! }
        type User @contract(version: "1.0.0") { id: ID!, address: Address! }
    "#;

    let report = check_schema_sdl_versions(old_sdl, new_sdl, DiffProfile::JsonWire, "contract")
        .expect("version check should produce a report");
    assert!(!report.passed);
    assert_eq!(report.root_types.len(), 1);
    assert_eq!(report.root_types[0].name, "User");
    assert_eq!(report.root_types[0].required_bump, SemverBump::Major);
    assert!(!report.root_types[0].passed);
}

#[test]
fn version_downgrade_and_directive_removal_fail_version_check() {
    let old_sdl = r#"
        directive @contract(version: String!) on OBJECT
        type User @contract(version: "2.0.0") { id: ID! }
    "#;
    let downgraded_sdl = r#"
        directive @contract(version: String!) on OBJECT
        type User @contract(version: "1.0.0") { id: ID! }
    "#;
    let stripped_sdl = r#"
        directive @contract(version: String!) on OBJECT
        type User { id: ID! }
    "#;

    let downgrade =
        check_schema_sdl_versions(old_sdl, downgraded_sdl, DiffProfile::JsonWire, "contract")
            .expect("downgrade should produce a failing report");
    assert!(!downgrade.passed);
    assert_eq!(downgrade.root_types[0].declared_bump, None);

    let stripped =
        check_schema_sdl_versions(old_sdl, stripped_sdl, DiffProfile::JsonWire, "contract")
            .expect("directive removal should produce a failing report");
    assert!(!stripped.passed);
    assert_eq!(stripped.root_types[0].new_version, None);
}

#[test]
fn invalid_semver_and_missing_directive_return_typed_errors() {
    let bad_ver_ir = lower_schema_sdl(
        r#"
        directive @contract(version: String!) on OBJECT
        type User @contract(version: "01.0.0") { id: ID! }
    "#,
    )
    .expect("SDL should lower");
    let good_ver_ir = lower_schema_sdl(
        r#"
        directive @contract(version: String!) on OBJECT
        type User @contract(version: "1.0.0") { id: ID! }
    "#,
    )
    .expect("SDL should lower");

    let invalid_err =
        check_schema_versions(&bad_ver_ir, &good_ver_ir, DiffProfile::JsonWire, "contract")
            .expect_err("leading-zero semver must fail");
    assert!(matches!(
        invalid_err,
        VersionCheckError::InvalidSemver {
            ref type_name,
            ref directive,
            ref value,
        } if type_name == "User" && directive == "contract" && value == "01.0.0"
    ));

    let unannotated_ir = lower_schema_sdl("type User { id: ID! }").expect("SDL should lower");
    let missing_err = check_schema_versions(
        &unannotated_ir,
        &unannotated_ir,
        DiffProfile::JsonWire,
        "contract",
    )
    .expect_err("no versioned root types must fail");
    assert!(matches!(
        missing_err,
        VersionCheckError::NoVersionedRootTypes { ref directive } if directive == "contract"
    ));
}

#[test]
fn single_string_argument_directive_is_accepted_regardless_of_arg_name() {
    let old_sdl = r#"
        directive @apiVersion(semver: String!) on OBJECT
        type Order @apiVersion(semver: "1.0.0") { id: ID! }
    "#;
    let new_sdl = r#"
        directive @apiVersion(semver: String!) on OBJECT
        type Order @apiVersion(semver: "1.1.0") { id: ID!, note: String }
    "#;

    let report = check_schema_sdl_versions(old_sdl, new_sdl, DiffProfile::JsonWire, "@apiVersion")
        .expect("single string argument directive should work");
    assert!(report.passed);
    assert_eq!(report.directive, "apiVersion");
    assert_eq!(report.root_types[0].declared_bump, Some(SemverBump::Minor));
}

#[test]
fn non_root_type_with_single_non_version_argument_change_requires_the_bump() {
    // Only object types are roots, and only they carry the version. A single argument on an
    // input type is a real contract argument and must stay in the comparison.
    let old_sdl = r#"
        directive @contract(version: String, wire: String) on OBJECT | INPUT_OBJECT
        input Filter @contract(wire: "v1") { id: ID! }
        type User @contract(version: "1.0.0") { lookup(filter: Filter): ID }
    "#;
    let new_sdl = r#"
        directive @contract(version: String, wire: String) on OBJECT | INPUT_OBJECT
        input Filter @contract(wire: "v2") { id: ID! }
        type User @contract(version: "1.0.0") { lookup(filter: Filter): ID }
    "#;
    let report = check_schema_sdl_versions(old_sdl, new_sdl, DiffProfile::JsonWire, "contract")
        .expect("version check should produce a report");
    assert!(
        !report.passed,
        "a changed single argument on a non-root input type must not pass with no bump"
    );
}

#[test]
fn adopting_a_version_on_an_existing_unversioned_type_passes() {
    // Adding the first declared version is not itself a change; the declared version is the
    // adoption. The directive must not appear as a structural change.
    let old_sdl = r#"
        directive @contract(version: String!) on OBJECT
        type User { id: ID! }
    "#;
    let new_sdl = r#"
        directive @contract(version: String!) on OBJECT
        type User @contract(version: "1.0.0") { id: ID! }
    "#;
    let report = check_schema_sdl_versions(old_sdl, new_sdl, DiffProfile::JsonWire, "contract")
        .expect("version check should produce a report");
    assert!(
        report.passed,
        "adopting the first version must pass: {:?}",
        report.root_types
    );
}

#[test]
fn object_becoming_interface_with_same_version_requires_major() {
    // Kind changes are breaking. A major bump satisfies the requirement; a minor one does not.
    let old_sdl = r#"
        directive @contract(version: String!) on OBJECT | INTERFACE
        type Thing @contract(version: "1.0.0") { id: ID! }
    "#;
    let major_sdl = r#"
        directive @contract(version: String!) on OBJECT | INTERFACE
        interface Thing @contract(version: "2.0.0") { id: ID! }
    "#;
    let minor_sdl = r#"
        directive @contract(version: String!) on OBJECT | INTERFACE
        interface Thing @contract(version: "1.1.0") { id: ID! }
    "#;
    let major = check_schema_sdl_versions(old_sdl, major_sdl, DiffProfile::JsonWire, "contract")
        .expect("version check should produce a report");
    assert!(
        major.passed,
        "a major bump must satisfy a kind change: {:?}",
        major.root_types
    );
    let minor = check_schema_sdl_versions(old_sdl, minor_sdl, DiffProfile::JsonWire, "contract")
        .expect("version check should produce a report");
    assert!(!minor.passed, "a minor bump must not satisfy a kind change");
}
