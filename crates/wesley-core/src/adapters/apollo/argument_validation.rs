//! Checks variable and literal argument values against their declared input types.

use super::{SchemaIndex, is_builtin_scalar, is_list_type, operation_error, operation_error_value};
use crate::domain::error::WesleyError;
use crate::domain::ir::{FieldArgument, TypeKind, TypeListWrapper, TypeReference};
use crate::domain::operation::OperationArgument;
use apollo_parser::cst;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn validate_root_argument_value(
    value: cst::Value,
    expected: &OperationArgument,
    variable_types: &BTreeMap<String, TypeReference>,
    schema: &SchemaIndex<'_>,
) -> Result<(), WesleyError> {
    validate_argument_value(
        value,
        ExpectedArgument {
            context: "Root argument",
            name: &expected.name,
            ty: &expected.r#type,
        },
        variable_types,
        schema,
    )
}

pub(super) fn validate_field_argument_value(
    value: cst::Value,
    expected: &FieldArgument,
    variable_types: &BTreeMap<String, TypeReference>,
    schema: &SchemaIndex<'_>,
) -> Result<(), WesleyError> {
    validate_argument_value(
        value,
        ExpectedArgument {
            context: "Field argument",
            name: &expected.name,
            ty: &expected.r#type,
        },
        variable_types,
        schema,
    )
}

struct ExpectedArgument<'a> {
    context: &'static str,
    name: &'a str,
    ty: &'a TypeReference,
}

fn validate_argument_value(
    value: cst::Value,
    expected: ExpectedArgument<'_>,
    variable_types: &BTreeMap<String, TypeReference>,
    schema: &SchemaIndex<'_>,
) -> Result<(), WesleyError> {
    let ExpectedArgument {
        context: argument_context,
        name: argument_name,
        ty: expected_type,
    } = expected;
    match value {
        cst::Value::Variable(variable) => {
            let variable_name = variable
                .name()
                .map(|name| name.text().to_string())
                .ok_or_else(|| operation_error_value("Variable reference missing name".into()))?;
            let variable_type = variable_types.get(&variable_name).ok_or_else(|| {
                operation_error_value(format!(
                    "{argument_context} '{argument_name}' references undefined variable '${variable_name}'"
                ))
            })?;

            if !variable_type_is_compatible(variable_type, expected_type) {
                return operation_error(format!(
                    "Variable '${variable_name}' has type '{}' but argument '{}' expects '{}'",
                    display_type_ref(variable_type),
                    argument_name,
                    display_type_ref(expected_type)
                ));
            }

            Ok(())
        }
        literal => validate_literal_value(
            literal,
            argument_context,
            argument_name,
            expected_type,
            schema,
        ),
    }
}

fn validate_literal_value(
    value: cst::Value,
    argument_context: &str,
    argument_name: &str,
    expected_type: &TypeReference,
    schema: &SchemaIndex<'_>,
) -> Result<(), WesleyError> {
    match value {
        cst::Value::NullValue(_) => {
            if expected_type.nullable {
                Ok(())
            } else {
                operation_error(format!(
                    "{argument_context} '{argument_name}' is non-null but received null",
                ))
            }
        }
        cst::Value::StringValue(_) => validate_named_scalar_literal(
            argument_context,
            argument_name,
            "String",
            expected_type,
            schema,
        ),
        cst::Value::IntValue(_) => {
            if expected_type.base == "Float" && !is_list_type(expected_type) {
                Ok(())
            } else {
                validate_named_scalar_literal(
                    argument_context,
                    argument_name,
                    "Int",
                    expected_type,
                    schema,
                )
            }
        }
        cst::Value::FloatValue(_) => validate_named_scalar_literal(
            argument_context,
            argument_name,
            "Float",
            expected_type,
            schema,
        ),
        cst::Value::BooleanValue(_) => validate_named_scalar_literal(
            argument_context,
            argument_name,
            "Boolean",
            expected_type,
            schema,
        ),
        cst::Value::EnumValue(value) => validate_enum_literal(
            value,
            argument_context,
            argument_name,
            expected_type,
            schema,
        ),
        cst::Value::ListValue(list) => {
            if !is_list_type(expected_type) {
                return literal_type_error(argument_context, argument_name, "List", expected_type);
            }
            let item_type = list_item_type_ref(expected_type);
            for item in list.values() {
                validate_literal_value(item, argument_context, argument_name, &item_type, schema)?;
            }
            Ok(())
        }
        cst::Value::ObjectValue(object) => validate_object_literal(
            object,
            argument_context,
            argument_name,
            expected_type,
            schema,
        ),
        cst::Value::Variable(_) => operation_error(format!(
            "{argument_context} '{argument_name}' received nested variable value"
        )),
    }
}

fn validate_named_scalar_literal(
    argument_context: &str,
    argument_name: &str,
    actual: &str,
    expected_type: &TypeReference,
    schema: &SchemaIndex<'_>,
) -> Result<(), WesleyError> {
    let builtin_matches = match actual {
        "String" => matches!(expected_type.base.as_str(), "String" | "ID"),
        "Int" => matches!(expected_type.base.as_str(), "Int" | "Float"),
        "Float" => expected_type.base == "Float",
        "Boolean" => expected_type.base == "Boolean",
        _ => false,
    };

    if builtin_matches && !is_list_type(expected_type) {
        return Ok(());
    }

    if schema.type_kind(&expected_type.base) == Some(TypeKind::Scalar)
        && !is_builtin_scalar(&expected_type.base)
        && !is_list_type(expected_type)
    {
        return Ok(());
    }

    literal_type_error(argument_context, argument_name, actual, expected_type)
}

fn validate_enum_literal(
    value: cst::EnumValue,
    argument_context: &str,
    argument_name: &str,
    expected_type: &TypeReference,
    schema: &SchemaIndex<'_>,
) -> Result<(), WesleyError> {
    let name = value
        .name()
        .map(|name| name.text().to_string())
        .ok_or_else(|| operation_error_value("Enum argument value missing name".into()))?;

    if is_list_type(expected_type) {
        return literal_type_error(argument_context, argument_name, "Enum", expected_type);
    }

    match schema.type_kind(&expected_type.base) {
        Some(TypeKind::Enum) => {
            let type_def = schema.require_type(&expected_type.base)?;
            if type_def.enum_values.contains(&name) {
                Ok(())
            } else {
                operation_error(format!(
                    "{argument_context} '{argument_name}' received unknown enum value '{name}' for '{}'",
                    expected_type.base
                ))
            }
        }
        Some(TypeKind::Scalar) if !is_builtin_scalar(&expected_type.base) => Ok(()),
        _ => literal_type_error(argument_context, argument_name, "Enum", expected_type),
    }
}

fn validate_object_literal(
    object: cst::ObjectValue,
    argument_context: &str,
    argument_name: &str,
    expected_type: &TypeReference,
    schema: &SchemaIndex<'_>,
) -> Result<(), WesleyError> {
    if is_list_type(expected_type) {
        return literal_type_error(argument_context, argument_name, "Object", expected_type);
    }

    let type_def = schema.require_type(&expected_type.base)?;
    if type_def.kind == TypeKind::Scalar && !is_builtin_scalar(&expected_type.base) {
        return Ok(());
    }
    if type_def.kind != TypeKind::InputObject {
        return literal_type_error(argument_context, argument_name, "Object", expected_type);
    }

    let expected_fields = type_def
        .fields
        .iter()
        .map(|field| (field.name.as_str(), field))
        .collect::<BTreeMap<_, _>>();
    let mut supplied = BTreeSet::new();

    for field in object.object_fields() {
        let name = field
            .name()
            .map(|name| name.text().to_string())
            .ok_or_else(|| operation_error_value("Object argument field missing name".into()))?;
        if !supplied.insert(name.clone()) {
            return operation_error(format!(
                "{argument_context} '{argument_name}' declares duplicate input field '{name}'"
            ));
        }

        let expected_field = expected_fields.get(name.as_str()).ok_or_else(|| {
            operation_error_value(format!(
                "{argument_context} '{argument_name}' declares unknown input field '{name}'"
            ))
        })?;
        let value = field.value().ok_or_else(|| {
            operation_error_value(format!("Object argument field '{name}' missing value"))
        })?;
        validate_literal_value(value, "Input field", &name, &expected_field.r#type, schema)?;
    }

    for expected_field in &type_def.fields {
        if !expected_field.r#type.nullable
            && expected_field.default_value.is_none()
            && !supplied.contains(&expected_field.name)
        {
            return operation_error(format!(
                "{argument_context} '{argument_name}' missing required input field '{}'",
                expected_field.name
            ));
        }
    }

    Ok(())
}

fn literal_type_error(
    argument_context: &str,
    argument_name: &str,
    actual: &str,
    expected: &TypeReference,
) -> Result<(), WesleyError> {
    operation_error(format!(
        "{argument_context} '{argument_name}' received {actual} value but expects '{}'",
        display_type_ref(expected)
    ))
}

fn variable_type_is_compatible(actual: &TypeReference, expected: &TypeReference) -> bool {
    actual.base == expected.base
        && actual.is_list == expected.is_list
        && actual.list_wrappers == expected.list_wrappers
        && (!actual.nullable || expected.nullable)
        && list_items_are_compatible(actual, expected)
}

fn list_items_are_compatible(actual: &TypeReference, expected: &TypeReference) -> bool {
    if matches!(
        (actual.list_item_nullable, expected.list_item_nullable),
        (Some(true), Some(false))
    ) {
        return false;
    }

    !matches!(
        (
            actual.leaf_nullable.or(actual.list_item_nullable),
            expected.leaf_nullable.or(expected.list_item_nullable),
        ),
        (Some(true), Some(false))
    )
}

fn list_item_type_ref(type_ref: &TypeReference) -> TypeReference {
    if let Some((_, inner_wrappers)) = type_ref.list_wrappers.split_first() {
        let leaf_nullable = type_ref
            .leaf_nullable
            .unwrap_or_else(|| type_ref.list_item_nullable.unwrap_or(true));
        return type_ref_from_list_shape(
            type_ref.base.clone(),
            inner_wrappers.to_vec(),
            leaf_nullable,
        );
    }

    type_ref_from_list_shape(
        type_ref.base.clone(),
        Vec::new(),
        type_ref.list_item_nullable.unwrap_or(true),
    )
}

fn type_ref_from_list_shape(
    base: String,
    list_wrappers: Vec<TypeListWrapper>,
    leaf_nullable: bool,
) -> TypeReference {
    let Some(outer) = list_wrappers.first() else {
        return TypeReference {
            base,
            nullable: leaf_nullable,
            is_list: false,
            list_item_nullable: None,
            list_wrappers: Vec::new(),
            leaf_nullable: None,
        };
    };

    let list_item_nullable = Some(
        list_wrappers
            .get(1)
            .map(|wrapper| wrapper.nullable)
            .unwrap_or(leaf_nullable),
    );
    let has_nested_lists = list_wrappers.len() > 1;

    TypeReference {
        base,
        nullable: outer.nullable,
        is_list: true,
        list_item_nullable,
        list_wrappers: if has_nested_lists {
            list_wrappers
        } else {
            Vec::new()
        },
        leaf_nullable: if has_nested_lists {
            Some(leaf_nullable)
        } else {
            None
        },
    }
}

fn display_type_ref(type_ref: &TypeReference) -> String {
    let mut rendered = if type_ref.is_list {
        format!(
            "[{}{}]",
            type_ref.base,
            if type_ref.list_item_nullable == Some(false) {
                "!"
            } else {
                ""
            }
        )
    } else {
        type_ref.base.clone()
    };

    if !type_ref.nullable {
        rendered.push('!');
    }

    rendered
}
