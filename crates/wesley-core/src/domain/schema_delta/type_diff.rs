//! Element-level diffing for GraphQL types, memberships, and directives.

use super::{
    ChangeKind, DiffProfile, SchemaElementChange, SemverBump, TypeKindChange, TypeModification,
    enum_values, fields, profile_bump,
};
use crate::domain::ir::{EnumMemberDirectives, TypeDefinition};
use std::collections::BTreeMap;

pub(super) fn diff_type(
    old_type: &TypeDefinition,
    new_type: &TypeDefinition,
    old_directives: Option<&EnumMemberDirectives>,
    new_directives: Option<&EnumMemberDirectives>,
    profile: DiffProfile,
) -> Option<TypeModification> {
    let description_change = diff_type_description(old_type, new_type, profile);
    let kind_change = diff_type_kind(old_type, new_type, profile);
    let field_changes = fields::diff_fields(old_type, new_type, profile);
    let enum_value_changes =
        enum_values::diff(old_type, new_type, old_directives, new_directives, profile);
    let union_member_changes = diff_string_members(
        &old_type.union_members,
        &new_type.union_members,
        "Union member",
        &old_type.name,
        profile,
    );
    let implements_changes = diff_string_members(
        &old_type.implements,
        &new_type.implements,
        "Implemented interface",
        &old_type.name,
        profile,
    );
    let directive_changes = diff_directives(old_type, new_type, profile);

    let breaking = has_breaking(
        description_change.as_ref(),
        kind_change.as_ref(),
        &[
            &field_changes,
            &enum_value_changes,
            &union_member_changes,
            &implements_changes,
            &directive_changes,
        ],
    );

    let parts = [
        count_part(description_change.is_some(), "description change"),
        count_part(kind_change.is_some(), "kind change"),
        count_vec_part(field_changes.len(), "field change"),
        count_vec_part(enum_value_changes.len(), "enum value change"),
        count_vec_part(union_member_changes.len(), "union member change"),
        count_vec_part(implements_changes.len(), "implements change"),
        count_vec_part(directive_changes.len(), "directive change"),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>();

    if parts.is_empty() {
        return None;
    }

    let semver_bump = max_modification_bump(
        profile,
        description_change.as_ref(),
        kind_change.as_ref(),
        &[
            &field_changes,
            &enum_value_changes,
            &union_member_changes,
            &implements_changes,
            &directive_changes,
        ],
    );

    Some(TypeModification {
        name: new_type.name.clone(),
        breaking,
        semver_bump,
        description: format!("Type \"{}\" modified: {}", new_type.name, parts.join(", ")),
        description_change,
        kind_change,
        field_changes,
        enum_value_changes,
        union_member_changes,
        implements_changes,
        directive_changes,
    })
}

fn has_breaking(
    description_change: Option<&SchemaElementChange>,
    kind_change: Option<&TypeKindChange>,
    lists: &[&[SchemaElementChange]],
) -> bool {
    description_change.is_some_and(|change| change.breaking)
        || kind_change.is_some_and(|change| change.breaking)
        || lists
            .iter()
            .any(|changes| changes.iter().any(|change| change.breaking))
}

fn max_modification_bump(
    profile: DiffProfile,
    description_change: Option<&SchemaElementChange>,
    kind_change: Option<&TypeKindChange>,
    lists: &[&[SchemaElementChange]],
) -> Option<SemverBump> {
    if profile == DiffProfile::Graphql {
        return None;
    }
    let max_bump = description_change
        .and_then(|change| change.semver_bump)
        .into_iter()
        .chain(kind_change.and_then(|change| change.semver_bump))
        .chain(
            lists
                .iter()
                .flat_map(|changes| changes.iter().filter_map(|change| change.semver_bump)),
        )
        .max()
        .unwrap_or(SemverBump::None);
    Some(max_bump)
}

fn diff_type_description(
    old_type: &TypeDefinition,
    new_type: &TypeDefinition,
    profile: DiffProfile,
) -> Option<SchemaElementChange> {
    if old_type.description == new_type.description {
        return None;
    }
    Some(SchemaElementChange {
        name: new_type.name.clone(),
        kind: ChangeKind::Description,
        breaking: false,
        semver_bump: profile_bump(profile, SemverBump::Patch),
        description: format!("Type \"{}\" description changed", new_type.name),
    })
}

fn diff_type_kind(
    old_type: &TypeDefinition,
    new_type: &TypeDefinition,
    profile: DiffProfile,
) -> Option<TypeKindChange> {
    if old_type.kind == new_type.kind {
        return None;
    }

    Some(TypeKindChange {
        old_kind: old_type.kind,
        new_kind: new_type.kind,
        breaking: true,
        semver_bump: profile_bump(profile, SemverBump::Major),
        description: format!(
            "Type \"{}\" changed kind from {:?} to {:?}",
            old_type.name, old_type.kind, new_type.kind
        ),
    })
}

pub(super) fn diff_string_members(
    old_values: &[String],
    new_values: &[String],
    label: &str,
    type_name: &str,
    profile: DiffProfile,
) -> Vec<SchemaElementChange> {
    let old_map = string_map(old_values);
    let new_map = string_map(new_values);
    let mut changes = Vec::new();

    for name in new_map.keys() {
        if !old_map.contains_key(name) {
            changes.push(SchemaElementChange {
                name: (*name).to_string(),
                kind: ChangeKind::Added,
                breaking: false,
                semver_bump: profile_bump(profile, SemverBump::Minor),
                description: format!("{label} \"{name}\" added to {type_name}"),
            });
        }
    }

    for name in old_map.keys() {
        if !new_map.contains_key(name) {
            changes.push(SchemaElementChange {
                name: (*name).to_string(),
                kind: ChangeKind::Removed,
                breaking: true,
                semver_bump: profile_bump(profile, SemverBump::Major),
                description: format!("{label} \"{name}\" removed from {type_name}"),
            });
        }
    }

    changes
}

fn string_map(values: &[String]) -> BTreeMap<&str, ()> {
    values.iter().map(|value| (value.as_str(), ())).collect()
}

fn diff_directives(
    old_type: &TypeDefinition,
    new_type: &TypeDefinition,
    profile: DiffProfile,
) -> Vec<SchemaElementChange> {
    let mut changes = Vec::new();

    for (name, value) in &new_type.directives {
        match old_type.directives.get(name) {
            None => changes.push(SchemaElementChange {
                name: name.clone(),
                kind: ChangeKind::Added,
                breaking: false,
                semver_bump: profile_bump(profile, SemverBump::Minor),
                description: format!("Directive @{name} added to {}", new_type.name),
            }),
            Some(old_value) if old_value != value => changes.push(SchemaElementChange {
                name: name.clone(),
                kind: ChangeKind::Changed,
                breaking: true,
                semver_bump: profile_bump(profile, SemverBump::Major),
                description: format!("Directive @{name} changed on {}", new_type.name),
            }),
            Some(_) => {}
        }
    }

    for name in old_type.directives.keys() {
        if !new_type.directives.contains_key(name) {
            changes.push(SchemaElementChange {
                name: name.clone(),
                kind: ChangeKind::Removed,
                breaking: true,
                semver_bump: profile_bump(profile, SemverBump::Major),
                description: format!("Directive @{name} removed from {}", old_type.name),
            });
        }
    }

    changes
}

fn count_part(has_change: bool, label: &'static str) -> Option<String> {
    if has_change {
        Some(format!("1 {label}"))
    } else {
        None
    }
}

fn count_vec_part(count: usize, label: &'static str) -> Option<String> {
    match count {
        0 => None,
        1 => Some(format!("1 {label}")),
        _ => Some(format!("{count} {label}s")),
    }
}
