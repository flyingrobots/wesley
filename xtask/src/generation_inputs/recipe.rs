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
    #[serde(default, deserialize_with = "present")]
    type_root: Option<String>,
    #[serde(default, deserialize_with = "present")]
    template_out: Option<String>,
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
    Toml,
    Rust,
    Typescript,
    LeBinaryRust,
    LeBinaryTypescript,
}

impl Target {
    pub(super) const fn command(self) -> &'static str {
        match self {
            Self::Toml => "toml",
            Self::Rust => "rust",
            Self::Typescript => "typescript",
            Self::LeBinaryRust => "le-binary-rust",
            Self::LeBinaryTypescript => "le-binary-typescript",
        }
    }

    // Pass these options explicitly and compare against omitted native defaults in tests.
    const fn default_import(self) -> Option<&'static str> {
        match self {
            Self::Rust | Self::Typescript | Self::Toml => None,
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
        recipe.check_profile()?;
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
        if let Some((root, template)) = self.toml() {
            return json!({"typeRoot":root, "out":self.out, "templateOut":template});
        }
        json!({"codecImport": self.codec_import(), "out": self.out, "metadataOut": self.metadata_out})
    }

    fn check_profile(&self) -> Result<(), Error> {
        match (&self.target, self.type_root.as_deref(), self.template_out.as_deref()) {
            (Target::Toml, Some(root), Some(template))
                if self.metadata_out.is_none() && self.codec_import.is_none()
                    && !root.is_empty() && root.len() <= 238
                    && root.bytes().enumerate().all(|(i,b)|
                        b == b'_' || b.is_ascii_alphabetic() || i != 0 && b.is_ascii_digit())
                    && self.out == format!("{root}.toml.schema.json")
                    && template == format!("{root}.template.toml") => Ok(()),
            (Target::Toml, _, _) => Err(Error::Usage(
                "expected TOML typeRoot and matching schema and template names without native options".into(),
            )),
            (_, None, None) => Ok(()),
            _ => Err(Error::Usage("TOML options require the toml target".into())),
        }
    }

    pub(super) fn toml(&self) -> Option<(&str, &str)> {
        self.type_root.as_deref().zip(self.template_out.as_deref())
    }

    #[cfg(unix)]
    pub(super) fn products(&self) -> impl Iterator<Item = &String> {
        std::iter::once(&self.out)
            .chain(self.metadata_out.iter())
            .chain(self.template_out.iter())
    }

    // Logical paths are never used as physical paths for the four legacy targets.
    // For TOML only, check_profile fixes both names to the selected type.
    pub(super) fn primary_path(&self) -> String {
        if self.toml().is_some() {
            format!("bundle/{}", self.out)
        } else {
            "product".into()
        }
    }

    #[cfg(unix)]
    pub(super) fn template_path(&self) -> Option<String> {
        self.template_out
            .as_ref()
            .map(|name| format!("bundle/{name}"))
    }
}
