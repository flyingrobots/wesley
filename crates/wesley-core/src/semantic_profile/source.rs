//! Source evidence for profiles whose input cannot be reconstructed from L1.

use super::{SemanticLoweringError, SemanticProfile, finish};
use crate::{DirectiveDefinition, SemanticIrV1, WesleyError, adapters::apollo::profile_source};

/// Syntactic site of a source declaration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DeclarationKind {
    /// Named type definition.
    Type,
    /// Extension of a named type.
    Extension,
    /// Object, interface or input field.
    Field,
    /// Enum member.
    EnumValue,
    /// Directive definition.
    Directive,
    /// Another site, including schema and argument directives.
    Other,
}

/// One directive before arguments become a map or values lose literal kinds.
#[derive(Debug)]
#[non_exhaustive]
pub struct SourceDirective {
    /// Name without the leading at sign.
    pub name: String,
    /// Arguments in source order. Only string literals have a decoded string.
    pub arguments: Vec<(String, Option<String>)>,
}

/// A syntactic site. Offsets and application order are independent of shape hashes.
#[derive(Debug)]
#[non_exhaustive]
pub struct SourceDeclaration {
    /// GraphQL coordinate, including `Type.field(arg:)` or `@directive(arg:)`
    /// for annotated arguments, or the enclosing definition for unnamed sites.
    pub coordinate: String,
    /// UTF-8 offset of the name, or start of an unnamed site.
    pub offset: usize,
    /// Syntactic role of this occurrence.
    pub kind: DeclarationKind,
    /// Type name written on a field, excluding list and nullability wrappers.
    pub field_type: Option<String>,
    /// Applications directly on this site, in source order.
    pub directives: Vec<SourceDirective>,
}

/// A single parsed input for source inspection followed by semantic lowering.
///
/// Holds the syntax tree and declaration metadata in memory. The source view
/// cannot be used as a replacement for the compiler's validated shape.
pub struct ProfileSource {
    parsed: profile_source::Parsed,
}

impl ProfileSource {
    /// Parses up to 256 KiB of SDL with names of at most 256 bytes.
    /// Allocates in proportion to the bounded document. Performs no I/O.
    ///
    /// # Errors
    ///
    /// Reports invalid syntax, size limits or malformed directive definitions.
    pub fn parse(sdl: &str) -> Result<Self, WesleyError> {
        Ok(Self {
            parsed: profile_source::parse(sdl)?,
        })
    }

    /// Type and member occurrences, directive definitions, and other annotated sites.
    pub fn declarations(&self) -> &[SourceDeclaration] {
        &self.parsed.declarations
    }

    /// Directive signatures, available before any application is interpreted.
    pub fn directive_definition(&self, name: &str) -> Option<&DirectiveDefinition> {
        self.parsed.definitions.get(name)
    }

    /// Lowers the same document without reparsing, then runs the profile once.
    /// Allocates the ordinary shape and model in memory without file access.
    ///
    /// # Errors
    ///
    /// Propagates shape, semantic and envelope validation failures.
    pub fn lower<P: SemanticProfile>(
        &self,
        profile: &P,
    ) -> Result<SemanticIrV1<P::Model>, SemanticLoweringError<P::Error>> {
        let (shape, applications) = self.parsed.lower()?;
        finish(shape, &applications, profile)
    }
}
