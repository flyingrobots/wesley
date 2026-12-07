//! Command positional, flag, default, and exclusive-group validation for `cli/v1`.

use crate::identifiers::{check_no_nul, invalid, is_graphql_name, is_long_flag, is_short_flag};
use crate::{
    ArgType, ArgTypeKind, CanonError, EnumDef, ExclusiveGroupSpec, FlagDefault, FlagSpec,
    PositionalSpec,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy)]
pub(crate) struct FieldMeta {
    pub(crate) required: bool,
    pub(crate) has_default: bool,
}

pub(crate) fn validate_positionals(
    positionals: &[PositionalSpec],
    cmd_id: &str,
    enums: &BTreeMap<String, &EnumDef>,
    fields: &mut BTreeMap<String, FieldMeta>,
) -> Result<(), CanonError> {
    let mut by_index: BTreeMap<u32, &PositionalSpec> = BTreeMap::new();
    for pos in positionals {
        check_no_nul("positional.name", &pos.name)?;
        if let Some(desc) = &pos.description {
            check_no_nul("positional.description", desc)?;
        }
        if !is_graphql_name(&pos.name) {
            return Err(invalid(
                "positional",
                format!("invalid field name `{}` on `{cmd_id}`", pos.name),
            ));
        }
        if by_index.insert(pos.index, pos).is_some() {
            return Err(invalid(
                "positional",
                format!("duplicate positional index {} on `{cmd_id}`", pos.index),
            ));
        }
        validate_arg_type(&pos.arg_type, cmd_id, enums, true)?;
        if pos.rest != pos.arg_type.list {
            return Err(invalid(
                "positional",
                format!(
                    "positional `{}` rest={} must match list={} on `{cmd_id}`",
                    pos.name, pos.rest, pos.arg_type.list
                ),
            ));
        }
        if fields
            .insert(
                pos.name.clone(),
                FieldMeta {
                    required: pos.arg_type.required,
                    has_default: false,
                },
            )
            .is_some()
        {
            return Err(invalid(
                "positional",
                format!("duplicate field name `{}` on `{cmd_id}`", pos.name),
            ));
        }
    }

    let mut saw_optional = false;
    let expected_len = u32::try_from(by_index.len())
        .map_err(|_| invalid("positional", format!("too many positionals on `{cmd_id}`")))?;
    for expected in 0..expected_len {
        let Some(pos) = by_index.get(&expected) else {
            return Err(invalid(
                "positional",
                format!("missing positional index {expected} on `{cmd_id}`"),
            ));
        };
        if pos.rest && expected.saturating_add(1) != expected_len {
            return Err(invalid(
                "positional",
                format!("rest positional `{}` must be final on `{cmd_id}`", pos.name),
            ));
        }
        if !pos.arg_type.required {
            saw_optional = true;
        } else if saw_optional {
            return Err(invalid(
                "positional",
                format!(
                    "required positional `{}` cannot follow optional positional on `{cmd_id}`",
                    pos.name
                ),
            ));
        }
    }
    Ok(())
}

pub(crate) fn validate_flags(
    flags: &[FlagSpec],
    cmd_id: &str,
    enums: &BTreeMap<String, &EnumDef>,
    fields: &mut BTreeMap<String, FieldMeta>,
) -> Result<(), CanonError> {
    let mut longs = BTreeSet::new();
    let mut shorts = BTreeSet::new();
    for flag in flags {
        check_no_nul("flag.long", &flag.long)?;
        check_no_nul("flag.name", &flag.name)?;
        if let Some(desc) = &flag.description {
            check_no_nul("flag.description", desc)?;
        }
        if !is_long_flag(&flag.long) {
            return Err(invalid(
                "flag",
                format!("invalid long flag `{}` on `{cmd_id}`", flag.long),
            ));
        }
        if flag.long == "--help" || flag.long == "--version" {
            return Err(invalid(
                "flag",
                format!("reserved flag `{}` on `{cmd_id}`", flag.long),
            ));
        }
        if !longs.insert(&flag.long) {
            return Err(invalid(
                "flag",
                format!("duplicate long flag `{}` on `{cmd_id}`", flag.long),
            ));
        }
        if let Some(short) = &flag.short {
            check_no_nul("flag.short", short)?;
            if !is_short_flag(short) || short == "-h" {
                return Err(invalid(
                    "flag",
                    format!("invalid or reserved short flag `{short}` on `{cmd_id}`"),
                ));
            }
            if !shorts.insert(short) {
                return Err(invalid(
                    "flag",
                    format!("duplicate short flag `{short}` on `{cmd_id}`"),
                ));
            }
        }
        if !is_graphql_name(&flag.name) {
            return Err(invalid(
                "flag",
                format!("invalid field name `{}` on `{cmd_id}`", flag.name),
            ));
        }
        validate_arg_type(&flag.arg_type, cmd_id, enums, false)?;
        validate_flag_default(flag, cmd_id, enums)?;

        if fields
            .insert(
                flag.name.clone(),
                FieldMeta {
                    required: flag.arg_type.required,
                    has_default: flag.default.is_some(),
                },
            )
            .is_some()
        {
            return Err(invalid(
                "flag",
                format!("duplicate field name `{}` on `{cmd_id}`", flag.name),
            ));
        }
    }
    Ok(())
}

fn validate_arg_type(
    ty: &ArgType,
    cmd_id: &str,
    enums: &BTreeMap<String, &EnumDef>,
    is_positional: bool,
) -> Result<(), CanonError> {
    match ty.kind {
        ArgTypeKind::Scalar => match ty.name.as_str() {
            "String" | "Int" => Ok(()),
            "Boolean" => {
                if is_positional {
                    return Err(invalid(
                        "positional",
                        format!("Boolean is flag-only on `{cmd_id}`"),
                    ));
                }
                if ty.list {
                    return Err(invalid(
                        "flag",
                        format!("Boolean list is unsupported on `{cmd_id}`"),
                    ));
                }
                Ok(())
            }
            other => Err(invalid(
                "argType",
                format!("unsupported scalar `{other}` on `{cmd_id}`"),
            )),
        },
        ArgTypeKind::Enum => {
            if !enums.contains_key(&ty.name) {
                return Err(CanonError::UnresolvedReference {
                    kind: "enum".to_owned(),
                    reference: ty.name.clone(),
                    from: cmd_id.to_owned(),
                });
            }
            Ok(())
        }
    }
}

fn validate_flag_default(
    flag: &FlagSpec,
    cmd_id: &str,
    enums: &BTreeMap<String, &EnumDef>,
) -> Result<(), CanonError> {
    if flag.arg_type.kind == ArgTypeKind::Scalar && flag.arg_type.name == "Boolean" {
        if flag.arg_type.required {
            if flag.default != Some(FlagDefault::Boolean(false)) {
                return Err(invalid(
                    "flag",
                    format!("required Boolean `{}` must default to false", flag.name),
                ));
            }
        } else if flag.default.is_some() {
            return Err(invalid(
                "flag",
                format!("optional Boolean `{}` cannot have a default", flag.name),
            ));
        }
        return Ok(());
    }

    let Some(default) = &flag.default else {
        return Ok(());
    };
    if !flag.arg_type.required || flag.arg_type.list {
        return Err(invalid(
            "flag",
            format!("default not allowed on `{}` in `{cmd_id}`", flag.name),
        ));
    }
    match (flag.arg_type.kind, flag.arg_type.name.as_str(), default) {
        (ArgTypeKind::Scalar, "String", FlagDefault::String(s)) => check_no_nul("flag.default", s),
        (ArgTypeKind::Scalar, "Int", FlagDefault::Int(_)) => Ok(()),
        (ArgTypeKind::Enum, enum_name, FlagDefault::String(member)) => {
            let Some(def) = enums.get(enum_name) else {
                return Err(CanonError::UnresolvedReference {
                    kind: "enum".to_owned(),
                    reference: enum_name.to_owned(),
                    from: cmd_id.to_owned(),
                });
            };
            if !def.values.iter().any(|v| &v.name == member) {
                return Err(invalid(
                    "flag",
                    format!("default `{member}` is not a member of `{enum_name}` on `{cmd_id}`"),
                ));
            }
            Ok(())
        }
        _ => Err(invalid(
            "flag",
            format!("default type mismatch on `{}` in `{cmd_id}`", flag.name),
        )),
    }
}

pub(crate) fn validate_exclusive_groups(
    groups: &[ExclusiveGroupSpec],
    cmd_id: &str,
    fields: &BTreeMap<String, FieldMeta>,
) -> Result<(), CanonError> {
    let mut group_names = BTreeSet::new();
    let mut assigned_fields = BTreeSet::new();
    for group in groups {
        check_no_nul("exclusiveGroup.group", &group.group)?;
        if !is_graphql_name(&group.group) {
            return Err(invalid(
                "exclusiveGroup",
                format!("invalid group name `{}` on `{cmd_id}`", group.group),
            ));
        }
        if !group_names.insert(&group.group) {
            return Err(invalid(
                "exclusiveGroup",
                format!("duplicate group `{}` on `{cmd_id}`", group.group),
            ));
        }
        if group.members.len() < 2 {
            return Err(invalid(
                "exclusiveGroup",
                format!("group `{}` needs at least 2 members", group.group),
            ));
        }
        let mut local_members = BTreeSet::new();
        for member in &group.members {
            if !local_members.insert(member) {
                return Err(invalid(
                    "exclusiveGroup",
                    format!("duplicate member `{member}` in `{}`", group.group),
                ));
            }
            let Some(meta) = fields.get(member) else {
                return Err(CanonError::UnresolvedReference {
                    kind: "field".to_owned(),
                    reference: member.clone(),
                    from: cmd_id.to_owned(),
                });
            };
            if meta.required || meta.has_default {
                return Err(invalid(
                    "exclusiveGroup",
                    format!("member `{member}` must be optional without default"),
                ));
            }
            if !assigned_fields.insert(member) {
                return Err(invalid(
                    "exclusiveGroup",
                    format!("field `{member}` belongs to multiple exclusive groups"),
                ));
            }
        }
    }
    Ok(())
}
