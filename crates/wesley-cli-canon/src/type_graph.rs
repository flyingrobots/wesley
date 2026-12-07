//! Type graph, result indexing, acyclicity, and reachability validation for `cli/v1`.

use crate::identifiers::{check_no_nul, invalid, is_graphql_name, is_result_id, is_strict_semver};
use crate::{ArgTypeKind, CanonError, CanonV1, EnumDef, ObjectDef, ResultSpec, TypeDef, TypeRef};
use std::collections::{BTreeMap, BTreeSet};

const MAX_TYPE_REF_DEPTH: usize = 16;

pub(crate) struct TypeIndex<'a> {
    pub(crate) enums: BTreeMap<String, &'a EnumDef>,
    pub(crate) objects: BTreeMap<String, &'a ObjectDef>,
}

pub(crate) fn index_types(types: &[TypeDef]) -> Result<TypeIndex<'_>, CanonError> {
    let mut enums = BTreeMap::new();
    let mut objects = BTreeMap::new();
    for ty in types {
        match ty {
            TypeDef::Enum(e) => {
                validate_enum_def(e)?;
                if enums.contains_key(&e.name) || objects.contains_key(&e.name) {
                    return Err(invalid(
                        "types",
                        format!("duplicate type name `{}`", e.name),
                    ));
                }
                enums.insert(e.name.clone(), e);
            }
            TypeDef::Object(o) => {
                if enums.contains_key(&o.name) || objects.contains_key(&o.name) {
                    return Err(invalid(
                        "types",
                        format!("duplicate type name `{}`", o.name),
                    ));
                }
                objects.insert(o.name.clone(), o);
            }
        }
    }
    for obj in objects.values() {
        validate_object_def(obj, &enums, &objects)?;
    }
    Ok(TypeIndex { enums, objects })
}

fn validate_enum_def(e: &EnumDef) -> Result<(), CanonError> {
    check_no_nul("enum.name", &e.name)?;
    if let Some(desc) = &e.description {
        check_no_nul("enum.description", desc)?;
    }
    if !is_graphql_name(&e.name) {
        return Err(invalid("types", format!("invalid enum name `{}`", e.name)));
    }
    if e.values.is_empty() {
        return Err(invalid(
            "types",
            format!("enum `{}` must have at least one value", e.name),
        ));
    }
    let mut seen = BTreeSet::new();
    for val in &e.values {
        check_no_nul("enum.value.name", &val.name)?;
        if let Some(desc) = &val.description {
            check_no_nul("enum.value.description", desc)?;
        }
        if !is_graphql_name(&val.name) {
            return Err(invalid(
                "types",
                format!("invalid enum value `{}` on `{}`", val.name, e.name),
            ));
        }
        if !seen.insert(&val.name) {
            return Err(invalid(
                "types",
                format!("duplicate enum value `{}` on `{}`", val.name, e.name),
            ));
        }
    }
    Ok(())
}

fn validate_object_def(
    obj: &ObjectDef,
    enums: &BTreeMap<String, &EnumDef>,
    objects: &BTreeMap<String, &ObjectDef>,
) -> Result<(), CanonError> {
    check_no_nul("object.name", &obj.name)?;
    if let Some(desc) = &obj.description {
        check_no_nul("object.description", desc)?;
    }
    if !is_graphql_name(&obj.name) {
        return Err(invalid(
            "types",
            format!("invalid object name `{}`", obj.name),
        ));
    }
    if obj.fields.is_empty() {
        return Err(invalid(
            "types",
            format!("object `{}` must have at least one field", obj.name),
        ));
    }
    let mut seen = BTreeSet::new();
    for field in &obj.fields {
        check_no_nul("object.field.name", &field.name)?;
        if let Some(desc) = &field.description {
            check_no_nul("object.field.description", desc)?;
        }
        if !is_graphql_name(&field.name) {
            return Err(invalid(
                "types",
                format!("invalid field name `{}` on `{}`", field.name, obj.name),
            ));
        }
        if !seen.insert(&field.name) {
            return Err(invalid(
                "types",
                format!("duplicate field `{}` on `{}`", field.name, obj.name),
            ));
        }
        validate_type_ref(&field.field_type, &obj.name, enums, objects, 0)?;
    }
    Ok(())
}

fn validate_type_ref(
    ty: &TypeRef,
    from: &str,
    enums: &BTreeMap<String, &EnumDef>,
    objects: &BTreeMap<String, &ObjectDef>,
    depth: usize,
) -> Result<(), CanonError> {
    if depth > MAX_TYPE_REF_DEPTH {
        return Err(invalid(
            "types",
            format!("list nesting exceeds {MAX_TYPE_REF_DEPTH} on `{from}`"),
        ));
    }
    match ty {
        TypeRef::Scalar { .. } => Ok(()),
        TypeRef::Enum { name, .. } => {
            if !enums.contains_key(name) {
                return Err(CanonError::UnresolvedReference {
                    kind: "enum".to_owned(),
                    reference: name.clone(),
                    from: from.to_owned(),
                });
            }
            Ok(())
        }
        TypeRef::Object { name, .. } => {
            if !objects.contains_key(name) {
                return Err(CanonError::UnresolvedReference {
                    kind: "object".to_owned(),
                    reference: name.clone(),
                    from: from.to_owned(),
                });
            }
            Ok(())
        }
        TypeRef::List { element, .. } => {
            validate_type_ref(element, from, enums, objects, depth.saturating_add(1))
        }
    }
}

pub(crate) fn index_results<'a>(
    results: &'a [ResultSpec],
    objects: &BTreeMap<String, &ObjectDef>,
) -> Result<BTreeMap<String, &'a ResultSpec>, CanonError> {
    let mut map = BTreeMap::new();
    for res in results {
        check_no_nul("result.id", &res.id)?;
        check_no_nul("result.version", &res.version)?;
        check_no_nul("result.rootType", &res.root_type)?;
        if !is_result_id(&res.id) {
            return Err(invalid(
                "results",
                format!("invalid result id `{}`", res.id),
            ));
        }
        if !is_strict_semver(&res.version) {
            return Err(invalid(
                "results",
                format!("invalid SemVer `{}` on result `{}`", res.version, res.id),
            ));
        }
        if !objects.contains_key(&res.root_type) {
            return Err(CanonError::UnresolvedReference {
                kind: "object".to_owned(),
                reference: res.root_type.clone(),
                from: res.id.clone(),
            });
        }
        if map.insert(res.id.clone(), res).is_some() {
            return Err(invalid(
                "results",
                format!("duplicate result id `{}`", res.id),
            ));
        }
    }
    Ok(map)
}

pub(crate) fn validate_object_acyclicity(
    objects: &BTreeMap<String, &ObjectDef>,
) -> Result<(), CanonError> {
    let mut state: BTreeMap<&str, u8> = BTreeMap::new();
    for name in objects.keys() {
        if state.get(name.as_str()).copied().unwrap_or(0) == 0 {
            dfs_object(name, objects, &mut state)?;
        }
    }
    Ok(())
}

fn dfs_object<'a>(
    name: &'a str,
    objects: &BTreeMap<String, &'a ObjectDef>,
    state: &mut BTreeMap<&'a str, u8>,
) -> Result<(), CanonError> {
    state.insert(name, 1);
    if let Some(obj) = objects.get(name) {
        for field in &obj.fields {
            if let Some(target) = extract_object_ref(&field.field_type) {
                match state.get(target).copied().unwrap_or(0) {
                    1 => {
                        return Err(invalid(
                            "types",
                            format!("recursive object cycle involving `{target}`"),
                        ));
                    }
                    0 => dfs_object(target, objects, state)?,
                    _ => {}
                }
            }
        }
    }
    state.insert(name, 2);
    Ok(())
}

fn extract_object_ref(ty: &TypeRef) -> Option<&str> {
    match ty {
        TypeRef::Object { name, .. } => Some(name.as_str()),
        TypeRef::List { element, .. } => extract_object_ref(element),
        TypeRef::Scalar { .. } | TypeRef::Enum { .. } => None,
    }
}

pub(crate) fn validate_reachability(
    canon: &CanonV1,
    enums: &BTreeMap<String, &EnumDef>,
    objects: &BTreeMap<String, &ObjectDef>,
    results: &BTreeMap<String, &ResultSpec>,
) -> Result<(), CanonError> {
    let mut used_results = BTreeSet::new();
    let mut reachable_types = BTreeSet::new();
    let mut queue = Vec::new();

    for cmd in &canon.commands {
        for pos in &cmd.positionals {
            if pos.arg_type.kind == ArgTypeKind::Enum {
                reachable_types.insert(pos.arg_type.name.as_str());
            }
        }
        for flag in &cmd.flags {
            if flag.arg_type.kind == ArgTypeKind::Enum {
                reachable_types.insert(flag.arg_type.name.as_str());
            }
        }
        for r in &cmd.emits {
            used_results.insert(r.id.as_str());
        }
    }

    for id in results.keys() {
        if !used_results.contains(id.as_str()) {
            return Err(invalid("results", format!("unreferenced result `{id}`")));
        }
    }

    for res in &canon.results {
        if reachable_types.insert(res.root_type.as_str()) {
            queue.push(res.root_type.as_str());
        }
    }

    while let Some(obj_name) = queue.pop() {
        if let Some(obj) = objects.get(obj_name) {
            for field in &obj.fields {
                collect_type_refs(&field.field_type, &mut reachable_types, &mut queue);
            }
        }
    }

    for name in enums.keys().chain(objects.keys()) {
        if !reachable_types.contains(name.as_str()) {
            return Err(invalid("types", format!("unreachable type `{name}`")));
        }
    }
    Ok(())
}

fn collect_type_refs<'a>(
    ty: &'a TypeRef,
    reachable: &mut BTreeSet<&'a str>,
    queue: &mut Vec<&'a str>,
) {
    match ty {
        TypeRef::Scalar { .. } => {}
        TypeRef::Enum { name, .. } => {
            reachable.insert(name.as_str());
        }
        TypeRef::Object { name, .. } => {
            if reachable.insert(name.as_str()) {
                queue.push(name.as_str());
            }
        }
        TypeRef::List { element, .. } => collect_type_refs(element, reachable, queue),
    }
}
