//! This module owns the spelling of GraphQL literal values in normalized SDL:
//! directive arguments and default values, rendered from their JSON form.

use crate::domain::ir::TypeReference;
use std::collections::{BTreeMap, BTreeSet};

/// For each input object type, the declared type of each of its fields.
pub(super) type InputObjectFieldTypes = BTreeMap<String, BTreeMap<String, TypeReference>>;

/// Passed where literals are written without looking inside input objects:
/// the fields of an object value are then rendered with no expected type.
pub(super) static UNTYPED_INPUT_OBJECTS: InputObjectFieldTypes = BTreeMap::new();

pub(super) fn render_graphql_value(
    value: &serde_json::Value,
    expected_type: Option<&TypeReference>,
    enum_type_names: &BTreeSet<String>,
    input_object_field_types: &InputObjectFieldTypes,
) -> String {
    match value {
        serde_json::Value::Null => "null".to_string(),
        serde_json::Value::Bool(value) => value.to_string(),
        serde_json::Value::Number(value) => value.to_string(),
        serde_json::Value::String(text) => {
            if expected_type
                .filter(|type_reference| {
                    !type_reference.is_list && enum_type_names.contains(&type_reference.base)
                })
                .is_some()
            {
                return text.clone();
            }

            value.to_string()
        }
        serde_json::Value::Array(values) => {
            let item_type = expected_type.and_then(list_item_type_reference);
            let rendered = values
                .iter()
                .map(|value| {
                    render_graphql_value(
                        value,
                        item_type.as_ref(),
                        enum_type_names,
                        input_object_field_types,
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            format!("[{rendered}]")
        }
        serde_json::Value::Object(fields) => {
            if fields.is_empty() {
                return "{}".to_string();
            }

            // An enum literal and a string have one JSON form, so a field is
            // written as an enum only when its declared type is known.
            let field_types = expected_type
                .filter(|type_reference| !type_reference.is_list)
                .and_then(|type_reference| input_object_field_types.get(&type_reference.base));
            let mut entries = fields.iter().collect::<Vec<_>>();
            entries.sort_by_key(|(key, _)| *key);
            let rendered = entries
                .into_iter()
                .map(|(key, value)| {
                    format!(
                        "{key}: {}",
                        render_graphql_value(
                            value,
                            field_types.and_then(|types| types.get(key)),
                            enum_type_names,
                            input_object_field_types
                        )
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            format!("{{ {rendered} }}")
        }
    }
}

fn list_item_type_reference(type_reference: &TypeReference) -> Option<TypeReference> {
    if !type_reference.is_list {
        return None;
    }

    if type_reference.list_wrappers.is_empty() {
        return Some(TypeReference {
            base: type_reference.base.clone(),
            nullable: type_reference.list_item_nullable.unwrap_or(true),
            is_list: false,
            list_item_nullable: None,
            list_wrappers: Vec::new(),
            leaf_nullable: None,
        });
    }

    let remaining_wrappers = type_reference.list_wrappers[1..].to_vec();
    if remaining_wrappers.is_empty() {
        return Some(TypeReference {
            base: type_reference.base.clone(),
            nullable: type_reference.leaf_nullable.unwrap_or(true),
            is_list: false,
            list_item_nullable: None,
            list_wrappers: Vec::new(),
            leaf_nullable: None,
        });
    }

    Some(TypeReference {
        base: type_reference.base.clone(),
        nullable: remaining_wrappers[0].nullable,
        is_list: true,
        list_item_nullable: Some(
            remaining_wrappers
                .get(1)
                .map(|wrapper| wrapper.nullable)
                .unwrap_or(type_reference.leaf_nullable.unwrap_or(true)),
        ),
        list_wrappers: remaining_wrappers,
        leaf_nullable: type_reference.leaf_nullable,
    })
}
