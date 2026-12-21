//! JSON and YAML manifest parsing into untyped JSON values.

use serde_json::{Map as JsonMap, Value as JsonValue};
use yaml_rust2::{Yaml, YamlLoader};

use super::ProjectManifestError;

pub(super) fn parse_manifest_value(source: &str) -> Result<JsonValue, ProjectManifestError> {
    match serde_json::from_str::<JsonValue>(source) {
        Ok(value) => Ok(value),
        Err(json_error) => {
            let documents = YamlLoader::load_from_str(source).map_err(|yaml_error| {
                ProjectManifestError::Parse(format!(
                    "not valid JSON ({json_error}); not valid YAML ({yaml_error})"
                ))
            })?;
            if documents.is_empty() {
                return Err(ProjectManifestError::Parse(
                    "YAML source contained no document".to_owned(),
                ));
            }
            if documents.len() != 1 {
                return Err(ProjectManifestError::Parse(
                    "YAML manifests must contain exactly one document".to_owned(),
                ));
            }
            yaml_to_json(&documents[0])
        }
    }
}

fn yaml_to_json(value: &Yaml) -> Result<JsonValue, ProjectManifestError> {
    match value {
        Yaml::Real(value) => value
            .parse::<f64>()
            .map(JsonValue::from)
            .map_err(|source| ProjectManifestError::Parse(source.to_string())),
        Yaml::Integer(value) => Ok(JsonValue::from(*value)),
        Yaml::String(value) => Ok(JsonValue::from(value.clone())),
        Yaml::Boolean(value) => Ok(JsonValue::from(*value)),
        Yaml::Array(values) => values
            .iter()
            .map(yaml_to_json)
            .collect::<Result<Vec<_>, _>>()
            .map(JsonValue::from),
        Yaml::Hash(values) => {
            let mut object = JsonMap::new();
            for (key, value) in values {
                let key = match key {
                    Yaml::String(key) => key.clone(),
                    _ => {
                        return Err(ProjectManifestError::Parse(
                            "YAML manifest keys must be strings".to_owned(),
                        ));
                    }
                };
                object.insert(key, yaml_to_json(value)?);
            }
            Ok(JsonValue::Object(object))
        }
        Yaml::Null | Yaml::BadValue => Ok(JsonValue::Null),
        Yaml::Alias(_) => Err(ProjectManifestError::Parse(
            "YAML aliases are not supported in Wesley manifests".to_owned(),
        )),
    }
}
