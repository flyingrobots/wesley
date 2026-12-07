//! Validate each record using the producer's packaged JSON Schemas.
use serde_json::{Value, json};
use std::sync::OnceLock;

fn compile(source: &str) -> Result<jsonschema::Validator, String> {
    let schema: Value = serde_json::from_str(source).map_err(|e| e.to_string())?;
    jsonschema::validator_for(&schema).map_err(|e| e.to_string())
}

type Schemas = [jsonschema::Validator; 3];

fn validators() -> Result<Schemas, String> {
    const ROOT: &str = include_str!("../../crates/wesley-bin/schemas/wesley.result.schema.json");
    const PAYLOADS: &str =
        include_str!("../../crates/wesley-bin/schemas/wesley.result-values.json");
    const ID: &str = "wesley.schema_lower.result";
    let mut result: Value = serde_json::from_str(ROOT).map_err(|e| e.to_string())?;
    let payloads: Value = serde_json::from_str(PAYLOADS).map_err(|e| e.to_string())?;
    result["properties"]["value"] = payloads
        .get(ID)
        .ok_or("missing schema lower declaration")?
        .clone();
    result["properties"]["_schema"]["properties"]["id"] = json!({"const":ID});
    Ok([
        compile(include_str!(
            "../../crates/wesley-bin/schemas/parley-vous.run.bootstrap.schema.json"
        ))?,
        jsonschema::validator_for(&result).map_err(|e| e.to_string())?,
        compile(include_str!(
            "../../crates/wesley-bin/schemas/parley-vous.end.schema.json"
        ))?,
    ])
}

pub(super) fn validate(records: [&Value; 3]) -> Result<(), super::Error> {
    static SCHEMAS: OnceLock<Result<Schemas, String>> = OnceLock::new();
    let checks = SCHEMAS
        .get_or_init(validators)
        .as_ref()
        .map_err(|e| super::Error::Usage(e.clone()))?;
    for (check, record) in checks.iter().zip(records) {
        check
            .validate(record)
            .map_err(|e| super::Error::Usage(format!("invalid schema lower stream: {e}")))?;
    }
    Ok(())
}
