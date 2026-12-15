//! Compatibility exports for the IR types and Wesley's canonical hashing.

use indexmap::IndexMap;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

pub use wesley_ir::{
    DirectiveApplication, DirectiveDefinition, DirectiveLocation, EnumMemberDirectives, Field,
    FieldArgument, IR_SCHEMA_VERSION, IR_SCHEMA_VERSION_1_0, IR_SCHEMA_VERSION_1_1, Metadata,
    OperationRoots, TypeDefinition, TypeKind, TypeListWrapper, TypeReference, UnitMeta, WesleyIR,
};

/// Computes the canonical registry hash for the given IR.
///
/// # Errors
///
/// Propagates a JSON serialization error if the IR with its metadata removed cannot be
/// encoded for hashing.
pub fn compute_registry_hash(ir: &WesleyIR) -> Result<String, serde_json::Error> {
    let mut parity_ir = ir.clone();
    parity_ir.metadata = None;

    let json = to_canonical_json(&parity_ir)?;
    Ok(compute_content_hash(&json))
}

/// Computes a deterministic SHA-256 registry hash for each object type in the IR
/// over its transitive type-reference closure.
///
/// Each entry maps an object type name to the canonical registry hash of a sub-IR
/// containing that type, every type it transitively reaches (via fields, field
/// arguments, implemented interfaces, union members, and used directive
/// definitions), and any enum-value or directive definitions used in that closure,
/// sorted canonically by name.
///
/// # Errors
///
/// Propagates a JSON serialization error if any type closure cannot be encoded
/// for hashing.
pub fn compute_type_hashes(ir: &WesleyIR) -> Result<BTreeMap<String, String>, serde_json::Error> {
    let type_index: BTreeMap<&str, &TypeDefinition> =
        ir.types.iter().map(|ty| (ty.name.as_str(), ty)).collect();
    let directive_index: BTreeMap<&str, &DirectiveDefinition> = ir
        .directive_definitions
        .iter()
        .map(|def| (def.name.as_str(), def))
        .collect();

    let mut hashes = BTreeMap::new();
    for ty in &ir.types {
        if ty.kind != TypeKind::Object {
            continue;
        }
        let closure_ir = build_type_closure_ir(ir, &type_index, &directive_index, ty.name.as_str());
        let hash = compute_registry_hash(&closure_ir)?;
        hashes.insert(ty.name.clone(), hash);
    }
    Ok(hashes)
}

pub(crate) fn build_type_closure_ir(
    ir: &WesleyIR,
    type_index: &BTreeMap<&str, &TypeDefinition>,
    directive_index: &BTreeMap<&str, &DirectiveDefinition>,
    root_type_name: &str,
) -> WesleyIR {
    let mut visited_types = BTreeSet::new();
    let mut visited_directives = BTreeSet::new();
    let mut pending_types = vec![root_type_name.to_owned()];
    let mut pending_directives = Vec::new();

    while !pending_types.is_empty() || !pending_directives.is_empty() {
        while let Some(type_name) = pending_types.pop() {
            if !visited_types.insert(type_name.clone()) {
                continue;
            }
            if let Some(ty) = type_index.get(type_name.as_str()) {
                collect_type_dependencies(
                    ty,
                    ir.enum_value_directives.get(ty.name.as_str()),
                    &mut pending_types,
                    &mut pending_directives,
                );
            }
        }
        while let Some(dir_name) = pending_directives.pop() {
            if !visited_directives.insert(dir_name.clone()) {
                continue;
            }
            if let Some(def) = directive_index.get(dir_name.as_str()) {
                collect_argument_dependencies(
                    &def.arguments,
                    &mut pending_types,
                    &mut pending_directives,
                );
            }
        }
    }

    let mut types = Vec::with_capacity(visited_types.len());
    if let Some(root_ty) = type_index.get(root_type_name) {
        types.push((*root_ty).clone());
    }
    for name in &visited_types {
        if name != root_type_name
            && let Some(ty) = type_index.get(name.as_str())
        {
            types.push((*ty).clone());
        }
    }
    let directive_definitions = visited_directives
        .iter()
        .filter_map(|name| directive_index.get(name.as_str()).map(|def| (*def).clone()))
        .collect();
    let enum_value_directives: IndexMap<String, EnumMemberDirectives> = visited_types
        .iter()
        .filter_map(|name| {
            ir.enum_value_directives
                .get(name.as_str())
                .map(|dirs| (name.clone(), dirs.clone()))
        })
        .collect();
    // A type's closure has no operation roots, so it stays at the oldest version
    // that can hold it and per-type hashes do not bind the schema's roots.
    let version = if enum_value_directives.is_empty() {
        IR_SCHEMA_VERSION_1_0.to_owned()
    } else {
        IR_SCHEMA_VERSION_1_1.to_owned()
    };

    WesleyIR {
        version,
        metadata: None,
        types,
        directive_definitions,
        enum_value_directives,
        schema_directives: IndexMap::new(),
        operation_roots: None,
    }
}

fn collect_type_dependencies(
    ty: &TypeDefinition,
    enum_directives: Option<&EnumMemberDirectives>,
    pending_types: &mut Vec<String>,
    pending_directives: &mut Vec<String>,
) {
    pending_types.extend(ty.implements.iter().cloned());
    pending_types.extend(ty.union_members.iter().cloned());
    pending_directives.extend(ty.directives.keys().cloned());

    for field in &ty.fields {
        pending_types.push(field.r#type.base.clone());
        pending_directives.extend(field.directives.keys().cloned());
        collect_argument_dependencies(&field.arguments, pending_types, pending_directives);
    }

    if let Some(member_map) = enum_directives {
        for apps in member_map.values() {
            pending_directives.extend(apps.iter().map(|app| app.name.clone()));
        }
    }
}

fn collect_argument_dependencies(
    arguments: &[FieldArgument],
    pending_types: &mut Vec<String>,
    pending_directives: &mut Vec<String>,
) {
    for arg in arguments {
        pending_types.push(arg.r#type.base.clone());
        pending_directives.extend(arg.directives.keys().cloned());
    }
}

/// Computes a stable SHA-256 hex hash for arbitrary UTF-8 content.
pub fn compute_content_hash(content: &str) -> String {
    compute_content_hash_bytes(content.as_bytes())
}

/// Computes a stable SHA-256 hex hash for arbitrary bytes.
pub fn compute_content_hash_bytes(content: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content);
    let result = hasher.finalize();

    hex::encode(result)
}

/// Serializes a value to a canonical JSON string (sorted keys, no whitespace).
///
/// # Errors
///
/// Returns the serializer’s error when the input cannot be represented as JSON, for
/// example when a map has a compound key, or when encoding the sorted JSON value fails.
pub fn to_canonical_json<T: Serialize>(value: &T) -> Result<String, serde_json::Error> {
    let val = serde_json::to_value(value)?;
    let sorted_val = sort_json_value(val);
    serde_json::to_string(&sorted_val)
}

fn sort_json_value(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Object(map) => {
            let mut sorted_map = serde_json::Map::new();
            let mut keys: Vec<String> = map.keys().cloned().collect();
            keys.sort();
            for key in keys {
                if let Some(val) = map.get(&key) {
                    sorted_map.insert(key, sort_json_value(val.clone()));
                }
            }
            serde_json::Value::Object(sorted_map)
        }
        serde_json::Value::Array(arr) => {
            serde_json::Value::Array(arr.into_iter().map(sort_json_value).collect())
        }
        _ => value,
    }
}
