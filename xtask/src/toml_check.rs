//! Explicit structural association for a reviewed local schema and TOML file.
//! Token and calendar semantics are outside this structural projection.
use crate::Error;
use serde_json::Value;
use std::{ffi::OsString, fs::File, io::Read};

fn text(path: &OsString) -> Result<String, Error> {
    let mut contents = String::new();
    File::open(path)
        .and_then(|file| file.take(4_194_305).read_to_string(&mut contents))
        .map_err(|source| Error::with_source(format!("cannot read {path:?}"), source))?;
    if contents.len() > 4_194_304 {
        return Err(Error::Usage(format!("{path:?} exceeds 4 MiB")));
    }
    Ok(contents)
}

pub(super) fn run(args: &[OsString]) -> Result<(), Error> {
    let [schema_path, template_path] = args else {
        return Err(Error::Usage("expected toml-check SCHEMA TEMPLATE".into()));
    };
    let schema: Value = serde_json::from_str(&text(schema_path)?)
        .map_err(|e| Error::with_source("invalid JSON Schema file", e))?;
    if schema.get("$schema").and_then(Value::as_str)
        != Some("https://json-schema.org/draft/2020-12/schema")
    {
        return Err(Error::Usage("expected a draft 2020-12 schema".into()));
    }
    let validator = jsonschema::draft202012::new(&schema).map_err(|e| {
        Error::Usage(format!(
            "invalid draft 2020-12 schema at {}",
            e.instance_path()
        ))
    })?;
    let instance: Value = toml::from_str(&text(template_path)?)
        .map_err(|e| Error::Usage(format!("invalid TOML at byte range {:?}", e.span())))?;
    validator
        .validate(&instance)
        .map_err(|error| Error::CheckFailed {
            check: "TOML structure".into(),
            failures: vec![format!(
                "{} violates {}",
                error.instance_path(),
                error.schema_path()
            )],
        })
}
