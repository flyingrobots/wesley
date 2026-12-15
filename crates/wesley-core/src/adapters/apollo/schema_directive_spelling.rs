//! This module owns the canonical spelling of schema-level directive
//! applications for normalized SDL, read from the literals in the source.

use super::lowering_error_value;
use super::schema_directives::directive_value_to_json;
use crate::domain::error::WesleyError;
use crate::domain::normalized_schema_definition::SchemaDirectiveSpelling;
use apollo_parser::cst;
use std::collections::BTreeMap;

/// The most levels of list or object a literal may have around a value. The
/// speller recurses once per level, so the bound keeps input from choosing the
/// depth of the stack.
const MAX_LITERAL_DEPTH: usize = 64;

/// The argument a literal belongs to, for naming it in a refusal.
struct ArgumentSite<'a> {
    directive: &'a str,
    argument: &'a str,
}

impl ArgumentSite<'_> {
    fn refusal(&self, fault: &str) -> WesleyError {
        lowering_error_value(
            "directive",
            format!(
                "schema directive '@{}' argument '{}' {fault}",
                self.directive, self.argument
            ),
        )
    }

    /// The depth one level inside `depth`, or the refusal when that passes the
    /// bound.
    fn nested(&self, depth: usize) -> Result<usize, WesleyError> {
        depth
            .checked_add(1)
            .filter(|inner| *inner <= MAX_LITERAL_DEPTH)
            .ok_or_else(|| {
                self.refusal(&format!(
                    "nests a literal more than {MAX_LITERAL_DEPTH} levels deep"
                ))
            })
    }
}

/// Spells every directive application on the `schema` definition and its
/// extensions, in document order.
///
/// # Errors
///
/// Returns a lowering error in the `directive` area when an application or an
/// argument lacks its name or value, a literal cannot be read, an application
/// repeats an argument name, an object literal repeats a field name, or a
/// literal nests lists and objects more than 64 levels deep.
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
        // GraphQL forbids the repeat (October 2021, section 5.4.2). Keeping
        // either value would write the normal form of a different document.
        if arguments.contains_key(&argument_name) {
            return Err(lowering_error_value(
                "directive",
                format!("schema directive '@{name}' repeats argument '{argument_name}'"),
            ));
        }
        let site = ArgumentSite {
            directive: &name,
            argument: &argument_name,
        };
        let literal = canonical_literal(value, &site, 0)?;
        arguments.insert(argument_name, literal);
    }
    Ok(SchemaDirectiveSpelling { name, arguments })
}

/// Spells one literal canonically and keeps its kind.
///
/// Numbers and strings take the spelling normalized SDL gives them elsewhere,
/// through the same JSON conversion lowering uses. The two kinds that
/// conversion turns into JSON strings are written back as they were: an enum
/// value as its bare name, and an integer too wide for 64 bits as its digits.
/// Object fields are sorted by name. `depth` counts the lists and objects
/// already around `value`.
fn canonical_literal(
    value: cst::Value,
    site: &ArgumentSite<'_>,
    depth: usize,
) -> Result<String, WesleyError> {
    match value {
        cst::Value::ListValue(list) => {
            let inner = site.nested(depth)?;
            let items = list
                .values()
                .map(|item| canonical_literal(item, site, inner))
                .collect::<Result<Vec<_>, _>>()?;
            Ok(format!("[{}]", items.join(", ")))
        }
        cst::Value::ObjectValue(object) => canonical_object(&object, site, site.nested(depth)?),
        value @ (cst::Value::EnumValue(_) | cst::Value::IntValue(_)) => {
            match directive_value_to_json(value)? {
                serde_json::Value::String(text) => Ok(text),
                number => Ok(number.to_string()),
            }
        }
        value => Ok(directive_value_to_json(value)?.to_string()),
    }
}

/// Spells one object literal with its fields sorted by name. `inner` is the
/// depth of the field values.
fn canonical_object(
    object: &cst::ObjectValue,
    site: &ArgumentSite<'_>,
    inner: usize,
) -> Result<String, WesleyError> {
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
        // GraphQL forbids the repeat (October 2021, section 5.6.3).
        if fields.contains_key(&name) {
            return Err(site.refusal(&format!("repeats input field '{name}'")));
        }
        let literal = canonical_literal(value, site, inner)?;
        fields.insert(name, literal);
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
