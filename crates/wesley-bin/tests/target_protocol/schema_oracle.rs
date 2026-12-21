//! JSON Schema oracle helpers loading committed `schemas/wesley-target-*-v1.schema.json`
//! and `test/fixtures/external-targets/hello-wesley-target` files.

use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("wesley-bin manifest dir should live two levels below repository root")
        .to_path_buf()
}

pub(crate) fn read_repo_text(relative: &str) -> String {
    let path = repo_root().join(relative);
    fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!("failed to read `{}`: {error}", path.display());
    })
}

pub(crate) fn read_repo_json(relative: &str) -> Value {
    let text = read_repo_text(relative);
    serde_json::from_str(&text).unwrap_or_else(|error| {
        panic!("failed to parse JSON `{relative}`: {error}");
    })
}

fn local_schema_ref(reference: &str) -> Option<&'static str> {
    match reference {
        "wesley-target-artifact-manifest-v1.schema.json#" => {
            Some("schemas/wesley-target-artifact-manifest-v1.schema.json")
        }
        "wesley-target-diagnostic-v1.schema.json#" => {
            Some("schemas/wesley-target-diagnostic-v1.schema.json")
        }
        _ => None,
    }
}

fn inline_local_schema_refs(value: &mut Value) {
    match value {
        Value::Object(object) => {
            if let Some(Value::String(reference)) = object.get("$ref")
                && let Some(path) = local_schema_ref(reference)
            {
                let mut target = read_repo_json(path);
                inline_local_schema_refs(&mut target);
                *value = target;
                return;
            }
            for child in object.values_mut() {
                inline_local_schema_refs(child);
            }
        }
        Value::Array(items) => {
            for child in items {
                inline_local_schema_refs(child);
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

pub(crate) fn assert_valid_against_schema(schema_path: &str, label: &str, instance: &Value) {
    let mut schema = read_repo_json(schema_path);
    inline_local_schema_refs(&mut schema);
    let validator = jsonschema::validator_for(&schema)
        .unwrap_or_else(|error| panic!("failed to compile schema `{schema_path}`: {error}"));
    let errors: Vec<String> = validator
        .iter_errors(instance)
        .map(|error| format!("{error}"))
        .collect();
    assert!(
        errors.is_empty(),
        "{label} failed `{schema_path}` validation:\n{}",
        errors.join("\n")
    );
}
