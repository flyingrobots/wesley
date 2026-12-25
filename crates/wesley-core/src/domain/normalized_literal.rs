//! This module owns the spelling of GraphQL literal values in normalized SDL:
//! directive arguments and default values, rendered from their JSON form.

use crate::domain::ir::TypeReference;
use bunny_num::binary64_finite::{Binary64Finite, ConversionPolicy};
use std::collections::{BTreeMap, BTreeSet};

pub(super) type InputObjectFieldTypes = BTreeMap<String, BTreeMap<String, TypeReference>>;

pub(super) fn render_graphql_value(
    value: &serde_json::Value,
    expected_type: Option<&TypeReference>,
    enum_type_names: &BTreeSet<String>,
    input_object_fields: &InputObjectFieldTypes,
) -> String {
    match value {
        serde_json::Value::Null => "null".to_string(),
        serde_json::Value::Bool(value) => value.to_string(),
        serde_json::Value::Number(value) => value
            .is_f64()
            .then(|| value.as_f64().and_then(Binary64Finite::try_from_f64))
            .flatten()
            .map(|finite| {
                finite
                    .canonical_text(ConversionPolicy::ExactIntegralOtherwiseRound)
                    .to_string()
            })
            .unwrap_or_else(|| value.to_string()),
        serde_json::Value::String(text) => {
            if expected_type
                .filter(|type_reference| {
                    !type_reference.is_list && enum_type_names.contains(&type_reference.base)
                })
                .is_some()
                && is_graphql_enum_token(text)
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
                        input_object_fields,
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

            // A single object is coerced to a one-item list, so unwrap list types.
            let mut object_type = expected_type.cloned();
            while let Some(type_reference) = object_type.as_ref().filter(|t| t.is_list) {
                object_type = list_item_type_reference(type_reference);
            }
            let field_types = object_type
                .as_ref()
                .and_then(|type_reference| input_object_fields.get(&type_reference.base));
            let mut entries = fields.iter().collect::<Vec<_>>();
            entries.sort_by_key(|(key, _)| *key);
            let rendered = entries
                .into_iter()
                .map(|(key, value)| {
                    let field_type = field_types.and_then(|fields| fields.get(key));
                    format!(
                        "{key}: {}",
                        render_graphql_value(
                            value,
                            field_type,
                            enum_type_names,
                            input_object_fields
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

    let remaining_wrappers = type_reference
        .list_wrappers
        .get(1..)
        .unwrap_or_default()
        .to_vec();
    let Some(next_nullable) = remaining_wrappers.first().map(|wrapper| wrapper.nullable) else {
        return Some(TypeReference {
            base: type_reference.base.clone(),
            nullable: type_reference.leaf_nullable.unwrap_or(true),
            is_list: false,
            list_item_nullable: None,
            list_wrappers: Vec::new(),
            leaf_nullable: None,
        });
    };

    Some(TypeReference {
        base: type_reference.base.clone(),
        nullable: next_nullable,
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

fn is_graphql_enum_token(text: &str) -> bool {
    if text.is_empty() || matches!(text, "true" | "false" | "null") {
        return false;
    }
    let mut chars = text.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == '_')
        && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}
