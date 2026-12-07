//! RFC 0001 G0 L1 capability witness for the `cli/v1` (`qw`) SDL profile.
//!
//! Oracle (Testing Standard rule 6): Specified by RFC 0001 (§2.3 and §3,
//! Listing 3.1). Exercises `wesley schema lower --json` at the CLI boundary.

use super::{assert_success, fixture, temp_file, wesley};
use serde_json::{Value, json};
use std::path::Path;

fn lower_schema_path(path: &Path) -> Value {
    let output = wesley()
        .args(["schema", "lower", "--schema"])
        .arg(path)
        .arg("--json")
        .output()
        .expect("wesley should run");
    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    serde_json::from_str(&stdout).expect("stdout should be valid L1 IR JSON")
}

fn find_type<'a>(ir: &'a Value, name: &str) -> &'a Value {
    ir["types"]
        .as_array()
        .expect("types must be an array")
        .iter()
        .find(|ty| ty["name"].as_str() == Some(name))
        .unwrap_or_else(|| panic!("missing type {name} in L1 IR"))
}

fn find_field<'a>(ty: &'a Value, name: &str) -> &'a Value {
    ty["fields"]
        .as_array()
        .expect("fields must be an array")
        .iter()
        .find(|field| field["name"].as_str() == Some(name))
        .unwrap_or_else(|| panic!("missing field {name} on type {}", ty["name"]))
}

fn find_directive_def<'a>(ir: &'a Value, name: &str) -> &'a Value {
    ir["directiveDefinitions"]
        .as_array()
        .expect("directiveDefinitions must be an array")
        .iter()
        .find(|def| def["name"].as_str() == Some(name))
        .unwrap_or_else(|| panic!("missing directiveDefinition @{name} in L1 IR"))
}

#[test]
fn wesley_schema_lower_preserves_qw_types_directives_defaults_and_descriptions() {
    let ir = lower_schema_path(&fixture("test/fixtures/cli-canon/qw.graphql"));
    assert_eq!(ir["version"], "1.0.0");

    // 1. All 6 cli/v1 directive definitions survive in directiveDefinitions.
    let expected_defs = [
        ("cliCommand", "INPUT_OBJECT"),
        ("cliResult", "OBJECT"),
        ("cliTool", "SCHEMA"),
        ("exclusive", "INPUT_FIELD_DEFINITION"),
        ("flag", "INPUT_FIELD_DEFINITION"),
        ("pos", "INPUT_FIELD_DEFINITION"),
    ];
    for (name, location) in expected_defs {
        let def = find_directive_def(&ir, name);
        let locations = def["locations"]
            .as_array()
            .expect("locations must be array");
        assert!(
            locations.iter().any(|loc| loc.as_str() == Some(location)),
            "@{name} missing location {location}: {def}"
        );
    }
    let cli_command_def = find_directive_def(&ir, "cliCommand");
    let emits_arg = cli_command_def["arguments"]
        .as_array()
        .expect("arguments array")
        .iter()
        .find(|arg| arg["name"] == "emits")
        .expect("emits argument");
    assert_eq!(emits_arg["defaultValue"], json!([]));

    let pos_def = find_directive_def(&ir, "pos");
    let rest_arg = pos_def["arguments"]
        .as_array()
        .expect("arguments array")
        .iter()
        .find(|arg| arg["name"] == "rest")
        .expect("rest argument");
    assert_eq!(rest_arg["defaultValue"], json!(false));

    // 2. InstallArgs INPUT_OBJECT: description, @cliCommand, fields, defaults, directives.
    let install_args = find_type(&ir, "InstallArgs");
    assert_eq!(install_args["kind"], "INPUT_OBJECT");
    assert_eq!(install_args["description"], "Install a WARPSpace.");
    assert_eq!(
        install_args["directives"]["cliCommand"],
        json!({
            "name": "install",
            "intent": "Lock, sync, project runtime, and verify a WARPSpace",
            "idempotent": false,
            "network": true,
            "emits": ["InstallResult"]
        })
    );

    let manifest_pos = find_field(install_args, "manifestPos");
    assert_eq!(
        manifest_pos["type"],
        json!({ "base": "String", "nullable": true, "isList": false })
    );
    assert!(
        manifest_pos.get("defaultValue").is_none(),
        "optional manifestPos without default must omit defaultValue"
    );
    assert_eq!(manifest_pos["directives"]["pos"], json!({ "index": 0 }));
    assert_eq!(
        manifest_pos["directives"]["exclusive"],
        json!({ "group": "manifestSource" })
    );

    let manifest_flag = find_field(install_args, "manifestFlag");
    assert_eq!(
        manifest_flag["directives"]["flag"],
        json!({ "name": "--manifest" })
    );
    assert_eq!(
        manifest_flag["directives"]["exclusive"],
        json!({ "group": "manifestSource" })
    );
    assert!(manifest_flag.get("defaultValue").is_none());

    for (field_name, flag_name) in [("root", "--root"), ("lock", "--lock")] {
        let field = find_field(install_args, field_name);
        assert!(field.get("defaultValue").is_none());
        assert_eq!(field["directives"]["flag"], json!({ "name": flag_name }));
    }

    for (field_name, flag_name) in [("allowDirty", "--allow-dirty"), ("skipSync", "--skip-sync")] {
        let field = find_field(install_args, field_name);
        assert_eq!(
            field["type"],
            json!({ "base": "Boolean", "nullable": false, "isList": false })
        );
        assert_eq!(field["defaultValue"], json!(false));
        assert_eq!(field["directives"]["flag"], json!({ "name": flag_name }));
    }

    let quiet = find_field(install_args, "quiet");
    assert_eq!(
        quiet["type"],
        json!({ "base": "Boolean", "nullable": false, "isList": false })
    );
    assert_eq!(quiet["defaultValue"], json!(false));
    assert_eq!(
        quiet["directives"]["flag"],
        json!({ "name": "--quiet", "short": "-q" })
    );

    // 3. VerifyMode ENUM and VerifyArgs INPUT_OBJECT (enum default + [String!]! rest positional).
    let verify_mode = find_type(&ir, "VerifyMode");
    assert_eq!(verify_mode["kind"], "ENUM");
    assert_eq!(verify_mode["enumValues"], json!(["FAST", "FULL"]));

    let verify_args = find_type(&ir, "VerifyArgs");
    assert_eq!(verify_args["kind"], "INPUT_OBJECT");
    assert_eq!(
        verify_args["directives"]["cliCommand"],
        json!({
            "name": "warpspace.verify",
            "intent": "Verify a local WARPSpace",
            "idempotent": true,
            "network": false
        })
    );

    let mode = find_field(verify_args, "mode");
    assert_eq!(
        mode["type"],
        json!({ "base": "VerifyMode", "nullable": false, "isList": false })
    );
    assert_eq!(mode["defaultValue"], json!("FAST"));
    assert_eq!(mode["directives"]["flag"], json!({ "name": "--mode" }));

    let roots = find_field(verify_args, "roots");
    assert_eq!(
        roots["type"],
        json!({
            "base": "String",
            "nullable": false,
            "isList": true,
            "listItemNullable": false
        })
    );
    assert!(roots.get("defaultValue").is_none());
    assert_eq!(
        roots["directives"]["pos"],
        json!({ "index": 0, "rest": true })
    );

    // 4. InstallResult OBJECT with @cliResult.
    let install_result = find_type(&ir, "InstallResult");
    assert_eq!(install_result["kind"], "OBJECT");
    assert_eq!(
        install_result["directives"]["cliResult"],
        json!({ "id": "qw.install.result", "version": "1.0.0" })
    );
    for (field_name, base) in [
        ("kind", "String"),
        ("ok", "Boolean"),
        ("manifestPath", "String"),
        ("lockPath", "String"),
        ("root", "String"),
    ] {
        let field = find_field(install_result, field_name);
        assert_eq!(
            field["type"],
            json!({ "base": base, "nullable": false, "isList": false })
        );
    }
}

#[test]
fn wesley_schema_lower_distinguishes_absent_from_explicit_null_default() {
    let probe = temp_file(
        "defaults-probe.graphql",
        "input DefaultsProbe {\n  absent: String\n  explicitNull: String = null\n}\n",
    );
    let ir = lower_schema_path(probe.as_ref());
    let probe_type = find_type(&ir, "DefaultsProbe");

    let absent = find_field(probe_type, "absent");
    assert!(
        absent.get("defaultValue").is_none(),
        "absent default must omit defaultValue key: {absent}"
    );

    let explicit_null = find_field(probe_type, "explicitNull");
    assert_eq!(
        explicit_null.get("defaultValue"),
        Some(&Value::Null),
        "explicit `= null` default must serialize as `\"defaultValue\": null`: {explicit_null}"
    );
}

/// Expected-failure pin (Testing Standard rule 17):
/// - Owner: @flyingrobots
/// - Issue: flyingrobots/wesley#1059 (and RFC 0001 §2.3)
/// - Expiry: remove once `WesleyIR` / `wesley schema lower` emits `schema`-level
///   directive applications (such as `schema @cliTool(...)`).
#[test]
#[should_panic(expected = "G0 counterexample: wesley schema lower dropped schema @cliTool")]
fn wesley_schema_lower_preserves_schema_cli_tool_directive() {
    let ir = lower_schema_path(&fixture("test/fixtures/cli-canon/qw.graphql"));
    let has_schema_cli_tool = ir
        .get("schemaDirectives")
        .and_then(|dirs| dirs.get("cliTool"))
        .is_some()
        || ir
            .get("schema")
            .and_then(|schema| schema.get("directives"))
            .and_then(|dirs| dirs.get("cliTool"))
            .is_some();
    assert!(
        has_schema_cli_tool,
        "G0 counterexample: wesley schema lower dropped schema @cliTool from L1 IR"
    );
}
