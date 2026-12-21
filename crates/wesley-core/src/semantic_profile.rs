//! Synchronous, opt-in semantic lowering.

use std::error::Error;

use serde::Serialize;
use thiserror::Error;
use wesley_ir::{SemanticIrV1, SemanticProfileId, SemanticShapeError, WesleyIR};

mod references;
pub(crate) mod source;

use crate::adapters::apollo::lower_schema_and_directives;
use crate::{SchemaDirectiveApplication, WesleyError};

/// An owner-supplied validator and normalizer for one versioned model.
///
/// The profile receives the structurally validated shape IR and can inspect
/// directive applications on the schema itself through [`Self::normalize_schema`].
/// It owns its annotation vocabulary and rejects unsupported or invalid applications.
/// Targets consume its normalized model without interpreting those applications.
pub trait SemanticProfile {
    /// One renderer-neutral model for the profile's accepted inputs.
    type Model: Serialize;
    /// The profile's validation error, with the affected schema coordinate.
    type Error: Error + 'static;

    /// Identifies the profile and its model version on the wire.
    fn identity(&self) -> &SemanticProfileId;

    /// Resolves the consumer's semantics from one structurally lowered schema.
    ///
    /// # Errors
    ///
    /// Returns the profile's diagnostic for unsupported or invalid semantics.
    fn normalize(&self, ir: &WesleyIR) -> Result<Self::Model, Self::Error>;

    /// Resolves the consumer's semantics with applications on the schema itself.
    ///
    /// The slice carries applications from schema definitions and extensions in SDL
    /// order. The default implementation delegates to [`Self::normalize`].
    ///
    /// # Errors
    ///
    /// Returns the profile's diagnostic for unsupported or invalid semantics.
    fn normalize_schema(
        &self,
        ir: &WesleyIR,
        _schema_directives: &[SchemaDirectiveApplication],
    ) -> Result<Self::Model, Self::Error> {
        self.normalize(ir)
    }
}

/// Failure in one of the stages of semantic lowering.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum SemanticLoweringError<E: Error + 'static> {
    /// The GraphQL document could not lower to shape IR.
    #[error(transparent)]
    Shape(#[from] WesleyError),
    /// The profile rejected the structurally valid shape.
    #[error("semantic profile '{profile}': {source}")]
    Profile {
        /// Owner-defined versioned identity of the selected profile.
        profile: SemanticProfileId,
        /// Diagnostic supplied by the consumer.
        #[source]
        source: E,
    },
    /// The shape compiler produced data incompatible with its wire version.
    #[error(transparent)]
    ShapeContract(#[from] SemanticShapeError),
}

/// Lowers SDL and invokes the selected semantic profile once before producing an envelope.
///
/// The profile runs only after structural lowering succeeds. This entry point
/// performs no filesystem access, process creation, or target invocation. It
/// allocates the same shape IR as ordinary lowering, a list of schema directive
/// applications, and the model the profile creates.
///
/// # Errors
///
/// Returns a shape error, a diagnostic supplied by the selected profile, or an
/// incompatible shape-IR version. No envelope is returned on failure.
pub fn lower_schema_sdl_with_profile<P: SemanticProfile>(
    sdl: &str,
    profile: &P,
) -> Result<SemanticIrV1<P::Model>, SemanticLoweringError<P::Error>> {
    let (shape, schema_directives) = lower_schema_and_directives(sdl)?;
    finish(shape, &schema_directives, profile)
}

fn finish<P: SemanticProfile>(
    shape: WesleyIR,
    schema_directives: &[SchemaDirectiveApplication],
    profile: &P,
) -> Result<SemanticIrV1<P::Model>, SemanticLoweringError<P::Error>> {
    references::validate(&shape)?;
    let identity = profile.identity();
    let model = profile
        .normalize_schema(&shape, schema_directives)
        .map_err(|source| SemanticLoweringError::Profile {
            profile: identity.clone(),
            source,
        })?;
    Ok(SemanticIrV1::new(identity.clone(), shape, model)?)
}
