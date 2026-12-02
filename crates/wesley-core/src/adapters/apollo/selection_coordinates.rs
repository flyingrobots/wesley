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
    let Some(selection_set) = op.selection_set() else {
        return Ok(Vec::new());
    };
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
    let mut walk = CoordinateWalk {
        schema,
        fragments: &parsed.fragments,
        active_fragments: Vec::new(),
        selections: Vec::new(),
    };
    walk.visit(selection_set, root_type)?;
    Ok(walk.selections)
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

struct CoordinateWalk<'a> {
    schema: SchemaIndex<'a>,
    fragments: &'a BTreeMap<String, cst::FragmentDefinition>,
    active_fragments: Vec<String>,
    selections: Vec<String>,
}

impl CoordinateWalk<'_> {
    fn visit(
        &mut self,
        set: cst::SelectionSet,
        parent: &str,
    ) -> Result<(), SelectionResolutionError> {
        for selection in set.selections() {
            match selection {
                cst::Selection::Field(field) => self.field(field, parent)?,
                cst::Selection::FragmentSpread(spread) => self.spread(spread, parent)?,
                cst::Selection::InlineFragment(fragment) => self.inline(fragment, parent)?,
            }
        }
        Ok(())
    }

    fn field(&mut self, field: cst::Field, parent: &str) -> Result<(), SelectionResolutionError> {
        let name = required_name(field.name(), "Field selection missing name")
            .map_err(operation_failure)?;
        let definition = self
            .schema
            .field(parent, &name)
            .map_err(operation_failure)?;
        push_unique(&mut self.selections, format!("{parent}.{name}"));
        let Some(set) = field.selection_set() else {
            return Ok(());
        };
        let output = definition.r#type.base.as_str();
        if self.schema.type_kind(output).is_none() && !is_builtin_scalar(output) {
            let message =
                format!("Field '{parent}.{name}' refers to undefined return type '{output}'");
            return Err(schema_failure(lowering_error_value("schema", message)));
        }
        self.schema
            .require_type(output)
            .map_err(operation_failure)?;
        self.visit(set, output)
    }

    fn spread(
        &mut self,
        spread: cst::FragmentSpread,
        parent: &str,
    ) -> Result<(), SelectionResolutionError> {
        let name = spread
            .fragment_name()
            .and_then(|fragment| fragment.name())
            .map(|name| name.text().to_string())
            .ok_or_else(|| {
                operation_failure(operation_error_value(
                    "Fragment spread missing name".to_string(),
                ))
            })?;
        if self.active_fragments.contains(&name) {
            return Err(operation_failure(operation_error_value(format!(
                "Cyclic fragment spread detected for fragment '{name}'"
            ))));
        }
        let fragment = self.fragments.get(&name).ok_or_else(|| {
            operation_failure(operation_error_value(format!(
                "Unknown fragment spread '{name}'"
            )))
        })?;
        let condition = fragment_type_condition(fragment).map_err(operation_failure)?;
        validate_fragment_type_condition(parent, &condition, &self.schema, &name)
            .map_err(operation_failure)?;
        self.active_fragments.push(name);
        if let Some(set) = fragment.selection_set() {
            self.visit(set, &condition)?;
        }
        self.active_fragments.pop();
        Ok(())
    }

    fn inline(
        &mut self,
        fragment: cst::InlineFragment,
        parent: &str,
    ) -> Result<(), SelectionResolutionError> {
        let condition = if let Some(condition) = fragment.type_condition() {
            named_type_name(condition.named_type(), "Inline fragment missing type")
                .map_err(operation_failure)?
        } else {
            parent.to_owned()
        };
        validate_fragment_type_condition(parent, &condition, &self.schema, "inline")
            .map_err(operation_failure)?;
        if let Some(set) = fragment.selection_set() {
            self.visit(set, &condition)?;
        }
        Ok(())
    }
}
