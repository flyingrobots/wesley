//! CLI error surface: usage, I/O, and core errors attributed to an input path.

use std::path::{Path, PathBuf};
use wesley_core::{ProjectManifestError, WesleyError};

const EXIT_FAILURE: u8 = 1;
const EXIT_USAGE: u8 = 2;

#[derive(Debug)]
pub(crate) enum CliError {
    Usage(String),
    Io {
        label: String,
        path: PathBuf,
        source: String,
    },
    Core(WesleyError),
    /// A core error tied to an SDL input path the CLI read (schema or operation).
    AtInputPath {
        path: PathBuf,
        error: WesleyError,
    },
    Config(ProjectManifestError),
    Git(String),
    Json(String),
    JsonInput {
        label: String,
        path: PathBuf,
        source: String,
    },
}

pub(crate) fn at_input_path(path: &Path, error: WesleyError) -> CliError {
    CliError::AtInputPath {
        path: path.to_path_buf(),
        error,
    }
}

impl CliError {
    pub(crate) fn usage(message: impl Into<String>) -> Self {
        Self::Usage(message.into())
    }

    pub(crate) fn exit_code(&self) -> u8 {
        match self {
            Self::Usage(_) => EXIT_USAGE,
            Self::Io { .. }
            | Self::Core(_)
            | Self::AtInputPath { .. }
            | Self::Config(_)
            | Self::Git(_)
            | Self::Json(_)
            | Self::JsonInput { .. } => EXIT_FAILURE,
        }
    }
}

impl std::fmt::Display for CliError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Usage(message) => {
                writeln!(formatter, "{message}")?;
                write!(formatter, "Run `wesley --help` for usage.")
            }
            Self::Io {
                label,
                path,
                source,
            } => write!(
                formatter,
                "failed to access {label} `{}`: {source}",
                path.display()
            ),
            Self::Core(error) => write!(formatter, "{error}"),
            Self::AtInputPath { path, error } => match error {
                WesleyError::ParseError {
                    message,
                    line: Some(line),
                    column: Some(column),
                } => write!(
                    formatter,
                    "{}:{line}:{column}: {message}",
                    path.display()
                ),
                _ => write!(formatter, "{}: {error}", path.display()),
            },
            Self::Config(error) => write!(formatter, "{error}"),
            Self::Git(error) => write!(formatter, "git error: {error}"),
            Self::Json(error) => write!(formatter, "failed to serialize JSON output: {error}"),
            Self::JsonInput {
                label,
                path,
                source,
            } => write!(
                formatter,
                "failed to parse {label} `{}`: {source}",
                path.display()
            ),
        }
    }
}

impl From<WesleyError> for CliError {
    fn from(error: WesleyError) -> Self {
        Self::Core(error)
    }
}

impl From<ProjectManifestError> for CliError {
    fn from(error: ProjectManifestError) -> Self {
        Self::Config(error)
    }
}

impl From<serde_json::Error> for CliError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error.to_string())
    }
}
