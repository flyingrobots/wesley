//! Resolves declared schema roots and lists their operations.

use super::schema_directives::repeatable_directive_names_from_document;
use super::schema_fields::{argument_parts_from_input_value, type_reference_from_type};
use super::schema_types::type_node_name;
use super::{
    ApolloLoweringAdapter, lowering_error_value, named_type_name, operation_error,
    operation_error_value, parse_document,
};
use crate::domain::error::WesleyError;
use crate::domain::normalized_sdl::SchemaRoots;
use crate::domain::operation::{OperationArgument, OperationType, SchemaOperation};
use apollo_parser::cst;
use indexmap::IndexMap;
use std::collections::BTreeSet;

/// Lists schema root operations from GraphQL SDL.
///
/// # Errors
///
/// Returns a parse error for malformed SDL or a lowering error when extracting root
/// declarations, root field signatures or their directive values.
pub fn list_schema_operations_sdl(schema_sdl: &str) -> Result<Vec<SchemaOperation>, WesleyError> {
    let doc = parse_document(schema_sdl)?;
    let repeatable_directives = repeatable_directive_names_from_document(&doc)?;
    let mut root_types = RootTypes::default();
    for def in doc.definitions() {
        match def {
            cst::Definition::SchemaDefinition(schema) => {
                update_root_types(schema.root_operation_type_definitions(), &mut root_types)?;
            }
            cst::Definition::SchemaExtension(schema) => {
                update_root_types(schema.root_operation_type_definitions(), &mut root_types)?;
            }
            _ => {}
        }
    }

    let mut operations = Vec::new();
    for def in doc.definitions() {
        match def {
            cst::Definition::ObjectTypeDefinition(node) => {
                collect_schema_operations_from_object(
                    node.name(),
                    node.fields_definition(),
                    &root_types,
                    &repeatable_directives,
                    &mut operations,
                )?;
            }
            cst::Definition::ObjectTypeExtension(node) => {
                collect_schema_operations_from_object(
                    node.name(),
                    node.fields_definition(),
                    &root_types,
                    &repeatable_directives,
                    &mut operations,
                )?;
            }
            _ => {}
        }
    }

    Ok(operations)
}

pub(super) struct RootTypes {
    query: String,
    mutation: String,
    subscription: String,
    /// Root type names named in a `schema { ... }` definition or extension.
    declared: BTreeSet<String>,
}

impl Default for RootTypes {
    fn default() -> Self {
        Self {
            query: "Query".to_string(),
            mutation: "Mutation".to_string(),
            subscription: "Subscription".to_string(),
            declared: BTreeSet::new(),
        }
    }
}

impl RootTypes {
    pub(super) fn is_declared(&self, type_name: &str) -> bool {
        self.declared.contains(type_name)
    }

    fn operation_types_for_type(&self, type_name: &str) -> Vec<OperationType> {
        let mut operation_types = Vec::new();

        if self.query == type_name {
            operation_types.push(OperationType::Query);
        }
        if self.mutation == type_name {
            operation_types.push(OperationType::Mutation);
        }
        if self.subscription == type_name {
            operation_types.push(OperationType::Subscription);
        }

        operation_types
    }

    pub(super) fn root_for_operation(
        &self,
        op: &cst::OperationDefinition,
    ) -> Result<&str, WesleyError> {
        let Some(operation_type) = op.operation_type() else {
            return Ok(self.query.as_str());
        };

        if operation_type.query_token().is_some() {
            Ok(self.query.as_str())
        } else if operation_type.mutation_token().is_some() {
            Ok(self.mutation.as_str())
        } else if operation_type.subscription_token().is_some() {
            Ok(self.subscription.as_str())
        } else {
            operation_error("Unknown GraphQL operation type".to_string())
        }
    }
}

pub(super) fn extract_schema_roots_from_document(
    doc: &cst::Document,
) -> Result<SchemaRoots, WesleyError> {
    let mut schema_roots = SchemaRoots::default();
    for def in doc.definitions() {
        let root_defs = match def {
            cst::Definition::SchemaDefinition(schema) => schema.root_operation_type_definitions(),
            cst::Definition::SchemaExtension(schema) => schema.root_operation_type_definitions(),
            _ => continue,
        };
        for root_def in root_defs {
            let operation_type = root_def.operation_type().ok_or_else(|| {
                operation_error_value("Schema root operation missing operation type".to_string())
            })?;
            let named_type = named_type_name(
                root_def.named_type(),
                "Schema root operation missing named type",
            )?;
            if operation_type.query_token().is_some() {
                schema_roots.query = Some(named_type);
            } else if operation_type.mutation_token().is_some() {
                schema_roots.mutation = Some(named_type);
            } else if operation_type.subscription_token().is_some() {
                schema_roots.subscription = Some(named_type);
            }
        }
    }
    Ok(schema_roots)
}

pub(super) fn extract_root_types(schema_sdl: &str) -> Result<RootTypes, WesleyError> {
    let doc = parse_document(schema_sdl)?;

    let mut root_types = RootTypes::default();

    for def in doc.definitions() {
        match def {
            cst::Definition::SchemaDefinition(schema) => {
                update_root_types(schema.root_operation_type_definitions(), &mut root_types)?;
            }
            cst::Definition::SchemaExtension(schema) => {
                update_root_types(schema.root_operation_type_definitions(), &mut root_types)?;
            }
            _ => {}
        }
    }

    Ok(root_types)
}

fn collect_schema_operations_from_object(
    name: Option<cst::Name>,
    fields_definition: Option<cst::FieldsDefinition>,
    root_types: &RootTypes,
    repeatable_directives: &BTreeSet<String>,
    operations: &mut Vec<SchemaOperation>,
) -> Result<(), WesleyError> {
    let type_name = type_node_name(name, "Object type missing name")?;
    let operation_types = root_types.operation_types_for_type(&type_name);
    if operation_types.is_empty() {
        return Ok(());
    }

    let Some(fields_definition) = fields_definition else {
        return Ok(());
    };

    for field_def in fields_definition.field_definitions() {
        for operation_type in &operation_types {
            operations.push(schema_operation_from_field(
                *operation_type,
                &type_name,
                field_def.clone(),
                repeatable_directives,
            )?);
        }
    }

    Ok(())
}

fn schema_operation_from_field(
    operation_type: OperationType,
    root_type_name: &str,
    field_def: cst::FieldDefinition,
    repeatable_directives: &BTreeSet<String>,
) -> Result<SchemaOperation, WesleyError> {
    let field_name = field_def
        .name()
        .map(|name| name.text().to_string())
        .ok_or_else(|| {
            lowering_error_value("schema operation", "Root field missing name".into())
        })?;
    let result_type = field_def.ty().ok_or_else(|| {
        lowering_error_value(
            "schema operation",
            format!("Root field '{field_name}' missing result type"),
        )
    })?;

    let mut directives = IndexMap::new();
    if let Some(dirs) = field_def.directives() {
        ApolloLoweringAdapter::extract_directives_with_repeatability(
            dirs,
            &mut directives,
            repeatable_directives,
        )?;
    }

    Ok(SchemaOperation {
        operation_type,
        root_type_name: root_type_name.to_string(),
        field_name,
        arguments: operation_arguments_from_definition(
            field_def.arguments_definition(),
            repeatable_directives,
        )?,
        result_type: type_reference_from_type(result_type, true)?,
        directives,
    })
}

fn operation_arguments_from_definition(
    arguments_definition: Option<cst::ArgumentsDefinition>,
    repeatable_directives: &BTreeSet<String>,
) -> Result<Vec<OperationArgument>, WesleyError> {
    let Some(arguments_definition) = arguments_definition else {
        return Ok(Vec::new());
    };

    arguments_definition
        .input_value_definitions()
        .map(|input_value| operation_argument_from_input_value(input_value, repeatable_directives))
        .collect()
}

fn operation_argument_from_input_value(
    input_value: cst::InputValueDefinition,
    repeatable_directives: &BTreeSet<String>,
) -> Result<OperationArgument, WesleyError> {
    let parts = argument_parts_from_input_value(
        input_value,
        "schema operation",
        "Operation argument missing name",
        |name| format!("Operation argument '{name}' missing type"),
        repeatable_directives,
    )?;

    Ok(OperationArgument {
        name: parts.name,
        r#type: parts.r#type,
        default_value: parts.default_value,
        directives: parts.directives,
    })
}

fn update_root_types(
    root_defs: cst::CstChildren<cst::RootOperationTypeDefinition>,
    root_types: &mut RootTypes,
) -> Result<(), WesleyError> {
    for root_def in root_defs {
        let operation_type = root_def.operation_type().ok_or_else(|| {
            operation_error_value("Schema root operation missing operation type".to_string())
        })?;
        let named_type = named_type_name(
            root_def.named_type(),
            "Schema root operation missing named type",
        )?;
        root_types.declared.insert(named_type.clone());

        if operation_type.query_token().is_some() {
            root_types.query = named_type;
        } else if operation_type.mutation_token().is_some() {
            root_types.mutation = named_type;
        } else if operation_type.subscription_token().is_some() {
            root_types.subscription = named_type;
        }
    }

    Ok(())
}
