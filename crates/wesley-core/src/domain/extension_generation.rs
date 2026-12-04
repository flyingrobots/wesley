//! Canonical input and provenance contracts for external generators.
//!
//! The types in this module are deliberately domain-empty. They bind Wesley's
//! canonical compiler facts to explicit owner declarations and generated
//! outputs without interpreting any external target's semantics.

mod provenance;

pub use provenance::{
    GenerationContractVersionsV1, GenerationProvenanceManifestV1,
    GenerationProvenanceVerificationV1, GenerationReviewV1, GeneratorIdentityV1,
    WESLEY_EXTENSION_GENERATOR_ABI_VERSION, WESLEY_GENERATION_PROVENANCE_MANIFEST_API_VERSION,
    WESLEY_GENERATION_PROVENANCE_MANIFEST_CODEC, WESLEY_GENERATION_REVIEW_API_VERSION,
    WESLEY_GENERATION_REVIEW_CODEC,
};

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

use super::ir::{WesleyIR, compute_content_hash_bytes, to_canonical_json};
use super::operation::{OperationType, SchemaOperation};

/// API version for [`ExtensionGenerationInputV1`].
pub const WESLEY_EXTENSION_GENERATION_INPUT_API_VERSION: &str =
    "wesley.extension-generation-input/v1";

/// Canonical JSON codec for [`ExtensionGenerationInputV1`].
pub const WESLEY_EXTENSION_GENERATION_INPUT_CODEC: &str =
    "wesley.extension-generation-input.canonical-json.v1";

const INPUT_HASH_DOMAIN: &str = "wesley.extension-generation-input.digest.v1";

/// One content-addressed source or generated artifact.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GenerationArtifactReferenceV1 {
    /// Stable owner-defined artifact coordinate.
    pub coordinate: String,
    /// Exact SHA-256 digest of the referenced bytes.
    pub digest: String,
}

impl GenerationArtifactReferenceV1 {
    /// Constructs a reference by hashing exact artifact bytes.
    ///
    /// # Errors
    ///
    /// Returns an invalid-coordinate error if the coordinate is empty, has leading or
    /// trailing whitespace, or contains a control character.
    pub fn for_bytes(
        coordinate: impl Into<String>,
        bytes: &[u8],
    ) -> Result<Self, GenerationContractError> {
        let coordinate = coordinate.into();
        validate_coordinate(&coordinate)?;
        Ok(Self {
            coordinate,
            digest: compute_generation_artifact_digest_v1(bytes),
        })
    }
}

/// Exact bytes supplied to provenance verification for one artifact coordinate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GenerationArtifactContentV1 {
    /// Stable owner-defined artifact coordinate.
    pub coordinate: String,
    /// Exact artifact bytes.
    pub bytes: Vec<u8>,
}

impl GenerationArtifactContentV1 {
    /// Constructs resolved artifact content without performing ambient discovery.
    pub fn new(coordinate: impl Into<String>, bytes: Vec<u8>) -> Self {
        Self {
            coordinate: coordinate.into(),
            bytes,
        }
    }

    /// Computes the content-addressed reference for these exact bytes.
    pub fn reference(&self) -> GenerationArtifactReferenceV1 {
        GenerationArtifactReferenceV1 {
            coordinate: self.coordinate.clone(),
            digest: compute_generation_artifact_digest_v1(&self.bytes),
        }
    }
}

/// Pure structural input consumed by an external generator.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExtensionGenerationInputV1 {
    /// Exact input contract version.
    pub api_version: String,
    /// Canonical path-free Wesley Shape IR.
    pub shape_ir: WesleyIR,
    /// Exact digest of canonical Shape IR bytes.
    pub shape_digest: String,
    /// Normalized root operation catalog.
    pub operations: Vec<SchemaOperation>,
    /// Exact owner-declaration artifacts outside Wesley Shape IR.
    pub owner_declarations: Vec<GenerationArtifactReferenceV1>,
    /// Digest of explicit generator settings, computed by the caller.
    pub settings_digest: String,
    /// Owner-defined generated projection roles requested for this invocation.
    pub projection_roles: Vec<String>,
}

impl ExtensionGenerationInputV1 {
    /// Builds a canonical generation input from explicit in-memory facts.
    ///
    /// This function performs no filesystem, registry, network, clock, process,
    /// or environment access.
    ///
    /// # Errors
    ///
    /// Returns an error for malformed digests, invalid coordinates or projection roles,
    /// duplicate operation coordinates or argument names, conflicting digests at one owner
    /// coordinate, or a failure encoding the shape IR.
    pub fn new(
        shape_ir: WesleyIR,
        operations: Vec<SchemaOperation>,
        owner_declarations: Vec<GenerationArtifactReferenceV1>,
        settings_digest: String,
        projection_roles: Vec<String>,
    ) -> Result<Self, GenerationContractError> {
        validate_digest(&settings_digest, "settingsDigest")?;
        let shape_ir = normalize_shape_ir(shape_ir)?;
        let operations = normalize_operations(operations)?;
        let shape_json = canonical_json_bytes(&shape_ir)?;
        let shape_digest = compute_generation_artifact_digest_v1(&shape_json);

        Ok(Self {
            api_version: WESLEY_EXTENSION_GENERATION_INPUT_API_VERSION.to_owned(),
            shape_ir,
            shape_digest,
            operations,
            owner_declarations: normalize_references(owner_declarations)?,
            settings_digest,
            projection_roles: normalize_strings(projection_roles, "projectionRoles")?,
        })
    }

    /// Returns canonical JSON bytes after revalidating every embedded digest.
    ///
    /// # Errors
    ///
    /// Rejects an unsupported API version, a stored shape digest that differs from the
    /// recomputed digest, or any input rejected by [`Self::new`]. JSON encoding errors also
    /// propagate.
    pub fn canonical_bytes(&self) -> Result<Vec<u8>, GenerationContractError> {
        canonical_json_bytes(&self.normalized()?)
    }

    /// Computes the domain-separated digest of canonical generation input bytes.
    ///
    /// # Errors
    ///
    /// Propagates validation and encoding errors from [`Self::canonical_bytes`], or fails
    /// if a length cannot be encoded in the digest’s 64-bit framing.
    pub fn digest(&self) -> Result<String, GenerationContractError> {
        domain_digest(INPUT_HASH_DOMAIN, &self.canonical_bytes()?)
    }

    fn normalized(&self) -> Result<Self, GenerationContractError> {
        if self.api_version != WESLEY_EXTENSION_GENERATION_INPUT_API_VERSION {
            return Err(GenerationContractError::mismatch(
                GenerationContractErrorKind::UnsupportedApiVersion,
                "apiVersion",
                WESLEY_EXTENSION_GENERATION_INPUT_API_VERSION,
                &self.api_version,
            ));
        }
        let normalized = Self::new(
            self.shape_ir.clone(),
            self.operations.clone(),
            self.owner_declarations.clone(),
            self.settings_digest.clone(),
            self.projection_roles.clone(),
        )?;
        if self.shape_digest != normalized.shape_digest {
            return Err(GenerationContractError::mismatch(
                GenerationContractErrorKind::ShapeDigestMismatch,
                "shapeDigest",
                &normalized.shape_digest,
                &self.shape_digest,
            ));
        }
        Ok(normalized)
    }
}

/// Stable failure categories for generation-input and provenance validation.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GenerationContractErrorKind {
    /// A versioned artifact used an unsupported API version.
    UnsupportedApiVersion,
    /// A coordinate, generator version, or operation coordinate was malformed.
    InvalidCoordinate,
    /// A non-coordinate contract token was empty or malformed.
    InvalidToken,
    /// A digest was not a lowercase `sha256:<hex>` value.
    InvalidDigest,
    /// A set-like declaration repeated one coordinate.
    DuplicateCoordinate,
    /// One artifact coordinate was associated with conflicting digests.
    CoordinateDigestConflict,
    /// The claimed Shape IR digest did not match canonical bytes.
    ShapeDigestMismatch,
    /// Frozen input-schema, provenance-schema, or generator-ABI identity changed.
    ContractVersionMismatch,
    /// A provenance manifest selected a different generation input.
    GenerationInputDigestMismatch,
    /// A provenance manifest selected different generator settings.
    SettingsDigestMismatch,
    /// Provenance source references did not equal input owner declarations.
    SourceArtifactMismatch,
    /// A referenced artifact was not supplied to verification.
    ArtifactMissing,
    /// Verification received an artifact not referenced by provenance.
    UnexpectedArtifact,
    /// Recomputed artifact bytes did not match the claimed digest.
    ArtifactDigestMismatch,
    /// A review projection attempted to claim authority.
    AuthoritativeReviewRejected,
    /// Canonical JSON serialization failed.
    CanonicalizationFailed,
}

impl GenerationContractErrorKind {
    /// Returns the stable machine-readable diagnostic code.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::UnsupportedApiVersion => "WESLEY_GENERATION_UNSUPPORTED_API_VERSION",
            Self::InvalidCoordinate => "WESLEY_GENERATION_INVALID_COORDINATE",
            Self::InvalidToken => "WESLEY_GENERATION_INVALID_TOKEN",
            Self::InvalidDigest => "WESLEY_GENERATION_INVALID_DIGEST",
            Self::DuplicateCoordinate => "WESLEY_GENERATION_DUPLICATE_COORDINATE",
            Self::CoordinateDigestConflict => "WESLEY_GENERATION_COORDINATE_DIGEST_CONFLICT",
            Self::ShapeDigestMismatch => "WESLEY_GENERATION_SHAPE_DIGEST_MISMATCH",
            Self::ContractVersionMismatch => "WESLEY_GENERATION_CONTRACT_VERSION_MISMATCH",
            Self::GenerationInputDigestMismatch => "WESLEY_GENERATION_INPUT_DIGEST_MISMATCH",
            Self::SettingsDigestMismatch => "WESLEY_GENERATION_SETTINGS_DIGEST_MISMATCH",
            Self::SourceArtifactMismatch => "WESLEY_GENERATION_SOURCE_ARTIFACT_MISMATCH",
            Self::ArtifactMissing => "WESLEY_GENERATION_ARTIFACT_MISSING",
            Self::UnexpectedArtifact => "WESLEY_GENERATION_UNEXPECTED_ARTIFACT",
            Self::ArtifactDigestMismatch => "WESLEY_GENERATION_ARTIFACT_DIGEST_MISMATCH",
            Self::AuthoritativeReviewRejected => "WESLEY_GENERATION_AUTHORITATIVE_REVIEW_REJECTED",
            Self::CanonicalizationFailed => "WESLEY_GENERATION_CANONICALIZATION_FAILED",
        }
    }
}

/// Structured generation-contract validation failure.
#[derive(Clone, Debug, Deserialize, Eq, Error, PartialEq, Serialize)]
#[error("{kind:?}: {subject}")]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GenerationContractError {
    /// Stable failure category.
    pub kind: GenerationContractErrorKind,
    /// Coordinate or contract field that failed.
    pub subject: String,
    /// Expected stable value when useful.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected: Option<String>,
    /// Observed stable value when useful.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actual: Option<String>,
}

impl GenerationContractError {
    fn new(kind: GenerationContractErrorKind, subject: impl Into<String>) -> Self {
        Self {
            kind,
            subject: subject.into(),
            expected: None,
            actual: None,
        }
    }

    fn mismatch(
        kind: GenerationContractErrorKind,
        subject: impl Into<String>,
        expected: impl Into<String>,
        actual: impl Into<String>,
    ) -> Self {
        Self {
            kind,
            subject: subject.into(),
            expected: Some(expected.into()),
            actual: Some(actual.into()),
        }
    }
}

/// Computes a lowercase `sha256:<hex>` digest over exact artifact bytes.
pub fn compute_generation_artifact_digest_v1(bytes: &[u8]) -> String {
    format!("sha256:{}", compute_content_hash_bytes(bytes))
}

fn normalize_shape_ir(mut shape_ir: WesleyIR) -> Result<WesleyIR, GenerationContractError> {
    shape_ir.metadata = None;
    // Shape IR ordering is already part of Wesley's canonical L1 contract.
    // Generation strips ambient metadata but does not silently assign a second
    // schema identity by reinterpreting that established ordering.
    Ok(shape_ir)
}

fn normalize_operations(
    mut operations: Vec<SchemaOperation>,
) -> Result<Vec<SchemaOperation>, GenerationContractError> {
    for (operation_index, operation) in operations.iter_mut().enumerate() {
        validate_coordinate_token(
            &operation.root_type_name,
            &format!("operations[{operation_index}].rootTypeName"),
        )?;
        validate_coordinate_token(
            &operation.field_name,
            &format!("operations[{operation_index}].fieldName"),
        )?;
        for (argument_index, argument) in operation.arguments.iter().enumerate() {
            validate_coordinate_token(
                &argument.name,
                &format!("operations[{operation_index}].arguments[{argument_index}].name"),
            )?;
        }
        operation
            .arguments
            .sort_by(|left, right| left.name.cmp(&right.name));
        reject_duplicate_keys(
            &operation.arguments,
            |argument| argument.name.as_str(),
            &format!(
                "operation:{}.{}.arguments",
                operation.root_type_name, operation.field_name
            ),
        )?;
    }
    operations.sort_by(|left, right| {
        (
            operation_type_rank(left.operation_type),
            left.root_type_name.as_str(),
            left.field_name.as_str(),
        )
            .cmp(&(
                operation_type_rank(right.operation_type),
                right.root_type_name.as_str(),
                right.field_name.as_str(),
            ))
    });
    for window in operations.windows(2) {
        if window[0].operation_type == window[1].operation_type
            && window[0].root_type_name == window[1].root_type_name
            && window[0].field_name == window[1].field_name
        {
            return Err(GenerationContractError::new(
                GenerationContractErrorKind::DuplicateCoordinate,
                format!(
                    "operation:{}.{}",
                    window[0].root_type_name, window[0].field_name
                ),
            ));
        }
    }
    Ok(operations)
}

fn normalize_references(
    references: Vec<GenerationArtifactReferenceV1>,
) -> Result<Vec<GenerationArtifactReferenceV1>, GenerationContractError> {
    let mut by_coordinate = BTreeMap::<String, String>::new();
    for reference in references {
        validate_coordinate(&reference.coordinate)?;
        validate_digest(&reference.digest, &reference.coordinate)?;
        match by_coordinate.get(&reference.coordinate) {
            Some(existing) if existing != &reference.digest => {
                return Err(GenerationContractError::mismatch(
                    GenerationContractErrorKind::CoordinateDigestConflict,
                    reference.coordinate,
                    existing,
                    reference.digest,
                ));
            }
            Some(_) => {}
            None => {
                by_coordinate.insert(reference.coordinate, reference.digest);
            }
        }
    }
    Ok(by_coordinate
        .into_iter()
        .map(|(coordinate, digest)| GenerationArtifactReferenceV1 { coordinate, digest })
        .collect())
}

fn normalize_strings(
    mut values: Vec<String>,
    subject: &str,
) -> Result<Vec<String>, GenerationContractError> {
    for value in &values {
        validate_token(value, subject)?;
    }
    values.sort();
    values.dedup();
    Ok(values)
}

fn reject_duplicate_keys<T, F>(
    values: &[T],
    key: F,
    subject: &str,
) -> Result<(), GenerationContractError>
where
    F: Fn(&T) -> &str,
{
    if let Some(window) = values
        .windows(2)
        .find(|window| key(&window[0]) == key(&window[1]))
    {
        return Err(GenerationContractError::new(
            GenerationContractErrorKind::DuplicateCoordinate,
            format!("{subject}.{}", key(&window[0])),
        ));
    }
    Ok(())
}

fn validate_coordinate(coordinate: &str) -> Result<(), GenerationContractError> {
    validate_coordinate_token(coordinate, coordinate)
}

fn validate_token(value: &str, subject: &str) -> Result<(), GenerationContractError> {
    validate_token_as(value, subject, GenerationContractErrorKind::InvalidToken)
}

fn validate_coordinate_token(value: &str, subject: &str) -> Result<(), GenerationContractError> {
    validate_token_as(
        value,
        subject,
        GenerationContractErrorKind::InvalidCoordinate,
    )
}

fn validate_token_as(
    value: &str,
    subject: &str,
    kind: GenerationContractErrorKind,
) -> Result<(), GenerationContractError> {
    if value.is_empty()
        || value.trim() != value
        || value.chars().any(|character| character.is_control())
    {
        return Err(GenerationContractError::new(kind, subject));
    }
    Ok(())
}

fn validate_digest(digest: &str, subject: &str) -> Result<(), GenerationContractError> {
    let valid = digest.strip_prefix("sha256:").is_some_and(|suffix| {
        suffix.len() == 64
            && suffix
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    });
    if !valid {
        return Err(GenerationContractError::new(
            GenerationContractErrorKind::InvalidDigest,
            subject,
        ));
    }
    Ok(())
}

fn canonical_json_bytes<T: Serialize>(value: &T) -> Result<Vec<u8>, GenerationContractError> {
    to_canonical_json(value)
        .map(String::into_bytes)
        .map_err(canonicalization_error)
}

fn canonicalization_error(error: impl std::fmt::Display) -> GenerationContractError {
    GenerationContractError::mismatch(
        GenerationContractErrorKind::CanonicalizationFailed,
        "canonicalJson",
        "serializable value",
        error.to_string(),
    )
}

fn domain_digest(domain: &str, bytes: &[u8]) -> Result<String, GenerationContractError> {
    let mut hasher = Sha256::new();
    for field in [domain.as_bytes(), bytes] {
        let len = u64::try_from(field.len()).map_err(canonicalization_error)?;
        hasher.update(len.to_be_bytes());
        hasher.update(field);
    }
    Ok(format!("sha256:{}", hex::encode(hasher.finalize())))
}

const fn operation_type_rank(kind: OperationType) -> u8 {
    match kind {
        OperationType::Query => 0,
        OperationType::Mutation => 1,
        OperationType::Subscription => 2,
    }
}
