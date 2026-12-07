//! Semantic and referential validator for `wesley.cli.canon/v1`.

use crate::command_fields::{validate_exclusive_groups, validate_flags, validate_positionals};
use crate::identifiers::{
    check_no_nul, invalid, is_dotted_command_id, is_graphql_name, is_segment, is_strict_semver,
};
use crate::type_graph::{
    TypeIndex, index_results, index_types, validate_object_acyclicity, validate_reachability,
};
use crate::{
    CanonError, CanonV1, CommandSpec, EnumDef, FORMAT_V1, ObjectDef, PROFILE_V1, ResultRef,
    ResultSpec, TypeDef,
};
use std::collections::{BTreeMap, BTreeSet};

/// Validates all structural, lexical, semantic, and referential invariants of a
/// [`CanonV1`] artifact, and returns a normalized copy with canonical set ordering.
///
/// # Errors
///
/// Returns [`CanonError`] if format/profile, identifiers, flags, positionals,
/// exclusive groups, defaults, result references, or type references are invalid.
///
/// # Panics
///
/// This function does not intentionally panic.
pub fn validate_canon(canon: &CanonV1) -> Result<CanonV1, CanonError> {
    if canon.format != FORMAT_V1 {
        return Err(CanonError::UnsupportedFormat {
            found: canon.format.clone(),
        });
    }
    if canon.profile != PROFILE_V1 {
        return Err(CanonError::UnsupportedProfile {
            found: canon.profile.clone(),
        });
    }

    validate_tool(canon)?;
    let TypeIndex { enums, objects } = index_types(&canon.types)?;
    let results = index_results(&canon.results, &objects)?;
    validate_commands(&canon.commands, &enums, &objects, &results)?;
    validate_object_acyclicity(&objects)?;
    validate_reachability(canon, &enums, &objects, &results)?;

    Ok(normalize_canon(canon))
}

fn validate_tool(canon: &CanonV1) -> Result<(), CanonError> {
    let tool = &canon.tool;
    check_no_nul("tool.name", &tool.name)?;
    check_no_nul("tool.version", &tool.version)?;
    check_no_nul("tool.intent", &tool.intent)?;
    if let Some(desc) = &tool.description {
        check_no_nul("tool.description", desc)?;
    }
    if !is_segment(&tool.name) {
        return Err(invalid(
            "tool",
            format!("invalid tool name `{}`", tool.name),
        ));
    }
    if !is_strict_semver(&tool.version) {
        return Err(invalid(
            "tool",
            format!("invalid SemVer version `{}`", tool.version),
        ));
    }
    if tool.intent.is_empty() {
        return Err(invalid("tool", "tool intent must not be empty".to_owned()));
    }
    Ok(())
}

fn validate_commands(
    commands: &[CommandSpec],
    enums: &BTreeMap<String, &EnumDef>,
    objects: &BTreeMap<String, &ObjectDef>,
    results: &BTreeMap<String, &ResultSpec>,
) -> Result<(), CanonError> {
    if commands.is_empty() {
        return Err(invalid(
            "commands",
            "contract must declare at least one command".to_owned(),
        ));
    }
    let mut ids = BTreeSet::new();
    let mut args_types = BTreeSet::new();
    let mut paths: Vec<&[String]> = Vec::with_capacity(commands.len());

    for cmd in commands {
        validate_single_command(cmd, enums, results)?;
        if !ids.insert(&cmd.id) {
            return Err(invalid(
                "commands",
                format!("duplicate command id `{}`", cmd.id),
            ));
        }
        if !args_types.insert(&cmd.args_type) {
            return Err(invalid(
                "commands",
                format!("duplicate argsType `{}`", cmd.args_type),
            ));
        }
        if enums.contains_key(&cmd.args_type) || objects.contains_key(&cmd.args_type) {
            return Err(invalid(
                "commands",
                format!("argsType `{}` collides with type name", cmd.args_type),
            ));
        }
        paths.push(&cmd.path);
    }

    for (i, left) in paths.iter().enumerate() {
        for (j, right) in paths.iter().enumerate() {
            if i != j && left.len() < right.len() && right.starts_with(left) {
                return Err(invalid(
                    "commands",
                    format!(
                        "command `{}` is a strict prefix of `{}`",
                        left.join("."),
                        right.join(".")
                    ),
                ));
            }
        }
    }
    Ok(())
}

fn validate_single_command(
    cmd: &CommandSpec,
    enums: &BTreeMap<String, &EnumDef>,
    results: &BTreeMap<String, &ResultSpec>,
) -> Result<(), CanonError> {
    check_no_nul("command.id", &cmd.id)?;
    check_no_nul("command.argsType", &cmd.args_type)?;
    check_no_nul("command.intent", &cmd.intent)?;
    if let Some(desc) = &cmd.description {
        check_no_nul("command.description", desc)?;
    }
    if !is_dotted_command_id(&cmd.id) {
        return Err(invalid(
            "command",
            format!("invalid command id `{}`", cmd.id),
        ));
    }
    let expected_path: Vec<String> = cmd.id.split('.').map(ToOwned::to_owned).collect();
    if cmd.path != expected_path {
        return Err(invalid(
            "command",
            format!("command `{}` path must match dotted id", cmd.id),
        ));
    }
    if !is_graphql_name(&cmd.args_type) {
        return Err(invalid(
            "command",
            format!("invalid argsType `{}` on `{}`", cmd.args_type, cmd.id),
        ));
    }
    if cmd.intent.is_empty() {
        return Err(invalid(
            "command",
            format!("command `{}` intent must not be empty", cmd.id),
        ));
    }

    let mut fields = BTreeMap::new();
    validate_positionals(&cmd.positionals, &cmd.id, enums, &mut fields)?;
    validate_flags(&cmd.flags, &cmd.id, enums, &mut fields)?;
    validate_exclusive_groups(&cmd.exclusive_groups, &cmd.id, &fields)?;
    validate_emits(&cmd.emits, &cmd.id, results)?;
    Ok(())
}

fn validate_emits(
    emits: &[ResultRef],
    cmd_id: &str,
    results: &BTreeMap<String, &ResultSpec>,
) -> Result<(), CanonError> {
    let mut seen = BTreeSet::new();
    for r in emits {
        let Some(decl) = results.get(&r.id) else {
            return Err(CanonError::UnresolvedReference {
                kind: "result".to_owned(),
                reference: r.id.clone(),
                from: cmd_id.to_owned(),
            });
        };
        if decl.version != r.version {
            return Err(CanonError::UnresolvedReference {
                kind: "result".to_owned(),
                reference: format!("{}@{}", r.id, r.version),
                from: cmd_id.to_owned(),
            });
        }
        if !seen.insert(&r.id) {
            return Err(invalid(
                "command",
                format!("duplicate emitted result `{}` on `{cmd_id}`", r.id),
            ));
        }
    }
    Ok(())
}

fn normalize_canon(canon: &CanonV1) -> CanonV1 {
    let mut out = canon.clone();
    out.commands.sort_by(|a, b| a.id.cmp(&b.id));
    for cmd in &mut out.commands {
        cmd.positionals.sort_by_key(|p| p.index);
        cmd.flags.sort_by(|a, b| a.long.cmp(&b.long));
        cmd.exclusive_groups.sort_by(|a, b| a.group.cmp(&b.group));
        for grp in &mut cmd.exclusive_groups {
            grp.members.sort();
        }
        cmd.emits.sort_by(|a, b| a.id.cmp(&b.id));
    }
    out.results.sort_by(|a, b| a.id.cmp(&b.id));
    out.types.sort_by(|a, b| type_name(a).cmp(type_name(b)));
    for ty in &mut out.types {
        match ty {
            TypeDef::Enum(e) => e.values.sort_by(|a, b| a.name.cmp(&b.name)),
            TypeDef::Object(o) => o.fields.sort_by(|a, b| a.name.cmp(&b.name)),
        }
    }
    out
}

fn type_name(ty: &TypeDef) -> &str {
    match ty {
        TypeDef::Enum(e) => &e.name,
        TypeDef::Object(o) => &o.name,
    }
}
