//! The schema's effective operation roots, and the rule that pairs the
//! `operationRoots` member with the IR versions that define it.

use std::fmt;

use indexmap::IndexMap;
use serde::{Deserialize, Deserializer, Serialize};

use crate::{
    DirectiveDefinition, EnumMemberDirectives, IR_SCHEMA_VERSION, IR_SCHEMA_VERSION_1_0,
    IR_SCHEMA_VERSION_1_1, Metadata, TypeDefinition, WesleyIR,
};

/// Deserializes an optional field that may be omitted (via `#[serde(default)]`)
/// but must not be explicitly `null` when present on the wire.
fn deserialize_present_non_null<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

/// The object type that serves each operation kind, as GraphQL resolves it
/// (October 2021, sections 3.3.1 and 3.3.2).
///
/// A kind with no root is `None` and is absent from the wire, never `null`. An
/// empty value means the schema has no root of any kind. The value records
/// meaning, not spelling: an implicit `Query` root and `schema { query: Query }`
/// produce the same value.
#[derive(Debug, Default, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct OperationRoots {
    /// Name of the query root type.
    #[serde(
        default,
        deserialize_with = "deserialize_present_non_null",
        skip_serializing_if = "Option::is_none"
    )]
    pub query: Option<String>,
    /// Name of the mutation root type.
    #[serde(
        default,
        deserialize_with = "deserialize_present_non_null",
        skip_serializing_if = "Option::is_none"
    )]
    pub mutation: Option<String>,
    /// Name of the subscription root type.
    #[serde(
        default,
        deserialize_with = "deserialize_present_non_null",
        skip_serializing_if = "Option::is_none"
    )]
    pub subscription: Option<String>,
}

/// The `operationRoots` member disagrees with the document's IR version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum OperationRootsVersionError {
    /// IR 1.2.0 must say what the roots are, even when there are none.
    Missing,
    /// IR 1.0.0 and 1.1.0 did not record roots, so the member cannot appear.
    Unexpected { version: String },
}

impl fmt::Display for OperationRootsVersionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing => write!(formatter, "IR {IR_SCHEMA_VERSION} requires operationRoots"),
            Self::Unexpected { version } => write!(
                formatter,
                "operationRoots requires IR {IR_SCHEMA_VERSION}, found {version:?}"
            ),
        }
    }
}

/// The wire shape of [`WesleyIR`] before the version pairing is checked.
#[derive(Deserialize)]
pub(crate) struct UncheckedWesleyIR {
    version: String,
    #[serde(default)]
    metadata: Option<Metadata>,
    types: Vec<TypeDefinition>,
    #[serde(rename = "directiveDefinitions", default)]
    directive_definitions: Vec<DirectiveDefinition>,
    #[serde(rename = "enumValueDirectives", default)]
    enum_value_directives: IndexMap<String, EnumMemberDirectives>,
    #[serde(rename = "schemaDirectives", default)]
    schema_directives: IndexMap<String, serde_json::Value>,
    #[serde(
        rename = "operationRoots",
        default,
        deserialize_with = "deserialize_present_non_null"
    )]
    operation_roots: Option<OperationRoots>,
}

impl TryFrom<UncheckedWesleyIR> for WesleyIR {
    type Error = OperationRootsVersionError;

    /// Refuses a known version whose `operationRoots` member is missing or not
    /// allowed. An unknown version passes through for
    /// [`WesleyIR::ensure_supported_version`] to refuse by name.
    fn try_from(unchecked: UncheckedWesleyIR) -> Result<Self, Self::Error> {
        let version = unchecked.version.as_str();
        let roots_present = unchecked.operation_roots.is_some();
        if version == IR_SCHEMA_VERSION && !roots_present {
            return Err(OperationRootsVersionError::Missing);
        }
        if roots_present && matches!(version, IR_SCHEMA_VERSION_1_0 | IR_SCHEMA_VERSION_1_1) {
            return Err(OperationRootsVersionError::Unexpected {
                version: unchecked.version,
            });
        }
        Ok(Self {
            version: unchecked.version,
            metadata: unchecked.metadata,
            types: unchecked.types,
            directive_definitions: unchecked.directive_definitions,
            enum_value_directives: unchecked.enum_value_directives,
            schema_directives: unchecked.schema_directives,
            operation_roots: unchecked.operation_roots,
        })
    }
}
