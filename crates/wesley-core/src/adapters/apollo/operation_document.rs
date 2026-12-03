//! Parses executable documents and resolves operations, fragments, and response paths.

use super::schema_directives::directive_value_to_json;
use super::{
    fragment_name, operation_error, operation_error_value, parse_document, push_unique,
    required_name,
};
use crate::domain::error::WesleyError;
use crate::domain::operation::{OperationDirectiveArgs, OperationType, SchemaOperation};
use crate::domain::operation_artifact::OperationKind;
use apollo_parser::cst;
use indexmap::IndexMap;
use std::collections::BTreeMap;

/// Resolves response-path field selections from a single GraphQL operation.
///
/// # Errors
///
/// Returns an error if the document cannot be parsed, does not contain exactly one
/// operation, defines a fragment name twice, or selects an unknown or cyclic fragment.
///
/// ```
/// use wesley_core::{WesleyError, resolve_operation_selections};
///
/// let result = resolve_operation_selections("{ viewer { ...Missing } }");
/// assert!(matches!(result, Err(WesleyError::LoweringError { message, .. })
///     if message.contains("Unknown fragment spread 'Missing'")));
/// ```
pub fn resolve_operation_selections(operation_sdl: &str) -> Result<Vec<String>, WesleyError> {
    let parsed = parse_operation_document(operation_sdl)?;
    let op = parsed.only_operation()?;
    let mut selections = Vec::new();

    if let Some(selection_set) = op.selection_set() {
        collect_selection_paths(
            &selection_set,
            "",
            &parsed.fragments,
            &mut Vec::new(),
            &mut selections,
        )?;
    }

    Ok(selections)
}

/// Extracts arguments from operation directives with the requested directive name.
///
/// # Errors
///
/// Returns an error if the operation document cannot be parsed, does not contain exactly
/// one operation, defines a fragment name twice, or contains a matching directive
/// argument that cannot be converted to JSON.
/// A missing directive yields an empty list.
pub fn extract_operation_directive_args(
    operation_sdl: &str,
    directive_name: &str,
) -> Result<Vec<OperationDirectiveArgs>, WesleyError> {
    let parsed = parse_operation_document(operation_sdl)?;
    let op = parsed.only_operation()?;
    let mut directives = Vec::new();

    let Some(operation_directives) = op.directives() else {
        return Ok(directives);
    };

    for directive in operation_directives.directives() {
        let name = required_name(directive.name(), "Directive missing name")?;
        if name != directive_name {
            continue;
        }

        directives.push(OperationDirectiveArgs {
            directive_name: name,
            arguments: extract_directive_arguments(directive.arguments())?,
        });
    }

    Ok(directives)
}

fn extract_directive_arguments(
    arguments: Option<cst::Arguments>,
) -> Result<IndexMap<String, serde_json::Value>, WesleyError> {
    let mut values = IndexMap::new();

    let Some(arguments) = arguments else {
        return Ok(values);
    };

    for argument in arguments.arguments() {
        let name = required_name(argument.name(), "Directive argument missing name")?;
        let value = argument.value().ok_or_else(|| {
            operation_error_value(format!("Directive argument '{name}' missing value"))
        })?;
        values.insert(name, directive_value_to_json(value)?);
    }

    Ok(values)
}

pub(super) struct ParsedOperationDocument {
    operations: Vec<cst::OperationDefinition>,
    pub(super) fragments: BTreeMap<String, cst::FragmentDefinition>,
}

impl ParsedOperationDocument {
    pub(super) fn only_operation(&self) -> Result<&cst::OperationDefinition, WesleyError> {
        match self.operations.as_slice() {
            [] => operation_error("No GraphQL operation found".to_string()),
            [operation] => Ok(operation),
            operations => operation_error(format!(
                "Expected exactly one GraphQL operation, found {}",
                operations.len()
            )),
        }
    }

    pub(super) fn selected_operation(
        &self,
        selected_operation: Option<&str>,
    ) -> Result<&cst::OperationDefinition, WesleyError> {
        let Some(selected_operation) = selected_operation else {
            return self.only_operation();
        };

        self.operations
            .iter()
            .find(|operation| {
                operation
                    .name()
                    .map(|name| name.text() == selected_operation)
                    .unwrap_or(false)
            })
            .ok_or_else(|| {
                operation_error_value(format!(
                    "Selected GraphQL operation '{selected_operation}' not found"
                ))
            })
    }
}

pub(super) fn parse_operation_document(
    operation_sdl: &str,
) -> Result<ParsedOperationDocument, WesleyError> {
    let doc = parse_document(operation_sdl)?;
    let mut operations = Vec::new();
    let mut fragments = BTreeMap::new();

    for def in doc.definitions() {
        match def {
            cst::Definition::OperationDefinition(op) => {
                operations.push(op);
            }
            cst::Definition::FragmentDefinition(fragment) => {
                let name = fragment_name(&fragment)?;
                if fragments.insert(name.clone(), fragment).is_some() {
                    return operation_error(format!("Duplicate fragment definition '{name}'"));
                }
            }
            _ => {}
        }
    }

    Ok(ParsedOperationDocument {
        operations,
        fragments,
    })
}

fn collect_selection_paths(
    selection_set: &cst::SelectionSet,
    prefix: &str,
    fragments: &BTreeMap<String, cst::FragmentDefinition>,
    active_fragments: &mut Vec<String>,
    actual_selections: &mut Vec<String>,
) -> Result<(), WesleyError> {
    for selection in selection_set.selections() {
        match selection {
            cst::Selection::Field(field) => {
                let field_name = required_name(field.name(), "Field selection missing name")?;
                let path = if prefix.is_empty() {
                    field_name
                } else {
                    format!("{prefix}.{field_name}")
                };

                push_unique(actual_selections, path.clone());

                if let Some(nested_selection_set) = field.selection_set() {
                    collect_selection_paths(
                        &nested_selection_set,
                        &path,
                        fragments,
                        active_fragments,
                        actual_selections,
                    )?;
                }
            }
            cst::Selection::FragmentSpread(spread) => {
                let name = spread
                    .fragment_name()
                    .and_then(|fragment_name| fragment_name.name())
                    .map(|name| name.text().to_string())
                    .ok_or_else(|| {
                        operation_error_value("Fragment spread missing name".to_string())
                    })?;

                if active_fragments.contains(&name) {
                    return operation_error(format!(
                        "Cyclic fragment spread detected for fragment '{name}'"
                    ));
                }

                let fragment = fragments.get(&name).ok_or_else(|| {
                    operation_error_value(format!("Unknown fragment spread '{name}'"))
                })?;

                active_fragments.push(name);
                if let Some(fragment_selection_set) = fragment.selection_set() {
                    collect_selection_paths(
                        &fragment_selection_set,
                        prefix,
                        fragments,
                        active_fragments,
                        actual_selections,
                    )?;
                }
                active_fragments.pop();
            }
            cst::Selection::InlineFragment(fragment) => {
                if let Some(inline_selection_set) = fragment.selection_set() {
                    collect_selection_paths(
                        &inline_selection_set,
                        prefix,
                        fragments,
                        active_fragments,
                        actual_selections,
                    )?;
                }
            }
        }
    }

    Ok(())
}

pub(super) fn operation_kind(op: &cst::OperationDefinition) -> Result<OperationKind, WesleyError> {
    let Some(operation_type) = op.operation_type() else {
        return Ok(OperationKind::Query);
    };

    if operation_type.query_token().is_some() {
        Ok(OperationKind::Query)
    } else if operation_type.mutation_token().is_some() {
        Ok(OperationKind::Mutation)
    } else if operation_type.subscription_token().is_some() {
        Ok(OperationKind::Subscription)
    } else {
        operation_error("Unknown GraphQL operation type".to_string())
    }
}

pub(super) fn selected_root_field(
    op: &cst::OperationDefinition,
) -> Result<cst::Field, WesleyError> {
    let selection_set = op.selection_set().ok_or_else(|| {
        operation_error_value("Operation artifact operation missing selection set".to_string())
    })?;
    let mut fields = Vec::new();

    for selection in selection_set.selections() {
        match selection {
            cst::Selection::Field(field) => fields.push(field),
            cst::Selection::FragmentSpread(_) | cst::Selection::InlineFragment(_) => {
                return operation_error(
                    "Operation artifact v0 requires a concrete top-level field selection"
                        .to_string(),
                );
            }
        }
    }

    match fields.as_slice() {
        [] => operation_error("Operation artifact operation selects no root field".to_string()),
        [field] => Ok(field.clone()),
        fields => operation_error(format!(
            "Operation artifact v0 expects exactly one root field selection, found {}",
            fields.len()
        )),
    }
}

pub(super) fn schema_operation_for_selected_field<'a>(
    schema_operations: &'a [SchemaOperation],
    kind: OperationKind,
    root_field_name: &str,
) -> Result<&'a SchemaOperation, WesleyError> {
    let operation_type = OperationType::from(kind);
    schema_operations
        .iter()
        .find(|operation| {
            operation.operation_type == operation_type && operation.field_name == root_field_name
        })
        .ok_or_else(|| {
            operation_error_value(format!(
                "Schema root operation '{root_field_name}' not found for {kind:?}"
            ))
        })
}
