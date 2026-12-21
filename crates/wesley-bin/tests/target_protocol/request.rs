//! Tests for `wesley.target-request/v1` construction and schema conformance.
//!
//! Oracle: `schemas/wesley-target-request-v1.schema.json` and
//! `test/fixtures/external-targets/hello-wesley-target/request.json`.

use crate::schema_oracle::{assert_valid_against_schema, read_repo_json, read_repo_text};
use serde_json::{Map, Value};
use wesley_bin::target_protocol::{
    CapabilityPolicy, TARGET_IR_API_VERSION, TARGET_OPERATIONS_API_VERSION,
    TARGET_REQUEST_API_VERSION, TargetCapabilityContextInput, TargetProtocolError,
    TargetRequestInput, TargetRequestIr, TargetRequestOperations, TargetRequestSchemaInput,
    TargetRequestTargetInput, TargetRequestV1,
};
use wesley_core::{compute_registry_hash, list_schema_operations_sdl, lower_schema_sdl};

const VALID_SHA256: &str =
    "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn valid_request_input() -> TargetRequestInput {
    TargetRequestInput {
        request_id: "req-0001".to_owned(),
        workspace_root: "/workspace".to_owned(),
        schema: TargetRequestSchemaInput {
            id: "app".to_owned(),
            path: "schema/app.graphql".to_owned(),
            hash: VALID_SHA256.to_owned(),
        },
        ir: TargetRequestIr::from_json_object(Map::new()),
        operations: TargetRequestOperations::from_json_objects(Vec::new()),
        target: TargetRequestTargetInput {
            name: "sample-target".to_owned(),
            module: None,
            output_dir: "generated/sample".to_owned(),
        },
        capability_context: TargetCapabilityContextInput {
            allowed_output_dirs: vec!["generated/sample".to_owned()],
            staging_output_root: "/tmp/wesley-target-runs/req-0001/out".to_owned(),
        },
    }
}

#[test]
fn hello_request_construction_matches_fixture_and_schema() {
    let fixture_dir = "test/fixtures/external-targets/hello-wesley-target";
    let sdl = read_repo_text(&format!("{fixture_dir}/schema.graphql"));
    let ir = lower_schema_sdl(&sdl).expect("fixture SDL should lower");
    let operations = list_schema_operations_sdl(&sdl).expect("fixture operations should list");
    let schema_hash = format!(
        "sha256:{}",
        compute_registry_hash(&ir).expect("registry hash should compute")
    );

    let request = TargetRequestV1::new(TargetRequestInput {
        request_id: "hello-request-0001".to_owned(),
        workspace_root: "/workspace".to_owned(),
        schema: TargetRequestSchemaInput {
            id: "hello".to_owned(),
            path: format!("{fixture_dir}/schema.graphql"),
            hash: schema_hash,
        },
        ir: TargetRequestIr::from_ir(&ir).expect("IR should convert to request IR"),
        operations: TargetRequestOperations::from_operations(&operations)
            .expect("operations should convert to request operations"),
        target: TargetRequestTargetInput {
            name: "hello-wesley-target".to_owned(),
            module: Some("example.hello".to_owned()),
            output_dir: "generated/hello".to_owned(),
        },
        capability_context: TargetCapabilityContextInput {
            allowed_output_dirs: vec!["generated/hello".to_owned()],
            staging_output_root: "/tmp/wesley-target-runs/hello-request-0001/out".to_owned(),
        },
    })
    .expect("hello target request should be admitted");

    assert_eq!(request.api_version(), TARGET_REQUEST_API_VERSION);
    assert_eq!(request.ir().api_version(), TARGET_IR_API_VERSION);
    assert_eq!(
        request.operations().api_version(),
        TARGET_OPERATIONS_API_VERSION
    );
    assert_eq!(
        request.capability_context().network(),
        CapabilityPolicy::Denied
    );
    assert_eq!(
        request.capability_context().ambient_filesystem(),
        CapabilityPolicy::Denied
    );

    let actual_json = request
        .to_json_value()
        .expect("request should serialize to JSON value");
    assert_valid_against_schema(
        "schemas/wesley-target-request-v1.schema.json",
        "constructed hello request",
        &actual_json,
    );

    let expected_json = read_repo_json(&format!("{fixture_dir}/request.json"));
    assert_eq!(actual_json, expected_json);
}

#[test]
fn empty_operations_and_omitted_module_produce_schema_valid_request() {
    let request = TargetRequestV1::new(valid_request_input())
        .expect("request with empty operations and omitted module should be admitted");

    let serialized = request
        .to_json_value()
        .expect("request should serialize to JSON");
    assert_valid_against_schema(
        "schemas/wesley-target-request-v1.schema.json",
        "minimal request",
        &serialized,
    );
    assert_eq!(
        serialized.pointer("/operations/items"),
        Some(&Value::Array(Vec::new()))
    );
    assert!(serialized.pointer("/target/module").is_none());
}

#[test]
fn empty_allowed_output_dirs_is_rejected() {
    let mut input = valid_request_input();
    input.capability_context.allowed_output_dirs.clear();

    let result = TargetRequestV1::new(input);
    assert!(matches!(
        result,
        Err(TargetProtocolError::InvalidField {
            field: "capabilityContext.allowedOutputDirs",
            ..
        })
    ));
}

#[test]
fn duplicate_allowed_output_dirs_is_rejected() {
    let mut input = valid_request_input();
    input.capability_context.allowed_output_dirs = vec![
        "generated/sample".to_owned(),
        "./generated/sample/".to_owned(),
    ];

    let result = TargetRequestV1::new(input);
    assert!(matches!(
        result,
        Err(TargetProtocolError::DuplicateAllowedOutputDir { ref path })
            if path == "generated/sample"
    ));
}

#[test]
fn invalid_schema_hash_format_is_rejected() {
    let mut input = valid_request_input();
    input.schema.hash =
        "sha256:0123456789ABCDEF0123456789abcdef0123456789abcdef0123456789abcdef".to_owned();

    let result = TargetRequestV1::new(input);
    assert!(matches!(
        result,
        Err(TargetProtocolError::InvalidDigestFormat {
            field: "schema.hash",
            ..
        })
    ));
}

#[test]
fn unsafe_schema_path_and_target_output_dir_are_rejected() {
    let mut bad_schema_path = valid_request_input();
    bad_schema_path.schema.path = "../outside.graphql".to_owned();
    assert!(matches!(
        TargetRequestV1::new(bad_schema_path),
        Err(TargetProtocolError::InvalidField {
            field: "schema.path",
            ..
        })
    ));

    let mut bad_output_dir = valid_request_input();
    bad_output_dir.target.output_dir = "/abs/output".to_owned();
    assert!(matches!(
        TargetRequestV1::new(bad_output_dir),
        Err(TargetProtocolError::InvalidField {
            field: "target.outputDir",
            ..
        })
    ));
}

#[test]
fn nul_bytes_in_request_strings_are_rejected() {
    let mut bad_id = valid_request_input();
    bad_id.request_id = "req\0id".to_owned();
    assert!(matches!(
        TargetRequestV1::new(bad_id),
        Err(TargetProtocolError::InvalidField {
            field: "requestId",
            ..
        })
    ));

    let mut bad_module = valid_request_input();
    bad_module.target.module = Some("mod\0name".to_owned());
    assert!(matches!(
        TargetRequestV1::new(bad_module),
        Err(TargetProtocolError::InvalidField {
            field: "target.module",
            ..
        })
    ));
}
