//! Lowers schema fields, input arguments, and nested type references.

use super::schema_directives::directive_value_to_json_for_type;
use super::schema_types::{TypeBuildAccumulator, named_type_name_for_lowering};
use super::{ApolloLoweringAdapter, description_from, lowering_error_value};
use crate::domain::error::WesleyError;
use crate::domain::ir::{Field, FieldArgument, TypeListWrapper, TypeReference};
use apollo_parser::cst;
use indexmap::IndexMap;
use std::collections::BTreeSet;

impl ApolloLoweringAdapter {
    pub(super) fn collect_fields(
        &self,
        owner_name: &str,
        fields_def: cst::FieldsDefinition,
        acc: &mut TypeBuildAccumulator,
        repeatable_directives: &BTreeSet<String>,
    ) -> Result<(), WesleyError> {
        for field_def in fields_def.field_definitions() {
            let field = self.build_field(field_def, repeatable_directives)?;
            acc.push_field(owner_name, field)?;
        }

        Ok(())
    }

    pub(super) fn collect_input_fields(
        &self,
        owner_name: &str,
        fields_def: cst::InputFieldsDefinition,
        acc: &mut TypeBuildAccumulator,
        repeatable_directives: &BTreeSet<String>,
    ) -> Result<(), WesleyError> {
        for field_def in fields_def.input_value_definitions() {
            let field = self.build_input_field(field_def, repeatable_directives)?;
            acc.push_field(owner_name, field)?;
        }

        Ok(())
    }

    fn build_field(
        &self,
        field_def: cst::FieldDefinition,
        repeatable_directives: &BTreeSet<String>,
    ) -> Result<Field, WesleyError> {
        let name = field_def
            .name()
            .ok_or(WesleyError::LoweringError {
                message: "Field missing name".to_string(),
                area: "field".to_string(),
            })?
            .text()
            .to_string();

        let type_node = field_def.ty().ok_or(WesleyError::LoweringError {
            message: "Field missing type".to_string(),
            area: "field".to_string(),
        })?;

        let mut field_directives = IndexMap::new();
        if let Some(dirs) = field_def.directives() {
            Self::extract_directives_with_repeatability(
                dirs,
                &mut field_directives,
                repeatable_directives,
            )?;
        }

        Ok(Field {
            name,
            r#type: self.build_type_reference(type_node)?,
            arguments: field_arguments_from_definition(
                field_def.arguments_definition(),
                repeatable_directives,
            )?,
            default_value: None,
            directives: field_directives,
            description: description_from(field_def.description()),
        })
    }

    fn build_input_field(
        &self,
        field_def: cst::InputValueDefinition,
        repeatable_directives: &BTreeSet<String>,
    ) -> Result<Field, WesleyError> {
        let name = field_def
            .name()
            .ok_or(WesleyError::LoweringError {
                message: "Input field missing name".to_string(),
                area: "field".to_string(),
            })?
            .text()
            .to_string();

        let type_node = field_def.ty().ok_or(WesleyError::LoweringError {
            message: "Input field missing type".to_string(),
            area: "field".to_string(),
        })?;

        let mut field_directives = IndexMap::new();
        if let Some(dirs) = field_def.directives() {
            Self::extract_directives_with_repeatability(
                dirs,
                &mut field_directives,
                repeatable_directives,
            )?;
        }
        let r#type = self.build_type_reference(type_node)?;
        let default_value = field_def
            .default_value()
            .and_then(|default_value| default_value.value())
            .map(|value| directive_value_to_json_for_type(value, &r#type, "field"))
            .transpose()?;

        Ok(Field {
            name,
            r#type,
            arguments: Vec::new(),
            default_value,
            directives: field_directives,
            description: description_from(field_def.description()),
        })
    }

    fn build_type_reference(&self, type_node: cst::Type) -> Result<TypeReference, WesleyError> {
        type_reference_from_type(type_node, true)
    }
}
#[derive(Debug)]
struct TypeReferenceShape {
    base: String,
    nullable: bool,
    list_wrappers: Vec<TypeListWrapper>,
    leaf_nullable: bool,
}

pub(super) fn type_reference_from_type(
    type_node: cst::Type,
    nullable: bool,
) -> Result<TypeReference, WesleyError> {
    let shape = type_reference_shape_from_type(type_node, nullable)?;
    let is_list = !shape.list_wrappers.is_empty();
    let list_item_nullable = if is_list {
        Some(
            shape
                .list_wrappers
                .get(1)
                .map(|wrapper| wrapper.nullable)
                .unwrap_or(shape.leaf_nullable),
        )
    } else {
        None
    };
    let has_nested_lists = shape.list_wrappers.len() > 1;

    Ok(TypeReference {
        base: shape.base,
        nullable: shape.nullable,
        is_list,
        list_item_nullable,
        list_wrappers: if has_nested_lists {
            shape.list_wrappers
        } else {
            Vec::new()
        },
        leaf_nullable: if has_nested_lists {
            Some(shape.leaf_nullable)
        } else {
            None
        },
    })
}

fn type_reference_shape_from_type(
    type_node: cst::Type,
    nullable: bool,
) -> Result<TypeReferenceShape, WesleyError> {
    match type_node {
        cst::Type::NamedType(named_type) => Ok(TypeReferenceShape {
            base: named_type_name_for_lowering(named_type, "Type reference missing name")?,
            nullable,
            list_wrappers: Vec::new(),
            leaf_nullable: nullable,
        }),
        cst::Type::ListType(list_type) => {
            let item_type = list_type.ty().ok_or_else(|| {
                lowering_error_value("type", "List type missing item type".to_string())
            })?;
            let item_ref = type_reference_shape_from_type(item_type, true)?;
            let mut list_wrappers = vec![TypeListWrapper { nullable }];
            list_wrappers.extend(item_ref.list_wrappers);

            Ok(TypeReferenceShape {
                base: item_ref.base,
                nullable,
                list_wrappers,
                leaf_nullable: item_ref.leaf_nullable,
            })
        }
        cst::Type::NonNullType(non_null_type) => {
            if let Some(named_type) = non_null_type.named_type() {
                Ok(TypeReferenceShape {
                    base: named_type_name_for_lowering(
                        named_type,
                        "Non-null type reference missing name",
                    )?,
                    nullable: false,
                    list_wrappers: Vec::new(),
                    leaf_nullable: false,
                })
            } else if let Some(list_type) = non_null_type.list_type() {
                let item_type = list_type.ty().ok_or_else(|| {
                    lowering_error_value("type", "Non-null list type missing item type".to_string())
                })?;
                let item_ref = type_reference_shape_from_type(item_type, true)?;
                let mut list_wrappers = vec![TypeListWrapper { nullable: false }];
                list_wrappers.extend(item_ref.list_wrappers);

                Ok(TypeReferenceShape {
                    base: item_ref.base,
                    nullable: false,
                    list_wrappers,
                    leaf_nullable: item_ref.leaf_nullable,
                })
            } else {
                Err(lowering_error_value(
                    "type",
                    "Non-null type missing inner type".to_string(),
                ))
            }
        }
    }
}

fn field_arguments_from_definition(
    arguments_definition: Option<cst::ArgumentsDefinition>,
    repeatable_directives: &BTreeSet<String>,
) -> Result<Vec<FieldArgument>, WesleyError> {
    let Some(arguments_definition) = arguments_definition else {
        return Ok(Vec::new());
    };

    arguments_definition
        .input_value_definitions()
        .map(|input_value| field_argument_from_input_value(input_value, repeatable_directives))
        .collect()
}

fn field_argument_from_input_value(
    input_value: cst::InputValueDefinition,
    repeatable_directives: &BTreeSet<String>,
) -> Result<FieldArgument, WesleyError> {
    let parts = argument_parts_from_input_value(
        input_value,
        "field argument",
        "Field argument missing name",
        |name| format!("Field argument '{name}' missing type"),
        repeatable_directives,
    )?;

    Ok(FieldArgument {
        name: parts.name,
        description: parts.description,
        r#type: parts.r#type,
        default_value: parts.default_value,
        directives: parts.directives,
    })
}

pub(super) struct ArgumentParts {
    pub(super) name: String,
    pub(super) description: Option<String>,
    pub(super) r#type: TypeReference,
    pub(super) default_value: Option<serde_json::Value>,
    pub(super) directives: IndexMap<String, serde_json::Value>,
}

pub(super) fn argument_parts_from_input_value<F>(
    input_value: cst::InputValueDefinition,
    error_area: &'static str,
    missing_name_message: &'static str,
    missing_type_message: F,
    repeatable_directives: &BTreeSet<String>,
) -> Result<ArgumentParts, WesleyError>
where
    F: FnOnce(&str) -> String,
{
    let name = input_value
        .name()
        .map(|name| name.text().to_string())
        .ok_or_else(|| lowering_error_value(error_area, missing_name_message.into()))?;
    let type_node = input_value
        .ty()
        .ok_or_else(|| lowering_error_value(error_area, missing_type_message(&name)))?;
    let r#type = type_reference_from_type(type_node, true)?;
    let default_value = input_value
        .default_value()
        .and_then(|default_value| default_value.value())
        .map(|value| directive_value_to_json_for_type(value, &r#type, error_area))
        .transpose()?;

    let mut directives = IndexMap::new();
    if let Some(dirs) = input_value.directives() {
        ApolloLoweringAdapter::extract_directives_with_repeatability(
            dirs,
            &mut directives,
            repeatable_directives,
        )?;
    }

    Ok(ArgumentParts {
        name,
        description: description_from(input_value.description()),
        r#type,
        default_value,
        directives,
    })
}
