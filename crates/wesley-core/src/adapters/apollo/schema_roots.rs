//! Resolves declared schema roots and lists their operations.

use super::schema_directives::repeatable_directive_names_from_document;
use super::schema_fields::{argument_parts_from_input_value, type_reference_from_type};
use super::schema_types::type_node_name;
use super::{
    ApolloLoweringAdapter, description_from, lowering_error_value, named_type_name,
    operation_error, operation_error_value, parse_document,
};
use crate::domain::error::WesleyError;
use crate::domain::ir::OperationRoots;
use crate::domain::normalized_schema_definition::{RootBindings, SchemaDefinitionForm};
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
    let root_types = resolve_root_types(&doc)?;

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

/// The effective root operation types of one schema document.
///
/// Built by [`resolve_root_types`]. Each slot names the object type that serves
/// that operation kind, or is `None` when the schema has no root of that kind.
pub(super) struct RootTypes {
    query: Option<String>,
    mutation: Option<String>,
    subscription: Option<String>,
    /// Root type names named in a `schema { ... }` definition or extension.
    declared: BTreeSet<String>,
}

impl RootTypes {
    /// Returns the name of the object type bound to `operation_type`, or `None`
    /// when the schema has no root of that kind.
    pub(super) fn root_type_name(&self, operation_type: OperationType) -> Option<&str> {
        match operation_type {
            OperationType::Query => self.query.as_deref(),
            OperationType::Mutation => self.mutation.as_deref(),
            OperationType::Subscription => self.subscription.as_deref(),
        }
    }

    pub(super) fn is_declared(&self, type_name: &str) -> bool {
        self.declared.contains(type_name)
    }

    fn operation_types_for_type(&self, type_name: &str) -> Vec<OperationType> {
        [
            OperationType::Query,
            OperationType::Mutation,
            OperationType::Subscription,
        ]
        .into_iter()
        .filter(|operation_type| self.root_type_name(*operation_type) == Some(type_name))
        .collect()
    }

    pub(super) fn root_for_operation(
        &self,
        op: &cst::OperationDefinition,
    ) -> Result<&str, WesleyError> {
        let operation_type = match op.operation_type() {
            None => OperationType::Query,
            Some(token) if token.query_token().is_some() => OperationType::Query,
            Some(token) if token.mutation_token().is_some() => OperationType::Mutation,
            Some(token) if token.subscription_token().is_some() => OperationType::Subscription,
            Some(_) => return operation_error("Unknown GraphQL operation type".to_string()),
        };

        self.root_type_name(operation_type).ok_or_else(|| {
            let kind = match operation_type {
                OperationType::Query => "query",
                OperationType::Mutation => "mutation",
                OperationType::Subscription => "subscription",
            };
            operation_error_value(format!(
                "Schema does not define a {kind} root operation type"
            ))
        })
    }
}

impl From<RootTypes> for RootBindings {
    fn from(root_types: RootTypes) -> Self {
        Self {
            query: root_types.query,
            mutation: root_types.mutation,
            subscription: root_types.subscription,
        }
    }
}

/// The IR records the same effective roots that operation resolution and
/// normalized SDL use, so all three agree on what the schema's roots are.
impl From<RootTypes> for OperationRoots {
    fn from(root_types: RootTypes) -> Self {
        Self {
            query: root_types.query,
            mutation: root_types.mutation,
            subscription: root_types.subscription,
        }
    }
}

/// Chooses how normalized SDL writes the schema's own definition.
///
/// The choice depends on what the document means, not on how it spells it. When
/// the effective roots from [`resolve_root_types`] equal the implicit defaults
/// from [`implicit_root_types`] and the schema has no description, no binding
/// is written. Otherwise a `schema` definition lists every effective root, so a
/// kind it leaves out stays absent when the text is read again.
///
/// # Errors
///
/// Propagates the errors of root resolution (including more than one `schema`
/// definition, or a `schema` definition with no root operation type) and
/// implicit-root inspection.
pub(super) fn schema_definition_form(
    doc: &cst::Document,
) -> Result<SchemaDefinitionForm, WesleyError> {
    let (definition, root_types) = resolve_root_types_with_definition(doc)?;
    let roots = RootBindings::from(root_types);
    let description = definition.and_then(|schema| description_from(schema.description()));
    if description.is_none() && roots == RootBindings::from(implicit_root_types(doc)?) {
        return Ok(SchemaDefinitionForm::ImplicitRoots);
    }
    // The roots are not empty here: a description needs a schema definition,
    // which binds at least one root, and without one the roots only add to
    // the implicit defaults.
    Ok(SchemaDefinitionForm::Definition { description, roots })
}

pub(super) fn extract_root_types(schema_sdl: &str) -> Result<RootTypes, WesleyError> {
    let doc = parse_document(schema_sdl)?;
    resolve_root_types(&doc)
}

/// Resolves the effective root operation types of a parsed schema document.
///
/// With a `schema { ... }` definition, only the kinds it binds, plus any bound by
/// `extend schema { ... }`, have a root: an omitted kind stays absent even when an
/// object type of the default name exists. Without a schema definition, each kind
/// defaults to the object type named `Query`, `Mutation` or `Subscription` when
/// that type is defined or extended in the document, and `extend schema` bindings
/// replace or add to those defaults (GraphQL specification, October 2021, sections
/// 3.3.1 and 3.3.2).
///
/// # Errors
///
/// Returns a lowering error in the `schema` area when the document contains more
/// than one `schema` definition or when a `schema` definition lists no root
/// operation type (GraphQL specification, October 2021, section 3.3). Returns an
/// operation lowering error when a root operation binding lacks its operation
/// type or named type, or names an unknown operation type.
pub(super) fn resolve_root_types(doc: &cst::Document) -> Result<RootTypes, WesleyError> {
    resolve_root_types_with_definition(doc).map(|(_, root_types)| root_types)
}

fn single_schema_definition(
    doc: &cst::Document,
) -> Result<Option<cst::SchemaDefinition>, WesleyError> {
    let mut definitions = doc.definitions().filter_map(|def| match def {
        cst::Definition::SchemaDefinition(schema) => Some(schema),
        _ => None,
    });
    let Some(definition) = definitions.next() else {
        return Ok(None);
    };
    let further_definitions = definitions.count();
    if further_definitions > 0 {
        return Err(lowering_error_value(
            "schema",
            format!(
                "document has {} schema definitions, expected at most one",
                further_definitions.saturating_add(1)
            ),
        ));
    }
    if definition
        .root_operation_type_definitions()
        .next()
        .is_none()
    {
        return Err(lowering_error_value(
            "schema",
            "schema definition binds no root operation type".to_string(),
        ));
    }
    Ok(Some(definition))
}

fn resolve_root_types_with_definition(
    doc: &cst::Document,
) -> Result<(Option<cst::SchemaDefinition>, RootTypes), WesleyError> {
    let definition = single_schema_definition(doc)?;
    let mut root_types = if definition.is_some() {
        RootTypes {
            query: None,
            mutation: None,
            subscription: None,
            declared: BTreeSet::new(),
        }
    } else {
        implicit_root_types(doc)?
    };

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

    Ok((definition, root_types))
}

/// The roots a document would have under the implicit form: for each kind, the
/// default name (`Query`, `Mutation` or `Subscription`) when the document defines
/// or extends an object type of that name, and `None` otherwise. Schema and
/// `extend schema` bindings are ignored.
///
/// [`resolve_root_types`] starts from this map when the document has no schema
/// definition. [`schema_definition_form`] compares the two maps slot by slot to
/// tell whether a document's root bindings mean the same as the implicit form.
///
/// # Errors
///
/// Returns a type lowering error when an object type definition or extension
/// has no name.
pub(super) fn implicit_root_types(doc: &cst::Document) -> Result<RootTypes, WesleyError> {
    let mut object_type_names = BTreeSet::new();
    for def in doc.definitions() {
        let name = match def {
            cst::Definition::ObjectTypeDefinition(node) => node.name(),
            cst::Definition::ObjectTypeExtension(node) => node.name(),
            _ => continue,
        };
        object_type_names.insert(type_node_name(name, "Object type missing name")?);
    }
    let default_root = |name: &str| object_type_names.contains(name).then(|| name.to_string());

    Ok(RootTypes {
        query: default_root("Query"),
        mutation: default_root("Mutation"),
        subscription: default_root("Subscription"),
        declared: BTreeSet::new(),
    })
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
            root_types.query = Some(named_type);
        } else if operation_type.mutation_token().is_some() {
            root_types.mutation = Some(named_type);
        } else if operation_type.subscription_token().is_some() {
            root_types.subscription = Some(named_type);
        } else {
            return operation_error("Unknown GraphQL operation type".to_string());
        }
    }

    Ok(())
}
