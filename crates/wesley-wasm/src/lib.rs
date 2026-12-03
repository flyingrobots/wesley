//! WebAssembly browser bridge for the Wesley GraphQL compiler.
//!
//! Exposes a minimal linear-memory ABI (`wesley_alloc`, `wesley_free`, `wesley_compile`)
//! so `site/` can invoke `wesley-core` directly in the browser without `wasm-bindgen-cli`.

use serde::Serialize;
use wesley_core::{compute_registry_hash, lower_schema_sdl};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct CompileOk {
    ok: bool,
    registry_hash: String,
    ir_json: String,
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

/// Compile GraphQL SDL into Wesley L1 IR JSON and its registry hash.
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

    let out = CompileOk {
        ok: true,
        registry_hash,
        ir_json,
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
    fn compiles_valid_sdl_to_ir() {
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
        let ir_json = parsed["irJson"]
            .as_str()
            .expect("compile_sdl must include the serialized IR");
        let ir: serde_json::Value =
            serde_json::from_str(ir_json).expect("irJson must be valid JSON");
        assert_eq!(ir["types"][0]["name"], "User");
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
