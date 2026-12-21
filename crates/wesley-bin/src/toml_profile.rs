//! Opt-in TOML contract lowering.

use wesley_core::{
    ProfileSource, SemanticIrV1, SemanticLoweringError, SemanticProfile, SemanticProfileId,
    SemanticShapeError, WesleyError, WesleyIR,
};

mod declarations;
mod diagnostics;
mod model;

use declarations::Names;

/// An admitted TOML semantic envelope.
#[derive(Debug, serde::Serialize)]
#[serde(transparent)]
pub struct TomlContract(SemanticIrV1<model::Model>);

/// The name and one-based position of a declaration in the original SDL.
#[derive(Debug, PartialEq, Eq)]
pub struct Site {
    /// GraphQL coordinate.
    pub coordinate: String,
    /// Line of the name.
    pub line: u32,
    /// Unicode scalar column of the name.
    pub column: u32,
}

/// Why the version-one profile cannot represent a declaration.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Problem {
    /// The root is defined more than once.
    AmbiguousRoot,
    /// The root is neither an object nor an input object.
    RootKind,
    /// A reference returns to an ancestor.
    Cycle,
    /// A table nests more than 32 levels deep.
    Depth,
    /// More than 4096 fields would be expanded.
    Expansion,
    /// A field has arguments.
    Arguments,
    /// An input field supplies a default.
    Default,
    /// A list element can be null.
    NullableElement,
    /// A list contains another list.
    NestedList,
    /// No mapping exists for the named type.
    UnsupportedType,
    /// A wire override violates the profile.
    InvalidOverride,
    /// The profile directive declaration has an incompatible signature.
    InvalidDefinition,
}

/// A refusal before producing any contract.
#[derive(Debug, PartialEq)]
#[non_exhaustive]
pub enum TomlError {
    /// The bundle input exceeds 1 MiB.
    SourceLimit,
    /// A rendered product exceeds 4 MiB.
    OutputLimit,
    /// Ordinary SDL parsing or structural lowering failed.
    Shape(WesleyError),
    /// The lowered shape violated the semantic envelope version contract.
    Envelope(SemanticShapeError),
    /// Profile metadata was unavailable or incompatible.
    Profile,
    /// A requested root exceeds the source name limit.
    RootTooLong,
    /// No declaration matches the exact root.
    MissingRoot(String),
    /// A declaration violates the profile.
    Rejected {
        /// Where the violation occurs.
        site: Site,
        /// Why the declaration is invalid.
        problem: Problem,
    },
    /// Two declarations in one scope have the same wire spelling.
    Collision {
        /// Duplicate table key or enum value.
        wire: String,
        /// Original declaration.
        first: Site,
        /// Conflicting declaration.
        second: Site,
    },
}

struct Profile<'a> {
    identity: SemanticProfileId,
    root: &'a str,
    names: Names<'a>,
}

impl SemanticProfile for Profile<'_> {
    type Model = model::Model;
    type Error = TomlError;

    fn identity(&self) -> &SemanticProfileId {
        &self.identity
    }

    fn normalize(&self, ir: &WesleyIR) -> Result<Self::Model, Self::Error> {
        model::project(ir, self.root, &self.names)
    }
}

/// Compiles the named root to a serializable `wesley.toml/v1` semantic envelope.
///
/// Allocates in proportion to the bounded SDL and its reachable declarations.
/// Performs no I/O. Ordinary GraphQL lowering remains independent of this profile.
///
/// # Errors
///
/// Refuses malformed SDL, invalid annotations, ambiguous names and unsupported
/// shapes. Rejects more than 32 table levels or 4096 expanded fields.
///
/// # Examples
///
/// ```
/// let result = wesley_bin::lower_toml_schema_sdl("type Root { treeDigest: String! }", "Root")?;
/// let envelope = serde_json::to_value(result)?;
/// assert_eq!(envelope.pointer("/model/tables/Root/tree_digest/field"),
///            Some(&serde_json::json!("treeDigest")));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn lower_toml_schema_sdl(sdl: &str, root: &str) -> Result<TomlContract, TomlError> {
    if root.len() > 256 {
        return Err(TomlError::RootTooLong);
    }
    let parsed = ProfileSource::parse(sdl).map_err(TomlError::Shape)?;
    let profile = Profile {
        root,
        identity: "wesley.toml/v1"
            .to_owned()
            .try_into()
            .map_err(|_| TomlError::Profile)?,
        names: Names::check(sdl, &parsed, root)?,
    };
    parsed
        .lower(&profile)
        .map(TomlContract)
        .map_err(|error| match error {
            SemanticLoweringError::Shape(error) => TomlError::Shape(error),
            SemanticLoweringError::Profile { source, .. } => source,
            SemanticLoweringError::ShapeContract(error) => TomlError::Envelope(error),
            _ => TomlError::Profile,
        })
}

/// Two UTF-8 products and the registry hash of their lowered schema.
pub struct TomlBundle {
    /// Closed JSON Schema draft 2020-12, ending in LF.
    pub schema: String,
    /// A commented TOML example, ending in LF.
    pub starter: String,
    /// Registry identity of the structural IR, independent of wire rendering.
    pub registry_hash: String,
}

/// Emit a schema and starter from one admitted TOML root, without I/O.
///
/// Allocates in proportion to the bounded SDL and rendered output.
///
/// # Errors
///
/// Refuses SDL over 1 MiB, any lowering failure and products over 4 MiB each.
///
/// # Examples
///
/// ```
/// let bundle = wesley_bin::emit_toml("input Config { enabled: Boolean! }", "Config")?;
/// assert!(bundle.starter.ends_with("enabled = false\n"));
/// # Ok::<(), wesley_bin::TomlError>(())
/// ```
pub fn emit_toml(sdl: &str, root: &str) -> Result<TomlBundle, TomlError> {
    if sdl.len() > 1_048_576 {
        return Err(TomlError::SourceLimit);
    }
    let contract = lower_toml_schema_sdl(sdl, root)?;
    let profile = "wesley.toml/v1"
        .to_owned()
        .try_into()
        .map_err(|_| TomlError::Profile)?;
    let model = contract
        .0
        .model_for(&profile)
        .map_err(|_| TomlError::Profile)?;
    let shape = contract.0.shape_ir();
    Ok(TomlBundle {
        schema: model.schema()?,
        starter: model.starter(shape)?,
        registry_hash: wesley_core::compute_registry_hash(shape).map_err(|_| TomlError::Profile)?,
    })
}
