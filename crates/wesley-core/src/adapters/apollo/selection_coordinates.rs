//! Resolve operation selections to coordinates, retaining the origin of failures.

use super::{
    extract_root_types, fragment_type_condition, is_builtin_scalar, lowering_error_value,
    named_type_name, operation_error_value, parse_operation_document, push_unique, required_name,
    validate_fragment_type_condition, ApolloLoweringAdapter, SchemaIndex,
};
use crate::domain::error::WesleyError;
use apollo_parser::cst;
use std::collections::BTreeMap;

/// Resolves schema-coordinate field selections from a single GraphQL operation.
///
/// # Errors
///
/// Returns the underlying schema or operation error from the input-aware resolver.
pub fn resolve_operation_selections_with_schema(
    schema_sdl: &str,
    operation_sdl: &str,
) -> Result<Vec<String>, WesleyError> {
    resolve_operation_selections_with_schema_input(schema_sdl, operation_sdl)
        .map_err(|failure| failure.error)
}

/// The input of [`resolve_operation_selections_with_schema_input`] that caused a failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionInput {
    /// The schema SDL.
    Schema,
    /// The operation document.
    Operation,
}

/// A selection-resolution failure, with the input that caused it.
#[derive(Debug, Clone, PartialEq)]
pub struct SelectionResolutionError {
    /// Which input caused the failure.
    pub input: SelectionInput,
    /// The underlying error.
    pub error: WesleyError,
}

/// Like [`resolve_operation_selections_with_schema`], but also reports whether a
/// failure comes from the schema or from the operation document.
///
/// # Errors
///
/// Returns [`SelectionInput::Schema`] for schema parsing, lowering, a missing
/// declared root or an undefined return type encountered during traversal.
/// Invalid operation syntax, unknown fields and fragment failures report
/// [`SelectionInput::Operation`].
pub fn resolve_operation_selections_with_schema_input(
    schema_sdl: &str,
    operation_sdl: &str,
) -> Result<Vec<String>, SelectionResolutionError> {
    let adapter = ApolloLoweringAdapter::new(0);
    let ir = adapter
        .parse_and_lower(schema_sdl)
        .map_err(schema_failure)?;
    let root_types = extract_root_types(schema_sdl).map_err(schema_failure)?;

    let parsed = parse_operation_document(operation_sdl).map_err(operation_failure)?;
    let op = parsed.only_operation().map_err(operation_failure)?;
    let mut selections = Vec::new();

    if let Some(selection_set) = op.selection_set() {
        let root_type = root_types
            .root_for_operation(op)
            .map_err(operation_failure)?;
        let schema = SchemaIndex::new(&ir);
        if schema.type_kind(root_type).is_none() && root_types.is_declared(root_type) {
            return Err(schema_failure(lowering_error_value(
                "schema",
                format!("Schema root operation type '{root_type}' is not defined"),
            )));
        }
        collect_schema_coordinates(
            &selection_set,
            root_type,
            &schema,
            &parsed.fragments,
            &mut Vec::new(),
            &mut selections,
        )?;
    }

    Ok(selections)
}

fn schema_failure(error: WesleyError) -> SelectionResolutionError {
    SelectionResolutionError {
        input: SelectionInput::Schema,
        error,
    }
}

fn operation_failure(error: WesleyError) -> SelectionResolutionError {
    SelectionResolutionError {
        input: SelectionInput::Operation,
        error,
    }
}

fn collect_schema_coordinates(
    selection_set: &cst::SelectionSet,
    parent_type: &str,
    schema: &SchemaIndex<'_>,
    fragments: &BTreeMap<String, cst::FragmentDefinition>,
    active_fragments: &mut Vec<String>,
    actual_selections: &mut Vec<String>,
) -> Result<(), SelectionResolutionError> {
    for selection in selection_set.selections() {
        match selection {
            cst::Selection::Field(field) => {
                let field_name = required_name(field.name(), "Field selection missing name")
                    .map_err(operation_failure)?;
                let schema_field = schema
                    .field(parent_type, &field_name)
                    .map_err(operation_failure)?;
                let coordinate = format!("{parent_type}.{field_name}");
                push_unique(actual_selections, coordinate);

                if let Some(nested_selection_set) = field.selection_set() {
                    let nested_parent = schema_field.r#type.base.as_str();
                    if schema.type_kind(nested_parent).is_none()
                        && !is_builtin_scalar(nested_parent)
                    {
                        return Err(schema_failure(lowering_error_value("schema",
                            format!("Field '{parent_type}.{field_name}' refers to undefined return type '{nested_parent}'"))));
                    }
                    schema
                        .require_type(nested_parent)
                        .map_err(operation_failure)?;
                    collect_schema_coordinates(
                        &nested_selection_set,
                        nested_parent,
                        schema,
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
                    })
                    .map_err(operation_failure)?;

                if active_fragments.contains(&name) {
                    return Err(operation_failure(operation_error_value(format!(
                        "Cyclic fragment spread detected for fragment '{name}'"
                    ))));
                }

                let fragment = fragments
                    .get(&name)
                    .ok_or_else(|| {
                        operation_error_value(format!("Unknown fragment spread '{name}'"))
                    })
                    .map_err(operation_failure)?;
                let fragment_parent =
                    fragment_type_condition(fragment).map_err(operation_failure)?;
                validate_fragment_type_condition(parent_type, &fragment_parent, schema, &name)
                    .map_err(operation_failure)?;

                active_fragments.push(name);
                if let Some(fragment_selection_set) = fragment.selection_set() {
                    collect_schema_coordinates(
                        &fragment_selection_set,
                        &fragment_parent,
                        schema,
                        fragments,
                        active_fragments,
                        actual_selections,
                    )?;
                }
                active_fragments.pop();
            }
            cst::Selection::InlineFragment(fragment) => {
                let inline_parent = if let Some(type_condition) = fragment.type_condition() {
                    named_type_name(type_condition.named_type(), "Inline fragment missing type")
                        .map_err(operation_failure)?
                } else {
                    parent_type.to_string()
                };
                validate_fragment_type_condition(parent_type, &inline_parent, schema, "inline")
                    .map_err(operation_failure)?;

                if let Some(inline_selection_set) = fragment.selection_set() {
                    collect_schema_coordinates(
                        &inline_selection_set,
                        &inline_parent,
                        schema,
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
