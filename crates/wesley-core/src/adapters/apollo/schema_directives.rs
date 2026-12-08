//! Reads schema directive arguments and enforces repeatability.

use super::{ApolloLoweringAdapter, directive_application, lowering_error_value};
use crate::domain::error::WesleyError;
use crate::domain::ir::{DirectiveApplication, TypeReference};
use crate::{SchemaDirectiveApplication, SchemaDirectiveArgument};
use apollo_parser::cst::{self, CstNode};
use indexmap::IndexMap;
use std::collections::BTreeSet;

impl ApolloLoweringAdapter {
    pub(super) fn extract_optional_directives(
        dirs: Option<cst::Directives>,
        map: &mut IndexMap<String, serde_json::Value>,
        repeatable_directives: &BTreeSet<String>,
    ) -> Result<(), WesleyError> {
        if let Some(dirs) = dirs {
            Self::extract_directives_with_repeatability(dirs, map, repeatable_directives)?;
        }

        Ok(())
    }

    pub(super) fn extract_directives_with_repeatability(
        dirs: cst::Directives,
        map: &mut IndexMap<String, serde_json::Value>,
        repeatable_directives: &BTreeSet<String>,
    ) -> Result<(), WesleyError> {
        for dir in dirs.directives() {
            let DirectiveApplication { name, arguments } = directive_application::parse(dir)?;
            let repeatable = repeatable_directives.contains(&name);
            let value = if arguments.is_empty() {
                serde_json::Value::Bool(true)
            } else {
                serde_json::Value::Object(arguments)
            };
            insert_directive_value(map, name, value, repeatable)?;
        }
        Ok(())
    }
}

pub(super) fn schema_directive_applications(
    doc: &cst::Document,
) -> Result<Vec<SchemaDirectiveApplication>, WesleyError> {
    doc.definitions()
        .filter_map(|definition| match definition {
            cst::Definition::SchemaDefinition(node) => node.directives(),
            cst::Definition::SchemaExtension(node) => node.directives(),
            _ => None,
        })
        .flat_map(|directives| directives.directives())
        .map(schema_directive_application)
        .collect()
}

fn schema_directive_application(
    directive: cst::Directive,
) -> Result<SchemaDirectiveApplication, WesleyError> {
    let name = directive
        .name()
        .map(|name| name.text().to_string())
        .ok_or_else(|| {
            lowering_error_value("directive", "schema application is missing a name".into())
        })?;
    let arguments = directive
        .arguments()
        .iter()
        .flat_map(cst::Arguments::arguments)
        .map(schema_directive_argument)
        .collect::<Result<_, _>>()?;
    Ok(SchemaDirectiveApplication { name, arguments })
}

fn schema_directive_argument(
    argument: cst::Argument,
) -> Result<SchemaDirectiveArgument, WesleyError> {
    let name = argument
        .name()
        .map(|name| name.text().to_string())
        .ok_or_else(|| {
            lowering_error_value("directive", "schema argument is missing a name".into())
        })?;
    let value = argument.value().ok_or_else(|| {
        lowering_error_value(
            "directive",
            format!("schema argument '{name}' is missing a value"),
        )
    })?;
    let literal_sdl = value.syntax().text().to_string();
    Ok(SchemaDirectiveArgument { name, literal_sdl })
}

fn float_literal_to_json(raw: &str) -> Result<serde_json::Value, WesleyError> {
    let parsed = raw.parse::<f64>().map_err(|err| {
        lowering_error_value(
            "directive",
            format!("Invalid float directive argument '{raw}': {err}"),
        )
    })?;
    serde_json::Number::from_f64(parsed)
        .map(serde_json::Value::Number)
        .ok_or_else(|| {
            lowering_error_value(
                "directive",
                format!("Invalid finite float directive argument '{raw}'"),
            )
        })
}

fn float_or_list_value_to_json(value: cst::Value) -> Result<serde_json::Value, WesleyError> {
    match value {
        cst::Value::IntValue(int_value) => {
            let raw = int_value
                .int_token()
                .map(|token| token.text().to_string())
                .unwrap_or_default();
            float_literal_to_json(&raw)
        }
        cst::Value::ListValue(list) => {
            let mut values = Vec::new();
            for item in list.values() {
                values.push(float_or_list_value_to_json(item)?);
            }
            Ok(serde_json::Value::Array(values))
        }
        other => directive_value_to_json(other),
    }
}

pub(super) fn directive_value_to_json_for_type(
    value: cst::Value,
    declared_type: &TypeReference,
) -> Result<serde_json::Value, WesleyError> {
    if declared_type.base == "Float" {
        return float_or_list_value_to_json(value);
    }
    directive_value_to_json(value)
}

pub(super) fn directive_value_to_json(value: cst::Value) -> Result<serde_json::Value, WesleyError> {
    match value {
        cst::Value::StringValue(value) => Ok(serde_json::Value::String(String::from(value))),
        cst::Value::FloatValue(value) => {
            let raw = value
                .float_token()
                .map(|token| token.text().to_string())
                .unwrap_or_default();
            float_literal_to_json(&raw)
        }
        cst::Value::IntValue(value) => {
            let raw = value
                .int_token()
                .map(|token| token.text().to_string())
                .unwrap_or_default();
            if let Ok(parsed) = raw.parse::<i64>() {
                Ok(serde_json::Value::Number(parsed.into()))
            } else if let Ok(parsed) = raw.parse::<u64>() {
                Ok(serde_json::Value::Number(parsed.into()))
            } else {
                // Custom scalars may accept integer literals wider than 64 bits.
                Ok(serde_json::Value::String(raw))
            }
        }
        cst::Value::BooleanValue(value) => Ok(serde_json::Value::Bool(
            value.true_token().is_some() && value.false_token().is_none(),
        )),
        cst::Value::NullValue(_) => Ok(serde_json::Value::Null),
        cst::Value::EnumValue(value) => {
            let name = value
                .name()
                .map(|name| name.text().to_string())
                .ok_or_else(|| {
                    lowering_error_value(
                        "directive",
                        "Enum directive value missing name".to_string(),
                    )
                })?;
            Ok(serde_json::Value::String(name))
        }
        cst::Value::ListValue(list) => {
            let mut values = Vec::new();
            for value in list.values() {
                values.push(directive_value_to_json(value)?);
            }
            Ok(serde_json::Value::Array(values))
        }
        cst::Value::ObjectValue(object) => {
            let mut map = serde_json::Map::new();
            for field in object.object_fields() {
                let name = field
                    .name()
                    .map(|name| name.text().to_string())
                    .ok_or_else(|| {
                        lowering_error_value(
                            "directive",
                            "Object directive value field missing name".to_string(),
                        )
                    })?;
                let value = field.value().ok_or_else(|| {
                    lowering_error_value(
                        "directive",
                        format!("Object directive value field '{name}' missing value"),
                    )
                })?;
                map.insert(name, directive_value_to_json(value)?);
            }
            Ok(serde_json::Value::Object(map))
        }
        cst::Value::Variable(variable) => Err(lowering_error_value(
            "directive",
            format!(
                "Directive argument values cannot be variables: {}",
                variable.text()
            ),
        )),
    }
}

pub(super) fn repeatable_directive_names_from_document(
    doc: &cst::Document,
) -> Result<BTreeSet<String>, WesleyError> {
    let mut repeatable = BTreeSet::new();
    for definition in doc.definitions() {
        let cst::Definition::DirectiveDefinition(directive) = definition else {
            continue;
        };
        if directive.repeatable_token().is_none() {
            continue;
        }

        let name = directive
            .name()
            .map(|name| name.text().to_string())
            .ok_or_else(|| {
                lowering_error_value("directive", "Directive definition missing name".to_string())
            })?;
        repeatable.insert(name);
    }

    Ok(repeatable)
}

fn insert_directive_value(
    map: &mut IndexMap<String, serde_json::Value>,
    name: String,
    value: serde_json::Value,
    repeatable: bool,
) -> Result<(), WesleyError> {
    match map.get_mut(&name) {
        Some(_) if !repeatable => {
            return Err(lowering_error_value(
                "directive",
                format!("Duplicate non-repeatable directive '@{name}'"),
            ));
        }
        Some(serde_json::Value::Array(values)) => values.push(value),
        Some(existing) => {
            let first = std::mem::take(existing);
            *existing = serde_json::Value::Array(vec![first, value]);
        }
        None => {
            map.insert(name, value);
        }
    }

    Ok(())
}
