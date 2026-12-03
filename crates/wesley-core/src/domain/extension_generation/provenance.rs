//! Provenance manifests, verification of their materials, and derived review projections.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{
    ExtensionGenerationInputV1, GenerationArtifactContentV1, GenerationArtifactReferenceV1,
    GenerationContractError, GenerationContractErrorKind,
    WESLEY_EXTENSION_GENERATION_INPUT_API_VERSION, canonical_json_bytes,
    compute_generation_artifact_digest_v1, domain_digest, normalize_references, normalize_strings,
    validate_coordinate, validate_coordinate_token, validate_digest,
};

/// API version for [`GenerationProvenanceManifestV1`].
pub const WESLEY_GENERATION_PROVENANCE_MANIFEST_API_VERSION: &str =
    "wesley.generation-provenance-manifest/v1";

/// Canonical JSON codec for [`GenerationProvenanceManifestV1`].
pub const WESLEY_GENERATION_PROVENANCE_MANIFEST_CODEC: &str =
    "wesley.generation-provenance-manifest.canonical-json.v1";

/// API version for the derived [`GenerationReviewV1`] projection.
pub const WESLEY_GENERATION_REVIEW_API_VERSION: &str = "wesley.generation-review/v1";

/// Canonical JSON codec for [`GenerationReviewV1`].
pub const WESLEY_GENERATION_REVIEW_CODEC: &str = "wesley.generation-review.canonical-json.v1";

/// ABI version implemented by external generators consuming this contract.
pub const WESLEY_EXTENSION_GENERATOR_ABI_VERSION: &str = "wesley.extension-generator/v1";

const PROVENANCE_HASH_DOMAIN: &str = "wesley.generation-provenance-manifest.digest.v1";

/// Generator executable or component identity bound into provenance.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GeneratorIdentityV1 {
    /// Stable generator coordinate.
    pub coordinate: String,
    /// Owner-defined generator release version.
    pub version: String,
    /// Exact digest of generator executable or component bytes.
    pub digest: String,
}

impl GeneratorIdentityV1 {
    /// Constructs a generator identity from exact executable or component bytes.
    ///
    /// # Errors
    ///
    /// Returns an invalid-coordinate error if the coordinate or version is empty, has
    /// surrounding whitespace, or contains a control character.
    pub fn for_bytes(
        coordinate: impl Into<String>,
        version: impl Into<String>,
        bytes: &[u8],
    ) -> Result<Self, GenerationContractError> {
        let value = Self {
            coordinate: coordinate.into(),
            version: version.into(),
            digest: compute_generation_artifact_digest_v1(bytes),
        };
        value.validate()?;
        Ok(value)
    }

    fn validate(&self) -> Result<(), GenerationContractError> {
        validate_coordinate(&self.coordinate)?;
        validate_coordinate_token(&self.version, "generator.version")?;
        validate_digest(&self.digest, &self.coordinate)
    }
}

/// Frozen schema and ABI identities used by one provenance manifest.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GenerationContractVersionsV1 {
    /// Extension-generation input schema identity.
    pub input_schema: String,
    /// Generation-provenance manifest schema identity.
    pub provenance_schema: String,
    /// External generator ABI identity.
    pub generator_abi: String,
}

impl Default for GenerationContractVersionsV1 {
    fn default() -> Self {
        Self {
            input_schema: WESLEY_EXTENSION_GENERATION_INPUT_API_VERSION.to_owned(),
            provenance_schema: WESLEY_GENERATION_PROVENANCE_MANIFEST_API_VERSION.to_owned(),
            generator_abi: WESLEY_EXTENSION_GENERATOR_ABI_VERSION.to_owned(),
        }
    }
}

/// Provenance for one deterministic external generation invocation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GenerationProvenanceManifestV1 {
    /// Exact manifest contract version.
    pub api_version: String,
    /// Exact generator identity.
    pub generator: GeneratorIdentityV1,
    /// Digest of the canonical [`ExtensionGenerationInputV1`].
    pub generation_input_digest: String,
    /// Digest of the explicit settings carried by the generation input.
    pub settings_digest: String,
    /// Frozen Wesley schema and generator ABI identities.
    pub contract_versions: GenerationContractVersionsV1,
    /// Exact owner-declaration source artifacts.
    pub source_artifacts: Vec<GenerationArtifactReferenceV1>,
    /// Exact emitted artifact references.
    pub emitted_artifacts: Vec<GenerationArtifactReferenceV1>,
}

impl GenerationProvenanceManifestV1 {
    /// Builds a provenance manifest from canonical input and explicit outputs.
    ///
    /// # Errors
    ///
    /// Returns an error if the input fails validation or hashing, the generator identity or
    /// an output reference is malformed, or references assign conflicting digests to a
    /// shared coordinate.
    pub fn new(
        input: &ExtensionGenerationInputV1,
        generator: GeneratorIdentityV1,
        emitted_artifacts: Vec<GenerationArtifactReferenceV1>,
    ) -> Result<Self, GenerationContractError> {
        let input = input.normalized()?;
        generator.validate()?;
        let emitted_artifacts = normalize_references(emitted_artifacts)?;
        validate_manifest_reference_consistency(
            &generator,
            &input.owner_declarations,
            &emitted_artifacts,
        )?;
        Ok(Self {
            api_version: WESLEY_GENERATION_PROVENANCE_MANIFEST_API_VERSION.to_owned(),
            generator,
            generation_input_digest: input.digest()?,
            settings_digest: input.settings_digest.clone(),
            contract_versions: GenerationContractVersionsV1::default(),
            source_artifacts: input.owner_declarations.clone(),
            emitted_artifacts,
        })
    }

    /// Returns canonical JSON bytes for deterministic publication.
    ///
    /// # Errors
    ///
    /// Returns an error for unsupported API or contract versions, malformed identities or
    /// digests, inconsistent artifact references, or a failure encoding the normalized
    /// manifest.
    pub fn canonical_bytes(&self) -> Result<Vec<u8>, GenerationContractError> {
        canonical_json_bytes(&self.normalized()?)
    }

    /// Computes the domain-separated manifest digest.
    ///
    /// # Errors
    ///
    /// Propagates errors from [`Self::canonical_bytes`] or returns a canonicalization error
    /// if a length cannot be encoded in the digest’s 64-bit framing.
    pub fn digest(&self) -> Result<String, GenerationContractError> {
        domain_digest(PROVENANCE_HASH_DOMAIN, &self.canonical_bytes()?)
    }

    /// Verifies the generator and every referenced source and emitted artifact.
    ///
    /// # Errors
    ///
    /// Rejects invalid input or manifest data, mismatched input or settings digests, and
    /// source declarations that differ from the input. The supplied generator and artifacts
    /// must match their recorded digests. Missing, unexpected or conflicting artifact
    /// coordinates also fail verification.
    pub fn verify(
        &self,
        input: &ExtensionGenerationInputV1,
        generator_bytes: &[u8],
        source_artifacts: &[GenerationArtifactContentV1],
        emitted_artifacts: &[GenerationArtifactContentV1],
    ) -> Result<GenerationProvenanceVerificationV1, GenerationContractError> {
        let manifest = self.normalized()?;
        let input = input.normalized()?;
        let input_digest = input.digest()?;
        if manifest.generation_input_digest != input_digest {
            return Err(GenerationContractError::mismatch(
                GenerationContractErrorKind::GenerationInputDigestMismatch,
                "generationInputDigest",
                &input_digest,
                &manifest.generation_input_digest,
            ));
        }
        if manifest.settings_digest != input.settings_digest {
            return Err(GenerationContractError::mismatch(
                GenerationContractErrorKind::SettingsDigestMismatch,
                "settingsDigest",
                &input.settings_digest,
                &manifest.settings_digest,
            ));
        }
        if manifest.source_artifacts != input.owner_declarations {
            return Err(GenerationContractError::new(
                GenerationContractErrorKind::SourceArtifactMismatch,
                "sourceArtifacts",
            ));
        }
        verify_digest(
            &manifest.generator.coordinate,
            &manifest.generator.digest,
            generator_bytes,
        )?;
        verify_materials(&manifest.source_artifacts, source_artifacts)?;
        verify_materials(&manifest.emitted_artifacts, emitted_artifacts)?;

        Ok(GenerationProvenanceVerificationV1 {
            generation_input_digest: input_digest,
            verified_source_count: manifest.source_artifacts.len(),
            verified_output_count: manifest.emitted_artifacts.len(),
        })
    }

    fn normalized(&self) -> Result<Self, GenerationContractError> {
        if self.api_version != WESLEY_GENERATION_PROVENANCE_MANIFEST_API_VERSION {
            return Err(GenerationContractError::mismatch(
                GenerationContractErrorKind::UnsupportedApiVersion,
                "apiVersion",
                WESLEY_GENERATION_PROVENANCE_MANIFEST_API_VERSION,
                &self.api_version,
            ));
        }
        self.generator.validate()?;
        validate_digest(&self.generation_input_digest, "generationInputDigest")?;
        validate_digest(&self.settings_digest, "settingsDigest")?;
        let expected_versions = GenerationContractVersionsV1::default();
        if self.contract_versions != expected_versions {
            return Err(GenerationContractError::new(
                GenerationContractErrorKind::ContractVersionMismatch,
                "contractVersions",
            ));
        }
        let source_artifacts = normalize_references(self.source_artifacts.clone())?;
        let emitted_artifacts = normalize_references(self.emitted_artifacts.clone())?;
        validate_manifest_reference_consistency(
            &self.generator,
            &source_artifacts,
            &emitted_artifacts,
        )?;
        Ok(Self {
            api_version: self.api_version.clone(),
            generator: self.generator.clone(),
            generation_input_digest: self.generation_input_digest.clone(),
            settings_digest: self.settings_digest.clone(),
            contract_versions: expected_versions,
            source_artifacts,
            emitted_artifacts,
        })
    }
}

/// Receipt proving exact provenance materials were recomputed successfully.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GenerationProvenanceVerificationV1 {
    /// Verified canonical generation-input digest.
    pub generation_input_digest: String,
    /// Number of exact source artifacts verified.
    pub verified_source_count: usize,
    /// Number of exact emitted artifacts verified.
    pub verified_output_count: usize,
}

/// Deterministic, derived, non-authoritative review projection.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GenerationReviewV1 {
    /// Exact review projection version.
    pub api_version: String,
    /// Always false: this projection is never an authority artifact.
    #[serde(deserialize_with = "deserialize_non_authoritative")]
    authoritative: bool,
    /// Canonical generation-input digest.
    pub generation_input_digest: String,
    /// Canonical provenance-manifest digest.
    pub provenance_manifest_digest: String,
    /// Generator identity copied from the provenance manifest.
    pub generator: GeneratorIdentityV1,
    /// Owner-requested projection roles.
    pub projection_roles: Vec<String>,
    /// Exact source references copied from provenance.
    pub source_artifacts: Vec<GenerationArtifactReferenceV1>,
    /// Exact emitted references copied from provenance.
    pub emitted_artifacts: Vec<GenerationArtifactReferenceV1>,
}

fn deserialize_non_authoritative<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: serde::Deserializer<'de>,
{
    if bool::deserialize(deserializer)? {
        return Err(serde::de::Error::custom(
            GenerationContractErrorKind::AuthoritativeReviewRejected.as_str(),
        ));
    }
    Ok(false)
}

impl GenerationReviewV1 {
    /// Returns false because review projections cannot claim authority.
    pub const fn authoritative(&self) -> bool {
        self.authoritative
    }

    /// Derives a non-authoritative review projection from validated input and provenance.
    ///
    /// # Errors
    ///
    /// Returns an error if the input or manifest cannot be validated or hashed, or the
    /// manifest’s input digest, settings digest or source declarations differ from the
    /// supplied input.
    pub fn from_manifest(
        input: &ExtensionGenerationInputV1,
        manifest: &GenerationProvenanceManifestV1,
    ) -> Result<Self, GenerationContractError> {
        let input = input.normalized()?;
        let manifest = manifest.normalized()?;
        let input_digest = input.digest()?;
        if manifest.generation_input_digest != input_digest {
            return Err(GenerationContractError::mismatch(
                GenerationContractErrorKind::GenerationInputDigestMismatch,
                "generationInputDigest",
                &input_digest,
                &manifest.generation_input_digest,
            ));
        }
        if manifest.settings_digest != input.settings_digest {
            return Err(GenerationContractError::mismatch(
                GenerationContractErrorKind::SettingsDigestMismatch,
                "settingsDigest",
                &input.settings_digest,
                &manifest.settings_digest,
            ));
        }
        if manifest.source_artifacts != input.owner_declarations {
            return Err(GenerationContractError::new(
                GenerationContractErrorKind::SourceArtifactMismatch,
                "sourceArtifacts",
            ));
        }
        Ok(Self {
            api_version: WESLEY_GENERATION_REVIEW_API_VERSION.to_owned(),
            authoritative: false,
            generation_input_digest: input_digest,
            provenance_manifest_digest: manifest.digest()?,
            generator: manifest.generator,
            projection_roles: input.projection_roles,
            source_artifacts: manifest.source_artifacts,
            emitted_artifacts: manifest.emitted_artifacts,
        })
    }

    /// Returns canonical JSON bytes for deterministic human review tooling.
    ///
    /// # Errors
    ///
    /// Rejects an unsupported review version, an authority claim, malformed generator
    /// identity, digests or projection roles, and inconsistent artifact references. Errors
    /// encoding the review also propagate.
    pub fn canonical_bytes(&self) -> Result<Vec<u8>, GenerationContractError> {
        if self.api_version != WESLEY_GENERATION_REVIEW_API_VERSION {
            return Err(GenerationContractError::mismatch(
                GenerationContractErrorKind::UnsupportedApiVersion,
                "apiVersion",
                WESLEY_GENERATION_REVIEW_API_VERSION,
                &self.api_version,
            ));
        }
        if self.authoritative {
            return Err(GenerationContractError::new(
                GenerationContractErrorKind::AuthoritativeReviewRejected,
                "authoritative",
            ));
        }
        self.generator.validate()?;
        validate_digest(&self.generation_input_digest, "generationInputDigest")?;
        validate_digest(&self.provenance_manifest_digest, "provenanceManifestDigest")?;
        let normalized = Self {
            api_version: self.api_version.clone(),
            authoritative: false,
            generation_input_digest: self.generation_input_digest.clone(),
            provenance_manifest_digest: self.provenance_manifest_digest.clone(),
            generator: self.generator.clone(),
            projection_roles: normalize_strings(self.projection_roles.clone(), "projectionRoles")?,
            source_artifacts: normalize_references(self.source_artifacts.clone())?,
            emitted_artifacts: normalize_references(self.emitted_artifacts.clone())?,
        };
        validate_manifest_reference_consistency(
            &normalized.generator,
            &normalized.source_artifacts,
            &normalized.emitted_artifacts,
        )?;
        canonical_json_bytes(&normalized)
    }
}

fn validate_manifest_reference_consistency(
    generator: &GeneratorIdentityV1,
    source_artifacts: &[GenerationArtifactReferenceV1],
    emitted_artifacts: &[GenerationArtifactReferenceV1],
) -> Result<(), GenerationContractError> {
    let mut references = Vec::with_capacity(1 + source_artifacts.len() + emitted_artifacts.len());
    references.push(GenerationArtifactReferenceV1 {
        coordinate: generator.coordinate.clone(),
        digest: generator.digest.clone(),
    });
    references.extend_from_slice(source_artifacts);
    references.extend_from_slice(emitted_artifacts);
    normalize_references(references).map(|_| ())
}

fn verify_materials(
    expected: &[GenerationArtifactReferenceV1],
    actual: &[GenerationArtifactContentV1],
) -> Result<(), GenerationContractError> {
    let actual_references = normalize_references(
        actual
            .iter()
            .map(GenerationArtifactContentV1::reference)
            .collect(),
    )?;
    let mut actual_by_coordinate = actual_references
        .into_iter()
        .map(|reference| (reference.coordinate, reference.digest))
        .collect::<BTreeMap<_, _>>();
    for reference in expected {
        let Some(actual_digest) = actual_by_coordinate.remove(&reference.coordinate) else {
            return Err(GenerationContractError::new(
                GenerationContractErrorKind::ArtifactMissing,
                &reference.coordinate,
            ));
        };
        if actual_digest != reference.digest {
            return Err(GenerationContractError::mismatch(
                GenerationContractErrorKind::ArtifactDigestMismatch,
                &reference.coordinate,
                &reference.digest,
                actual_digest,
            ));
        }
    }
    if let Some((coordinate, _)) = actual_by_coordinate.into_iter().next() {
        return Err(GenerationContractError::new(
            GenerationContractErrorKind::UnexpectedArtifact,
            coordinate,
        ));
    }
    Ok(())
}

fn verify_digest(
    coordinate: &str,
    expected_digest: &str,
    bytes: &[u8],
) -> Result<(), GenerationContractError> {
    let actual_digest = compute_generation_artifact_digest_v1(bytes);
    if expected_digest != actual_digest {
        return Err(GenerationContractError::mismatch(
            GenerationContractErrorKind::ArtifactDigestMismatch,
            coordinate,
            expected_digest,
            actual_digest,
        ));
    }
    Ok(())
}
