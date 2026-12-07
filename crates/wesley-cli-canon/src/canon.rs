//! Wire data model for `wesley.cli.canon/v1` (RFC 0001 §5).

use serde::{Deserialize, Deserializer, Serialize};

fn deserialize_non_null_option<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    match Option::<T>::deserialize(deserializer)? {
        Some(value) => Ok(Some(value)),
        None => Err(serde::de::Error::custom(
            "explicit null is not allowed for optional fields; omit the field instead",
        )),
    }
}

/// Canonical format identifier for v1 CLI Canon artifacts.
pub const FORMAT_V1: &str = "wesley.cli.canon/v1";

/// Canonical semantic profile identifier for v1 CLI contracts.
pub const PROFILE_V1: &str = "cli/v1";

/// Top-level `wesley.cli.canon/v1` artifact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CanonV1 {
    /// Wire format identifier (`"wesley.cli.canon/v1"`).
    pub format: String,
    /// Semantic profile identifier (`"cli/v1"`).
    pub profile: String,
    /// Tool-level metadata.
    pub tool: ToolSpec,
    /// Leaf commands sorted by dotted `id`.
    pub commands: Vec<CommandSpec>,
    /// Declared result identities sorted by `id`.
    pub results: Vec<ResultSpec>,
    /// Reachable structural types (enums and output objects) sorted by `name`.
    pub types: Vec<TypeDef>,
}

/// Tool-level metadata from `@cliTool`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolSpec {
    /// Single-segment tool name.
    pub name: String,
    /// Strict SemVer 2.0.0 version without `v` prefix.
    pub version: String,
    /// Non-empty tool intent summary.
    pub intent: String,
    /// Optional schema description.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_non_null_option"
    )]
    pub description: Option<String>,
}

/// A leaf command declaration from `@cliCommand`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CommandSpec {
    /// Canonical dotted command ID (e.g. `"warpspace.verify"`).
    pub id: String,
    /// Ordered command path segments (e.g. `["warpspace", "verify"]`).
    pub path: Vec<String>,
    /// GraphQL input object name for the command's normalized argument domain.
    pub args_type: String,
    /// Non-empty command intent summary.
    pub intent: String,
    /// Optional GraphQL description.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_non_null_option"
    )]
    pub description: Option<String>,
    /// Author-asserted idempotence flag.
    pub idempotent: bool,
    /// Author-asserted network usage flag.
    pub network: bool,
    /// Positional arguments sorted by `index`.
    pub positionals: Vec<PositionalSpec>,
    /// Flag arguments sorted by `long`.
    pub flags: Vec<FlagSpec>,
    /// Exclusive groups sorted by `group`.
    pub exclusive_groups: Vec<ExclusiveGroupSpec>,
    /// Emitted result references sorted by `id`.
    pub emits: Vec<ResultRef>,
}

/// Scalar types admitted in `cli/v1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScalarKind {
    /// UTF-8 string without NUL.
    String,
    /// Signed 32-bit integer.
    Int,
    /// Boolean switch or output field.
    Boolean,
}

/// Kind of argument field type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ArgTypeKind {
    /// Built-in scalar (`String`, `Int`, or `Boolean`).
    Scalar,
    /// Declared GraphQL enum.
    Enum,
}

/// Normalized argument field type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArgType {
    /// Whether this type is a scalar or enum.
    pub kind: ArgTypeKind,
    /// Scalar name (`String`, `Int`, `Boolean`) or declared enum name.
    pub name: String,
    /// Whether the field is a list (`[T!]`, `[T!]!`).
    pub list: bool,
    /// Whether the field is non-null in the normalized output object.
    pub required: bool,
}

/// A positional argument binding (`@pos`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PositionalSpec {
    /// Zero-based contiguous positional index.
    pub index: u32,
    /// Whether this final positional consumes remaining positional tokens.
    pub rest: bool,
    /// Authored GraphQL field name.
    pub name: String,
    /// Normalized argument type.
    #[serde(rename = "type")]
    pub arg_type: ArgType,
    /// Optional GraphQL field description.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_non_null_option"
    )]
    pub description: Option<String>,
}

/// A flag argument default value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FlagDefault {
    /// String or enum member default.
    String(String),
    /// Signed 32-bit integer default.
    Int(i32),
    /// Boolean default (`false` only in v1).
    Boolean(bool),
}

/// A flag argument binding (`@flag`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlagSpec {
    /// Long flag spelling (`--kebab-case`).
    pub long: String,
    /// Optional single-letter short alias (`-x`).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_non_null_option"
    )]
    pub short: Option<String>,
    /// Authored GraphQL field name.
    pub name: String,
    /// Normalized argument type.
    #[serde(rename = "type")]
    pub arg_type: ArgType,
    /// Optional default value.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_non_null_option"
    )]
    pub default: Option<FlagDefault>,
    /// Optional GraphQL field description.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_non_null_option"
    )]
    pub description: Option<String>,
}

/// A command-local `@exclusive` group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExclusiveGroupSpec {
    /// Group name.
    pub group: String,
    /// Member field names sorted ascending ASCII.
    pub members: Vec<String>,
}

/// A command's reference to a declared result identity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResultRef {
    /// Result identifier.
    pub id: String,
    /// Strict SemVer 2.0.0 version.
    pub version: String,
}

/// A declared `@cliResult` identity and its root output object type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ResultSpec {
    /// Result identifier.
    pub id: String,
    /// Strict SemVer 2.0.0 version.
    pub version: String,
    /// GraphQL output object type name in `types`.
    pub root_type: String,
}

/// A reachable structural type in `types`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TypeDef {
    /// GraphQL enum definition.
    Enum(EnumDef),
    /// GraphQL output object definition.
    Object(ObjectDef),
}

/// An enum type definition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnumDef {
    /// Enum type name.
    pub name: String,
    /// Optional description.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_non_null_option"
    )]
    pub description: Option<String>,
    /// Enum members sorted by `name`.
    pub values: Vec<EnumValueDef>,
}

/// An enum member definition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnumValueDef {
    /// Enum member name.
    pub name: String,
    /// Optional description.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_non_null_option"
    )]
    pub description: Option<String>,
}

/// An output object type definition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectDef {
    /// Output object type name.
    pub name: String,
    /// Optional description.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_non_null_option"
    )]
    pub description: Option<String>,
    /// Output fields sorted by `name`.
    pub fields: Vec<ObjectFieldDef>,
}

/// An output object field definition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectFieldDef {
    /// Field name.
    pub name: String,
    /// Recursive GraphQL field type reference.
    #[serde(rename = "type")]
    pub field_type: TypeRef,
    /// Optional description.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_non_null_option"
    )]
    pub description: Option<String>,
}

/// Recursive type reference for result object fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE", deny_unknown_fields)]
pub enum TypeRef {
    /// Built-in scalar (`String`, `Int`, `Boolean`).
    Scalar {
        /// Scalar name.
        name: ScalarKind,
        /// Whether null is permitted at this position.
        nullable: bool,
    },
    /// Declared enum reference.
    Enum {
        /// Enum type name.
        name: String,
        /// Whether null is permitted at this position.
        nullable: bool,
    },
    /// Declared output object reference.
    Object {
        /// Output object type name.
        name: String,
        /// Whether null is permitted at this position.
        nullable: bool,
    },
    /// List wrapper with nested element type.
    List {
        /// Element type reference.
        element: Box<TypeRef>,
        /// Whether null is permitted for the list itself.
        nullable: bool,
    },
}
