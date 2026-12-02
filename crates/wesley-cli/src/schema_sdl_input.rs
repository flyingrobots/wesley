//! SDL text the CLI has read, paired with the path that produced it.

use std::path::PathBuf;

/// One schema (or schema-revision) input for commands that compare or lower SDL.
pub(crate) struct SchemaSdlInput {
    pub(crate) path: PathBuf,
    pub(crate) sdl: String,
}
