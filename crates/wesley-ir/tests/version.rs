//! Version admission as seen by Rust targets depending on the standalone crate.

use wesley_ir::{IR_SCHEMA_VERSION, UnsupportedIrVersion, WesleyIR};

#[test]
fn a_target_admits_the_schema_version_this_crate_implements() {
    let ir: WesleyIR = serde_json::from_value(serde_json::json!({
        "version": IR_SCHEMA_VERSION,
        "operationRoots": {},
        "types": []
    }))
    .expect("a minimal versioned IR decodes");
    assert_eq!(ir.ensure_supported_version(), Ok(()));
}

#[test]
fn a_target_can_reject_an_unknown_version_before_using_the_ir() {
    let ir: WesleyIR = serde_json::from_str(r#"{"version":"2.0.0","types":[]}"#)
        .expect("the structurally compatible document decodes");
    assert_eq!(
        ir.ensure_supported_version(),
        Err(UnsupportedIrVersion { received: "2.0.0" })
    );
}
