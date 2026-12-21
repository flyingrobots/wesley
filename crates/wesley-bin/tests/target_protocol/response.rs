//! Tests for `wesley.target-response/v1`, `wesley.target-artifact-manifest/v1`,
//! and `wesley.target-diagnostic/v1` decoding and path-safety validation.
//!
//! Oracle: `schemas/wesley-target-{response,artifact-manifest,diagnostic}-v1.schema.json`,
//! `docs/adr/ADR-0005-project-manifest-target-binding.md`, and the checked-in
//! `test/fixtures/external-targets/hello-wesley-target` fixtures.

use crate::schema_oracle::{assert_valid_against_schema, read_repo_text};
use serde_json::json;
use wesley_bin::target_protocol::{
    DiagnosticSeverity, TARGET_ARTIFACT_MANIFEST_API_VERSION, TARGET_RESPONSE_API_VERSION,
    TargetProtocolError, TargetResponseStatus, parse_and_validate_artifact_manifest,
    parse_and_validate_diagnostic, parse_and_validate_response,
};

const VALID_SHA256: &str =
    "sha256:045b61e78729e77f18f0eead41e5324e41f6d3a28eb3f37a6f4d4b17677f9f0e";
const OTHER_SHA256: &str =
    "sha256:abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789";

fn allowed_hello_dir() -> Vec<String> {
    vec!["generated/hello".to_owned()]
}

#[test]
fn hello_response_fixture_decodes_and_round_trips_against_schema() {
    let fixture = "test/fixtures/external-targets/hello-wesley-target/response.json";
    let raw = read_repo_text(fixture);
    let response = parse_and_validate_response(&raw, "hello-request-0001", &allowed_hello_dir())
        .expect("hello response fixture should validate");

    assert_eq!(response.api_version(), TARGET_RESPONSE_API_VERSION);
    assert_eq!(response.request_id(), "hello-request-0001");
    assert_eq!(response.status(), TargetResponseStatus::Ok);
    assert_eq!(response.diagnostics().len(), 1);
    assert_eq!(
        response.diagnostics()[0].severity(),
        DiagnosticSeverity::Info
    );
    assert_eq!(response.diagnostics()[0].code(), "target.fixture.ready");
    assert_eq!(
        response.diagnostics()[0].subject(),
        Some("hello-wesley-target")
    );

    let manifest = response
        .artifacts()
        .expect("ok response should carry artifact manifest");
    assert_eq!(manifest.api_version(), TARGET_ARTIFACT_MANIFEST_API_VERSION);
    assert_eq!(manifest.items().len(), 1);
    assert_eq!(manifest.items()[0].path(), "generated/hello/model.txt");
    assert_eq!(manifest.items()[0].kind(), "text");
    assert_eq!(manifest.items()[0].sha256(), VALID_SHA256);

    let round_trip = serde_json::to_value(&response).expect("response should re-serialize");
    assert_valid_against_schema(
        "schemas/wesley-target-response-v1.schema.json",
        "decoded hello response",
        &round_trip,
    );
}

#[test]
fn nested_relative_artifact_path_under_output_dir_is_accepted() {
    let payload = json!({
        "apiVersion": "wesley.target-response/v1",
        "requestId": "req-nested",
        "status": "ok",
        "diagnostics": [],
        "artifacts": {
            "apiVersion": "wesley.target-artifact-manifest/v1",
            "items": [
                {
                    "path": "generated/hello/nested/deep/model.rs",
                    "kind": "rust",
                    "sha256": VALID_SHA256
                }
            ]
        }
    })
    .to_string();

    let response = parse_and_validate_response(&payload, "req-nested", &allowed_hello_dir())
        .expect("nested path inside allowedOutputDirs should be accepted");
    let manifest = response.artifacts().expect("artifacts should be present");
    assert_eq!(
        manifest.items()[0].path(),
        "generated/hello/nested/deep/model.rs"
    );
}

#[test]
fn error_status_without_artifacts_is_accepted() {
    let payload = json!({
        "apiVersion": "wesley.target-response/v1",
        "requestId": "req-err",
        "status": "error",
        "diagnostics": [
            {
                "severity": "error",
                "code": "target.schema.unsupported_scalar",
                "message": "custom scalar BigInt is not supported"
            }
        ]
    })
    .to_string();

    let response = parse_and_validate_response(&payload, "req-err", &allowed_hello_dir())
        .expect("error response without artifacts should be accepted");
    assert_eq!(response.status(), TargetResponseStatus::Error);
    assert!(response.artifacts().is_none());
    assert_eq!(response.diagnostics().len(), 1);
}

#[test]
fn ok_status_without_artifacts_is_rejected() {
    let payload = json!({
        "apiVersion": "wesley.target-response/v1",
        "requestId": "req-missing-artifacts",
        "status": "ok",
        "diagnostics": []
    })
    .to_string();

    let result =
        parse_and_validate_response(&payload, "req-missing-artifacts", &allowed_hello_dir());
    assert!(matches!(
        result,
        Err(TargetProtocolError::MissingArtifactManifest)
    ));
}

#[test]
fn malformed_json_and_unknown_fields_are_rejected() {
    let malformed = parse_and_validate_response("{not json", "req-1", &allowed_hello_dir());
    assert!(matches!(malformed, Err(TargetProtocolError::Json { .. })));

    let unknown_response_field = json!({
        "apiVersion": "wesley.target-response/v1",
        "requestId": "req-1",
        "status": "error",
        "diagnostics": [],
        "extra": true
    })
    .to_string();
    assert!(matches!(
        parse_and_validate_response(&unknown_response_field, "req-1", &allowed_hello_dir()),
        Err(TargetProtocolError::Json { .. })
    ));

    let unknown_diagnostic_field = json!({
        "severity": "info",
        "code": "target.fixture.ready",
        "message": "ok",
        "extra": 1
    })
    .to_string();
    assert!(matches!(
        parse_and_validate_diagnostic(&unknown_diagnostic_field),
        Err(TargetProtocolError::Json { .. })
    ));

    let unknown_artifact_field = json!({
        "apiVersion": "wesley.target-artifact-manifest/v1",
        "items": [
            {
                "path": "generated/hello/model.txt",
                "kind": "text",
                "sha256": VALID_SHA256,
                "extra": "nope"
            }
        ]
    })
    .to_string();
    assert!(matches!(
        parse_and_validate_artifact_manifest(&unknown_artifact_field, &allowed_hello_dir()),
        Err(TargetProtocolError::Json { .. })
    ));
}

#[test]
fn wrong_api_version_and_request_id_mismatch_are_rejected() {
    let wrong_version = json!({
        "apiVersion": "wesley.target-response/v2",
        "requestId": "req-1",
        "status": "error",
        "diagnostics": []
    })
    .to_string();
    assert!(matches!(
        parse_and_validate_response(&wrong_version, "req-1", &allowed_hello_dir()),
        Err(TargetProtocolError::UnsupportedApiVersion {
            expected: TARGET_RESPONSE_API_VERSION,
            ref observed,
        }) if observed == "wesley.target-response/v2"
    ));

    let wrong_request_id = json!({
        "apiVersion": "wesley.target-response/v1",
        "requestId": "req-other",
        "status": "error",
        "diagnostics": []
    })
    .to_string();
    assert!(matches!(
        parse_and_validate_response(&wrong_request_id, "req-1", &allowed_hello_dir()),
        Err(TargetProtocolError::RequestIdMismatch {
            ref expected,
            ref observed,
        }) if expected == "req-1" && observed == "req-other"
    ));
}

#[test]
fn duplicate_artifact_paths_are_rejected_even_when_metadata_differs() {
    let payload = json!({
        "apiVersion": "wesley.target-artifact-manifest/v1",
        "items": [
            {
                "path": "generated/hello/model.txt",
                "kind": "text",
                "sha256": VALID_SHA256
            },
            {
                "path": "./generated/hello/model.txt",
                "kind": "binary",
                "sha256": OTHER_SHA256
            }
        ]
    })
    .to_string();

    let result = parse_and_validate_artifact_manifest(&payload, &allowed_hello_dir());
    assert!(matches!(
        result,
        Err(TargetProtocolError::DuplicateArtifactPath { ref path })
            if path == "generated/hello/model.txt"
    ));
}

#[test]
fn unsafe_artifact_paths_are_rejected() {
    for bad_path in [
        "../escape.txt",
        "generated/hello/../../escape.txt",
        "/etc/passwd",
        "/generated/hello/model.txt",
        "generated/hello/bad\0.txt",
        "C:/generated/hello/model.txt",
        "generated\\hello\\model.txt",
        ".",
        "./.",
    ] {
        let payload = json!({
            "apiVersion": "wesley.target-artifact-manifest/v1",
            "items": [
                {
                    "path": bad_path,
                    "kind": "text",
                    "sha256": VALID_SHA256
                }
            ]
        })
        .to_string();

        let result = parse_and_validate_artifact_manifest(&payload, &allowed_hello_dir());
        assert!(
            matches!(
                result,
                Err(TargetProtocolError::UnsafeArtifactPath { ref path }) if path == bad_path
            ),
            "expected UnsafeArtifactPath for `{bad_path}`, got `{result:?}`"
        );
    }
}

#[test]
fn artifact_path_escaping_allowed_output_dirs_is_rejected() {
    for outside_path in [
        "other/model.txt",
        "generated/hello-other/model.txt",
        "generated/hello",
    ] {
        let payload = json!({
            "apiVersion": "wesley.target-artifact-manifest/v1",
            "items": [
                {
                    "path": outside_path,
                    "kind": "text",
                    "sha256": VALID_SHA256
                }
            ]
        })
        .to_string();

        let result = parse_and_validate_artifact_manifest(&payload, &allowed_hello_dir());
        assert!(
            matches!(
                result,
                Err(TargetProtocolError::ArtifactPathOutsideAllowedDirs { ref path })
                    if path == outside_path
            ),
            "expected ArtifactPathOutsideAllowedDirs for `{outside_path}`, got `{result:?}`"
        );
    }
}

#[test]
fn invalid_diagnostic_code_and_nul_message_are_rejected() {
    let bad_code = json!({
        "severity": "error",
        "code": "INVALID_CODE",
        "message": "bad code"
    })
    .to_string();
    assert!(matches!(
        parse_and_validate_diagnostic(&bad_code),
        Err(TargetProtocolError::InvalidDiagnosticCode { ref observed })
            if observed == "INVALID_CODE"
    ));

    let nul_message = json!({
        "severity": "warning",
        "code": "target.output.warn",
        "message": "bad\0message"
    })
    .to_string();
    assert!(matches!(
        parse_and_validate_diagnostic(&nul_message),
        Err(TargetProtocolError::InvalidField {
            field: "diagnostic.message",
            ..
        })
    ));
}
