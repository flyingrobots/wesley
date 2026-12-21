//! Domain-free Wesley project manifest parsing and validation.
//!
//! The manifest names GraphQL source files, generic output/evidence locations,
//! and extension target metadata. It intentionally does not assign database,
//! runtime, renderer, or product semantics to those targets.

mod parse;
mod path_matching;
mod selection;
mod validation;

use parse::parse_manifest_value;
use path_matching::normalize_path;

pub use selection::select_changed_schema_paths;
pub use validation::validate_project_manifest;

/// Supported Wesley project manifest API version.
pub const PROJECT_MANIFEST_API_VERSION: &str = "wesley.project-manifest/v1";

/// Domain-free project manifest for Wesley compiler and evidence workflows.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ProjectManifest {
    /// Manifest API version.
    #[serde(default = "default_api_version")]
    pub api_version: String,
    /// GraphQL schema paths, optionally with per-schema rebuild globs.
    #[serde(default)]
    pub schema_paths: Vec<SchemaPathConfig>,
    /// Directory used for generated Wesley evidence bundles.
    #[serde(default = "default_bundle_dir")]
    pub bundle_dir: String,
    /// Global file globs that force every schema set to rebuild.
    #[serde(default)]
    pub rebuild_on_globs: Vec<String>,
    /// Preferred PR comment update behavior for automation.
    #[serde(default)]
    pub comment_mode: CommentMode,
    /// Optional dashboard artifact settings.
    #[serde(default)]
    pub dashboard: DashboardConfig,
    /// Selected extension targets. Target-specific semantics belong to modules.
    #[serde(default)]
    pub targets: Vec<ManifestTargetConfig>,
}

impl ProjectManifest {
    /// Returns schema paths with stable ids, rebuild globs, and resolved targets.
    pub fn resolved_schema_paths(&self) -> Vec<ResolvedSchemaPath> {
        let default_targets = self
            .targets
            .iter()
            .filter(|target| target.is_default)
            .map(|target| target.name.clone())
            .collect::<Vec<_>>();
        self.schema_paths
            .iter()
            .enumerate()
            .map(|(index, entry)| entry.resolve(index, &default_targets))
            .collect()
    }
}

/// Schema path entry, either compact string form or object form.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SchemaPathConfig {
    /// Compact schema path form.
    Path(String),
    /// Detailed schema path form.
    Detailed(DetailedSchemaPathConfig),
}

/// Detailed schema path form with a stable id, rebuild globs, and target bindings.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DetailedSchemaPathConfig {
    /// Stable schema set id.
    #[serde(default)]
    pub id: Option<String>,
    /// GraphQL SDL path.
    pub path: String,
    /// File globs that rebuild this schema set.
    #[serde(default)]
    pub rebuild_on_globs: Vec<String>,
    /// Optional explicit target names bound to this schema.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub targets: Option<Vec<String>>,
}

impl SchemaPathConfig {
    fn resolve(&self, index: usize, default_targets: &[String]) -> ResolvedSchemaPath {
        match self {
            Self::Path(path) => ResolvedSchemaPath {
                id: slug_from_path(path, index),
                path: path.clone(),
                rebuild_on_globs: Vec::new(),
                targets: default_targets.to_vec(),
            },
            Self::Detailed(DetailedSchemaPathConfig {
                id,
                path,
                rebuild_on_globs,
                targets,
            }) => ResolvedSchemaPath {
                id: id.clone().unwrap_or_else(|| slug_from_path(path, index)),
                path: path.clone(),
                rebuild_on_globs: rebuild_on_globs.clone(),
                targets: targets.clone().unwrap_or_else(|| default_targets.to_vec()),
            },
        }
    }
}

/// Normalized schema path used for validation and changed-file selection.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedSchemaPath {
    /// Stable schema set id.
    pub id: String,
    /// GraphQL SDL path.
    pub path: String,
    /// File globs that rebuild this schema set.
    pub rebuild_on_globs: Vec<String>,
    /// Resolved target names bound to this schema in declared order.
    pub targets: Vec<String>,
}

/// Schema selected by changed-file analysis.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectedSchemaPath {
    /// Stable schema set id.
    pub id: String,
    /// GraphQL SDL path.
    pub path: String,
    /// Bundle directory for this schema set.
    pub bundle_dir: String,
    /// Why this schema set was selected.
    pub reason: String,
}

/// PR comment update behavior for Wesley automation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CommentMode {
    /// Update the existing bot comment when possible.
    #[default]
    Update,
    /// Append a new comment for each run.
    Append,
    /// Do not write PR comments.
    Silent,
}

impl CommentMode {
    /// Stable manifest string for this mode.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Update => "update",
            Self::Append => "append",
            Self::Silent => "silent",
        }
    }
}

/// Optional dashboard artifact settings.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DashboardConfig {
    /// Whether to emit dashboard artifacts.
    #[serde(default)]
    pub enabled: bool,
    /// Dashboard artifact path.
    #[serde(default)]
    pub artifact_path: Option<String>,
}

/// Domain-free extension target selection.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ManifestTargetConfig {
    /// Stable target name.
    pub name: String,
    /// Optional external module identity that owns target semantics.
    #[serde(default)]
    pub module: Option<String>,
    /// Optional manifest-relative path to a `wesley.target-descriptor/v1` file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub descriptor: Option<String>,
    /// Whether this target is selected when no explicit target is requested.
    #[serde(default, rename = "default")]
    pub is_default: bool,
    /// Optional output directory for this target.
    #[serde(default)]
    pub output_dir: Option<String>,
    /// Generic mutually-exclusive target group.
    #[serde(default)]
    pub exclusive_group: Option<String>,
    /// Target names that cannot be selected with this target.
    #[serde(default)]
    pub conflicts_with: Vec<String>,
}

/// Parse or validation error for a Wesley project manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectManifestError {
    /// The manifest could not be parsed as JSON or YAML.
    Parse(String),
    /// The manifest API version is unsupported.
    UnsupportedApiVersion(String),
    /// The manifest shape parsed but failed validation.
    Validation(Vec<String>),
}

impl std::fmt::Display for ProjectManifestError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Parse(message) => write!(formatter, "manifest parse error: {message}"),
            Self::UnsupportedApiVersion(version) => write!(
                formatter,
                "unsupported manifest apiVersion '{version}'; expected {PROJECT_MANIFEST_API_VERSION}"
            ),
            Self::Validation(diagnostics) => {
                write!(formatter, "manifest validation failed")?;
                for diagnostic in diagnostics {
                    write!(formatter, "; {diagnostic}")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for ProjectManifestError {}

/// Parse and validate a Wesley project manifest from JSON or YAML.
///
/// # Errors
///
/// Returns a parse error for malformed input, empty or multi-document YAML streams,
/// or values that do not deserialize to the manifest shape. Propagates errors from
/// [`validate_project_manifest`] after deserialization.
pub fn load_project_manifest(source: &str) -> Result<ProjectManifest, ProjectManifestError> {
    let value = parse_manifest_value(source)?;
    let manifest = serde_json::from_value::<ProjectManifest>(value)
        .map_err(|source| ProjectManifestError::Parse(source.to_string()))?;
    validate_project_manifest(&manifest)?;
    Ok(manifest)
}

fn default_api_version() -> String {
    PROJECT_MANIFEST_API_VERSION.to_owned()
}

fn default_bundle_dir() -> String {
    ".wesley-cache".to_owned()
}

fn slug_from_path(path: &str, index: usize) -> String {
    let mut slug = normalize_path(path)
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>();
    while slug.contains("--") {
        slug = slug.replace("--", "-");
    }
    let slug = slug.trim_matches('-').to_owned();
    if slug.is_empty() {
        format!("schema-{index}")
    } else {
        slug
    }
}
