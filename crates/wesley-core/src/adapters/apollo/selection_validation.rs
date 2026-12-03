//! Validates executable selections against schema field types and response names.

use super::executable_value::executable_value_to_json;
use super::{
    SchemaIndex, fragment_type_condition, is_builtin_scalar, named_type_name, operation_error,
    operation_error_value, required_name, response_field_name, stable_json_string,
    validate_fragment_type_condition,
};
use crate::domain::error::WesleyError;
use crate::domain::ir::{TypeKind, TypeReference, WesleyIR};
use apollo_parser::cst;
use indexmap::IndexMap;
use std::collections::BTreeMap;

pub(super) fn reject_operation_artifact_unsupported_schema_features(
    ir: &WesleyIR,
) -> Result<(), WesleyError> {
    for type_def in &ir.types {
        if type_def.kind == TypeKind::Interface && !type_def.implements.is_empty() {
            return operation_error(format!(
                "Operation artifact v0 does not support interface inheritance on '{}'",
                type_def.name
            ));
        }
    }

    Ok(())
}

pub(super) fn reject_operation_artifact_variable_defaults(
    op: &cst::OperationDefinition,
) -> Result<(), WesleyError> {
    let Some(variable_definitions) = op.variable_definitions() else {
        return Ok(());
    };

    for variable in variable_definitions.variable_definitions() {
        if variable.default_value().is_some() {
            let name = variable
                .variable()
                .and_then(|variable| variable.name())
                .map(|name| name.text().to_string())
                .unwrap_or_else(|| "<unknown>".to_string());
            return operation_error(format!(
                "Operation artifact v0 does not support default value for variable '${name}'"
            ));
        }
    }

    Ok(())
}

pub(super) fn validate_operation_artifact_executable_selection(
    root_field: &cst::Field,
    root_type: &str,
    schema: &SchemaIndex<'_>,
    fragments: &BTreeMap<String, cst::FragmentDefinition>,
) -> Result<(), WesleyError> {
    validate_operation_artifact_field_selection(
        root_field,
        root_type,
        schema,
        fragments,
        &mut Vec::new(),
    )
}

fn validate_operation_artifact_selection_set(
    selection_set: &cst::SelectionSet,
    parent_type: &str,
    schema: &SchemaIndex<'_>,
    fragments: &BTreeMap<String, cst::FragmentDefinition>,
    active_fragments: &mut Vec<String>,
) -> Result<(), WesleyError> {
    let mut response_signatures = BTreeMap::new();
    validate_operation_artifact_selection_set_into(
        selection_set,
        parent_type,
        schema,
        fragments,
        active_fragments,
        &mut response_signatures,
    )
}

fn validate_operation_artifact_selection_set_into(
    selection_set: &cst::SelectionSet,
    parent_type: &str,
    schema: &SchemaIndex<'_>,
    fragments: &BTreeMap<String, cst::FragmentDefinition>,
    active_fragments: &mut Vec<String>,
    response_signatures: &mut BTreeMap<String, OperationArtifactFieldSignature>,
) -> Result<(), WesleyError> {
    for selection in selection_set.selections() {
        match selection {
            cst::Selection::Field(field) => {
                let (response_name, signature) =
                    operation_artifact_field_signature(&field, parent_type, schema)?;
                if let Some(existing) = response_signatures.get(&response_name) {
                    if existing != &signature {
                        return operation_error(format!(
                            "Operation artifact response name '{response_name}' has conflicting field selections"
                        ));
                    }
                } else {
                    response_signatures.insert(response_name, signature);
                }

                validate_operation_artifact_field_selection(
                    &field,
                    parent_type,
                    schema,
                    fragments,
                    active_fragments,
                )?;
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
                let fragment_parent = fragment_type_condition(fragment)?;
                validate_fragment_type_condition(parent_type, &fragment_parent, schema, &name)?;

                active_fragments.push(name);
                if let Some(fragment_selection_set) = fragment.selection_set() {
                    validate_operation_artifact_selection_set_into(
                        &fragment_selection_set,
                        &fragment_parent,
                        schema,
                        fragments,
                        active_fragments,
                        response_signatures,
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
                validate_fragment_type_condition(parent_type, &inline_parent, schema, "inline")?;

                if let Some(inline_selection_set) = fragment.selection_set() {
                    validate_operation_artifact_selection_set_into(
                        &inline_selection_set,
                        &inline_parent,
                        schema,
                        fragments,
                        active_fragments,
                        response_signatures,
                    )?;
                }
            }
        }
    }

    Ok(())
}

fn validate_operation_artifact_field_selection(
    field: &cst::Field,
    parent_type: &str,
    schema: &SchemaIndex<'_>,
    fragments: &BTreeMap<String, cst::FragmentDefinition>,
    active_fragments: &mut Vec<String>,
) -> Result<(), WesleyError> {
    let field_name = required_name(field.name(), "Field selection missing name")?;
    reject_operation_artifact_unsupported_field_name(&field_name)?;
    let schema_field = schema.field(parent_type, &field_name)?;
    let has_selection_set = field.selection_set().is_some();
    let is_composite = is_composite_output_type(&schema_field.r#type, schema)?;

    match (is_composite, has_selection_set) {
        (true, false) => operation_error(format!(
            "Operation artifact field '{parent_type}.{field_name}' returns composite type '{}' and requires a subselection",
            schema_field.r#type.base
        )),
        (false, true) => operation_error(format!(
            "Operation artifact field '{parent_type}.{field_name}' returns leaf type '{}' and must not have a subselection",
            schema_field.r#type.base
        )),
        _ => {
            if let Some(selection_set) = field.selection_set() {
                validate_operation_artifact_selection_set(
                    &selection_set,
                    &schema_field.r#type.base,
                    schema,
                    fragments,
                    active_fragments,
                )?;
            }
            Ok(())
        }
    }
}

#[derive(Clone, PartialEq)]
struct OperationArtifactFieldSignature {
    parent_type: String,
    field_name: String,
    arguments_canonical_json: String,
    type_ref: TypeReference,
}

fn operation_artifact_field_signature(
    field: &cst::Field,
    parent_type: &str,
    schema: &SchemaIndex<'_>,
) -> Result<(String, OperationArtifactFieldSignature), WesleyError> {
    let field_name = required_name(field.name(), "Field selection missing name")?;
    reject_operation_artifact_unsupported_field_name(&field_name)?;
    let response_name = response_field_name(field)?;
    let schema_field = schema.field(parent_type, &field_name)?;

    Ok((
        response_name,
        OperationArtifactFieldSignature {
            parent_type: parent_type.to_string(),
            field_name,
            arguments_canonical_json: field_arguments_canonical_json(field.arguments())?,
            type_ref: schema_field.r#type.clone(),
        },
    ))
}

fn field_arguments_canonical_json(
    arguments: Option<cst::Arguments>,
) -> Result<String, WesleyError> {
    let mut values = IndexMap::new();

    if let Some(arguments) = arguments {
        for argument in arguments.arguments() {
            let name = required_name(argument.name(), "Field argument missing name")?;
            if values.contains_key(&name) {
                return operation_error(format!(
                    "Operation artifact field argument '{name}' is declared more than once"
                ));
            }
            let value = argument.value().ok_or_else(|| {
                operation_error_value(format!("Field argument '{name}' missing value"))
            })?;
            values.insert(name, executable_value_to_json(value)?);
        }
    }

    stable_json_string(&values, "operation artifact field arguments")
}

fn reject_operation_artifact_unsupported_field_name(field_name: &str) -> Result<(), WesleyError> {
    if field_name == "__typename" {
        return operation_error(
            "Operation artifact v0 does not support __typename selections".to_string(),
        );
    }

    Ok(())
}

fn is_composite_output_type(
    type_ref: &TypeReference,
    schema: &SchemaIndex<'_>,
) -> Result<bool, WesleyError> {
    match schema.type_kind(&type_ref.base) {
        Some(TypeKind::Object | TypeKind::Interface | TypeKind::Union) => Ok(true),
        Some(TypeKind::Enum | TypeKind::Scalar) => Ok(false),
        Some(TypeKind::InputObject) => operation_error(format!(
            "Operation artifact field references input object '{}' as an output type",
            type_ref.base
        )),
        None if is_builtin_scalar(&type_ref.base) => Ok(false),
        None => operation_error(format!(
            "Operation artifact field references unknown output type '{}'",
            type_ref.base
        )),
    }
}
