//! CLI error surface: usage, I/O, and core errors attributed to an input path.

use std::path::{Path, PathBuf};
use wesley_bin::TomlError;
use wesley_core::{ProjectManifestError, WesleyError};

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
    Toml {
        path: PathBuf,
        error: Box<TomlError>,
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

pub(crate) fn at_toml_path(path: &Path, error: TomlError) -> CliError {
    match error {
        TomlError::Shape(source) => at_input_path(path, source),
        other => CliError::Toml {
            path: path.to_path_buf(),
            error: Box::new(other),
        },
    }
}

impl CliError {
    pub(crate) fn usage(message: impl Into<String>) -> Self {
        Self::Usage(message.into())
    }

    pub(crate) fn code(&self) -> &'static str {
        match self {
            Self::Usage(_) => "command.usage",
            Self::Io { .. } => "file.access",
            Self::Core(_) | Self::AtInputPath { .. } | Self::Toml { .. } => "compiler.invalid",
            Self::Config(_) => "config.invalid",
            Self::Git(_) => "git.failed",
            Self::Json(_) => "output.serialization",
            Self::JsonInput { .. } => "input.invalid_json",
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
            Self::Toml { path, error } => {
                write!(formatter, "{}: ", path.display())?;
                match error.as_ref() {
                    // A wire override is an arbitrary string literal. Both
                    // declaration sites identify the collision without it.
                    TomlError::Collision { first, second, .. } => write!(
                        formatter,
                        "{second}: duplicate wire name, first declared at {first}"
                    ),
                    other => other.fmt(formatter),
                }
            }
            Self::AtInputPath { path, error } => match error {
                WesleyError::ParseError {
                    message,
                    line: Some(line),
                    column: Some(column),
                } => write!(formatter, "{}:{line}:{column}: {message}", path.display()),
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
