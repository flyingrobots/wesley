//! Compare enum membership and directive applications on surviving members.

use super::type_diff::diff_string_members;
use super::{ChangeKind, DiffProfile, SchemaElementChange, SemverBump, profile_bump};
use crate::domain::ir::{EnumMemberDirectives, TypeDefinition};
use std::collections::BTreeSet;

pub(super) fn diff(
    old: &TypeDefinition,
    new: &TypeDefinition,
    old_members: Option<&EnumMemberDirectives>,
    new_members: Option<&EnumMemberDirectives>,
    profile: DiffProfile,
) -> Vec<SchemaElementChange> {
    let mut changes = diff_string_members(
        &old.enum_values,
        &new.enum_values,
        "Enum value",
        &old.name,
        profile,
    );

    let mut annotated = old_members
        .into_iter()
        .chain(new_members)
        .flat_map(|members| members.keys())
        .collect::<BTreeSet<_>>();
    // Added or removed members already have their own change.
    for change in &changes {
        annotated.remove(&change.name);
    }
    for name in annotated {
        if old_members.and_then(|members| members.get(name))
            != new_members.and_then(|members| members.get(name))
        {
            changes.push(SchemaElementChange {
                name: name.clone(),
                kind: ChangeKind::Changed,
                breaking: true,
                semver_bump: profile_bump(profile, SemverBump::Major),
                description: format!("Enum value \"{name}\" directives changed on {}", new.name),
            });
        }
    }
    changes
}
