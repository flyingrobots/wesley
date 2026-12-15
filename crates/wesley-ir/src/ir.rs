//! Serializable types shared by the lowerer and external targets.

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use crate::OperationRoots;
use crate::operation_roots::UncheckedWesleyIR;

/// Directive applications in source order, keyed by enum member name.
pub type EnumMemberDirectives = IndexMap<String, Vec<DirectiveApplication>>;

/// One occurrence of a directive in the SDL.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct DirectiveApplication {
    /// Directive name as written, without the leading at sign.
    pub name: String,
    /// Argument values keyed by their declared names. Empty when no arguments were supplied.
    pub arguments: serde_json::Map<String, serde_json::Value>,
}

/// The root Wesley IR structure.
///
/// Reading refuses IR 1.2.0 without `operationRoots`, and IR 1.0.0 or 1.1.0
/// with it.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(try_from = "UncheckedWesleyIR")]
pub struct WesleyIR {
    /// IR Schema version (e.g. "1.0.0").
    pub version: String,
    /// Non-deterministic metadata (stripped during parity hashing).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
    /// Consolidated type definitions.
    pub types: Vec<TypeDefinition>,
    /// Directive definitions declared in the schema document, sorted by
    /// canonical name.
    ///
    /// Absent from the serialized IR when the schema declares no directives,
    /// so the IR and registry hash of such a schema are unchanged by this
    /// member. Built-in GraphQL directives are not recorded unless the schema
    /// declares them itself.
    #[serde(
        rename = "directiveDefinitions",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    pub directive_definitions: Vec<DirectiveDefinition>,
    /// Enum names mapped to their annotated members in IR 1.1.0.
    /// Unannotated members and enums are omitted. All applications retain SDL order.
    #[serde(
        rename = "enumValueDirectives",
        default,
        skip_serializing_if = "IndexMap::is_empty"
    )]
    pub enum_value_directives: IndexMap<String, EnumMemberDirectives>,
    /// Directive applications on the `schema` definition or extensions.
    ///
    /// Absent from the serialized IR when the schema has no schema-level
    /// directives, so the IR and registry hash of such a schema are unchanged.
    #[serde(
        rename = "schemaDirectives",
        default,
        skip_serializing_if = "IndexMap::is_empty"
    )]
    pub schema_directives: IndexMap<String, serde_json::Value>,
    /// The effective operation roots, recorded from IR 1.2.0.
    ///
    /// `None` only in IR 1.0.0 and 1.1.0, which did not record roots: such a
    /// document says nothing about them, and a reader must not reconstruct them
    /// from type names. IR 1.2.0 always carries the member, and the registry
    /// hash covers it.
    #[serde(
        rename = "operationRoots",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub operation_roots: Option<OperationRoots>,
}

/// A directive definition: the declaration that says which arguments a
/// directive takes, where it may be used, and whether it may repeat.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DirectiveDefinition {
    /// Canonical directive name, without the `@`. Wesley core directive
    /// aliases are recorded under their canonical `wes_` name.
    pub name: String,
    /// Optional description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Declared arguments, in declaration order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub arguments: Vec<FieldArgument>,
    /// Locations where the directive may be used, sorted and unique.
    pub locations: Vec<DirectiveLocation>,
    /// Whether the directive may be used more than once at one site.
    pub repeatable: bool,
}

/// A location at which a GraphQL directive may be used.
///
/// Variants are declared in the alphabetical order of their wire names, so
/// sorting by this type sorts by wire name.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DirectiveLocation {
    /// An argument definition.
    ArgumentDefinition,
    /// An enum type.
    Enum,
    /// An enum value.
    EnumValue,
    /// A field in an executable document.
    Field,
    /// A field definition.
    FieldDefinition,
    /// A fragment definition.
    FragmentDefinition,
    /// A fragment spread.
    FragmentSpread,
    /// An inline fragment.
    InlineFragment,
    /// An input object field definition.
    InputFieldDefinition,
    /// An input object type.
    InputObject,
    /// An interface type.
    Interface,
    /// A mutation operation.
    Mutation,
    /// An object type.
    Object,
    /// A query operation.
    Query,
    /// A scalar type.
    Scalar,
    /// A schema definition or extension.
    Schema,
    /// A subscription operation.
    Subscription,
    /// A union type.
    Union,
    /// A variable definition.
    VariableDefinition,
}

impl DirectiveLocation {
    /// Returns the GraphQL spelling of the location, such as `FIELD_DEFINITION`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ArgumentDefinition => "ARGUMENT_DEFINITION",
            Self::Enum => "ENUM",
            Self::EnumValue => "ENUM_VALUE",
            Self::Field => "FIELD",
            Self::FieldDefinition => "FIELD_DEFINITION",
            Self::FragmentDefinition => "FRAGMENT_DEFINITION",
            Self::FragmentSpread => "FRAGMENT_SPREAD",
            Self::InlineFragment => "INLINE_FRAGMENT",
            Self::InputFieldDefinition => "INPUT_FIELD_DEFINITION",
            Self::InputObject => "INPUT_OBJECT",
            Self::Interface => "INTERFACE",
            Self::Mutation => "MUTATION",
            Self::Object => "OBJECT",
            Self::Query => "QUERY",
            Self::Scalar => "SCALAR",
            Self::Schema => "SCHEMA",
            Self::Subscription => "SUBSCRIPTION",
            Self::Union => "UNION",
            Self::VariableDefinition => "VARIABLE_DEFINITION",
        }
    }

    /// Parses the GraphQL spelling of a location. Returns `None` for any
    /// other text.
    pub fn from_graphql_name(name: &str) -> Option<Self> {
        let location = match name {
            "ARGUMENT_DEFINITION" => Self::ArgumentDefinition,
            "ENUM" => Self::Enum,
            "ENUM_VALUE" => Self::EnumValue,
            "FIELD" => Self::Field,
            "FIELD_DEFINITION" => Self::FieldDefinition,
            "FRAGMENT_DEFINITION" => Self::FragmentDefinition,
            "FRAGMENT_SPREAD" => Self::FragmentSpread,
            "INLINE_FRAGMENT" => Self::InlineFragment,
            "INPUT_FIELD_DEFINITION" => Self::InputFieldDefinition,
            "INPUT_OBJECT" => Self::InputObject,
            "INTERFACE" => Self::Interface,
            "MUTATION" => Self::Mutation,
            "OBJECT" => Self::Object,
            "QUERY" => Self::Query,
            "SCALAR" => Self::Scalar,
            "SCHEMA" => Self::Schema,
            "SUBSCRIPTION" => Self::Subscription,
            "UNION" => Self::Union,
            "VARIABLE_DEFINITION" => Self::VariableDefinition,
            _ => return None,
        };
        Some(location)
    }
}

/// Metadata for the IR.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Metadata {
    /// Source SDL hash.
    pub source_hash: Option<String>,
    /// Generation timestamp.
    pub generated_at: Option<String>,
    /// Compilation units involved.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub units: Vec<UnitMeta>,
}

/// Compilation unit metadata.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct UnitMeta {
    /// Unit ID (usually path).
    pub id: String,
    /// Package name. Empty when a document omits the package.
    #[serde(default)]
    pub package: String,
    /// Unit hash.
    pub hash: String,
}

/// A type definition (Object, Interface, etc.).
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TypeDefinition {
    /// Type name.
    pub name: String,
    /// Kind of type.
    pub kind: TypeKind,
    /// Optional description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Generic map of directives.
    pub directives: IndexMap<String, serde_json::Value>,
    /// Interfaces this type implements (for Objects and Interfaces).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub implements: Vec<String>,
    /// Fields (for Objects, Interfaces, InputObjects).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<Field>,
    /// Enum values (for Enums).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub enum_values: Vec<String>,
    /// Union member type names (for Unions).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub union_members: Vec<String>,
}

/// Kinds of GraphQL types.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TypeKind {
    /// Object type.
    Object,
    /// Interface type.
    Interface,
    /// Union type.
    Union,
    /// Enum type.
    Enum,
    /// Scalar type.
    Scalar,
    /// Input object type.
    InputObject,
}

/// A field definition.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Field {
    /// Field name.
    pub name: String,
    /// Optional description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Field type reference.
    pub r#type: TypeReference,
    /// Field arguments, for object and interface fields.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub arguments: Vec<FieldArgument>,
    /// Default value, if an input object field declares one.
    #[serde(
        default,
        deserialize_with = "deserialize_present_default",
        skip_serializing_if = "Option::is_none"
    )]
    pub default_value: Option<serde_json::Value>,
    /// Generic map of directives.
    pub directives: IndexMap<String, serde_json::Value>,
}

/// A field argument definition.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FieldArgument {
    /// Argument name.
    pub name: String,
    /// Optional description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Argument type reference.
    pub r#type: TypeReference,
    /// Default value, if the schema declares one.
    #[serde(
        default,
        deserialize_with = "deserialize_present_default",
        skip_serializing_if = "Option::is_none"
    )]
    pub default_value: Option<serde_json::Value>,
    /// Generic map of directives attached to the argument.
    pub directives: IndexMap<String, serde_json::Value>,
}

/// Reference to a type with nullability and list information.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TypeReference {
    /// Base type name.
    pub base: String,
    /// Whether the type is nullable.
    pub nullable: bool,
    /// Whether the type is a list.
    pub is_list: bool,
    /// Whether list items are nullable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_item_nullable: Option<bool>,
    /// Nested list wrappers ordered from outermost to innermost.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub list_wrappers: Vec<TypeListWrapper>,
    /// Whether the named leaf value is nullable for nested list references.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub leaf_nullable: Option<bool>,
}

/// One list wrapper inside a nested GraphQL type reference.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TypeListWrapper {
    /// Whether this list wrapper is nullable.
    pub nullable: bool,
}

// Serde's Option decoder folds explicit JSON null into None. Only a missing
// member means that the GraphQL field or argument declares no default.
fn deserialize_present_default<'de, D>(
    deserializer: D,
) -> Result<Option<serde_json::Value>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    serde_json::Value::deserialize(deserializer).map(Some)
}
