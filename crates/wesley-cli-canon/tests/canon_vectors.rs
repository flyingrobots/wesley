//! Golden vector, JSON Schema, JCS canonicalization, and invariance tests for
//! `wesley.cli.canon/v1` (RFC 0001 §5).
//!
//! Oracle (Testing Standard rule 6):
//! - Golden `qw` digest: independent RFC 8785 JCS + SHA-256 computation in
//!   `test/fixtures/cli-canon/qw.canon.sha256`.
//! - Wire schema: `schemas/wesley-cli-canon-v1.schema.json` (Draft 2020-12).
//! - JCS ordering: RFC 8785 §3.2.3 UTF-16 code-unit ordering.

use serde_json::{Value, json};
use wesley_cli_canon::{
    canonicalize_jcs, canonicalize_value_jcs, decode_strict_json, fingerprint_v1, validate_canon,
};

const QW_CANON_JSON: &str = include_str!("../../../test/fixtures/cli-canon/qw.canon.json");
const QW_CANON_SHA256: &str = include_str!("../../../test/fixtures/cli-canon/qw.canon.sha256");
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

#[test]
fn qw_canon_fixture_decodes_canonicalizes_and_matches_golden_sha256() {
    let canon = decode_strict_json(QW_CANON_JSON).expect("qw.canon.json must decode");
    let validated = validate_canon(&canon).expect("qw.canon.json must validate");
    let canonical_bytes = canonicalize_jcs(&validated).expect("JCS canonicalization must succeed");

    // RFC 0001 §5: UTF-8 with no BOM and no trailing newline.
    assert!(!canonical_bytes.starts_with(b"\xEF\xBB\xBF"));
    assert!(!canonical_bytes.ends_with(b"\n"));

    let expected_digest = QW_CANON_SHA256.trim();
    assert_eq!(expected_digest.len(), 64);
    let actual_digest = fingerprint_v1(&validated).expect("fingerprint must succeed");
    assert_eq!(actual_digest, expected_digest);
}

#[test]
fn source_order_invariance_preserves_canonical_bytes_and_fingerprint() {
    let baseline = decode_strict_json(QW_CANON_JSON).expect("baseline must decode");
    let baseline_bytes = canonicalize_jcs(&baseline).expect("baseline JCS");
    let baseline_digest = fingerprint_v1(&baseline).expect("baseline digest");

    // Reorder JSON object keys, commands, flags, exclusive group members,
    // object fields, enum values, and types.
    let reordered_json = r#"{
      "types": [
        {
          "values": [{ "name": "FULL" }, { "name": "FAST" }],
          "name": "VerifyMode",
          "kind": "ENUM"
        },
        {
          "fields": [
            { "type": { "nullable": false, "name": "String", "kind": "SCALAR" }, "name": "root" },
            { "type": { "nullable": false, "name": "Boolean", "kind": "SCALAR" }, "name": "ok" },
            { "type": { "nullable": false, "name": "String", "kind": "SCALAR" }, "name": "manifestPath" },
            { "type": { "nullable": false, "name": "String", "kind": "SCALAR" }, "name": "lockPath" },
            { "type": { "nullable": false, "name": "String", "kind": "SCALAR" }, "name": "kind" }
          ],
          "name": "InstallResult",
          "kind": "OBJECT"
        }
      ],
      "results": [
        { "rootType": "InstallResult", "version": "1.0.0", "id": "qw.install.result" }
      ],
      "commands": [
        {
          "emits": [],
          "exclusiveGroups": [],
          "flags": [
            {
              "default": "FAST",
              "type": { "required": true, "list": false, "name": "VerifyMode", "kind": "ENUM" },
              "name": "mode",
              "long": "--mode"
            }
          ],
          "positionals": [
            {
              "type": { "required": true, "list": true, "name": "String", "kind": "SCALAR" },
              "name": "roots",
              "rest": true,
              "index": 0
            }
          ],
          "network": false,
          "idempotent": true,
          "intent": "Verify a local WARPSpace",
          "argsType": "VerifyArgs",
          "path": ["warpspace", "verify"],
          "id": "warpspace.verify"
        },
        {
          "emits": [{ "version": "1.0.0", "id": "qw.install.result" }],
          "exclusiveGroups": [
            { "members": ["manifestPos", "manifestFlag"], "group": "manifestSource" }
          ],
          "flags": [
            { "default": false, "type": { "required": true, "list": false, "name": "Boolean", "kind": "SCALAR" }, "name": "skipSync", "long": "--skip-sync" },
            { "type": { "required": false, "list": false, "name": "String", "kind": "SCALAR" }, "name": "root", "long": "--root" },
            { "default": false, "type": { "required": true, "list": false, "name": "Boolean", "kind": "SCALAR" }, "name": "quiet", "short": "-q", "long": "--quiet" },
            { "type": { "required": false, "list": false, "name": "String", "kind": "SCALAR" }, "name": "manifestFlag", "long": "--manifest" },
            { "type": { "required": false, "list": false, "name": "String", "kind": "SCALAR" }, "name": "lock", "long": "--lock" },
            { "default": false, "type": { "required": true, "list": false, "name": "Boolean", "kind": "SCALAR" }, "name": "allowDirty", "long": "--allow-dirty" }
          ],
          "positionals": [
            { "type": { "required": false, "list": false, "name": "String", "kind": "SCALAR" }, "name": "manifestPos", "rest": false, "index": 0 }
          ],
          "network": true,
          "idempotent": false,
          "description": "Install a WARPSpace.",
          "intent": "Lock, sync, project runtime, and verify a WARPSpace",
          "argsType": "InstallArgs",
          "path": ["install"],
          "id": "install"
        }
      ],
      "tool": {
        "description": "CLI contract, not a GraphQL execution service.",
        "intent": "Manage WARPSpace",
        "version": "1.0.0",
        "name": "qw"
      },
      "profile": "cli/v1",
      "format": "wesley.cli.canon/v1"
    }"#;

    let reordered = decode_strict_json(reordered_json).expect("reordered JSON must decode");
    let reordered_bytes = canonicalize_jcs(&reordered).expect("reordered JCS");
    let reordered_digest = fingerprint_v1(&reordered).expect("reordered digest");

    assert_eq!(reordered_bytes, baseline_bytes);
    assert_eq!(reordered_digest, baseline_digest);
}

#[test]
fn jcs_sorts_object_keys_by_utf16_code_units_not_utf8_bytes() {
    // U+10000 (UTF-8: F0 90 80 80, UTF-16: D800 DC00) must sort BEFORE
    // U+E000 (UTF-8: EE 80 80, UTF-16: E000) per RFC 8785 §3.2.3.
    let val = json!({
        "\u{E000}": 1,
        "\u{10000}": 2
    });
    let bytes = canonicalize_value_jcs(&val).expect("JCS must serialize valid Unicode keys");
    let rendered = String::from_utf8(bytes).expect("JCS output must be UTF-8");
    assert_eq!(rendered, "{\"𐀀\":2,\"\u{E000}\":1}");
}

#[test]
fn jcs_preserves_unicode_prose_without_normalization() {
    // U+00E9 (NFC é) vs "e\u{0301}" (NFD e + combining acute) must not be normalized.
    let nfc = "caf\u{00E9} — résumé";
    let nfd = "cafe\u{0301} — re\u{0301}sume\u{0301}";

    let v_nfc = json!({ "text": nfc });
    let v_nfd = json!({ "text": nfd });

    let b_nfc = canonicalize_value_jcs(&v_nfc).expect("NFC JCS");
    let b_nfd = canonicalize_value_jcs(&v_nfd).expect("NFD JCS");

    assert_ne!(b_nfc, b_nfd);
    assert_eq!(
        String::from_utf8(b_nfc).expect("utf8"),
        format!("{{\"text\":\"{nfc}\"}}")
    );
    assert_eq!(
        String::from_utf8(b_nfd).expect("utf8"),
        format!("{{\"text\":\"{nfd}\"}}")
    );
}
