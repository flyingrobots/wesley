//! Binds root and selected field arguments to operation variables and literals.

use super::argument_validation::{validate_field_argument_value, validate_root_argument_value};
use super::executable_value::executable_value_to_json;
use super::{
    SchemaIndex, fragment_type_condition, named_type_name, operation_error, operation_error_value,
    required_name, response_field_name, stable_json_string, type_reference_from_type,
    validate_fragment_type_condition,
};
use crate::domain::error::WesleyError;
use crate::domain::ir::Field;
use crate::domain::ir::TypeReference;
use crate::domain::operation::SchemaOperation;
use crate::domain::operation_artifact::{RootArgumentBinding, SelectionArgumentBinding};
use apollo_parser::cst;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn variable_definition_types(
    op: &cst::OperationDefinition,
) -> Result<BTreeMap<String, TypeReference>, WesleyError> {
    let mut variables = BTreeMap::new();

    let Some(variable_definitions) = op.variable_definitions() else {
        return Ok(variables);
    };

    for variable in variable_definitions.variable_definitions() {
        let name = variable
            .variable()
            .and_then(|variable| variable.name())
            .map(|name| name.text().to_string())
            .ok_or_else(|| operation_error_value("Variable definition missing name".to_string()))?;
        let type_node = variable.ty().ok_or_else(|| {
            operation_error_value(format!("Variable definition '{name}' missing type"))
        })?;
        let type_ref = type_reference_from_type(type_node, true)?;

        if variables.insert(name.clone(), type_ref).is_some() {
            return operation_error(format!("Duplicate variable definition '${name}'"));
        }
    }

    Ok(variables)
}

pub(super) fn root_argument_bindings(
    root_field: &cst::Field,
    schema_operation: &SchemaOperation,
    variable_types: &BTreeMap<String, TypeReference>,
    schema: &SchemaIndex<'_>,
) -> Result<Vec<RootArgumentBinding>, WesleyError> {
    let expected_arguments = schema_operation
        .arguments
        .iter()
        .map(|argument| (argument.name.as_str(), argument))
        .collect::<BTreeMap<_, _>>();
    let mut supplied = BTreeSet::new();
    let mut bindings = Vec::new();

    if let Some(arguments) = root_field.arguments() {
        for argument in arguments.arguments() {
            let name = required_name(argument.name(), "Root field argument missing name")?;
            if !supplied.insert(name.clone()) {
                return operation_error(format!(
                    "Operation artifact root field '{}' declares duplicate argument '{name}'",
                    schema_operation.field_name
                ));
            }

            let expected = expected_arguments.get(name.as_str()).ok_or_else(|| {
                operation_error_value(format!(
                    "Operation artifact root field '{}' declares unknown argument '{name}'",
                    schema_operation.field_name
                ))
            })?;
            let value = argument.value().ok_or_else(|| {
                operation_error_value(format!("Root field argument '{name}' missing value"))
            })?;

            validate_root_argument_value(value.clone(), expected, variable_types, schema)?;
            let value_canonical_json = stable_json_string(
                &executable_value_to_json(value)?,
                "operation artifact argument",
            )?;
            bindings.push(RootArgumentBinding {
                name,
                type_ref: expected.r#type.clone(),
                value_canonical_json,
            });
        }
    }

    for expected in &schema_operation.arguments {
        if !expected.r#type.nullable
            && expected.default_value.is_none()
            && !supplied.contains(&expected.name)
        {
            return operation_error(format!(
                "Operation artifact root field '{}' missing required argument '{}'",
                schema_operation.field_name, expected.name
            ));
        }
    }

    bindings.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(bindings)
}

pub(super) fn selection_argument_bindings(
    root_field: &cst::Field,
    result_type: &TypeReference,
    schema: &SchemaIndex<'_>,
    fragments: &BTreeMap<String, cst::FragmentDefinition>,
    variable_types: &BTreeMap<String, TypeReference>,
) -> Result<Vec<SelectionArgumentBinding>, WesleyError> {
    let mut bindings = Vec::new();
    let context = SelectionArgumentBindingContext {
        schema,
        fragments,
        variable_types,
    };

    if let Some(selection_set) = root_field.selection_set() {
        collect_selection_argument_bindings(
            &selection_set,
            &result_type.base,
            &context,
            &mut Vec::new(),
            "",
            &mut bindings,
        )?;
    }

    Ok(bindings)
}

struct SelectionArgumentBindingContext<'a> {
    schema: &'a SchemaIndex<'a>,
    fragments: &'a BTreeMap<String, cst::FragmentDefinition>,
    variable_types: &'a BTreeMap<String, TypeReference>,
}

fn collect_selection_argument_bindings(
    selection_set: &cst::SelectionSet,
    parent_type: &str,
    context: &SelectionArgumentBindingContext<'_>,
    active_fragments: &mut Vec<String>,
    prefix: &str,
    bindings: &mut Vec<SelectionArgumentBinding>,
) -> Result<(), WesleyError> {
    for selection in selection_set.selections() {
        match selection {
            cst::Selection::Field(field) => {
                let field_name = required_name(field.name(), "Field selection missing name")?;
                let response_name = response_field_name(&field)?;
                let schema_field = context.schema.field(parent_type, &field_name)?;
                let path = if prefix.is_empty() {
                    response_name
                } else {
                    format!("{prefix}.{response_name}")
                };

                append_field_argument_bindings(
                    &field,
                    &path,
                    schema_field,
                    context.variable_types,
                    context.schema,
                    bindings,
                )?;

                if let Some(nested_selection_set) = field.selection_set() {
                    let nested_parent = schema_field.r#type.base.as_str();
                    context.schema.require_type(nested_parent)?;
                    collect_selection_argument_bindings(
                        &nested_selection_set,
                        nested_parent,
                        context,
                        active_fragments,
                        &path,
                        bindings,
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

                let fragment = context.fragments.get(&name).ok_or_else(|| {
                    operation_error_value(format!("Unknown fragment spread '{name}'"))
                })?;
                let fragment_parent = fragment_type_condition(fragment)?;
                validate_fragment_type_condition(
                    parent_type,
                    &fragment_parent,
                    context.schema,
                    &name,
                )?;

                active_fragments.push(name);
                if let Some(fragment_selection_set) = fragment.selection_set() {
                    collect_selection_argument_bindings(
                        &fragment_selection_set,
                        &fragment_parent,
                        context,
                        active_fragments,
                        prefix,
                        bindings,
                    )?;
                }
                active_fragments.pop();
            }
            cst::Selection::InlineFragment(fragment) => {
                let inline_parent = if let Some(type_condition) = fragment.type_condition() {
                    named_type_name(type_condition.named_type(), "Inline fragment missing type")?
                } else {
                    parent_type.to_string()
                };
                validate_fragment_type_condition(
                    parent_type,
                    &inline_parent,
                    context.schema,
                    "inline",
                )?;

                if let Some(inline_selection_set) = fragment.selection_set() {
                    collect_selection_argument_bindings(
                        &inline_selection_set,
                        &inline_parent,
                        context,
                        active_fragments,
                        prefix,
                        bindings,
                    )?;
                }
            }
        }
    }

    Ok(())
}

fn append_field_argument_bindings(
    field: &cst::Field,
    path: &str,
    schema_field: &Field,
    variable_types: &BTreeMap<String, TypeReference>,
    schema: &SchemaIndex<'_>,
    bindings: &mut Vec<SelectionArgumentBinding>,
) -> Result<(), WesleyError> {
    let expected_arguments = schema_field
        .arguments
        .iter()
        .map(|argument| (argument.name.as_str(), argument))
        .collect::<BTreeMap<_, _>>();
    let mut supplied = BTreeSet::new();
    let mut field_bindings = Vec::new();

    if let Some(arguments) = field.arguments() {
        for argument in arguments.arguments() {
            let name = required_name(argument.name(), "Field argument missing name")?;
            if !supplied.insert(name.clone()) {
                return operation_error(format!(
                    "Operation artifact field '{path}' declares duplicate argument '{name}'"
                ));
            }

            let expected = expected_arguments.get(name.as_str()).ok_or_else(|| {
                operation_error_value(format!(
                    "Operation artifact field '{path}' declares unknown argument '{name}'"
                ))
            })?;
            let value = argument.value().ok_or_else(|| {
                operation_error_value(format!("Field argument '{name}' missing value"))
            })?;

            validate_field_argument_value(value.clone(), expected, variable_types, schema)?;
            let value_canonical_json = stable_json_string(
                &executable_value_to_json(value)?,
                "operation artifact selection argument",
            )?;
            field_bindings.push(SelectionArgumentBinding {
                path: path.to_string(),
                name,
                type_ref: expected.r#type.clone(),
                value_canonical_json,
            });
        }
    }

    for expected in &schema_field.arguments {
        if !expected.r#type.nullable
            && expected.default_value.is_none()
            && !supplied.contains(&expected.name)
        {
            return operation_error(format!(
                "Operation artifact field '{path}' missing required argument '{}'",
                expected.name
            ));
        }
    }

    field_bindings.sort_by(|left, right| left.name.cmp(&right.name));
    bindings.extend(field_bindings);
    Ok(())
}
