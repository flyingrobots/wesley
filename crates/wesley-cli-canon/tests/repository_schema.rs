//! The `qw` canon fixture against the repository's `wesley.cli.canon/v1` JSON
//! Schema.
//!
//! The schema is defined once, in `schemas/` at the repository root, which is
//! outside the crate directory. `Cargo.toml` therefore excludes this file from
//! the packaged crate: it builds only in the repository, and the other test
//! files build from the package too.
//!
//! Oracle (Testing Standard rule 6): the wire schema
//! `schemas/wesley-cli-canon-v1.schema.json` (Draft 2020-12).

use serde_json::Value;

const QW_CANON_JSON: &str = include_str!("fixtures/qw.canon.json");
const CANON_SCHEMA_JSON: &str = include_str!("../../../schemas/wesley-cli-canon-v1.schema.json");

#[test]
fn qw_canon_fixture_validates_against_draft_2020_12_schema() {
    let schema: Value = serde_json::from_str(CANON_SCHEMA_JSON).expect("schema must be valid JSON");
    let validator = jsonschema::validator_for(&schema).expect("schema must compile");
    let instance: Value =
        serde_json::from_str(QW_CANON_JSON).expect("qw.canon.json must be valid JSON");
    assert!(
        validator.is_valid(&instance),
        "qw.canon.json failed schema validation: {:?}",
        validator
            .iter_errors(&instance)
            .map(|e| e.to_string())
            .collect::<Vec<_>>()
    );
}
