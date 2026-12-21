//! Versioned declarations embedded in the published crate.
use serde_json::{Value, json};
pub(super) const COMMANDS: &[(&str, &str)] = &[
    ("wesley", "Compile a GraphQL schema"),
    ("normalize-sdl", "Normalize SDL or hash its normalized text"),
    ("doctor", "Run native health checks"),
    ("build", "Compile project schemas across bound targets"),
    ("version", "Report the Wesley CLI version"),
    ("config", "Inspect project configuration"),
    ("target", "Validate and run external target descriptors"),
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
    ("target run", "Execute an external target process"),
    ("schema lower", "Lower SDL to Wesley L1 IR"),
    ("schema hash", "Compute the Wesley registry hash"),
    ("schema operations", "List schema root operations"),
    ("schema diff", "Compare the two schema states"),
    (
        "emit toml",
        "Write a TOML schema and starter in a new directory",
    ),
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
    let writes: &[&str] = if !discovery && cmd == "emit toml" {
        &["--out (new directory with schema and starter)"]
    } else if !discovery && cmd.starts_with("emit ") {
        &["--out", "--metadata-out (when supplied)"]
    } else if !discovery && cmd == "target run" {
        &["--out-dir (or descriptor defaultOutDir)"]
    } else if !discovery && cmd == "build" {
        &["manifest target outputDirs (or descriptor defaultOutDir)"]
    } else {
        &[]
    };
    json!({"reads":reads,"writes":writes,"network":false,"idempotent":discovery || cmd != "emit toml","bookkeeping":[{"op":"create","scope":"receipt and local ignore file"}]})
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
        "warning",
        "startup.failed",
        "command",
        "schema"
    );
    let payloads: serde_json::Map<String, Value> =
        serde_json::from_str(include_str!("../../schemas/wesley.result-values.json"))?;
    for (id, value) in payloads {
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
