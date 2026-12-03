//! The opt-in transport for normalized consumer semantics.

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, de};

use crate::{UnsupportedIrVersion, WesleyIR};

/// The owner-defined, versioned identity of a semantic model.
///
/// Give each incompatible model version its own identity, such as
/// `example.contract/v1`. An identity is a nonempty token without whitespace
/// or control characters, using ASCII letters, digits, and `-._:/`. It is opaque.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(try_from = "String")]
pub struct SemanticProfileId(String);

impl SemanticProfileId {
    /// Returns the versioned identity as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SemanticProfileId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl TryFrom<String> for SemanticProfileId {
    type Error = InvalidSemanticProfileId;

    fn try_from(identity: String) -> Result<Self, Self::Error> {
        if identity.is_empty()
            || !identity
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"-._:/".contains(&byte))
        {
            return Err(InvalidSemanticProfileId);
        }
        Ok(Self(identity))
    }
}

/// A profile identity was empty or used a disallowed character.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidSemanticProfileId;

impl fmt::Display for InvalidSemanticProfileId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("semantic profile identity must be a nonempty ASCII token")
    }
}

impl std::error::Error for InvalidSemanticProfileId {}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
enum SemanticIrVersion {
    #[serde(rename = "wesley.semantic-ir/v1")]
    V1,
}

/// Transport for Wesley shape IR and a consumer's normalized semantic model.
///
/// The wire format is defined by `schemas/wesley-semantic-ir-v1.schema.json`.
/// This envelope validates its own version, profile identity, and the shape
/// IR's version. The profile owns the schema, semantics, and version of `M`.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SemanticIrV1<M> {
    api_version: SemanticIrVersion,
    profile: SemanticProfileId,
    #[serde(deserialize_with = "deserialize_shape_ir")]
    shape_ir: WesleyIR,
    model: M,
}

impl<M> SemanticIrV1<M> {
    /// Packages one owned shape IR and the model resolved from it.
    ///
    /// # Errors
    ///
    /// Returns an error if the shape IR version is unsupported.
    pub fn new(
        profile: SemanticProfileId,
        shape_ir: WesleyIR,
        model: M,
    ) -> Result<Self, UnsupportedSemanticShapeVersion> {
        shape_ir
            .ensure_supported_version()
            .map_err(|error| UnsupportedSemanticShapeVersion(error.received.to_owned()))?;
        Ok(Self {
            api_version: SemanticIrVersion::V1,
            profile,
            shape_ir,
            model,
        })
    }

    /// Returns the identity of the profile and model version.
    pub const fn profile(&self) -> &SemanticProfileId {
        &self.profile
    }

    /// Returns the original shape IR, including the opaque directive data.
    pub const fn shape_ir(&self) -> &WesleyIR {
        &self.shape_ir
    }

    /// Returns the model after checking its profile identity.
    ///
    /// # Errors
    ///
    /// Returns a mismatch when the delivered model comes from a different
    /// profile or a different profile version.
    pub fn model_for(&self, expected: &SemanticProfileId) -> Result<&M, SemanticProfileMismatch> {
        if self.profile != *expected {
            return Err(SemanticProfileMismatch {
                expected: expected.clone(),
                found: self.profile.clone(),
            });
        }
        Ok(&self.model)
    }
}

/// A target requested a semantic model under a different identity.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SemanticProfileMismatch {
    /// Versioned identity requested by the target.
    pub expected: SemanticProfileId,
    /// Versioned identity declared by the envelope.
    pub found: SemanticProfileId,
}

impl fmt::Display for SemanticProfileMismatch {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "expected semantic profile '{}', found '{}'",
            self.expected.as_str(),
            self.found.as_str()
        )
    }
}

impl std::error::Error for SemanticProfileMismatch {}

/// The shape IR version was unsupported when constructing an owned envelope.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnsupportedSemanticShapeVersion(String);

impl UnsupportedSemanticShapeVersion {
    /// Returns the version that was refused.
    pub fn received(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for UnsupportedSemanticShapeVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        UnsupportedIrVersion {
            received: self.received(),
        }
        .fmt(formatter)
    }
}

impl std::error::Error for UnsupportedSemanticShapeVersion {}

fn deserialize_shape_ir<'de, D>(deserializer: D) -> Result<WesleyIR, D::Error>
where
    D: Deserializer<'de>,
{
    let ir = WesleyIR::deserialize(deserializer)?;
    ir.ensure_supported_version().map_err(de::Error::custom)?;
    Ok(ir)
}
