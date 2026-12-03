//! Compatibility exports for the IR types and Wesley's canonical hashing.

use serde::Serialize;
use sha2::{Digest, Sha256};

pub use wesley_ir::{
    DirectiveApplication, DirectiveDefinition, DirectiveLocation, EnumMemberDirectives, Field,
    FieldArgument, IR_SCHEMA_VERSION, IR_SCHEMA_VERSION_1_0, Metadata, TypeDefinition, TypeKind,
    TypeListWrapper, TypeReference, UnitMeta, WesleyIR,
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
