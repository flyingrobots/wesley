//! Operation root bindings in the lowered IR, and the `schema_id` that hashes it.
//!
//! Oracles. The `operationRoots` values are specified: they are the effective
//! roots that GraphQL (October 2021, sections 3.3.1 and 3.3.2) gives each
//! document. The pinned canonical bytes were written by hand from IR 1.1.0
//! output with the `operationRoots` member added in sorted key position, and
//! each pinned id is `shasum -a 256` of those bytes, computed outside Wesley.
//! They are class-5 goldens only in the sense that the key spelling is a
//! choice this format makes.

use pretty_assertions::assert_eq;
use serde_json::{Value, json};
use wesley_core::{
    IR_SCHEMA_VERSION, compute_registry_hash, compute_type_hashes, lower_schema_sdl,
    to_canonical_json,
};

const QUERY_ONLY_IMPLICIT: &str = "type Query { a: Int }";
const QUERY_ONLY_EXPLICIT: &str = "schema { query: Query }\ntype Query { a: Int }";
const QUERY_ONLY_BYTES: &str = r#"{"operationRoots":{"query":"Query"},"types":[{"directives":{},"fields":[{"directives":{},"name":"a","type":{"base":"Int","isList":false,"nullable":true}}],"kind":"OBJECT","name":"Query"}],"version":"1.2.0"}"#;
const QUERY_ONLY_ID: &str = "01113b1b663355686ebd65bf6d4393d42d3d22e50e41770c7a4a7bed473100c4";

const QUERY_MUTATION_IMPLICIT: &str = "type Query { a: Int }\ntype Mutation { b: Int }";
const QUERY_MUTATION_IMPLICIT_BYTES: &str = r#"{"operationRoots":{"mutation":"Mutation","query":"Query"},"types":[{"directives":{},"fields":[{"directives":{},"name":"b","type":{"base":"Int","isList":false,"nullable":true}}],"kind":"OBJECT","name":"Mutation"},{"directives":{},"fields":[{"directives":{},"name":"a","type":{"base":"Int","isList":false,"nullable":true}}],"kind":"OBJECT","name":"Query"}],"version":"1.2.0"}"#;
const QUERY_MUTATION_IMPLICIT_ID: &str =
    "d51f9c5b47bc417c5e7ac92cd9e384686c1bed5f783d9362535539127ac5025a";

const MUTATION_OMITTED: &str =
    "schema { query: Query }\ntype Query { a: Int }\ntype Mutation { b: Int }";
const MUTATION_OMITTED_BYTES: &str = r#"{"operationRoots":{"query":"Query"},"types":[{"directives":{},"fields":[{"directives":{},"name":"b","type":{"base":"Int","isList":false,"nullable":true}}],"kind":"OBJECT","name":"Mutation"},{"directives":{},"fields":[{"directives":{},"name":"a","type":{"base":"Int","isList":false,"nullable":true}}],"kind":"OBJECT","name":"Query"}],"version":"1.2.0"}"#;
const MUTATION_OMITTED_ID: &str =
    "748e93e3775a36af1dfec312ce741a641e07a68b2e98637d3ea315e44e639e91";

const NO_ROOTS: &str = "type Thing { a: Int }";
const NO_ROOTS_BYTES: &str = r#"{"operationRoots":{},"types":[{"directives":{},"fields":[{"directives":{},"name":"a","type":{"base":"Int","isList":false,"nullable":true}}],"kind":"OBJECT","name":"Thing"}],"version":"1.2.0"}"#;
const NO_ROOTS_ID: &str = "7b1d0296471b888505a25e79afff1f5ea7e907a721f2cc58a1f0d0cdc47785b8";

fn canonical_ir(sdl: &str) -> String {
    let mut ir = lower_schema_sdl(sdl).unwrap_or_else(|error| panic!("{sdl}: {error}"));
    ir.metadata = None;
    to_canonical_json(&ir).unwrap_or_else(|error| panic!("{sdl}: {error}"))
}

fn schema_id(sdl: &str) -> String {
    let ir = lower_schema_sdl(sdl).unwrap_or_else(|error| panic!("{sdl}: {error}"));
    compute_registry_hash(&ir).unwrap_or_else(|error| panic!("{sdl}: {error}"))
}

fn operation_roots(sdl: &str) -> Value {
    let ir = lower_schema_sdl(sdl).unwrap_or_else(|error| panic!("{sdl}: {error}"));
    let mut document = serde_json::to_value(&ir).unwrap_or_else(|error| panic!("{sdl}: {error}"));
    document
        .get_mut("operationRoots")
        .map_or(Value::Null, Value::take)
}

#[test]
fn equivalent_implicit_and_explicit_query_roots_share_ir_bytes_and_schema_id() {
    assert_eq!(canonical_ir(QUERY_ONLY_IMPLICIT), QUERY_ONLY_BYTES);
    assert_eq!(canonical_ir(QUERY_ONLY_EXPLICIT), QUERY_ONLY_BYTES);
    assert_eq!(schema_id(QUERY_ONLY_IMPLICIT), QUERY_ONLY_ID);
    assert_eq!(schema_id(QUERY_ONLY_EXPLICIT), QUERY_ONLY_ID);
}

#[test]
fn explicitly_omitted_mutation_beside_a_default_named_type_stays_absent() {
    assert_eq!(canonical_ir(MUTATION_OMITTED), MUTATION_OMITTED_BYTES);
    assert_eq!(schema_id(MUTATION_OMITTED), MUTATION_OMITTED_ID);
    assert_eq!(
        canonical_ir(QUERY_MUTATION_IMPLICIT),
        QUERY_MUTATION_IMPLICIT_BYTES
    );
    assert_eq!(
        schema_id(QUERY_MUTATION_IMPLICIT),
        QUERY_MUTATION_IMPLICIT_ID
    );
}

#[test]
fn different_bindings_of_the_same_types_have_different_ir_and_schema_id() {
    let types = "type Query { a: Int }\ntype Mutation { b: Int }\ntype Writes { c: Int }";
    let default_mutation = format!("schema {{ query: Query mutation: Mutation }}\n{types}");
    let custom_mutation = format!("schema {{ query: Query mutation: Writes }}\n{types}");

    assert_eq!(
        operation_roots(&default_mutation),
        json!({ "query": "Query", "mutation": "Mutation" })
    );
    assert_eq!(
        operation_roots(&custom_mutation),
        json!({ "query": "Query", "mutation": "Writes" })
    );
    assert_ne!(
        canonical_ir(&default_mutation),
        canonical_ir(&custom_mutation)
    );
    assert_ne!(schema_id(&default_mutation), schema_id(&custom_mutation));
}

#[test]
fn reordered_root_declarations_share_a_schema_id() {
    let types = "type Query { a: Int }\ntype Mutation { b: Int }";
    let query_first = format!("schema {{ query: Query mutation: Mutation }}\n{types}");
    let mutation_first = format!("schema {{ mutation: Mutation query: Query }}\n{types}");

    assert_eq!(canonical_ir(&query_first), canonical_ir(&mutation_first));
    assert_eq!(schema_id(&query_first), QUERY_MUTATION_IMPLICIT_ID);
    assert_eq!(schema_id(&mutation_first), QUERY_MUTATION_IMPLICIT_ID);
}

#[test]
fn custom_root_names_are_recorded_under_their_operation_kind() {
    let sdl =
        "schema { query: Root subscription: Feed }\ntype Root { a: Int }\ntype Feed { b: Int }";

    assert_eq!(
        operation_roots(sdl),
        json!({ "query": "Root", "subscription": "Feed" })
    );
}

#[test]
fn an_extend_schema_binding_is_recorded_beside_the_implicit_query_root() {
    let sdl = "type Query { a: Int }\ntype Writes { b: Int }\nextend schema { mutation: Writes }";

    assert_eq!(
        operation_roots(sdl),
        json!({ "query": "Query", "mutation": "Writes" })
    );
}

#[test]
fn a_schema_without_roots_records_an_empty_root_set() {
    assert_eq!(canonical_ir(NO_ROOTS), NO_ROOTS_BYTES);
    assert_eq!(schema_id(NO_ROOTS), NO_ROOTS_ID);
}

#[test]
fn lowered_ir_declares_the_current_wire_version() {
    let ir = lower_schema_sdl(QUERY_ONLY_IMPLICIT).unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(IR_SCHEMA_VERSION, "1.2.0");
    assert_eq!(ir.version, IR_SCHEMA_VERSION);
}

#[test]
fn type_hashes_do_not_bind_operation_roots() {
    // Class 5: the per-type closure hashes recorded by `wesley schema hash` before
    // this change. A type's closure carries no root binding, so they stay put.
    let omitted = lower_schema_sdl(MUTATION_OMITTED).unwrap_or_else(|error| panic!("{error}"));
    let implicit =
        lower_schema_sdl(QUERY_MUTATION_IMPLICIT).unwrap_or_else(|error| panic!("{error}"));
    let expected = [
        (
            "Mutation".to_owned(),
            "de28a5ec45631c8e65c05fa80280220fd2d63fe434d9bf0c9bc4c5cbca0ee031".to_owned(),
        ),
        (
            "Query".to_owned(),
            "9d257fbc7fb91d372cc4dbb51cbe4c98cffafbbb25442d07e5ae149cf3b0c90a".to_owned(),
        ),
    ]
    .into_iter()
    .collect();

    assert_eq!(
        compute_type_hashes(&omitted).unwrap_or_else(|error| panic!("{error}")),
        expected
    );
    assert_eq!(
        compute_type_hashes(&implicit).unwrap_or_else(|error| panic!("{error}")),
        expected
    );
}
