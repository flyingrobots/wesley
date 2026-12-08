//! SDL text the CLI has read, paired with the path that produced it.

use crate::error::CliError;
use crate::parley::Output;
use crate::read_file;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

const STDIN_PATH: &str = "-";
const STDIN_DISPLAY_PATH: &str = "<stdin>";

/// One schema (or schema-revision) input for commands that compare or lower SDL.
pub(crate) struct SchemaSdlInput {
    pub(crate) path: PathBuf,
    pub(crate) sdl: String,
}

/// Reads schema SDL from stdin when `schema_path` is `-`, or from the filesystem otherwise.
pub(crate) fn read_schema_input(
    output: &mut Output,
    schema_path: &Path,
) -> Result<SchemaSdlInput, CliError> {
    if schema_path == Path::new(STDIN_PATH) {
        let display_path = Path::new(STDIN_DISPLAY_PATH);
        let mut sdl = String::new();
        let result = io::stdin()
            .lock()
            .read_to_string(&mut sdl)
            .map_err(|source| CliError::Io {
                label: "schema".to_string(),
                path: display_path.to_path_buf(),
                source: source.to_string(),
            })
            .and_then(|_| {
                if sdl.trim().is_empty() {
                    Err(CliError::Io {
                        label: "schema".to_string(),
                        path: display_path.to_path_buf(),
                        source: "schema input on stdin is empty".to_string(),
                    })
                } else {
                    Ok(sdl)
                }
            });
        output.input(display_path, "schema", &result)?;
        return result.map(|sdl| SchemaSdlInput {
            path: display_path.to_path_buf(),
            sdl,
        });
    }

    let sdl = read_file(output, schema_path, "schema")?;
    Ok(SchemaSdlInput {
        path: schema_path.to_path_buf(),
        sdl,
    })
}
