//! Conformance of the lowered IR to the JSON Schema consumed by external targets.

use std::fs;
use std::path::Path;

use serde_json::Value;
use wesley_core::lower_schema_sdl;

fn ir_schema() -> Value {
    // The checked-in draft-07 document is the wire contract.
    serde_json::from_str(include_str!("../../../schemas/ir.schema.json"))
        .expect("the IR JSON Schema is valid JSON")
}

fn validator() -> jsonschema::Validator {
    jsonschema::validator_for(&ir_schema()).expect("the IR JSON Schema compiles")
}

fn producer_validator() -> jsonschema::Validator {
    let mut schema = ir_schema();
    let definitions = schema
        .get_mut("definitions")
        .and_then(Value::as_object_mut)
        .expect("the IR schema declares definitions");
    // Older v1 readers accept extensions to open objects. Wesley itself must
    // declare all the fixed members it emits. Directive maps remain dynamic.
    for definition in definitions.values_mut().filter_map(Value::as_object_mut) {
        if definition.contains_key("properties") {
            definition.insert("additionalProperties".to_owned(), Value::Bool(false));
        }
    }
    jsonschema::validator_for(&schema).expect("the producer schema compiles")
}

// These are diagnostic inputs, historical examples rejected by the current
// lowerer, composition fragments used with a manifest, or an operation.
const NON_STANDALONE_FIXTURES: &[&str] = &[
    "composition/game.graphql",
    "composition/protocol.graphql",
    "examples/multi-tenant.graphql",
    "examples/rpc-example.graphql",
    "examples/schema-with-rls.graphql",
    "freaky-rpc-schema.graphql",
    "ir-parity-invalid/parser-syntax-error.graphql",
    "normalized-sdl/directives-and-defaults.normalized.graphql",
    "operation-artifacts/rename_symbol.graphql",
    "parser-diagnostics/mixed-type-kind.graphql",
    "parser-diagnostics/parser-syntax-error.graphql",
    "reference/schema.graphql",
    "rls-schema.graphql",
];

fn find_sdl_fixtures(directory: &Path, paths: &mut Vec<std::path::PathBuf>) {
    for entry in fs::read_dir(directory).expect("fixture directory exists") {
        let entry = entry.expect("fixture entry is readable");
        let file_type = entry.file_type().expect("fixture type is readable");
        let path = entry.path();
        if file_type.is_dir() {
            find_sdl_fixtures(&path, paths);
        } else if file_type.is_file() && path.extension().is_some_and(|ext| ext == "graphql") {
            paths.push(path);
        }
    }
}

#[test]
fn every_standalone_sdl_fixture_lowers_to_the_declared_ir_schema() {
    let fixture_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test/fixtures");
    let mut paths = Vec::new();
    find_sdl_fixtures(&fixture_dir, &mut paths);
    paths.retain(|path| {
        !NON_STANDALONE_FIXTURES
            .iter()
            .any(|excluded| path == &fixture_dir.join(excluded))
    });
    paths.sort();

    assert!(!paths.is_empty(), "no SDL fixtures were checked");
    let validator = producer_validator();
    let count = paths.len();
    for path in paths {
        let sdl = fs::read_to_string(&path).expect("schema fixture contains UTF-8 SDL");
        let ir: wesley_ir::WesleyIR = lower_schema_sdl(&sdl)
            .unwrap_or_else(|error| panic!("{} did not lower: {error}", path.display()));
        let artifact = serde_json::to_value(&ir).expect("lowered IR serializes");
        let errors = validator
            .iter_errors(&artifact)
            .map(|error| format!("{}: {error}", error.instance_path()))
            .collect::<Vec<_>>();
        assert!(
            errors.is_empty(),
            "{} failed IR validation in a corpus of {count} SDL fixtures: {errors:?}",
            path.display(),
        );
    }
}

#[test]
fn the_producer_contract_rejects_an_undeclared_nested_field_member() {
    let ir = lower_schema_sdl("type Query { greeting: String }").expect("fixture lowers");
    let mut artifact = serde_json::to_value(ir).expect("lowered IR serializes");
    artifact
        .pointer_mut("/types/0/fields/0")
        .and_then(Value::as_object_mut)
        .expect("the Query fixture contains a field object")
        .insert("unknownMember".to_owned(), Value::Bool(true));

    assert!(
        validator().is_valid(&artifact),
        "the v1 reader schema retains its tolerance of extra field members"
    );
    let validator = producer_validator();
    let violations = validator
        .iter_errors(&artifact)
        .map(|error| error.instance_path().to_string())
        .collect::<Vec<_>>();
    assert_eq!(
        violations,
        ["/types/0/fields/0"],
        "a serialized field member outside the contract must fail at the field object",
    );
}

#[test]
fn rust_targets_preserve_explicit_null_defaults_in_lowered_ir() {
    let ir = lower_schema_sdl(
        "input Criteria { flag: Boolean = null }
         type Query { search(flag: Boolean = null, criteria: Criteria): String }",
    )
    .expect("nullable input field and argument defaults lower");
    let artifact = serde_json::to_value(&ir).expect("lowered IR serializes");
    let decoded: wesley_ir::WesleyIR =
        serde_json::from_value(artifact).expect("the Rust target can decode lowered IR");
    assert_eq!(
        decoded, ir,
        "the Rust target must preserve defaultValue:null and distinguish it from omission",
    );
}

#[test]
fn rust_targets_admit_schema_valid_metadata_from_older_documents() {
    let artifact = serde_json::json!({
        "version": "1.0.0",
        "types": [],
        "metadata": {
            "sourceHash": "source",
            "generatedAt": "2026-01-01T00:00:00Z",
            "units": [{"id": "catalog", "hash": "unit"}]
        }
    });
    assert!(
        validator().is_valid(&artifact),
        "the v1 schema permits unit metadata without a package"
    );
    let decoded: wesley_ir::WesleyIR =
        serde_json::from_value(artifact).expect("the Rust target can decode valid v1 metadata");
    let encoded = serde_json::to_value(&decoded).expect("IR metadata serializes");
    assert!(
        producer_validator().is_valid(&encoded),
        "metadata serialized by Rust must stay within the producer contract: {encoded}"
    );
    assert_eq!(
        decoded.metadata,
        Some(wesley_ir::Metadata {
            source_hash: Some("source".to_owned()),
            generated_at: Some("2026-01-01T00:00:00Z".to_owned()),
            units: vec![wesley_ir::UnitMeta {
                id: "catalog".to_owned(),
                package: String::new(),
                hash: "unit".to_owned(),
            }],
        })
    );
}

#[test]
fn schema_directives_edge_cases_omit_empty_and_preserve_multiple_applications() {
    let without_directives =
        lower_schema_sdl("type Query { ok: Boolean }").expect("plain schema lowers");
    let without_json = serde_json::to_value(&without_directives).expect("plain IR serializes");
    assert!(
        without_json.get("schemaDirectives").is_none(),
        "schema with no schema-level directives must omit schemaDirectives: {without_json}"
    );
    assert!(
        producer_validator().is_valid(&without_json),
        "plain schema IR must satisfy producer contract"
    );

    let with_multiple = lower_schema_sdl(
        r#"
        directive @cliTool(name: String!) on SCHEMA
        directive @schemaTag(label: String!) repeatable on SCHEMA
        directive @internal on SCHEMA

        schema @cliTool(name: "qw") @internal {
          query: Query
        }
        extend schema @schemaTag(label: "alpha") @schemaTag(label: "beta")
        type Query { ok: Boolean }
        "#,
    )
    .expect("schema with multiple directives lowers");
    let with_json = serde_json::to_value(&with_multiple).expect("annotated IR serializes");
    assert_eq!(
        with_json["schemaDirectives"],
        serde_json::json!({
            "cliTool": { "name": "qw" },
            "internal": true,
            "schemaTag": [
                { "label": "alpha" },
                { "label": "beta" }
            ]
        }),
        "multiple schema directives (including extensions and repeatable directives) must be preserved"
    );
    let errors = producer_validator()
        .iter_errors(&with_json)
        .map(|error| format!("{}: {error}", error.instance_path()))
        .collect::<Vec<_>>();
    assert!(
        errors.is_empty(),
        "annotated schema IR must satisfy producer contract: {errors:?}"
    );
}
