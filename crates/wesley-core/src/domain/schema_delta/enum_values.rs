//! Compare enum membership and directive applications on surviving members.

use super::{
    diff_string_members, ChangeKind, EnumMemberDirectives, SchemaElementChange, TypeDefinition,
};
use std::collections::BTreeSet;

pub(super) fn diff(
    old: &TypeDefinition,
    new: &TypeDefinition,
    old_members: Option<&EnumMemberDirectives>,
    new_members: Option<&EnumMemberDirectives>,
) -> Vec<SchemaElementChange> {
    let mut changes = diff_string_members(
        &old.enum_values,
        &new.enum_values,
        "Enum value",
        &old.name,
        false,
        true,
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
                description: format!("Enum value \"{name}\" directives changed on {}", new.name),
            });
        }
    }
    changes
}
