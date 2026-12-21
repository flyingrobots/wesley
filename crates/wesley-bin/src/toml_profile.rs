//! Opt-in TOML contract lowering.

use wesley_core::WesleyError;

/// An admitted TOML semantic envelope.
#[derive(Debug, serde::Serialize)]
pub struct TomlContract(());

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
    /// Ordinary SDL parsing or structural lowering failed.
    Shape(WesleyError),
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

/// Compiles the named TOML root in memory without writing files.
///
/// # Errors
///
/// The profile is unavailable at the WT01 test checkpoint.
pub fn lower_toml_schema_sdl(_sdl: &str, _root: &str) -> Result<TomlContract, TomlError> {
    Err(TomlError::Shape(WesleyError::LoweringError {
        area: "TOML profile".to_owned(),
        message: "TOML lowering is not implemented".to_owned(),
    }))
}
