//! Conformance of the lowered IR to the JSON Schema consumed by external targets.

use std::fs;
use std::path::Path;

use serde_json::Value;
use wesley_core::lower_schema_sdl;

fn validator() -> jsonschema::Validator {
    // The checked-in draft-07 document is the wire contract.
    let schema: Value = serde_json::from_str(include_str!("../../../schemas/ir.schema.json"))
        .expect("the IR JSON Schema is valid JSON");
    jsonschema::validator_for(&schema).expect("the IR JSON Schema compiles")
}

#[test]
fn every_parity_sdl_fixture_lowers_to_the_declared_ir_schema() {
    let fixture_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test/fixtures/ir-parity");
    let mut paths = fs::read_dir(fixture_dir)
        .expect("the parity fixture directory exists")
        .map(|entry| entry.expect("parity fixture is readable").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "graphql")
        })
        .collect::<Vec<_>>();
    paths.sort();

    assert!(!paths.is_empty(), "no SDL fixtures were checked");
    let validator = validator();
    let count = paths.len();
    for path in paths {
        let sdl = fs::read_to_string(&path).expect("parity fixture contains UTF-8 SDL");
        let ir = lower_schema_sdl(&sdl)
            .unwrap_or_else(|error| panic!("{} did not lower: {error}", path.display()));
        let artifact = serde_json::to_value(ir).expect("lowered IR serializes");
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
fn the_schema_rejects_an_undeclared_nested_field_member() {
    let ir = lower_schema_sdl("type Query { greeting: String }").expect("fixture lowers");
    let mut artifact = serde_json::to_value(ir).expect("lowered IR serializes");
    artifact
        .pointer_mut("/types/0/fields/0")
        .and_then(Value::as_object_mut)
        .expect("the Query fixture contains a field object")
        .insert("unknownMember".to_owned(), Value::Bool(true));

    let validator = validator();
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
