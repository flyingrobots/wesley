//! Converts executable GraphQL values to their operation artifact representation.

use super::operation_error_value;
use crate::domain::error::WesleyError;
use apollo_parser::cst;

pub(super) fn executable_value_to_json(
    value: cst::Value,
) -> Result<serde_json::Value, WesleyError> {
    match value {
        cst::Value::Variable(variable) => {
            let name = variable
                .name()
                .map(|name| name.text().to_string())
                .ok_or_else(|| operation_error_value("Variable reference missing name".into()))?;
            Ok(serde_json::json!({ "$variable": name }))
        }
        cst::Value::StringValue(value) => Ok(serde_json::Value::String(String::from(value))),
        cst::Value::FloatValue(value) => {
            let raw = value
                .float_token()
                .map(|token| token.text().to_string())
                .unwrap_or_default();
            let parsed = raw.parse::<f64>().map_err(|err| {
                operation_error_value(format!("Invalid float argument value '{raw}': {err}"))
            })?;
            serde_json::Number::from_f64(parsed)
                .map(serde_json::Value::Number)
                .ok_or_else(|| {
                    operation_error_value(format!("Invalid finite float argument value '{raw}'"))
                })
        }
        cst::Value::IntValue(value) => {
            let raw = value
                .int_token()
                .map(|token| token.text().to_string())
                .unwrap_or_default();
            raw.parse::<i64>()
                .map(|parsed| serde_json::Value::Number(parsed.into()))
                .map_err(|err| {
                    operation_error_value(format!("Invalid integer argument value '{raw}': {err}"))
                })
        }
        cst::Value::BooleanValue(value) => Ok(serde_json::Value::Bool(
            value.true_token().is_some() && value.false_token().is_none(),
        )),
        cst::Value::NullValue(_) => Ok(serde_json::Value::Null),
        cst::Value::EnumValue(value) => {
            let name = value
                .name()
                .map(|name| name.text().to_string())
                .ok_or_else(|| operation_error_value("Enum argument value missing name".into()))?;
            Ok(serde_json::Value::String(name))
        }
        cst::Value::ListValue(list) => {
            let mut values = Vec::new();
            for value in list.values() {
                values.push(executable_value_to_json(value)?);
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
                        operation_error_value("Object argument field missing name".into())
                    })?;
                let value = field.value().ok_or_else(|| {
                    operation_error_value(format!("Object argument field '{name}' missing value"))
                })?;
                map.insert(name, executable_value_to_json(value)?);
            }
            Ok(serde_json::Value::Object(map))
        }
    }
}
