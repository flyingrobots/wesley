//! Derives variable and payload codec fields for an operation artifact.

use super::{
    SchemaIndex, fragment_type_condition, is_list_type, named_type_name, operation_error,
    operation_error_value, required_name, response_field_name, type_reference_from_type,
    validate_fragment_type_condition,
};
use crate::domain::error::WesleyError;
use crate::domain::ir::TypeReference;
use crate::domain::operation::SchemaOperation;
use crate::domain::operation_artifact::{CodecField, CodecShape};
use apollo_parser::cst;
use std::collections::BTreeMap;

pub(super) fn variable_codec_shape(
    op: &cst::OperationDefinition,
    schema_operation: &SchemaOperation,
) -> Result<CodecShape, WesleyError> {
    let type_name = op
        .name()
        .map(|name| format!("{}Variables", name.text()))
        .unwrap_or_else(|| format!("{}Variables", schema_operation.field_name));

    let fields = if let Some(variable_definitions) = op.variable_definitions() {
        variable_definitions
            .variable_definitions()
            .map(variable_codec_field)
            .collect::<Result<Vec<_>, _>>()?
    } else {
        schema_operation
            .arguments
            .iter()
            .map(|argument| CodecField {
                name: argument.name.clone(),
                type_ref: argument.r#type.clone(),
                required: argument.default_value.is_none() && !argument.r#type.nullable,
                list: is_list_type(&argument.r#type),
            })
            .collect()
    };

    Ok(CodecShape { type_name, fields })
}

fn variable_codec_field(variable: cst::VariableDefinition) -> Result<CodecField, WesleyError> {
    let name = variable
        .variable()
        .and_then(|variable| variable.name())
        .map(|name| name.text().to_string())
        .ok_or_else(|| operation_error_value("Variable definition missing name".to_string()))?;
    let type_node = variable.ty().ok_or_else(|| {
        operation_error_value(format!("Variable definition '{name}' missing type"))
    })?;
    let type_ref = type_reference_from_type(type_node, true)?;

    Ok(CodecField {
        name,
        required: variable.default_value().is_none() && !type_ref.nullable,
        list: is_list_type(&type_ref),
        type_ref,
    })
}

pub(super) fn payload_codec_shape(
    root_field: &cst::Field,
    result_type: &TypeReference,
    schema: &SchemaIndex<'_>,
    fragments: &BTreeMap<String, cst::FragmentDefinition>,
) -> Result<CodecShape, WesleyError> {
    let mut fields = Vec::new();
    let context = PayloadCodecContext { schema, fragments };

    if let Some(selection_set) = root_field.selection_set() {
        collect_payload_codec_fields(
            &selection_set,
            &result_type.base,
            &context,
            &mut Vec::new(),
            "",
            !result_type.nullable,
            &mut fields,
        )?;
    }

    Ok(CodecShape {
        type_name: result_type.base.to_string(),
        fields,
    })
}

struct PayloadCodecContext<'a> {
    schema: &'a SchemaIndex<'a>,
    fragments: &'a BTreeMap<String, cst::FragmentDefinition>,
}

fn collect_payload_codec_fields(
    selection_set: &cst::SelectionSet,
    parent_type: &str,
    context: &PayloadCodecContext<'_>,
    active_fragments: &mut Vec<String>,
    prefix: &str,
    parent_path_required: bool,
    fields: &mut Vec<CodecField>,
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
                let field_required = parent_path_required && !schema_field.r#type.nullable;

                push_unique_codec_field(
                    fields,
                    CodecField {
                        name: path.clone(),
                        type_ref: schema_field.r#type.clone(),
                        required: field_required,
                        list: is_list_type(&schema_field.r#type),
                    },
                );

                if let Some(nested_selection_set) = field.selection_set() {
                    let nested_parent = schema_field.r#type.base.as_str();
                    context.schema.require_type(nested_parent)?;
                    collect_payload_codec_fields(
                        &nested_selection_set,
                        nested_parent,
                        context,
                        active_fragments,
                        &path,
                        field_required,
                        fields,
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
                    collect_payload_codec_fields(
                        &fragment_selection_set,
                        &fragment_parent,
                        context,
                        active_fragments,
                        prefix,
                        parent_path_required,
                        fields,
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
                    collect_payload_codec_fields(
                        &inline_selection_set,
                        &inline_parent,
                        context,
                        active_fragments,
                        prefix,
                        parent_path_required,
                        fields,
                    )?;
                }
            }
        }
    }

    Ok(())
}

fn push_unique_codec_field(fields: &mut Vec<CodecField>, field: CodecField) {
    if !fields.iter().any(|existing| existing.name == field.name) {
        fields.push(field);
    }
}
