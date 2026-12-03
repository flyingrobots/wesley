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
    let mut collector = PayloadFieldCollector {
        schema,
        fragments,
        active_fragments: Vec::new(),
        fields: Vec::new(),
    };

    if let Some(selection_set) = root_field.selection_set() {
        collector.collect(
            &selection_set,
            &result_type.base,
            "",
            PathRequiredness::Required.through(result_type),
        )?;
    }

    Ok(CodecShape {
        type_name: result_type.base.to_string(),
        fields: collector.fields,
    })
}

#[derive(Clone, Copy)]
enum PathRequiredness {
    Required,
    Optional,
}

impl PathRequiredness {
    fn through(self, field_type: &TypeReference) -> Self {
        match self {
            Self::Required if !field_type.nullable => Self::Required,
            Self::Required | Self::Optional => Self::Optional,
        }
    }
}

struct PayloadFieldCollector<'a> {
    schema: &'a SchemaIndex<'a>,
    fragments: &'a BTreeMap<String, cst::FragmentDefinition>,
    active_fragments: Vec<String>,
    fields: Vec<CodecField>,
}

impl PayloadFieldCollector<'_> {
    fn collect(
        &mut self,
        selection_set: &cst::SelectionSet,
        parent_type: &str,
        prefix: &str,
        parent_requiredness: PathRequiredness,
    ) -> Result<(), WesleyError> {
        for selection in selection_set.selections() {
            match selection {
                cst::Selection::Field(field) => {
                    self.field(&field, parent_type, prefix, parent_requiredness)?;
                }
                cst::Selection::FragmentSpread(spread) => {
                    self.spread(&spread, parent_type, prefix, parent_requiredness)?;
                }
                cst::Selection::InlineFragment(fragment) => {
                    self.inline_fragment(&fragment, parent_type, prefix, parent_requiredness)?;
                }
            }
        }

        Ok(())
    }

    fn field(
        &mut self,
        field: &cst::Field,
        parent_type: &str,
        prefix: &str,
        parent_requiredness: PathRequiredness,
    ) -> Result<(), WesleyError> {
        let field_name = required_name(field.name(), "Field selection missing name")?;
        let response_name = response_field_name(field)?;
        let schema_field = self.schema.field(parent_type, &field_name)?;
        let path = if prefix.is_empty() {
            response_name
        } else {
            format!("{prefix}.{response_name}")
        };
        let field_requiredness = parent_requiredness.through(&schema_field.r#type);

        push_unique_codec_field(
            &mut self.fields,
            CodecField {
                name: path.clone(),
                type_ref: schema_field.r#type.clone(),
                required: matches!(field_requiredness, PathRequiredness::Required),
                list: is_list_type(&schema_field.r#type),
            },
        );

        if let Some(nested_selection_set) = field.selection_set() {
            let nested_parent = schema_field.r#type.base.as_str();
            self.schema.require_type(nested_parent)?;
            self.collect(
                &nested_selection_set,
                nested_parent,
                &path,
                field_requiredness,
            )?;
        }
        Ok(())
    }

    fn spread(
        &mut self,
        spread: &cst::FragmentSpread,
        parent_type: &str,
        prefix: &str,
        parent_requiredness: PathRequiredness,
    ) -> Result<(), WesleyError> {
        let name = spread
            .fragment_name()
            .and_then(|fragment_name| fragment_name.name())
            .map(|name| name.text().to_string())
            .ok_or_else(|| operation_error_value("Fragment spread missing name".to_string()))?;

        if self.active_fragments.contains(&name) {
            return operation_error(format!(
                "Cyclic fragment spread detected for fragment '{name}'"
            ));
        }

        let fragment = self
            .fragments
            .get(&name)
            .ok_or_else(|| operation_error_value(format!("Unknown fragment spread '{name}'")))?;
        let fragment_parent = fragment_type_condition(fragment)?;
        validate_fragment_type_condition(parent_type, &fragment_parent, self.schema, &name)?;

        self.active_fragments.push(name);
        if let Some(fragment_selection_set) = fragment.selection_set() {
            self.collect(
                &fragment_selection_set,
                &fragment_parent,
                prefix,
                parent_requiredness,
            )?;
        }
        self.active_fragments.pop();
        Ok(())
    }

    fn inline_fragment(
        &mut self,
        fragment: &cst::InlineFragment,
        parent_type: &str,
        prefix: &str,
        parent_requiredness: PathRequiredness,
    ) -> Result<(), WesleyError> {
        let inline_parent = if let Some(type_condition) = fragment.type_condition() {
            named_type_name(type_condition.named_type(), "Inline fragment missing type")?
        } else {
            parent_type.to_string()
        };
        validate_fragment_type_condition(parent_type, &inline_parent, self.schema, "inline")?;

        if let Some(inline_selection_set) = fragment.selection_set() {
            self.collect(
                &inline_selection_set,
                &inline_parent,
                prefix,
                parent_requiredness,
            )?;
        }
        Ok(())
    }
}

fn push_unique_codec_field(fields: &mut Vec<CodecField>, field: CodecField) {
    if !fields.iter().any(|existing| existing.name == field.name) {
        fields.push(field);
    }
}
