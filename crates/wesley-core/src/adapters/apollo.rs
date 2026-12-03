//! Apollo Parser implementation of the LoweringPort.

use crate::domain::error::WesleyError;
use crate::domain::ir::*;
use crate::domain::normalized_sdl::{DirectiveArgumentTypes, render_normalized_sdl};
use crate::domain::operation::{
    OperationArgument, OperationDirectiveArgs, OperationType, SchemaOperation,
};
use crate::domain::operation_artifact::{
    CompiledOperation, IdentityRequirement, OPERATION_REQUIREMENTS_ARTIFACT_CODEC,
    OperationArtifact, OperationKind, OperationRegistrationDescriptor, OperationRequirements,
    OperationRequirementsArtifact,
};
use crate::domain::schema_delta::{SchemaDelta, diff_schema_ir};
#[cfg(feature = "resilience")]
use crate::ports::lowering::LoweringPort;
use apollo_parser::{Error as ApolloParserError, Parser, cst};
#[cfg(feature = "resilience")]
use async_trait::async_trait;
use indexmap::IndexMap;
use std::collections::{BTreeMap, BTreeSet, HashMap};

mod argument_bindings;
mod argument_validation;
mod codec_shapes;
mod directive_application;
mod directive_definitions;
mod directive_literal;
mod directive_records;
mod directive_usage;
mod enum_values;
mod executable_value;
mod selection_coordinates;
mod selection_validation;

pub use selection_coordinates::{
    SelectionInput, SelectionResolutionError, resolve_operation_selections_with_schema,
    resolve_operation_selections_with_schema_input,
};

use argument_bindings::{
    root_argument_bindings, selection_argument_bindings, variable_definition_types,
};
use codec_shapes::{payload_codec_shape, variable_codec_shape};
use directive_definitions::directive_definitions_from_document;
use directive_records::directive_records_for_operation;
use directive_usage::check_directive_usages;
use selection_validation::{
    reject_operation_artifact_unsupported_schema_features,
    reject_operation_artifact_variable_defaults, validate_operation_artifact_executable_selection,
};

/// Adapter that uses `apollo-parser` to lower SDL to IR.
pub struct ApolloLoweringAdapter {
    _max_retries: usize,
}

impl ApolloLoweringAdapter {
    /// Creates a new adapter.
    pub fn new(max_retries: usize) -> Self {
        Self {
            _max_retries: max_retries,
        }
    }
}

#[cfg(feature = "resilience")]
#[async_trait]
impl LoweringPort for ApolloLoweringAdapter {
    async fn lower_sdl(&self, sdl: &str) -> Result<WesleyIR, WesleyError> {
        self.parse_and_lower(sdl)
    }
}

/// Lowers GraphQL SDL into the Wesley L1 IR using the Apollo parser adapter.
///
/// # Errors
///
/// Returns a parse error for malformed SDL or a lowering error when a declaration cannot
/// be represented in the IR, for example when a non-repeatable directive is applied twice.
pub fn lower_schema_sdl(sdl: &str) -> Result<WesleyIR, WesleyError> {
    ApolloLoweringAdapter::new(0).parse_and_lower(sdl)
}

/// Renders GraphQL SDL as a deterministic Rust-core semantic view.
///
/// # Errors
///
/// Propagates the parse and lowering errors from [`lower_schema_sdl`]. Rendering begins
/// only after the schema has lowered successfully.
pub fn normalize_schema_sdl(sdl: &str) -> Result<String, WesleyError> {
    let ir = lower_schema_sdl(sdl)?;
    let directive_argument_types = ir
        .directive_definitions
        .iter()
        .map(|definition| {
            let arguments = definition
                .arguments
                .iter()
                .map(|argument| (argument.name.clone(), argument.r#type.clone()))
                .collect();
            (definition.name.clone(), arguments)
        })
        .collect::<DirectiveArgumentTypes>();

    Ok(render_normalized_sdl(&ir, &directive_argument_types))
}

/// Computes the structural L1 delta between two GraphQL SDL documents.
///
/// # Errors
///
/// Returns the parse or lowering error from the first invalid input. The old schema is
/// lowered before the new schema.
pub fn diff_schema_sdl(old_sdl: &str, new_sdl: &str) -> Result<SchemaDelta, WesleyError> {
    let adapter = ApolloLoweringAdapter::new(0);
    let old_ir = adapter.parse_and_lower(old_sdl)?;
    let new_ir = adapter.parse_and_lower(new_sdl)?;

    Ok(diff_schema_ir(&old_ir, &new_ir))
}

/// Lists schema root operations from GraphQL SDL.
///
/// # Errors
///
/// Returns a parse error for malformed SDL or a lowering error when extracting root
/// declarations, root field signatures or their directive values.
pub fn list_schema_operations_sdl(schema_sdl: &str) -> Result<Vec<SchemaOperation>, WesleyError> {
    let parser = Parser::new(schema_sdl);
    let cst = parser.parse();

    let errors = cst.errors().collect::<Vec<_>>();
    if !errors.is_empty() {
        let err = &errors[0];
        return Err(parse_error_from_apollo(schema_sdl, err));
    }

    let doc = cst.document();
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

/// Represents the consolidated parts of a single GraphQL Type.
struct TypeAggregate {
    name: String,
    kind: TypeKind,
    definitions: Vec<TypeDefinitionNode>,
    extensions: Vec<TypeExtensionNode>,
}

#[derive(Default)]
struct TypeBuildAccumulator {
    directives: IndexMap<String, serde_json::Value>,
    implements: Vec<String>,
    fields: Vec<Field>,
    enum_values: Vec<String>,
    enum_value_directives: EnumMemberDirectives,
    union_members: Vec<String>,
}

enum TypeDefinitionNode {
    Scalar(cst::ScalarTypeDefinition),
    Object(cst::ObjectTypeDefinition),
    Interface(cst::InterfaceTypeDefinition),
    Union(cst::UnionTypeDefinition),
    Enum(cst::EnumTypeDefinition),
    InputObject(cst::InputObjectTypeDefinition),
}

impl TypeDefinitionNode {
    fn name(&self) -> Option<cst::Name> {
        match self {
            TypeDefinitionNode::Scalar(node) => node.name(),
            TypeDefinitionNode::Object(node) => node.name(),
            TypeDefinitionNode::Interface(node) => node.name(),
            TypeDefinitionNode::Union(node) => node.name(),
            TypeDefinitionNode::Enum(node) => node.name(),
            TypeDefinitionNode::InputObject(node) => node.name(),
        }
    }

    fn description(&self) -> Option<cst::Description> {
        match self {
            TypeDefinitionNode::Scalar(node) => node.description(),
            TypeDefinitionNode::Object(node) => node.description(),
            TypeDefinitionNode::Interface(node) => node.description(),
            TypeDefinitionNode::Union(node) => node.description(),
            TypeDefinitionNode::Enum(node) => node.description(),
            TypeDefinitionNode::InputObject(node) => node.description(),
        }
    }
}

enum TypeExtensionNode {
    Scalar(cst::ScalarTypeExtension),
    Object(cst::ObjectTypeExtension),
    Interface(cst::InterfaceTypeExtension),
    Union(cst::UnionTypeExtension),
    Enum(cst::EnumTypeExtension),
    InputObject(cst::InputObjectTypeExtension),
}

impl TypeExtensionNode {
    fn name(&self) -> Option<cst::Name> {
        match self {
            TypeExtensionNode::Scalar(node) => node.name(),
            TypeExtensionNode::Object(node) => node.name(),
            TypeExtensionNode::Interface(node) => node.name(),
            TypeExtensionNode::Union(node) => node.name(),
            TypeExtensionNode::Enum(node) => node.name(),
            TypeExtensionNode::InputObject(node) => node.name(),
        }
    }
}

impl ApolloLoweringAdapter {
    fn parse_and_lower(&self, sdl: &str) -> Result<WesleyIR, WesleyError> {
        let parser = Parser::new(sdl);
        let cst = parser.parse();

        let errors = cst.errors().collect::<Vec<_>>();
        if !errors.is_empty() {
            let err = &errors[0];
            return Err(parse_error_from_apollo(sdl, err));
        }

        let doc = cst.document();
        let repeatable_directives = repeatable_directive_names_from_document(&doc)?;
        let mut aggregates: BTreeMap<String, TypeAggregate> = BTreeMap::new();

        for def in doc.definitions() {
            match def {
                cst::Definition::ScalarTypeDefinition(node) => self.aggregate_definition(
                    TypeDefinitionNode::Scalar(node),
                    TypeKind::Scalar,
                    &mut aggregates,
                )?,
                cst::Definition::ObjectTypeDefinition(node) => self.aggregate_definition(
                    TypeDefinitionNode::Object(node),
                    TypeKind::Object,
                    &mut aggregates,
                )?,
                cst::Definition::InterfaceTypeDefinition(node) => self.aggregate_definition(
                    TypeDefinitionNode::Interface(node),
                    TypeKind::Interface,
                    &mut aggregates,
                )?,
                cst::Definition::UnionTypeDefinition(node) => self.aggregate_definition(
                    TypeDefinitionNode::Union(node),
                    TypeKind::Union,
                    &mut aggregates,
                )?,
                cst::Definition::EnumTypeDefinition(node) => self.aggregate_definition(
                    TypeDefinitionNode::Enum(node),
                    TypeKind::Enum,
                    &mut aggregates,
                )?,
                cst::Definition::InputObjectTypeDefinition(node) => self.aggregate_definition(
                    TypeDefinitionNode::InputObject(node),
                    TypeKind::InputObject,
                    &mut aggregates,
                )?,
                cst::Definition::ScalarTypeExtension(node) => self.aggregate_extension(
                    TypeExtensionNode::Scalar(node),
                    TypeKind::Scalar,
                    &mut aggregates,
                )?,
                cst::Definition::ObjectTypeExtension(node) => self.aggregate_extension(
                    TypeExtensionNode::Object(node),
                    TypeKind::Object,
                    &mut aggregates,
                )?,
                cst::Definition::InterfaceTypeExtension(node) => self.aggregate_extension(
                    TypeExtensionNode::Interface(node),
                    TypeKind::Interface,
                    &mut aggregates,
                )?,
                cst::Definition::UnionTypeExtension(node) => self.aggregate_extension(
                    TypeExtensionNode::Union(node),
                    TypeKind::Union,
                    &mut aggregates,
                )?,
                cst::Definition::EnumTypeExtension(node) => self.aggregate_extension(
                    TypeExtensionNode::Enum(node),
                    TypeKind::Enum,
                    &mut aggregates,
                )?,
                cst::Definition::InputObjectTypeExtension(node) => self.aggregate_extension(
                    TypeExtensionNode::InputObject(node),
                    TypeKind::InputObject,
                    &mut aggregates,
                )?,
                _ => {}
            }
        }

        let mut types = Vec::new();
        let mut enum_value_directives = IndexMap::new();
        for agg in aggregates.values() {
            let (definition, directives) =
                self.build_type_from_aggregate(agg, &repeatable_directives)?;
            if !directives.is_empty() {
                enum_value_directives.insert(definition.name.clone(), directives);
            }
            types.push(definition);
        }

        let directive_definitions =
            directive_definitions_from_document(&doc, &repeatable_directives)?;
        check_directive_usages(&doc, &directive_definitions, &types)?;

        Ok(WesleyIR {
            version: if enum_value_directives.is_empty() {
                IR_SCHEMA_VERSION_1_0
            } else {
                IR_SCHEMA_VERSION
            }
            .to_owned(),
            enum_value_directives,
            metadata: None,
            types,
            directive_definitions: directive_definitions.into_values().collect(),
        })
    }

    fn aggregate_definition(
        &self,
        node: TypeDefinitionNode,
        kind: TypeKind,
        aggregates: &mut BTreeMap<String, TypeAggregate>,
    ) -> Result<(), WesleyError> {
        let name = type_node_name(node.name(), "Type definition missing name")?;
        let agg = aggregate_for(aggregates, name, kind)?;
        agg.definitions.push(node);
        Ok(())
    }

    fn aggregate_extension(
        &self,
        node: TypeExtensionNode,
        kind: TypeKind,
        aggregates: &mut BTreeMap<String, TypeAggregate>,
    ) -> Result<(), WesleyError> {
        let name = type_node_name(node.name(), "Type extension missing name")?;
        let agg = aggregate_for(aggregates, name, kind)?;
        agg.extensions.push(node);
        Ok(())
    }

    fn build_type_from_aggregate(
        &self,
        agg: &TypeAggregate,
        repeatable_directives: &BTreeSet<String>,
    ) -> Result<(TypeDefinition, EnumMemberDirectives), WesleyError> {
        let mut acc = TypeBuildAccumulator::default();
        let mut description = None;

        for def in &agg.definitions {
            if description.is_none() {
                description = description_from(def.description());
            }
            self.merge_definition(def, &mut acc, repeatable_directives)?;
        }

        for ext in &agg.extensions {
            self.merge_extension(ext, &mut acc, repeatable_directives)?;
        }

        Ok((
            TypeDefinition {
                name: agg.name.clone(),
                kind: agg.kind,
                description,
                directives: acc.directives,
                implements: acc.implements,
                fields: acc.fields,
                enum_values: acc.enum_values,
                union_members: acc.union_members,
            },
            acc.enum_value_directives,
        ))
    }

    fn merge_definition(
        &self,
        def: &TypeDefinitionNode,
        acc: &mut TypeBuildAccumulator,
        repeatable_directives: &BTreeSet<String>,
    ) -> Result<(), WesleyError> {
        match def {
            TypeDefinitionNode::Scalar(node) => {
                Self::extract_optional_directives(
                    node.directives(),
                    &mut acc.directives,
                    repeatable_directives,
                )?;
            }
            TypeDefinitionNode::Object(node) => {
                if let Some(interfaces) = node.implements_interfaces() {
                    collect_implements(interfaces, &mut acc.implements)?;
                }
                Self::extract_optional_directives(
                    node.directives(),
                    &mut acc.directives,
                    repeatable_directives,
                )?;
                if let Some(fields_def) = node.fields_definition() {
                    self.collect_fields(fields_def, &mut acc.fields, repeatable_directives)?;
                }
            }
            TypeDefinitionNode::Interface(node) => {
                if let Some(interfaces) = node.implements_interfaces() {
                    collect_implements(interfaces, &mut acc.implements)?;
                }
                Self::extract_optional_directives(
                    node.directives(),
                    &mut acc.directives,
                    repeatable_directives,
                )?;
                if let Some(fields_def) = node.fields_definition() {
                    self.collect_fields(fields_def, &mut acc.fields, repeatable_directives)?;
                }
            }
            TypeDefinitionNode::Union(node) => {
                Self::extract_optional_directives(
                    node.directives(),
                    &mut acc.directives,
                    repeatable_directives,
                )?;
                if let Some(member_types) = node.union_member_types() {
                    collect_union_members(member_types, &mut acc.union_members)?;
                }
            }
            TypeDefinitionNode::Enum(node) => {
                Self::extract_optional_directives(
                    node.directives(),
                    &mut acc.directives,
                    repeatable_directives,
                )?;
                if let Some(values_def) = node.enum_values_definition() {
                    enum_values::collect(values_def, acc)?;
                }
            }
            TypeDefinitionNode::InputObject(node) => {
                Self::extract_optional_directives(
                    node.directives(),
                    &mut acc.directives,
                    repeatable_directives,
                )?;
                if let Some(fields_def) = node.input_fields_definition() {
                    self.collect_input_fields(fields_def, &mut acc.fields, repeatable_directives)?;
                }
            }
        }

        Ok(())
    }

    fn merge_extension(
        &self,
        ext: &TypeExtensionNode,
        acc: &mut TypeBuildAccumulator,
        repeatable_directives: &BTreeSet<String>,
    ) -> Result<(), WesleyError> {
        match ext {
            TypeExtensionNode::Scalar(node) => {
                Self::extract_optional_directives(
                    node.directives(),
                    &mut acc.directives,
                    repeatable_directives,
                )?;
            }
            TypeExtensionNode::Object(node) => {
                if let Some(interfaces) = node.implements_interfaces() {
                    collect_implements(interfaces, &mut acc.implements)?;
                }
                Self::extract_optional_directives(
                    node.directives(),
                    &mut acc.directives,
                    repeatable_directives,
                )?;
                if let Some(fields_def) = node.fields_definition() {
                    self.collect_fields(fields_def, &mut acc.fields, repeatable_directives)?;
                }
            }
            TypeExtensionNode::Interface(node) => {
                if let Some(interfaces) = node.implements_interfaces() {
                    collect_implements(interfaces, &mut acc.implements)?;
                }
                Self::extract_optional_directives(
                    node.directives(),
                    &mut acc.directives,
                    repeatable_directives,
                )?;
                if let Some(fields_def) = node.fields_definition() {
                    self.collect_fields(fields_def, &mut acc.fields, repeatable_directives)?;
                }
            }
            TypeExtensionNode::Union(node) => {
                Self::extract_optional_directives(
                    node.directives(),
                    &mut acc.directives,
                    repeatable_directives,
                )?;
                if let Some(member_types) = node.union_member_types() {
                    collect_union_members(member_types, &mut acc.union_members)?;
                }
            }
            TypeExtensionNode::Enum(node) => {
                Self::extract_optional_directives(
                    node.directives(),
                    &mut acc.directives,
                    repeatable_directives,
                )?;
                if let Some(values_def) = node.enum_values_definition() {
                    enum_values::collect(values_def, acc)?;
                }
            }
            TypeExtensionNode::InputObject(node) => {
                Self::extract_optional_directives(
                    node.directives(),
                    &mut acc.directives,
                    repeatable_directives,
                )?;
                if let Some(fields_def) = node.input_fields_definition() {
                    self.collect_input_fields(fields_def, &mut acc.fields, repeatable_directives)?;
                }
            }
        }

        Ok(())
    }

    fn extract_optional_directives(
        dirs: Option<cst::Directives>,
        map: &mut IndexMap<String, serde_json::Value>,
        repeatable_directives: &BTreeSet<String>,
    ) -> Result<(), WesleyError> {
        if let Some(dirs) = dirs {
            Self::extract_directives_with_repeatability(dirs, map, repeatable_directives)?;
        }

        Ok(())
    }

    fn extract_directives_with_repeatability(
        dirs: cst::Directives,
        map: &mut IndexMap<String, serde_json::Value>,
        repeatable_directives: &BTreeSet<String>,
    ) -> Result<(), WesleyError> {
        for dir in dirs.directives() {
            let DirectiveApplication { name, arguments } = directive_application::parse(dir)?;
            let repeatable = repeatable_directives.contains(&name);
            let value = if arguments.is_empty() {
                serde_json::Value::Bool(true)
            } else {
                serde_json::Value::Object(arguments)
            };
            insert_directive_value(map, name, value, repeatable)?;
        }
        Ok(())
    }

    fn collect_fields(
        &self,
        fields_def: cst::FieldsDefinition,
        fields: &mut Vec<Field>,
        repeatable_directives: &BTreeSet<String>,
    ) -> Result<(), WesleyError> {
        for field_def in fields_def.field_definitions() {
            fields.push(self.build_field(field_def, repeatable_directives)?);
        }

        Ok(())
    }

    fn collect_input_fields(
        &self,
        fields_def: cst::InputFieldsDefinition,
        fields: &mut Vec<Field>,
        repeatable_directives: &BTreeSet<String>,
    ) -> Result<(), WesleyError> {
        for field_def in fields_def.input_value_definitions() {
            fields.push(self.build_input_field(field_def, repeatable_directives)?);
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
        let default_value = field_def
            .default_value()
            .and_then(|default_value| default_value.value())
            .map(directive_value_to_json)
            .transpose()?;

        Ok(Field {
            name,
            r#type: self.build_type_reference(type_node)?,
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

fn aggregate_for(
    aggregates: &mut BTreeMap<String, TypeAggregate>,
    name: String,
    kind: TypeKind,
) -> Result<&mut TypeAggregate, WesleyError> {
    use std::collections::btree_map::Entry;

    match aggregates.entry(name.clone()) {
        Entry::Vacant(entry) => Ok(entry.insert(TypeAggregate {
            name,
            kind,
            definitions: Vec::new(),
            extensions: Vec::new(),
        })),
        Entry::Occupied(entry) => {
            let aggregate = entry.into_mut();
            if aggregate.kind != kind {
                return Err(lowering_error_value(
                    "type",
                    format!(
                        "Type '{}' is declared as both {:?} and {:?}",
                        aggregate.name, aggregate.kind, kind
                    ),
                ));
            }
            Ok(aggregate)
        }
    }
}

fn type_node_name(name: Option<cst::Name>, message: &str) -> Result<String, WesleyError> {
    name.map(|name| name.text().to_string())
        .ok_or_else(|| lowering_error_value("type", message.to_string()))
}

fn description_from(description: Option<cst::Description>) -> Option<String> {
    description
        .and_then(|description| description.string_value())
        .map(String::from)
}

fn collect_implements(
    interfaces: cst::ImplementsInterfaces,
    implements: &mut Vec<String>,
) -> Result<(), WesleyError> {
    for named_type in interfaces.named_types() {
        let name = named_type_name_for_lowering(named_type, "Implemented interface missing name")?;
        push_unique(implements, name);
    }

    Ok(())
}

fn collect_union_members(
    member_types: cst::UnionMemberTypes,
    union_members: &mut Vec<String>,
) -> Result<(), WesleyError> {
    for named_type in member_types.named_types() {
        let name = named_type_name_for_lowering(named_type, "Union member missing name")?;
        push_unique(union_members, name);
    }

    Ok(())
}

fn named_type_name_for_lowering(
    named_type: cst::NamedType,
    message: &str,
) -> Result<String, WesleyError> {
    named_type
        .name()
        .map(|name| name.text().to_string())
        .ok_or_else(|| lowering_error_value("type", message.to_string()))
}

#[derive(Debug)]
struct TypeReferenceShape {
    base: String,
    nullable: bool,
    list_wrappers: Vec<TypeListWrapper>,
    leaf_nullable: bool,
}

fn type_reference_from_type(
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

struct ArgumentParts {
    name: String,
    description: Option<String>,
    r#type: TypeReference,
    default_value: Option<serde_json::Value>,
    directives: IndexMap<String, serde_json::Value>,
}

fn argument_parts_from_input_value<F>(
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
    let default_value = input_value
        .default_value()
        .and_then(|default_value| default_value.value())
        .map(directive_value_to_json)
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
        r#type: type_reference_from_type(type_node, true)?,
        default_value,
        directives,
    })
}

fn directive_value_to_json(value: cst::Value) -> Result<serde_json::Value, WesleyError> {
    match value {
        cst::Value::StringValue(value) => Ok(serde_json::Value::String(String::from(value))),
        cst::Value::FloatValue(value) => {
            let raw = value
                .float_token()
                .map(|token| token.text().to_string())
                .unwrap_or_default();
            let parsed = raw.parse::<f64>().map_err(|err| {
                lowering_error_value(
                    "directive",
                    format!("Invalid float directive argument '{raw}': {err}"),
                )
            })?;
            serde_json::Number::from_f64(parsed)
                .map(serde_json::Value::Number)
                .ok_or_else(|| {
                    lowering_error_value(
                        "directive",
                        format!("Invalid finite float directive argument '{raw}'"),
                    )
                })
        }
        cst::Value::IntValue(value) => {
            let raw = value
                .int_token()
                .map(|token| token.text().to_string())
                .unwrap_or_default();
            raw.parse::<i64>()
                .map(|parsed| serde_json::Value::Number(parsed.into()))
                .map_err(|err| {
                    lowering_error_value(
                        "directive",
                        format!("Invalid integer directive argument '{raw}': {err}"),
                    )
                })
        }
        cst::Value::BooleanValue(value) => Ok(serde_json::Value::Bool(
            value.true_token().is_some() && value.false_token().is_none(),
        )),
        cst::Value::NullValue(_) => Ok(serde_json::Value::Null),
        cst::Value::EnumValue(value) => {
            let name = value
                .name()
                .map(|name| name.text().to_string())
                .ok_or_else(|| {
                    lowering_error_value(
                        "directive",
                        "Enum directive value missing name".to_string(),
                    )
                })?;
            Ok(serde_json::Value::String(name))
        }
        cst::Value::ListValue(list) => {
            let mut values = Vec::new();
            for value in list.values() {
                values.push(directive_value_to_json(value)?);
            }
            Ok(serde_json::Value::Array(values))
        }
        cst::Value::ObjectValue(object) => {
            let mut map = serde_json::Map::new();
            for field in object.object_fields() {
                let name = field
                    .name()
                    .map(|name| name.text().to_string())
                    .ok_or_else(|| {
                        lowering_error_value(
                            "directive",
                            "Object directive value field missing name".to_string(),
                        )
                    })?;
                let value = field.value().ok_or_else(|| {
                    lowering_error_value(
                        "directive",
                        format!("Object directive value field '{name}' missing value"),
                    )
                })?;
                map.insert(name, directive_value_to_json(value)?);
            }
            Ok(serde_json::Value::Object(map))
        }
        cst::Value::Variable(variable) => Err(lowering_error_value(
            "directive",
            format!(
                "Directive argument values cannot be variables: {}",
                variable.text()
            ),
        )),
    }
}

fn lowering_error_value(area: &str, message: String) -> WesleyError {
    WesleyError::LoweringError {
        message,
        area: area.to_string(),
    }
}

fn parse_error_from_apollo(sdl: &str, error: &ApolloParserError) -> WesleyError {
    let (line, column) = source_location_for_byte_index(sdl, error.index());
    WesleyError::ParseError {
        message: error.message().to_string(),
        line: Some(line),
        column: Some(column),
    }
}

fn source_location_for_byte_index(source: &str, index: usize) -> (u32, u32) {
    let mut line = 1;
    let mut column = 1;

    for (byte_index, character) in source.char_indices() {
        if byte_index >= index {
            break;
        }
        if character == '\n' {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
    }

    (line, column)
}

fn repeatable_directive_names_from_document(
    doc: &cst::Document,
) -> Result<BTreeSet<String>, WesleyError> {
    let mut repeatable = BTreeSet::new();
    for definition in doc.definitions() {
        let cst::Definition::DirectiveDefinition(directive) = definition else {
            continue;
        };
        if directive.repeatable_token().is_none() {
            continue;
        }

        let name = directive
            .name()
            .map(|name| name.text().to_string())
            .ok_or_else(|| {
                lowering_error_value("directive", "Directive definition missing name".to_string())
            })?;
        repeatable.insert(name);
    }

    Ok(repeatable)
}

fn insert_directive_value(
    map: &mut IndexMap<String, serde_json::Value>,
    name: String,
    value: serde_json::Value,
    repeatable: bool,
) -> Result<(), WesleyError> {
    match map.get_mut(&name) {
        Some(_) if !repeatable => {
            return Err(lowering_error_value(
                "directive",
                format!("Duplicate non-repeatable directive '@{name}'"),
            ));
        }
        Some(serde_json::Value::Array(values)) => values.push(value),
        Some(existing) => {
            let first = std::mem::take(existing);
            *existing = serde_json::Value::Array(vec![first, value]);
        }
        None => {
            map.insert(name, value);
        }
    }

    Ok(())
}

/// Resolves response-path field selections from a single GraphQL operation.
///
/// # Errors
///
/// Returns an error if the document cannot be parsed, does not contain exactly one
/// operation, defines a fragment name twice, or selects an unknown or cyclic fragment.
///
/// ```
/// use wesley_core::{WesleyError, resolve_operation_selections};
///
/// let result = resolve_operation_selections("{ viewer { ...Missing } }");
/// assert!(matches!(result, Err(WesleyError::LoweringError { message, .. })
///     if message.contains("Unknown fragment spread 'Missing'")));
/// ```
pub fn resolve_operation_selections(operation_sdl: &str) -> Result<Vec<String>, WesleyError> {
    let parsed = parse_operation_document(operation_sdl)?;
    let op = parsed.only_operation()?;
    let mut selections = Vec::new();

    if let Some(selection_set) = op.selection_set() {
        collect_selection_paths(
            &selection_set,
            "",
            &parsed.fragments,
            &mut Vec::new(),
            &mut selections,
        )?;
    }

    Ok(selections)
}

/// Compiles runtime-provided SDL plus one GraphQL operation into an operation artifact.
///
/// This is a compiler-only entry point. It validates and inspects the declared
/// operation shape, but it does not execute the operation or grant authority.
///
/// # Errors
///
/// Returns an error if the schema cannot be lowered, the requested operation cannot be
/// selected, or its root field, selections, arguments or variable bindings cannot be
/// compiled against the schema. Unsupported schema or operation features and failures
/// encoding the artifact identities also return errors.
pub fn compile_operation_artifact(
    sdl: &str,
    operation_source: &str,
    selected_operation: Option<&str>,
) -> Result<OperationArtifact, WesleyError> {
    let adapter = ApolloLoweringAdapter::new(0);
    let ir = adapter.parse_and_lower(sdl)?;
    let schema_id = compute_registry_hash(&ir).map_err(|err| {
        lowering_error_value(
            "operation artifact",
            format!("Failed to compute schema identity: {err}"),
        )
    })?;
    let schema = SchemaIndex::new(&ir);
    reject_operation_artifact_unsupported_schema_features(&ir)?;
    let root_types = extract_root_types(sdl)?;
    let schema_operations = list_schema_operations_sdl(sdl)?;

    let parsed = parse_operation_document(operation_source)?;
    let op = parsed.selected_operation(selected_operation)?;
    let kind = operation_kind(op)?;
    let root_type = root_types.root_for_operation(op)?;
    let root_field = selected_root_field(op)?;
    let root_field_name = required_name(root_field.name(), "Root field selection missing name")?;
    let schema_operation =
        schema_operation_for_selected_field(&schema_operations, kind, &root_field_name)?;
    reject_operation_artifact_variable_defaults(op)?;
    let variable_types = variable_definition_types(op)?;
    validate_operation_artifact_executable_selection(
        &root_field,
        root_type,
        &schema,
        &parsed.fragments,
    )?;
    let root_arguments =
        root_argument_bindings(&root_field, schema_operation, &variable_types, &schema)?;
    let selection_arguments = selection_argument_bindings(
        &root_field,
        &schema_operation.result_type,
        &schema,
        &parsed.fragments,
        &variable_types,
    )?;

    let operation_name = op.name().map(|name| name.text().to_string());
    let directives =
        directive_records_for_operation(op, root_type, &root_field, &schema, &parsed.fragments)?;
    let variable_shape = variable_codec_shape(op, schema_operation)?;
    let payload_shape = payload_codec_shape(
        &root_field,
        &schema_operation.result_type,
        &schema,
        &parsed.fragments,
    )?;

    let identity_seed = serde_json::json!({
        "kind": kind,
        "name": operation_name,
        "rootArguments": root_arguments,
        "rootField": root_field_name,
        "schemaId": schema_id,
        "selectionArguments": selection_arguments,
        "variableShape": variable_shape,
        "payloadShape": payload_shape,
        "directives": directives,
    });
    let operation_id = stable_json_hash(&identity_seed, "operation identity")?;
    let requirements = operation_requirements();
    let requirements_artifact = canonical_requirements_artifact(&serde_json::json!({
        "requirements": &requirements,
    }))?;
    let requirements_digest = requirements_artifact.digest.clone();
    let artifact_hash = stable_json_hash(
        &serde_json::json!({
            "directives": &directives,
            "operationId": &operation_id,
            "payloadShape": &payload_shape,
            "requirementsArtifact": {
                "codec": &requirements_artifact.codec,
                "digest": &requirements_artifact.digest,
            },
            "schemaId": &schema_id,
            "variableShape": &variable_shape,
        }),
        "operation artifact hash",
    )?;
    let artifact_id = artifact_hash.clone();
    let registration = OperationRegistrationDescriptor {
        artifact_id: artifact_id.clone(),
        artifact_hash: artifact_hash.clone(),
        schema_id: schema_id.clone(),
        operation_id: operation_id.clone(),
        requirements_digest: requirements_digest.clone(),
    };

    Ok(OperationArtifact {
        artifact_id,
        artifact_hash,
        schema_id,
        requirements_digest,
        requirements_artifact,
        operation: CompiledOperation {
            operation_id,
            name: operation_name,
            kind,
            root_field: root_field_name,
            root_arguments,
            selection_arguments,
            variable_shape,
            payload_shape,
            directives,
        },
        requirements,
        registration,
    })
}

/// Compiles runtime-provided SDL plus one GraphQL operation into a registration descriptor.
///
/// This returns a descriptor an external target can compare against the full
/// artifact before storing or importing compiler-produced evidence.
///
/// # Errors
///
/// Propagates the schema, operation selection, validation and encoding errors from
/// [`compile_operation_artifact`].
pub fn compile_operation_artifact_registration(
    sdl: &str,
    operation_source: &str,
    selected_operation: Option<&str>,
) -> Result<OperationRegistrationDescriptor, WesleyError> {
    Ok(compile_operation_artifact(sdl, operation_source, selected_operation)?.registration)
}

/// Extracts arguments from operation directives with the requested directive name.
///
/// # Errors
///
/// Returns an error if the operation document cannot be parsed, does not contain exactly
/// one operation, defines a fragment name twice, or contains a matching directive
/// argument that cannot be converted to JSON.
/// A missing directive yields an empty list.
pub fn extract_operation_directive_args(
    operation_sdl: &str,
    directive_name: &str,
) -> Result<Vec<OperationDirectiveArgs>, WesleyError> {
    let parsed = parse_operation_document(operation_sdl)?;
    let op = parsed.only_operation()?;
    let mut directives = Vec::new();

    let Some(operation_directives) = op.directives() else {
        return Ok(directives);
    };

    for directive in operation_directives.directives() {
        let name = required_name(directive.name(), "Directive missing name")?;
        if name != directive_name {
            continue;
        }

        directives.push(OperationDirectiveArgs {
            directive_name: name,
            arguments: extract_directive_arguments(directive.arguments())?,
        });
    }

    Ok(directives)
}

fn extract_directive_arguments(
    arguments: Option<cst::Arguments>,
) -> Result<IndexMap<String, serde_json::Value>, WesleyError> {
    let mut values = IndexMap::new();

    let Some(arguments) = arguments else {
        return Ok(values);
    };

    for argument in arguments.arguments() {
        let name = required_name(argument.name(), "Directive argument missing name")?;
        let value = argument.value().ok_or_else(|| {
            operation_error_value(format!("Directive argument '{name}' missing value"))
        })?;
        values.insert(name, directive_value_to_json(value)?);
    }

    Ok(values)
}

struct ParsedOperationDocument {
    operations: Vec<cst::OperationDefinition>,
    fragments: BTreeMap<String, cst::FragmentDefinition>,
}

impl ParsedOperationDocument {
    fn only_operation(&self) -> Result<&cst::OperationDefinition, WesleyError> {
        match self.operations.len() {
            0 => operation_error("No GraphQL operation found".to_string()),
            1 => Ok(&self.operations[0]),
            count => operation_error(format!(
                "Expected exactly one GraphQL operation, found {count}"
            )),
        }
    }

    fn selected_operation(
        &self,
        selected_operation: Option<&str>,
    ) -> Result<&cst::OperationDefinition, WesleyError> {
        let Some(selected_operation) = selected_operation else {
            return self.only_operation();
        };

        self.operations
            .iter()
            .find(|operation| {
                operation
                    .name()
                    .map(|name| name.text() == selected_operation)
                    .unwrap_or(false)
            })
            .ok_or_else(|| {
                operation_error_value(format!(
                    "Selected GraphQL operation '{selected_operation}' not found"
                ))
            })
    }
}

fn parse_operation_document(operation_sdl: &str) -> Result<ParsedOperationDocument, WesleyError> {
    let parser = Parser::new(operation_sdl);
    let cst = parser.parse();

    let errors = cst.errors().collect::<Vec<_>>();
    if !errors.is_empty() {
        let err = &errors[0];
        return Err(parse_error_from_apollo(operation_sdl, err));
    }

    let doc = cst.document();
    let mut operations = Vec::new();
    let mut fragments = BTreeMap::new();

    for def in doc.definitions() {
        match def {
            cst::Definition::OperationDefinition(op) => {
                operations.push(op);
            }
            cst::Definition::FragmentDefinition(fragment) => {
                let name = fragment_name(&fragment)?;
                if fragments.insert(name.clone(), fragment).is_some() {
                    return operation_error(format!("Duplicate fragment definition '{name}'"));
                }
            }
            _ => {}
        }
    }

    Ok(ParsedOperationDocument {
        operations,
        fragments,
    })
}

fn collect_selection_paths(
    selection_set: &cst::SelectionSet,
    prefix: &str,
    fragments: &BTreeMap<String, cst::FragmentDefinition>,
    active_fragments: &mut Vec<String>,
    actual_selections: &mut Vec<String>,
) -> Result<(), WesleyError> {
    for selection in selection_set.selections() {
        match selection {
            cst::Selection::Field(field) => {
                let field_name = required_name(field.name(), "Field selection missing name")?;
                let path = if prefix.is_empty() {
                    field_name
                } else {
                    format!("{prefix}.{field_name}")
                };

                push_unique(actual_selections, path.clone());

                if let Some(nested_selection_set) = field.selection_set() {
                    collect_selection_paths(
                        &nested_selection_set,
                        &path,
                        fragments,
                        active_fragments,
                        actual_selections,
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

                let fragment = fragments.get(&name).ok_or_else(|| {
                    operation_error_value(format!("Unknown fragment spread '{name}'"))
                })?;

                active_fragments.push(name);
                if let Some(fragment_selection_set) = fragment.selection_set() {
                    collect_selection_paths(
                        &fragment_selection_set,
                        prefix,
                        fragments,
                        active_fragments,
                        actual_selections,
                    )?;
                }
                active_fragments.pop();
            }
            cst::Selection::InlineFragment(fragment) => {
                if let Some(inline_selection_set) = fragment.selection_set() {
                    collect_selection_paths(
                        &inline_selection_set,
                        prefix,
                        fragments,
                        active_fragments,
                        actual_selections,
                    )?;
                }
            }
        }
    }

    Ok(())
}

fn operation_kind(op: &cst::OperationDefinition) -> Result<OperationKind, WesleyError> {
    let Some(operation_type) = op.operation_type() else {
        return Ok(OperationKind::Query);
    };

    if operation_type.query_token().is_some() {
        Ok(OperationKind::Query)
    } else if operation_type.mutation_token().is_some() {
        Ok(OperationKind::Mutation)
    } else if operation_type.subscription_token().is_some() {
        Ok(OperationKind::Subscription)
    } else {
        operation_error("Unknown GraphQL operation type".to_string())
    }
}

fn selected_root_field(op: &cst::OperationDefinition) -> Result<cst::Field, WesleyError> {
    let selection_set = op.selection_set().ok_or_else(|| {
        operation_error_value("Operation artifact operation missing selection set".to_string())
    })?;
    let mut fields = Vec::new();

    for selection in selection_set.selections() {
        match selection {
            cst::Selection::Field(field) => fields.push(field),
            cst::Selection::FragmentSpread(_) | cst::Selection::InlineFragment(_) => {
                return operation_error(
                    "Operation artifact v0 requires a concrete top-level field selection"
                        .to_string(),
                );
            }
        }
    }

    match fields.len() {
        0 => operation_error("Operation artifact operation selects no root field".to_string()),
        1 => Ok(fields.remove(0)),
        count => operation_error(format!(
            "Operation artifact v0 expects exactly one root field selection, found {count}"
        )),
    }
}

fn schema_operation_for_selected_field<'a>(
    schema_operations: &'a [SchemaOperation],
    kind: OperationKind,
    root_field_name: &str,
) -> Result<&'a SchemaOperation, WesleyError> {
    let operation_type = OperationType::from(kind);
    schema_operations
        .iter()
        .find(|operation| {
            operation.operation_type == operation_type && operation.field_name == root_field_name
        })
        .ok_or_else(|| {
            operation_error_value(format!(
                "Schema root operation '{root_field_name}' not found for {kind:?}"
            ))
        })
}

fn is_builtin_scalar(name: &str) -> bool {
    matches!(name, "ID" | "String" | "Int" | "Float" | "Boolean")
}

fn response_field_name(field: &cst::Field) -> Result<String, WesleyError> {
    field
        .alias()
        .and_then(|alias| alias.name())
        .or_else(|| field.name())
        .map(|name| name.text().to_string())
        .ok_or_else(|| operation_error_value("Field selection missing response name".into()))
}

/// What every compiled operation requires. Core derives no permissions or forbidden resources
/// from directives; a consumer that gives a directive such meaning reads the directive record.
fn operation_requirements() -> OperationRequirements {
    OperationRequirements {
        identity: IdentityRequirement {
            required: true,
            accepted_principal_kinds: Vec::new(),
        },
        required_permissions: Vec::new(),
        forbidden_resources: Vec::new(),
    }
}

fn is_list_type(type_ref: &TypeReference) -> bool {
    type_ref.is_list || !type_ref.list_wrappers.is_empty()
}

fn stable_json_hash<T: serde::Serialize>(value: &T, area: &str) -> Result<String, WesleyError> {
    let canonical = stable_json_string(value, area)?;
    Ok(compute_content_hash(&canonical))
}

fn canonical_requirements_artifact<T: serde::Serialize>(
    value: &T,
) -> Result<OperationRequirementsArtifact, WesleyError> {
    let canonical = stable_json_string(value, "operation artifact requirements artifact")?;
    let bytes = canonical.into_bytes();
    let digest = compute_content_hash_bytes(&bytes);

    Ok(OperationRequirementsArtifact {
        digest,
        codec: OPERATION_REQUIREMENTS_ARTIFACT_CODEC.to_string(),
        bytes,
    })
}

fn stable_json_string<T: serde::Serialize>(value: &T, area: &str) -> Result<String, WesleyError> {
    to_canonical_json(value)
        .map_err(|err| lowering_error_value(area, format!("Failed to serialize JSON: {err}")))
}

struct SchemaIndex<'a> {
    types: HashMap<&'a str, &'a TypeDefinition>,
}

impl<'a> SchemaIndex<'a> {
    fn new(ir: &'a WesleyIR) -> Self {
        let types = ir
            .types
            .iter()
            .map(|type_def| (type_def.name.as_str(), type_def))
            .collect::<HashMap<_, _>>();
        Self { types }
    }

    fn require_type(&self, name: &str) -> Result<&'a TypeDefinition, WesleyError> {
        self.types
            .get(name)
            .copied()
            .ok_or_else(|| operation_error_value(format!("Unknown selection parent type '{name}'")))
    }

    fn type_kind(&self, name: &str) -> Option<TypeKind> {
        self.types.get(name).map(|type_def| type_def.kind)
    }

    fn possible_runtime_types(&self, name: &str) -> Result<BTreeSet<String>, WesleyError> {
        let type_def = self.require_type(name)?;
        match type_def.kind {
            TypeKind::Object => Ok(BTreeSet::from([name.to_string()])),
            TypeKind::Interface => Ok(self
                .types
                .values()
                .filter(|candidate| {
                    candidate.kind == TypeKind::Object
                        && candidate
                            .implements
                            .iter()
                            .any(|interface| interface == name)
                })
                .map(|candidate| candidate.name.clone())
                .collect()),
            TypeKind::Union => Ok(type_def.union_members.iter().cloned().collect()),
            _ => operation_error(format!("Type '{name}' is not a composite fragment parent")),
        }
    }

    fn field(&self, parent_type: &str, field_name: &str) -> Result<&'a Field, WesleyError> {
        let type_def = self.require_type(parent_type)?;
        type_def
            .fields
            .iter()
            .find(|field| field.name == field_name)
            .ok_or_else(|| {
                operation_error_value(format!(
                    "Type '{parent_type}' does not define selected field '{field_name}'"
                ))
            })
    }
}

struct RootTypes {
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
    fn is_declared(&self, type_name: &str) -> bool {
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

    fn root_for_operation(&self, op: &cst::OperationDefinition) -> Result<&str, WesleyError> {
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

fn extract_root_types(schema_sdl: &str) -> Result<RootTypes, WesleyError> {
    let parser = Parser::new(schema_sdl);
    let cst = parser.parse();

    let errors = cst.errors().collect::<Vec<_>>();
    if !errors.is_empty() {
        let err = &errors[0];
        return Err(parse_error_from_apollo(schema_sdl, err));
    }

    let mut root_types = RootTypes::default();

    for def in cst.document().definitions() {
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

fn push_unique(values: &mut Vec<String>, value: String) {
    if !values.contains(&value) {
        values.push(value);
    }
}

fn fragment_name(fragment: &cst::FragmentDefinition) -> Result<String, WesleyError> {
    fragment
        .fragment_name()
        .and_then(|fragment_name| fragment_name.name())
        .map(|name| name.text().to_string())
        .ok_or_else(|| operation_error_value("Fragment definition missing name".to_string()))
}

fn fragment_type_condition(fragment: &cst::FragmentDefinition) -> Result<String, WesleyError> {
    let type_condition = fragment.type_condition().ok_or_else(|| {
        operation_error_value("Fragment definition missing type condition".to_string())
    })?;
    named_type_name(
        type_condition.named_type(),
        "Fragment definition missing type condition",
    )
}

fn validate_fragment_type_condition(
    parent_type: &str,
    condition_type: &str,
    schema: &SchemaIndex<'_>,
    context: &str,
) -> Result<(), WesleyError> {
    let parent_possible = schema.possible_runtime_types(parent_type)?;
    let condition_possible = schema.possible_runtime_types(condition_type)?;

    if parent_possible.is_disjoint(&condition_possible) {
        return operation_error(format!(
            "Fragment '{context}' type condition '{condition_type}' cannot apply to parent type '{parent_type}'"
        ));
    }

    Ok(())
}

fn named_type_name(name: Option<cst::NamedType>, message: &str) -> Result<String, WesleyError> {
    name.and_then(|named_type| named_type.name())
        .map(|name| name.text().to_string())
        .ok_or_else(|| operation_error_value(message.to_string()))
}

fn required_name(name: Option<cst::Name>, message: &str) -> Result<String, WesleyError> {
    name.map(|name| name.text().to_string())
        .ok_or_else(|| operation_error_value(message.to_string()))
}

fn operation_error<T>(message: String) -> Result<T, WesleyError> {
    Err(operation_error_value(message))
}

fn operation_error_value(message: String) -> WesleyError {
    WesleyError::LoweringError {
        message,
        area: "operation".to_string(),
    }
}
