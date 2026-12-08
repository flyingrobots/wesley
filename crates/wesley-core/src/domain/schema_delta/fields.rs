//! Field and field-argument diffing for object, input, and interface types.

use super::{ChangeKind, DiffProfile, SchemaElementChange, SemverBump, profile_bump};
use crate::domain::ir::{Field, FieldArgument, TypeDefinition, TypeKind, TypeReference};
use std::collections::BTreeMap;

pub(super) fn diff_fields(
    old_type: &TypeDefinition,
    new_type: &TypeDefinition,
    profile: DiffProfile,
) -> Vec<SchemaElementChange> {
    let old_fields = field_map(&old_type.fields);
    let new_fields = field_map(&new_type.fields);
    let mut changes = Vec::new();

    for (name, field) in &new_fields {
        if !old_fields.contains_key(name) {
            changes.push(added_field_change(new_type, name, field, profile));
        }
    }

    for name in old_fields.keys() {
        if !new_fields.contains_key(name) {
            changes.push(SchemaElementChange {
                name: (*name).to_string(),
                kind: ChangeKind::Removed,
                breaking: true,
                semver_bump: profile_bump(profile, SemverBump::Major),
                description: format!("Field \"{name}\" removed from {}", old_type.name),
            });
        }
    }

    for (name, new_field) in &new_fields {
        let Some(old_field) = old_fields.get(name) else {
            continue;
        };
        changes.extend(diff_existing_field(
            &new_type.name,
            old_field,
            new_field,
            profile,
        ));
    }

    changes
}

fn added_field_change(
    new_type: &TypeDefinition,
    name: &str,
    field: &Field,
    profile: DiffProfile,
) -> SchemaElementChange {
    let required = is_required_type_ref(&field.r#type);
    match profile {
        DiffProfile::Graphql => {
            let breaking = new_type.kind == TypeKind::InputObject && required;
            let description = if breaking {
                format!(
                    "Required input field \"{name}\" added to {} (breaking)",
                    new_type.name
                )
            } else {
                format!("Field \"{name}\" added to {}", new_type.name)
            };
            SchemaElementChange {
                name: name.to_string(),
                kind: ChangeKind::Added,
                breaking,
                semver_bump: None,
                description,
            }
        }
        DiffProfile::JsonWire => {
            let (breaking, bump, description) = if required {
                (
                    true,
                    SemverBump::Major,
                    format!(
                        "Required field \"{name}\" added to {} (major)",
                        new_type.name
                    ),
                )
            } else {
                (
                    false,
                    SemverBump::Minor,
                    format!(
                        "Optional field \"{name}\" added to {} (minor)",
                        new_type.name
                    ),
                )
            };
            SchemaElementChange {
                name: name.to_string(),
                kind: ChangeKind::Added,
                breaking,
                semver_bump: Some(bump),
                description,
            }
        }
    }
}

fn diff_existing_field(
    type_name: &str,
    old_field: &Field,
    new_field: &Field,
    profile: DiffProfile,
) -> Vec<SchemaElementChange> {
    let field_name = new_field.name.as_str();
    let mut changes = Vec::new();
    let old_type_ref = format_type_reference(&old_field.r#type);
    let new_type_ref = format_type_reference(&new_field.r#type);
    if old_type_ref != new_type_ref {
        changes.push(SchemaElementChange {
            name: field_name.to_string(),
            kind: ChangeKind::Changed,
            breaking: true,
            semver_bump: profile_bump(profile, SemverBump::Major),
            description: format!(
                "Field \"{field_name}\" on {type_name} changed type from {old_type_ref} to {new_type_ref}"
            ),
        });
    }

    if old_field.directives != new_field.directives {
        changes.push(SchemaElementChange {
            name: field_name.to_string(),
            kind: ChangeKind::Changed,
            breaking: true,
            semver_bump: profile_bump(profile, SemverBump::Major),
            description: format!("Field \"{field_name}\" directives changed on {type_name}"),
        });
    }

    if old_field.description != new_field.description {
        changes.push(SchemaElementChange {
            name: field_name.to_string(),
            kind: ChangeKind::Description,
            breaking: false,
            semver_bump: profile_bump(profile, SemverBump::Patch),
            description: format!("Field \"{field_name}\" description changed on {type_name}"),
        });
    }

    changes.extend(diff_field_arguments(
        type_name, field_name, old_field, new_field, profile,
    ));
    changes
}

fn field_map(fields: &[Field]) -> BTreeMap<&str, &Field> {
    fields
        .iter()
        .map(|field| (field.name.as_str(), field))
        .collect()
}

fn diff_field_arguments(
    type_name: &str,
    field_name: &str,
    old_field: &Field,
    new_field: &Field,
    profile: DiffProfile,
) -> Vec<SchemaElementChange> {
    let old_arguments = argument_map(&old_field.arguments);
    let new_arguments = argument_map(&new_field.arguments);
    let mut changes = Vec::new();

    for (name, argument) in &new_arguments {
        if !old_arguments.contains_key(name) {
            let breaking = is_required_argument(argument);
            let bump = if breaking {
                SemverBump::Major
            } else {
                SemverBump::Minor
            };
            let description = if breaking {
                format!("Required argument \"{name}\" added to {type_name}.{field_name} (breaking)")
            } else {
                format!("Argument \"{name}\" added to {type_name}.{field_name}")
            };
            changes.push(SchemaElementChange {
                name: argument_coordinate(field_name, name),
                kind: ChangeKind::Added,
                breaking,
                semver_bump: profile_bump(profile, bump),
                description,
            });
        }
    }

    for name in old_arguments.keys() {
        if !new_arguments.contains_key(name) {
            changes.push(SchemaElementChange {
                name: argument_coordinate(field_name, name),
                kind: ChangeKind::Removed,
                breaking: true,
                semver_bump: profile_bump(profile, SemverBump::Major),
                description: format!("Argument \"{name}\" removed from {type_name}.{field_name}"),
            });
        }
    }

    for (name, new_argument) in &new_arguments {
        let Some(old_argument) = old_arguments.get(name) else {
            continue;
        };
        changes.extend(diff_existing_argument(
            type_name,
            field_name,
            old_argument,
            new_argument,
            profile,
        ));
    }

    changes
}

fn diff_existing_argument(
    type_name: &str,
    field_name: &str,
    old_argument: &FieldArgument,
    new_argument: &FieldArgument,
    profile: DiffProfile,
) -> Vec<SchemaElementChange> {
    let name = new_argument.name.as_str();
    let coord = argument_coordinate(field_name, name);
    let mut changes = Vec::new();
    let old_type_ref = format_type_reference(&old_argument.r#type);
    let new_type_ref = format_type_reference(&new_argument.r#type);
    if old_type_ref != new_type_ref {
        changes.push(SchemaElementChange {
            name: coord.clone(),
            kind: ChangeKind::Changed,
            breaking: true,
            semver_bump: profile_bump(profile, SemverBump::Major),
            description: format!(
                "Argument \"{name}\" on {type_name}.{field_name} changed type from {old_type_ref} to {new_type_ref}"
            ),
        });
    }

    if old_argument.default_value != new_argument.default_value {
        changes.push(SchemaElementChange {
            name: coord.clone(),
            kind: ChangeKind::Changed,
            breaking: true,
            semver_bump: profile_bump(profile, SemverBump::Major),
            description: format!(
                "Argument \"{name}\" default value changed on {type_name}.{field_name}"
            ),
        });
    }

    if old_argument.directives != new_argument.directives {
        changes.push(SchemaElementChange {
            name: coord.clone(),
            kind: ChangeKind::Changed,
            breaking: true,
            semver_bump: profile_bump(profile, SemverBump::Major),
            description: format!(
                "Argument \"{name}\" directives changed on {type_name}.{field_name}"
            ),
        });
    }

    if old_argument.description != new_argument.description {
        changes.push(SchemaElementChange {
            name: coord,
            kind: ChangeKind::Description,
            breaking: false,
            semver_bump: profile_bump(profile, SemverBump::Patch),
            description: format!(
                "Argument \"{name}\" description changed on {type_name}.{field_name}"
            ),
        });
    }

    changes
}

fn argument_map(arguments: &[FieldArgument]) -> BTreeMap<&str, &FieldArgument> {
    arguments
        .iter()
        .map(|argument| (argument.name.as_str(), argument))
        .collect()
}

fn argument_coordinate(field_name: &str, argument_name: &str) -> String {
    format!("{field_name}({argument_name})")
}

fn is_required_argument(argument: &FieldArgument) -> bool {
    is_required_type_ref(&argument.r#type) && argument.default_value.is_none()
}

fn is_required_type_ref(type_ref: &TypeReference) -> bool {
    type_ref
        .list_wrappers
        .first()
        .map_or(!type_ref.nullable, |wrapper| !wrapper.nullable)
}

fn format_type_reference(type_ref: &TypeReference) -> String {
    if !type_ref.list_wrappers.is_empty() {
        let mut formatted = type_ref.base.clone();
        if type_ref.leaf_nullable == Some(false) {
            formatted.push('!');
        }

        for wrapper in type_ref.list_wrappers.iter().rev() {
            formatted = format!("[{formatted}]");
            if !wrapper.nullable {
                formatted.push('!');
            }
        }

        return formatted;
    }

    let mut formatted = if type_ref.is_list {
        let item_suffix = match type_ref.list_item_nullable {
            Some(false) => "!",
            Some(true) | None => "",
        };
        format!("[{}{}]", type_ref.base, item_suffix)
    } else {
        type_ref.base.clone()
    };

    if !type_ref.nullable {
        formatted.push('!');
    }

    formatted
}
