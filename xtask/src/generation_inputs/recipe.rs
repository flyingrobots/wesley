//! The closed native recipe profile. Paths in a recipe are logical names.

use crate::Error;
use serde::{Deserialize, Deserializer};
use serde_json::{Value, json};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Recipe {
    pub(super) root: String,
    pub(super) documents: Vec<Document>,
    pub(super) target: Target,
    pub(super) out: String,
    #[serde(default, deserialize_with = "present")]
    pub(super) metadata_out: Option<String>,
    #[serde(default, deserialize_with = "present")]
    codec_import: Option<String>,
}

// Omission selects a default. Explicit null is outside this profile.
fn present<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    String::deserialize(deserializer).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Document {
    pub(super) path: String,
    pub(super) imports: Vec<String>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Target {
    Rust,
    Typescript,
    LeBinaryRust,
    LeBinaryTypescript,
}

impl Target {
    pub(super) const fn command(self) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::Typescript => "typescript",
            Self::LeBinaryRust => "le-binary-rust",
            Self::LeBinaryTypescript => "le-binary-typescript",
        }
    }

    // Pass these options explicitly and compare against omitted native defaults in tests.
    const fn default_import(self) -> Option<&'static str> {
        match self {
            Self::Rust | Self::Typescript => None,
            Self::LeBinaryRust => Some("crate::codec"),
            Self::LeBinaryTypescript => Some("../../codec.js"),
        }
    }
}

pub(super) fn logical(path: &str) -> Result<(), Error> {
    if path.len() > 1024
        || path.contains(['\\', ':'])
        || path.chars().any(char::is_control)
        || path
            .split('/')
            .any(|part| matches!(part, "" | "." | "..") || part.ends_with([' ', '.']))
    {
        return Err(Error::Usage("unsafe logical path".into()));
    }
    Ok(())
}

impl Recipe {
    pub(super) fn parse(bytes: &[u8]) -> Result<Self, Error> {
        let recipe: Self = serde_json::from_slice(bytes)
            .map_err(|error| Error::Usage(format!("invalid recipe: {error}")))?;
        // A derived struct also accepts positional arrays. Check the JSON shape
        // separately after typed decoding has rejected duplicate object keys.
        let shape: Value = serde_json::from_slice(bytes)
            .map_err(|error| Error::Usage(format!("invalid recipe: {error}")))?;
        if !shape
            .get("documents")
            .and_then(Value::as_array)
            .is_some_and(|docs| docs.iter().all(Value::is_object))
        {
            return Err(Error::Usage(
                "expected object for recipe and each document".into(),
            ));
        }
        // Serde also accepts a unit variant tagged as {"variant": null}.
        if !shape.get("target").is_some_and(Value::is_string) {
            return Err(Error::Usage("expected string for target".into()));
        }
        logical(&recipe.root)?;
        logical(&recipe.out)?;
        if let Some(path) = &recipe.metadata_out {
            logical(path)?;
            let metadata = path.to_lowercase();
            let product = recipe.out.to_lowercase();
            if product == metadata
                || product.starts_with(&format!("{metadata}/"))
                || metadata.starts_with(&format!("{product}/"))
            {
                return Err(Error::Usage("duplicate destination".into()));
            }
        }
        if recipe.codec_import.as_ref().is_some_and(|value| {
            recipe.target.default_import().is_none()
                || value.is_empty()
                || value.len() > 1024
                || value.starts_with(['/', '-'])
                || value.contains(['\\', '\'', '"', '`'])
                || value.contains(":/")
                || value.chars().any(char::is_control)
        }) {
            return Err(Error::Usage("invalid codecImport for native target".into()));
        }
        Ok(recipe)
    }

    pub(super) fn codec_import(&self) -> Option<&str> {
        self.codec_import
            .as_deref()
            .or(self.target.default_import())
    }

    pub(super) fn options(&self) -> Value {
        json!({"codecImport": self.codec_import(), "out": self.out, "metadataOut": self.metadata_out})
    }
}
