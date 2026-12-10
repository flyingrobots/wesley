//! This module owns the canonical spelling of schema-level directive
//! applications for normalized SDL, read from the literals in the source.

use super::lowering_error_value;
use super::schema_directives::directive_value_to_json;
use crate::domain::error::WesleyError;
use crate::domain::normalized_schema_definition::SchemaDirectiveSpelling;
use apollo_parser::cst;
use std::collections::BTreeMap;

/// Spells every directive application on the `schema` definition and its
/// extensions, in document order.
///
/// # Errors
///
/// Returns a lowering error in the `directive` area when an application or an
/// argument lacks its name or value, or a literal cannot be read.
pub(super) fn schema_directive_spellings(
    doc: &cst::Document,
) -> Result<Vec<SchemaDirectiveSpelling>, WesleyError> {
    doc.definitions()
        .filter_map(|definition| match definition {
            cst::Definition::SchemaDefinition(node) => node.directives(),
            cst::Definition::SchemaExtension(node) => node.directives(),
            _ => None,
        })
        .flat_map(|directives| directives.directives())
        .map(spell_application)
        .collect()
}

fn spell_application(directive: cst::Directive) -> Result<SchemaDirectiveSpelling, WesleyError> {
    let name = directive
        .name()
        .map(|name| name.text().to_string())
        .ok_or_else(|| {
            lowering_error_value("directive", "schema application is missing a name".into())
        })?;
    let mut arguments = BTreeMap::new();
    for argument in directive
        .arguments()
        .iter()
        .flat_map(cst::Arguments::arguments)
    {
        let argument_name = argument
            .name()
            .map(|name| name.text().to_string())
            .ok_or_else(|| {
                lowering_error_value("directive", "schema argument is missing a name".into())
            })?;
        let value = argument.value().ok_or_else(|| {
            lowering_error_value(
                "directive",
                format!("schema argument '{argument_name}' is missing a value"),
            )
        })?;
        arguments.insert(argument_name, canonical_literal(value)?);
    }
    Ok(SchemaDirectiveSpelling { name, arguments })
}

/// Spells one literal canonically and keeps its kind.
///
/// Numbers and strings take the spelling normalized SDL gives them elsewhere,
/// through the same JSON conversion lowering uses. The two kinds that
/// conversion turns into JSON strings are written back as they were: an enum
/// value as its bare name, and an integer too wide for 64 bits as its digits.
/// Object fields are sorted by name.
fn canonical_literal(value: cst::Value) -> Result<String, WesleyError> {
    match value {
        cst::Value::ListValue(list) => {
            let items = list
                .values()
                .map(canonical_literal)
                .collect::<Result<Vec<_>, _>>()?;
            Ok(format!("[{}]", items.join(", ")))
        }
        cst::Value::ObjectValue(object) => {
            let mut fields = BTreeMap::new();
            for field in object.object_fields() {
                let name = field
                    .name()
                    .map(|name| name.text().to_string())
                    .ok_or_else(|| {
                        lowering_error_value(
                            "directive",
                            "object directive value field is missing a name".into(),
                        )
                    })?;
                let value = field.value().ok_or_else(|| {
                    lowering_error_value(
                        "directive",
                        format!("object directive value field '{name}' is missing a value"),
                    )
                })?;
                fields.insert(name, canonical_literal(value)?);
            }
            if fields.is_empty() {
                return Ok("{}".to_string());
            }
            let rendered = fields
                .into_iter()
                .map(|(name, literal)| format!("{name}: {literal}"))
                .collect::<Vec<_>>()
                .join(", ");
            Ok(format!("{{ {rendered} }}"))
        }
        value @ (cst::Value::EnumValue(_) | cst::Value::IntValue(_)) => {
            match directive_value_to_json(value)? {
                serde_json::Value::String(text) => Ok(text),
                number => Ok(number.to_string()),
            }
        }
        value => Ok(directive_value_to_json(value)?.to_string()),
    }
}
