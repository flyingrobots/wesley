//! Versioned declarations embedded in the published crate.
use serde_json::{json, Value};
pub(super) const COMMANDS: &[(&str, &str)] = &[
    ("wesley", "Compile a GraphQL schema"),
    ("normalize-sdl", "Normalize SDL or hash its normalized text"),
    ("doctor", "Run native health checks"),
    ("version", "Report the Wesley CLI version"),
    ("config", "Inspect project configuration"),
    ("target", "Inspect external target descriptors"),
    ("schema", "Lower and compare schemas"),
    ("emit", "Generate language artifacts"),
    ("operation", "Inspect GraphQL operations"),
    ("config validate", "Validate a project manifest"),
    ("config inspect", "Inspect the resolved project manifest"),
    (
        "config changed-schemas",
        "Select schema sets affected by changed files",
    ),
    ("target verify", "Validate an external target descriptor"),
    ("schema lower", "Lower SDL to Wesley L1 IR"),
    ("schema hash", "Compute the Wesley registry hash"),
    ("schema operations", "List schema root operations"),
    ("schema diff", "Compare the two schema states"),
    ("emit rust", "Write Rust bindings"),
    ("emit typescript", "Write TypeScript bindings"),
    ("emit le-binary-rust", "Write Rust binary codecs"),
    (
        "emit le-binary-typescript",
        "Write TypeScript binary codecs",
    ),
    ("operation selections", "Resolve selected fields"),
    (
        "operation directive-args",
        "Extract operation directive arguments",
    ),
];

pub(super) fn effects(cmd: &str, discovery: bool) -> Value {
    let reads: &[&str] = if discovery || matches!(cmd, "version" | "doctor") {
        &[]
    } else {
        &["command inputs and project configuration"]
    };
    let writes: &[&str] = if !discovery && cmd.starts_with("emit ") {
        &["--out", "--metadata-out (when supplied)"]
    } else {
        &[]
    };
    json!({"reads":reads,"writes":writes,"network":false,"idempotent":true,"bookkeeping":[{"op":"create","scope":"receipt and local ignore file"}]})
}

pub(super) fn result_id(cmd: &str) -> String {
    format!("wesley.{}.result", cmd.replace([' ', '-'], "_"))
}
pub(super) fn declarations() -> Result<Vec<(String, Value)>, serde_json::Error> {
    let mut docs = Vec::new();
    macro_rules! common {
        ($($name:literal),+) => {
            $(docs.push((
                concat!("parley-vous.", $name).to_owned(),
                serde_json::from_str(include_str!(concat!(
                    "../../schemas/parley-vous.", $name, ".schema.json"
                )))?,
            ));)+
        };
    }
    common!(
        "run.bootstrap",
        "receipt.head",
        "receipt.inputs",
        "end",
        "error",
        "startup.failed",
        "command",
        "schema"
    );
    for cmd in COMMANDS.iter().map(|(name, _)| *name).chain(["human"]) {
        let id = result_id(cmd);
        let value = match cmd {
            "schema lower" => {
                json!({"type":"object","required":["version","types"],"properties":{"types":{"type":"array"},"version":{"type":"string"}}})
            }
            "version" | "normalize-sdl" => json!({"type":"string"}),
            "schema hash" => json!({"type":"object","required":["schemaHash"]}),
            "schema operations" | "operation directive-args" => {
                json!({"type":"array","items":{"type":"object"}})
            }
            "operation selections" => json!({"type":"array","items":{"type":"string"}}),
            "doctor" => json!({"type":"object","required":["ok","checks"]}),
            "config inspect" | "config validate" => {
                json!({"type":"object","required":["manifestPath","manifest","valid","resolvedSchemaPaths"]})
            }
            "config changed-schemas" => {
                json!({"type":"object","required":["manifestPath","changedFiles","selectedSchemaPaths"]})
            }
            "target verify" => {
                json!({"type":"object","required":["valid","descriptorPath","descriptor","diagnostics"]})
            }
            cmd if cmd.starts_with("emit ") => {
                json!({"type":"object","required":["path"],"properties":{"path":{"type":"string"}}})
            }
            "human" => json!({}),
            "schema diff" => json!({"type":["string","object"]}),
            _ => json!({"type":"string"}),
        };
        let mut schema: Value =
            serde_json::from_str(include_str!("../../schemas/wesley.result.schema.json"))?;
        schema["$id"] = json!(format!(
            "https://flyingrobots.dev/wesley/schemas/{id}/1.0.0"
        ));
        schema["properties"]["value"] = value;
        schema["properties"]["_schema"]["properties"]["id"] = json!({"const":id});
        docs.push((id, schema));
    }
    Ok(docs)
}
