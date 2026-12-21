//! Explicit structural association for a reviewed local schema and TOML file.
//! Token and calendar semantics are outside this structural projection.
use crate::Error;
use jsonschema::{ValidationError, error::ValidationErrorKind};
use serde_json::Value;
use std::{ffi::OsString, fmt, fs::File, io::Read};

#[derive(Debug)]
pub(super) enum InputError {
    Template(OsString, toml::de::Error),
    Schema(OsString, ValidationError<'static>),
}

impl std::error::Error for InputError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Template(_, error) => Some(error),
            Self::Schema(_, error) => Some(error),
        }
    }
}

// A schema location or filename can be long and contain line breaks.
fn bounded(text: &str) -> String {
    let mut result = String::new();
    for ch in text.chars().flat_map(char::escape_debug) {
        if result.len() >= 192 {
            result.push_str("...");
            break;
        }
        result.push(ch);
    }
    result
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Template(path, error) => {
                write!(f, "{}: invalid TOML", bounded(&path.to_string_lossy()))?;
                if let Some(span) = error.span() {
                    write!(f, " at bytes {}..{}", span.start, span.end)?;
                }
                // Display on the parser error includes the input line.
                write!(f, ": {}", bounded(error.message()))
            }
            Self::Schema(path, error) => {
                write!(
                    f,
                    "{}: invalid draft 2020-12 schema",
                    bounded(&path.to_string_lossy())
                )?;
                let location = error.instance_path().as_str();
                if !location.is_empty() {
                    write!(f, " at {}", bounded(location))?;
                }
                f.write_str(": ")?;
                schema_reason(f, error)
            }
        }
    }
}

fn schema_reason(f: &mut fmt::Formatter<'_>, error: &ValidationError<'_>) -> fmt::Result {
    // Even the masked renderer delegates reference errors to the resolver,
    // which can echo the complete URI. Only render safe meta-schema checks.
    match error.kind() {
        ValidationErrorKind::Referencing(_) => {
            f.write_str("cannot resolve the schema reference, check its target")
        }
        ValidationErrorKind::AnyOf { .. } if error.instance_path().as_str().ends_with("/type") => {
            f.write_str("expected a JSON type name or a nonempty array of unique type names")
        }
        ValidationErrorKind::Type { .. }
        | ValidationErrorKind::MinItems { .. }
        | ValidationErrorKind::UniqueItems
        | ValidationErrorKind::Minimum { .. }
        | ValidationErrorKind::Format { .. } => {
            write!(f, "{}", error.masked_with("the keyword value"))
        }
        _ => write!(
            f,
            "check the {} constraint for this keyword",
            bounded(error.kind().keyword())
        ),
    }
}

fn text(path: &OsString) -> Result<String, Error> {
    let mut contents = String::new();
    File::open(path)
        .and_then(|file| file.take(4_194_305).read_to_string(&mut contents))
        .map_err(|source| {
            Error::with_source(
                format!("cannot read {}", bounded(&path.to_string_lossy())),
                source,
            )
        })?;
    if contents.len() > 4_194_304 {
        return Err(Error::Usage(format!(
            "{} exceeds 4 MiB",
            bounded(&path.to_string_lossy())
        )));
    }
    Ok(contents)
}

pub(super) fn run(args: &[OsString]) -> Result<(), Error> {
    let [schema_path, template_path] = args else {
        return Err(Error::Usage("expected toml-check SCHEMA TEMPLATE".into()));
    };
    let schema: Value = serde_json::from_str(&text(schema_path)?).map_err(|e| {
        Error::with_source(
            format!(
                "{}: invalid JSON Schema file",
                bounded(&schema_path.to_string_lossy())
            ),
            e,
        )
    })?;
    if schema.get("$schema").and_then(Value::as_str)
        != Some("https://json-schema.org/draft/2020-12/schema")
    {
        return Err(Error::Usage(format!(
            "{}: expected a draft 2020-12 schema",
            bounded(&schema_path.to_string_lossy())
        )));
    }
    let validator = jsonschema::draft202012::new(&schema)
        .map_err(|e| Error::TomlInput(Box::new(InputError::Schema(schema_path.clone(), e))))?;
    let instance: Value = toml::from_str(&text(template_path)?)
        .map_err(|e| Error::TomlInput(Box::new(InputError::Template(template_path.clone(), e))))?;
    validator
        .validate(&instance)
        .map_err(|error| Error::CheckFailed {
            check: "TOML structure".into(),
            failures: vec![format!(
                "{}: {} violates {}",
                bounded(&template_path.to_string_lossy()),
                bounded(error.instance_path().as_str()),
                bounded(error.schema_path().as_str())
            )],
        })
}
