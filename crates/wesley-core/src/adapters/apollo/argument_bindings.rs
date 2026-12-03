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
    let mut collector = SelectionArgumentCollector {
        schema,
        fragments,
        variable_types,
        active_fragments: Vec::new(),
        bindings: Vec::new(),
    };

    if let Some(selection_set) = root_field.selection_set() {
        collector.collect(&selection_set, &result_type.base, "")?;
    }

    Ok(collector.bindings)
}

struct SelectionArgumentCollector<'a> {
    schema: &'a SchemaIndex<'a>,
    fragments: &'a BTreeMap<String, cst::FragmentDefinition>,
    variable_types: &'a BTreeMap<String, TypeReference>,
    active_fragments: Vec<String>,
    bindings: Vec<SelectionArgumentBinding>,
}

impl SelectionArgumentCollector<'_> {
    fn collect(
        &mut self,
        selection_set: &cst::SelectionSet,
        parent_type: &str,
        prefix: &str,
    ) -> Result<(), WesleyError> {
        for selection in selection_set.selections() {
            match selection {
                cst::Selection::Field(field) => {
                    let field_name = required_name(field.name(), "Field selection missing name")?;
                    let response_name = response_field_name(&field)?;
                    let schema_field = self.schema.field(parent_type, &field_name)?;
                    let path = if prefix.is_empty() {
                        response_name
                    } else {
                        format!("{prefix}.{response_name}")
                    };

                    self.append_field(&field, &path, schema_field)?;

                    if let Some(nested_selection_set) = field.selection_set() {
                        let nested_parent = schema_field.r#type.base.as_str();
                        self.schema.require_type(nested_parent)?;
                        self.collect(&nested_selection_set, nested_parent, &path)?;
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

                    if self.active_fragments.contains(&name) {
                        return operation_error(format!(
                            "Cyclic fragment spread detected for fragment '{name}'"
                        ));
                    }

                    let fragment = self.fragments.get(&name).ok_or_else(|| {
                        operation_error_value(format!("Unknown fragment spread '{name}'"))
                    })?;
                    let fragment_parent = fragment_type_condition(fragment)?;
                    validate_fragment_type_condition(
                        parent_type,
                        &fragment_parent,
                        self.schema,
                        &name,
                    )?;

                    self.active_fragments.push(name);
                    if let Some(fragment_selection_set) = fragment.selection_set() {
                        self.collect(&fragment_selection_set, &fragment_parent, prefix)?;
                    }
                    self.active_fragments.pop();
                }
                cst::Selection::InlineFragment(fragment) => {
                    let inline_parent = if let Some(type_condition) = fragment.type_condition() {
                        named_type_name(
                            type_condition.named_type(),
                            "Inline fragment missing type",
                        )?
                    } else {
                        parent_type.to_string()
                    };
                    validate_fragment_type_condition(
                        parent_type,
                        &inline_parent,
                        self.schema,
                        "inline",
                    )?;

                    if let Some(inline_selection_set) = fragment.selection_set() {
                        self.collect(&inline_selection_set, &inline_parent, prefix)?;
                    }
                }
            }
        }

        Ok(())
    }

    fn append_field(
        &mut self,
        field: &cst::Field,
        path: &str,
        schema_field: &Field,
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

                validate_field_argument_value(
                    value.clone(),
                    expected,
                    self.variable_types,
                    self.schema,
                )?;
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
        self.bindings.extend(field_bindings);
        Ok(())
    }
}
