//! Render refusals without exposing unrelated schema text.

use std::{error::Error, fmt};

use super::{Problem, Site, TomlError};

impl fmt::Display for Site {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{} {}", self.line, self.column, self.coordinate)
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::AmbiguousRoot => "multiple root declarations",
            Self::RootKind => "expected an object or input object root",
            Self::Cycle => "recursive table reference",
            Self::Depth => "table nesting exceeds 32 levels",
            Self::Expansion => "more than 4096 fields after expansion",
            Self::Arguments => "field arguments are unsupported",
            Self::Default => "input defaults are unsupported",
            Self::NullableElement => "list elements must be non-null",
            Self::NestedList => "nested lists are unsupported",
            Self::UnsupportedType => "type has no TOML v1 mapping",
            Self::InvalidOverride => {
                "expected one @wes_toml string with a bare field key or enum value"
            }
            Self::InvalidDefinition => "incompatible @wes_toml definition",
        })
    }
}

impl fmt::Display for TomlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Shape(error) => error.fmt(f),
            Self::Envelope(error) => error.fmt(f),
            Self::Profile => f.write_str("incompatible TOML profile metadata"),
            Self::SourceLimit => f.write_str("TOML source exceeds 1 MiB"),
            Self::OutputLimit => f.write_str("TOML product exceeds 4 MiB"),
            Self::RootTooLong => f.write_str("root name exceeds 256 bytes"),
            Self::MissingRoot(root) => write!(f, "no type definition named {root:?}"),
            Self::Rejected { site, problem } => write!(f, "{site}: {problem}"),
            Self::Collision {
                wire,
                first,
                second,
            } => write!(
                f,
                "{second}: duplicate wire name {wire:?}, first declared at {first}"
            ),
        }
    }
}

impl Error for TomlError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Shape(error) => Some(error),
            Self::Envelope(error) => Some(error),
            _ => None,
        }
    }
}
