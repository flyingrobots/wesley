//! Public CLI and saved-file checker diagnostics. Retain with the TOML profile.
use super::{Case, FixtureCommand, SCHEMA, SDL, TEMPLATE};
use serde_json::{Value, json};
use std::{fs, process::Command};

#[test]
fn malformed_sdl_keeps_the_compiler_code_and_location() {
    let case = Case::new("type Query { id }\n# PRIVATE-SDL");
    let out = case.emit();
    assert_eq!(out.status.code(), Some(2));
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["code"], "compiler.invalid", "{error}");
    let problem = error["problem"].as_str().unwrap();
    assert!(
        problem.starts_with("trusted/vendor.graphql:1:17:"),
        "{problem}"
    );
    assert!(problem.contains("expected a type"), "{problem}");
    assert!(!problem.contains("PRIVATE-SDL") && !problem.contains("--help"));
    assert!(!case.0.path().join("checkout/generated").exists());

    let missing = Command::new(case.0.path().join("wesley"))
        .current_dir(case.0.path())
        .env_clear()
        .args(["emit", "toml", "--schema", "trusted/vendor.graphql"])
        .fixture_output()
        .unwrap();
    let usage: Value = serde_json::from_slice(&missing.stderr).unwrap();
    assert_eq!(usage["code"], "command.usage");
    assert!(usage["problem"].as_str().unwrap().contains("--help"));
}

#[test]
fn a_profile_refusal_is_a_compiler_diagnostic() {
    let case = Case::new("input VendorManifest { values: [String] }");
    let out = case.emit();
    assert_eq!(out.status.code(), Some(2));
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["code"], "compiler.invalid", "{error}");
    let problem = error["problem"].as_str().unwrap();
    assert!(problem.contains("VendorManifest.values"), "{problem}");
    assert!(!problem.contains("--help"));
}

#[test]
fn duplicate_wire_values_name_both_declarations_without_echoing_the_literal() {
    let secret = "PRIVATE-WIRE".repeat(2048);
    let case = Case::new(&format!(
        r#"enum Mode {{
            FIRST @wes_toml(value: "{secret}")
            SECOND @wes_toml(value: "{secret}")
        }} input VendorManifest {{ mode: Mode! }}"#
    ));
    let out = case.emit();
    assert_eq!(out.status.code(), Some(2));
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    let problem = error["problem"].as_str().unwrap();
    assert!(problem.len() < 1024, "diagnostic length {}", problem.len());
    assert!(!problem.contains("PRIVATE-WIRE"));
    assert!(problem.contains("Mode.FIRST") && problem.contains("Mode.SECOND"));
}

fn refusal(case: &Case, file: &str) -> String {
    let out = case.check();
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(out.stdout.is_empty());
    let message = String::from_utf8(out.stderr).unwrap();
    assert!(message.contains(file), "{message}");
    assert!(message.len() < 1024);
    assert!(!message.contains("PRIVATE") && !message.contains("--help"));
    message
}

#[test]
fn template_parse_errors_preserve_the_reason_and_span_without_values() {
    let case = Case::new(SDL);
    case.generated();
    for (input, reason) in [
        ("id = 'PRIVATE'\nid = 'other'\n", "duplicate key"),
        ("id = ['PRIVATE'\n", "expected"),
    ] {
        fs::write(
            case.0.path().join("checkout/generated").join(TEMPLATE),
            input,
        )
        .unwrap();
        let message = refusal(&case, TEMPLATE);
        assert!(message.contains(reason), "{message}");
        assert!(
            message.contains("byte") && message.contains(".."),
            "{message}"
        );
    }
}

#[test]
fn schema_compilation_reports_the_keyword_location_without_schema_values() {
    let case = Case::new(SDL);
    case.generated();
    let schema = json!({
        "$schema":"https://json-schema.org/draft/2020-12/schema",
        "properties":{"name":{"type":"PRIVATE".repeat(2048)}}
    });
    fs::write(
        case.0.path().join("checkout/generated").join(SCHEMA),
        schema.to_string(),
    )
    .unwrap();
    let message = refusal(&case, SCHEMA);
    assert!(message.contains("/properties/name/type"), "{message}");
    assert!(message.contains("type name"), "{message}");
}

#[test]
fn unresolved_schema_references_do_not_echo_the_reference_target() {
    let case = Case::new(SDL);
    case.generated();
    let schema = json!({
        "$schema":"https://json-schema.org/draft/2020-12/schema",
        "$ref":"#/PRIVATE-TARGET"
    });
    fs::write(
        case.0.path().join("checkout/generated").join(SCHEMA),
        schema.to_string(),
    )
    .unwrap();
    let message = refusal(&case, SCHEMA);
    assert!(message.contains("reference"), "{message}");
}
