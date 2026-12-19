//! Consolidates SDL definitions and extensions into the schema IR.

use super::directive_definitions::directive_definitions_from_document;
use super::directive_usage::check_directive_usages;
use super::schema_directives::repeatable_directive_names_from_document;
use super::schema_roots::resolve_root_types;
use super::{
    ApolloLoweringAdapter, description_from, enum_values, lowering_error_value, parse_document,
    push_unique,
};
use crate::domain::error::WesleyError;
use crate::domain::ir::{
    EnumMemberDirectives, Field, IR_SCHEMA_VERSION, OperationRoots, TypeDefinition, TypeKind,
    WesleyIR,
};
use apollo_parser::cst;
use indexmap::IndexMap;
use std::collections::{BTreeMap, BTreeSet};

/// Represents the consolidated parts of a single GraphQL Type.
struct TypeAggregate {
    name: String,
    kind: TypeKind,
    definition: Option<TypeDefinitionNode>,
    extensions: Vec<TypeExtensionNode>,
}

#[derive(Default)]
pub(super) struct TypeBuildAccumulator {
    directives: IndexMap<String, serde_json::Value>,
    implements: Vec<String>,
    fields: Vec<Field>,
    field_names: BTreeSet<String>,
    pub(super) enum_values: Vec<String>,
    pub(super) enum_value_directives: EnumMemberDirectives,
    union_members: Vec<String>,
}

impl TypeBuildAccumulator {
    pub(super) fn push_field(&mut self, owner_name: &str, field: Field) -> Result<(), WesleyError> {
        if !self.field_names.insert(field.name.clone()) {
            return Err(lowering_error_value(
                "field",
                format!("duplicate field '{}' on type '{}'", field.name, owner_name),
            ));
        }
        self.fields.push(field);
        Ok(())
    }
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
    pub(super) fn parse_and_lower(&self, sdl: &str) -> Result<WesleyIR, WesleyError> {
        self.lower_document(&parse_document(sdl)?)
    }

    pub(super) fn lower_document(&self, doc: &cst::Document) -> Result<WesleyIR, WesleyError> {
        let repeatable_directives = repeatable_directive_names_from_document(doc)?;
        let operation_roots = OperationRoots::from(resolve_root_types(doc)?);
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
            directive_definitions_from_document(doc, &repeatable_directives)?;
        check_directive_usages(doc, &directive_definitions, &types)?;

        let mut schema_directives = IndexMap::new();
        for def in doc.definitions() {
            let dirs = match def {
                cst::Definition::SchemaDefinition(node) => node.directives(),
                cst::Definition::SchemaExtension(node) => node.directives(),
                _ => None,
            };
            Self::extract_optional_directives(
                dirs,
                &mut schema_directives,
                &repeatable_directives,
            )?;
        }

        Ok(WesleyIR {
            version: IR_SCHEMA_VERSION.to_owned(),
            operation_roots: Some(operation_roots),
            enum_value_directives,
            schema_directives,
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
        if agg.definition.is_some() {
            return Err(lowering_error_value(
                "type",
                format!("duplicate type definition '{}'", agg.name),
            ));
        }
        agg.definition = Some(node);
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

        if let Some(def) = &agg.definition {
            description = description_from(def.description());
            self.merge_definition(&agg.name, def, &mut acc, repeatable_directives)?;
        }

        for ext in &agg.extensions {
            self.merge_extension(&agg.name, ext, &mut acc, repeatable_directives)?;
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
        owner_name: &str,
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
                    self.collect_fields(owner_name, fields_def, acc, repeatable_directives)?;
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
                    self.collect_fields(owner_name, fields_def, acc, repeatable_directives)?;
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
                    self.collect_input_fields(owner_name, fields_def, acc, repeatable_directives)?;
                }
            }
        }

        Ok(())
    }

    fn merge_extension(
        &self,
        owner_name: &str,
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
                    self.collect_fields(owner_name, fields_def, acc, repeatable_directives)?;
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
                    self.collect_fields(owner_name, fields_def, acc, repeatable_directives)?;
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
                    self.collect_input_fields(owner_name, fields_def, acc, repeatable_directives)?;
                }
            }
        }

        Ok(())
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
            definition: None,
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

pub(super) fn type_node_name(
    name: Option<cst::Name>,
    message: &str,
) -> Result<String, WesleyError> {
    name.map(|name| name.text().to_string())
        .ok_or_else(|| lowering_error_value("type", message.to_string()))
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

pub(super) fn named_type_name_for_lowering(
    named_type: cst::NamedType,
    message: &str,
) -> Result<String, WesleyError> {
    named_type
        .name()
        .map(|name| name.text().to_string())
        .ok_or_else(|| lowering_error_value("type", message.to_string()))
}
