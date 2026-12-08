//! Integration tests for per-root-type diffing, `description` changes, and `DiffProfile::JsonWire`.

use wesley_core::{ChangeKind, DiffProfile, SemverBump, diff_schema_sdl_with_profile};

#[test]
fn description_only_changes_on_type_field_and_argument_report_description_kind_and_patch() {
    let old_sdl = r#"
        "Old type doc."
        type Query {
          "Old field doc."
          greet("Old arg doc." name: String): String
        }
    "#;
    let new_sdl = r#"
        "New type doc."
        type Query {
          "New field doc."
          greet("New arg doc." name: String): String
        }
    "#;

    let delta = diff_schema_sdl_with_profile(old_sdl, new_sdl, DiffProfile::JsonWire)
        .expect("schema diff should succeed");

    assert!(!delta.is_empty());
    assert!(!delta.has_breaking_changes());
    assert_eq!(delta.semver_bump, Some(SemverBump::Patch));
    assert_eq!(delta.root_types.len(), 1);
    assert_eq!(delta.root_types[0].name, "Query");
    assert_eq!(delta.root_types[0].semver_bump, Some(SemverBump::Patch));

    let query = &delta.modified_types[0];
    let type_desc = query
        .description_change
        .as_ref()
        .expect("type description change should be recorded");
    assert_eq!(type_desc.kind, ChangeKind::Description);
    assert!(!type_desc.breaking);
    assert_eq!(type_desc.semver_bump, Some(SemverBump::Patch));

    let field_desc = query
        .field_changes
        .iter()
        .find(|change| change.name == "greet")
        .expect("field description change should be recorded");
    assert_eq!(field_desc.kind, ChangeKind::Description);
    assert_eq!(field_desc.semver_bump, Some(SemverBump::Patch));

    let arg_desc = query
        .field_changes
        .iter()
        .find(|change| change.name == "greet(name)")
        .expect("argument description change should be recorded");
    assert_eq!(arg_desc.kind, ChangeKind::Description);
    assert_eq!(arg_desc.semver_bump, Some(SemverBump::Patch));
}

#[test]
fn json_wire_optional_field_added_is_minor_and_non_breaking() {
    let old_sdl = "type Event { id: ID! }";
    let new_sdl = "type Event { id: ID!, note: String }";

    let delta = diff_schema_sdl_with_profile(old_sdl, new_sdl, DiffProfile::JsonWire)
        .expect("schema diff should succeed");

    assert!(!delta.has_breaking_changes());
    assert_eq!(delta.semver_bump, Some(SemverBump::Minor));
    assert_eq!(delta.root_types[0].semver_bump, Some(SemverBump::Minor));
    let field_change = &delta.modified_types[0].field_changes[0];
    assert_eq!(field_change.kind, ChangeKind::Added);
    assert!(!field_change.breaking);
    assert_eq!(field_change.semver_bump, Some(SemverBump::Minor));
}

#[test]
fn json_wire_required_field_added_is_major_and_breaking() {
    let old_sdl = "type Event { id: ID! }";
    let new_sdl = "type Event { id: ID!, requiredTag: String! }";

    let delta = diff_schema_sdl_with_profile(old_sdl, new_sdl, DiffProfile::JsonWire)
        .expect("schema diff should succeed");

    assert!(delta.has_breaking_changes());
    assert_eq!(delta.semver_bump, Some(SemverBump::Major));
    assert_eq!(delta.root_types[0].semver_bump, Some(SemverBump::Major));
    let field_change = &delta.modified_types[0].field_changes[0];
    assert_eq!(field_change.kind, ChangeKind::Added);
    assert!(field_change.breaking);
    assert_eq!(field_change.semver_bump, Some(SemverBump::Major));
}

#[test]
fn json_wire_field_removed_is_major_and_breaking() {
    let old_sdl = "type Event { id: ID!, note: String }";
    let new_sdl = "type Event { id: ID! }";

    let delta = diff_schema_sdl_with_profile(old_sdl, new_sdl, DiffProfile::JsonWire)
        .expect("schema diff should succeed");

    assert!(delta.has_breaking_changes());
    assert_eq!(delta.semver_bump, Some(SemverBump::Major));
    let field_change = &delta.modified_types[0].field_changes[0];
    assert_eq!(field_change.kind, ChangeKind::Removed);
    assert!(field_change.breaking);
    assert_eq!(field_change.semver_bump, Some(SemverBump::Major));
}

#[test]
fn json_wire_field_retyped_is_major_and_breaking() {
    let old_sdl = "type Event { id: ID!, code: Int }";
    let new_sdl = "type Event { id: ID!, code: String }";

    let delta = diff_schema_sdl_with_profile(old_sdl, new_sdl, DiffProfile::JsonWire)
        .expect("schema diff should succeed");

    assert!(delta.has_breaking_changes());
    assert_eq!(delta.semver_bump, Some(SemverBump::Major));
    let field_change = &delta.modified_types[0].field_changes[0];
    assert_eq!(field_change.kind, ChangeKind::Changed);
    assert!(field_change.breaking);
    assert_eq!(field_change.semver_bump, Some(SemverBump::Major));
}

#[test]
fn json_wire_constraint_narrowed_is_major_and_breaking() {
    let old_sdl = "type Event { id: ID!, note: String, tags: [String] }";
    let new_sdl = "type Event { id: ID!, note: String!, tags: [String!]! }";

    let delta = diff_schema_sdl_with_profile(old_sdl, new_sdl, DiffProfile::JsonWire)
        .expect("schema diff should succeed");

    assert!(delta.has_breaking_changes());
    assert_eq!(delta.semver_bump, Some(SemverBump::Major));
    let changes = &delta.modified_types[0].field_changes;
    assert_eq!(changes.len(), 2);
    assert!(changes.iter().all(|change| {
        change.kind == ChangeKind::Changed
            && change.breaking
            && change.semver_bump == Some(SemverBump::Major)
    }));
}

#[test]
fn per_root_type_grouping_propagates_reachable_changes_only_to_referencing_roots() {
    let old_sdl = r#"
        enum Role {
          ADMIN
          USER
        }

        type Account {
          id: ID!
          role: Role!
        }

        type Health {
          ok: Boolean!
        }
    "#;
    let new_sdl = r#"
        enum Role {
          ADMIN
          USER
          GUEST
        }

        type Account {
          id: ID!
          role: Role!
        }

        type Health {
          ok: Boolean!
        }
    "#;

    let delta = diff_schema_sdl_with_profile(old_sdl, new_sdl, DiffProfile::JsonWire)
        .expect("schema diff should succeed");

    assert_eq!(delta.root_types.len(), 1);
    assert_eq!(delta.root_types[0].name, "Account");
    assert_eq!(delta.root_types[0].kind, ChangeKind::Changed);
    assert_eq!(delta.root_types[0].semver_bump, Some(SemverBump::Minor));
    assert_eq!(delta.root_types[0].modified_types[0].name, "Role");
}

#[test]
fn graphql_profile_preserves_required_object_field_addition_as_non_breaking() {
    let old_sdl = "type Event { id: ID! }";
    let new_sdl = "type Event { id: ID!, requiredTag: String! }";

    let delta = diff_schema_sdl_with_profile(old_sdl, new_sdl, DiffProfile::Graphql)
        .expect("schema diff should succeed");

    assert!(!delta.has_breaking_changes());
    assert_eq!(delta.semver_bump, None);
    assert!(!delta.modified_types[0].field_changes[0].breaking);
    assert_eq!(delta.modified_types[0].field_changes[0].semver_bump, None);
}
