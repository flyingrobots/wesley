//! WebAssembly browser bridge for the Wesley GraphQL compiler and emitters.
//!
//! Exposes a minimal linear-memory ABI (`wesley_alloc`, `wesley_free`, `wesley_compile`)
//! so `site/` can invoke `wesley-core`, `wesley-emit-rust`, and `wesley-emit-typescript`
//! directly in the browser without `wasm-bindgen-cli`.

use serde::Serialize;
use wesley_core::{compute_registry_hash, lower_schema_sdl};
use wesley_emit_rust::emit_rust;
use wesley_emit_typescript::emit_typescript;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CompileOk {
    ok: bool,
    registry_hash: String,
    ir_json: String,
    rust: String,
    typescript: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CompileErr {
    ok: bool,
    error: String,
}

fn serialize_err(message: impl Into<String>) -> String {
    let err = CompileErr {
        ok: false,
        error: message.into(),
    };
    serde_json::to_string(&err)
        .unwrap_or_else(|_| String::from(r#"{"ok":false,"error":"serialization error"}"#))
}

/// Compile GraphQL SDL into Wesley L1 IR JSON, registry hash, Rust, and TypeScript.
pub fn compile_sdl(sdl: &str) -> String {
    let ir = match lower_schema_sdl(sdl) {
        Ok(ir) => ir,
        Err(err) => return serialize_err(err.to_string()),
    };

    let registry_hash = match compute_registry_hash(&ir) {
        Ok(hash) => hash,
        Err(err) => return serialize_err(err.to_string()),
    };

    let ir_json = match serde_json::to_string_pretty(&ir) {
        Ok(json) => json,
        Err(err) => return serialize_err(err.to_string()),
    };

    let rust = emit_rust(&ir);
    let typescript = emit_typescript(&ir);

    let out = CompileOk {
        ok: true,
        registry_hash,
        ir_json,
        rust,
        typescript,
    };
    serde_json::to_string(&out).unwrap_or_else(|err| serialize_err(err.to_string()))
}

#[cfg(target_arch = "wasm32")]
mod abi;

#[cfg(target_arch = "wasm32")]
pub use abi::{wesley_alloc, wesley_compile, wesley_free};

#[cfg(test)]
mod tests {
    use super::compile_sdl;

    #[test]
    fn compiles_valid_sdl_to_ir_rust_and_typescript() {
        let sdl = r#"
            type User @wes_table {
              id: ID! @wes_pk
              email: String! @wes_unique
            }
        "#;
        let raw = compile_sdl(sdl);
        let parsed: serde_json::Value =
            serde_json::from_str(&raw).expect("compile_sdl must return valid JSON");
        assert_eq!(parsed["ok"], serde_json::Value::Bool(true));
        assert!(parsed["irJson"].as_str().unwrap_or("").contains("\"User\""));
        assert!(
            parsed["rust"]
                .as_str()
                .unwrap_or("")
                .contains("pub struct User")
        );
        assert!(
            parsed["typescript"]
                .as_str()
                .unwrap_or("")
                .contains("interface User")
        );
        assert!(!parsed["registryHash"].as_str().unwrap_or("").is_empty());
    }

    #[test]
    fn reports_error_on_invalid_sdl() {
        let raw = compile_sdl("type Broken {");
        let parsed: serde_json::Value =
            serde_json::from_str(&raw).expect("compile_sdl must return valid JSON on error");
        assert_eq!(parsed["ok"], serde_json::Value::Bool(false));
        assert!(!parsed["error"].as_str().unwrap_or("").is_empty());
    }
}
