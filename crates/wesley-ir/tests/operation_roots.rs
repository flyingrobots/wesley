//! The `operationRoots` member of the IR wire format and its version pairing.
//!
//! Oracle: specified. IR 1.2.0 records the effective operation roots and must
//! carry them; IR 1.0.0 and 1.1.0 never recorded them, so a reader must not
//! accept roots there or invent them when they are absent.

use serde_json::{Value, json};
use wesley_ir::WesleyIR;

fn read(document: &Value) -> Result<WesleyIR, String> {
    serde_json::from_value(document.clone()).map_err(|error| error.to_string())
}

#[test]
fn current_ir_with_operation_roots_round_trips_and_is_supported() {
    let document = json!({
        "version": "1.2.0",
        "operationRoots": { "query": "Query", "subscription": "Feed" },
        "types": [],
    });

    let ir = read(&document).unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(ir.ensure_supported_version(), Ok(()));
    assert_eq!(
        serde_json::to_value(&ir).unwrap_or_else(|error| panic!("{error}")),
        document
    );
}

#[test]
fn current_ir_with_an_empty_root_set_round_trips() {
    let document = json!({ "version": "1.2.0", "operationRoots": {}, "types": [] });

    let ir = read(&document).unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(
        serde_json::to_value(&ir).unwrap_or_else(|error| panic!("{error}")),
        document
    );
}

#[test]
fn current_ir_without_operation_roots_is_refused() {
    let document = json!({ "version": "1.2.0", "types": [] });

    assert_eq!(
        read(&document).map(|_| ()),
        Err("IR 1.2.0 requires operationRoots".to_owned())
    );
}

#[test]
fn legacy_ir_with_operation_roots_is_refused() {
    for version in ["1.0.0", "1.1.0"] {
        let document = json!({
            "version": version,
            "operationRoots": { "query": "Query" },
            "types": [],
        });

        assert_eq!(
            read(&document).map(|_| ()),
            Err(format!(
                "operationRoots requires IR 1.2.0, found {version:?}"
            )),
            "version {version}"
        );
    }
}

#[test]
fn legacy_ir_is_read_without_inventing_operation_roots() {
    for version in ["1.0.0", "1.1.0"] {
        let document = json!({
            "version": version,
            "types": [{
                "name": "Query",
                "kind": "OBJECT",
                "directives": {},
                "fields": [{
                    "name": "a",
                    "type": { "base": "Int", "nullable": true, "isList": false },
                    "directives": {},
                }],
            }],
        });

        let ir = read(&document).unwrap_or_else(|error| panic!("{version}: {error}"));

        assert_eq!(ir.ensure_supported_version(), Ok(()), "version {version}");
        // Re-serializing yields the document unchanged: no root was invented.
        assert_eq!(
            serde_json::to_value(&ir).unwrap_or_else(|error| panic!("{error}")),
            document,
            "version {version}"
        );
    }
}

#[test]
fn an_unknown_operation_kind_is_refused() {
    let document = json!({
        "version": "1.2.0",
        "operationRoots": { "query": "Query", "command": "Command" },
        "types": [],
    });

    let error = read(&document).map(|_| ());

    assert!(
        matches!(&error, Err(message) if message.starts_with("unknown field `command`")),
        "{error:?}"
    );
}

#[test]
fn explicit_null_operation_root_slots_are_refused() {
    for slot in ["query", "mutation", "subscription"] {
        let document = json!({
            "version": "1.2.0",
            "operationRoots": { slot: null },
            "types": [],
        });

        let error = read(&document).map(|_| ());

        assert!(
            matches!(&error, Err(message) if message.contains("invalid type: null")),
            "slot {slot}: {error:?}"
        );
    }
}

#[test]
fn explicit_null_operation_roots_member_is_refused_in_all_versions() {
    for version in ["1.0.0", "1.1.0", "1.2.0"] {
        let document = json!({
            "version": version,
            "operationRoots": null,
            "types": [],
        });

        let error = read(&document).map(|_| ());

        assert!(
            matches!(&error, Err(message) if message.contains("invalid type: null")),
            "version {version}: {error:?}"
        );
    }
}
