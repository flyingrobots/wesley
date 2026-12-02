//! Read the spelled name and literal arguments of a directive application.

use super::directive_value_to_json;
use crate::WesleyError;
use apollo_parser::cst;

pub(super) fn parse(dir: cst::Directive) -> Result<(String, serde_json::Value), WesleyError> {
    let name = dir
        .name()
        .ok_or(WesleyError::LoweringError {
            message: "Directive missing name".to_string(),
            area: "directive".to_string(),
        })?
        .text()
        .to_string();

    let mut args_map = serde_json::Map::new();
    if let Some(args) = dir.arguments() {
        for arg in args.arguments() {
            let arg_name = arg.name().map(|n| n.text().to_string()).unwrap_or_default();
            if let Some(val) = arg.value() {
                args_map.insert(arg_name, directive_value_to_json(val)?);
            }
        }
    }

    let val = if args_map.is_empty() {
        serde_json::Value::Bool(true)
    } else {
        serde_json::Value::Object(args_map)
    };

    Ok((name, val))
}
