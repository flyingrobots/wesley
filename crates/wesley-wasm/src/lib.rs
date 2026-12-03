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
const MAX_SCHEMA_BYTES: usize = 1_048_576;

/// Allocate `len` bytes in WASM linear memory for host writes.
///
/// Returns a null pointer if the one MiB input limit is exceeded or allocation fails.
#[cfg(target_arch = "wasm32")]
#[allow(unsafe_code, reason = "C ABI export required by wasm32 host")]
#[unsafe(no_mangle)]
pub extern "C" fn wesley_alloc(len: usize) -> *mut u8 {
    let mut buffer = Vec::new();
    if len > MAX_SCHEMA_BYTES || buffer.try_reserve_exact(len).is_err() {
        return std::ptr::null_mut();
    }
    buffer.resize(len, 0_u8);
    Box::into_raw(buffer.into_boxed_slice()).cast::<u8>()
}

/// Free a buffer previously allocated by `wesley_alloc` or returned by `wesley_compile`.
///
/// # Safety
/// `ptr` must have been allocated by this module with exact length `len`.
#[cfg(target_arch = "wasm32")]
#[allow(unsafe_code, reason = "C ABI deallocation for wasm32 host")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wesley_free(ptr: *mut u8, len: usize) {
    if ptr.is_null() || len == 0 {
        return;
    }
    let slice = std::ptr::slice_from_raw_parts_mut(ptr, len);
    // SAFETY: Caller guarantees `ptr` and `len` came from `Box::into_raw` on a boxed `[u8]`.
    drop(unsafe { Box::from_raw(slice) });
}

/// Compile UTF-8 SDL at `(ptr, len)` and return packed `(out_ptr << 32) | out_len`.
/// Returns zero if the input pointer is null or its length exceeds the one MiB limit.
///
/// # Safety
/// `(ptr, len)` must point to a valid UTF-8 byte slice in WASM linear memory.
#[cfg(target_arch = "wasm32")]
#[allow(unsafe_code, reason = "C ABI entry point for wasm32 host")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wesley_compile(ptr: *const u8, len: usize) -> u64 {
    if ptr.is_null() || len > MAX_SCHEMA_BYTES {
        return 0;
    }
    // SAFETY: Caller guarantees `(ptr, len)` is valid for reads of `len` bytes.
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    let result = match std::str::from_utf8(bytes) {
        Ok(sdl) => compile_sdl(sdl),
        Err(err) => serialize_err(format!("invalid UTF-8 input: {err}")),
    };
    let out = result.into_bytes().into_boxed_slice();
    let out_len = out.len();
    let out_ptr = Box::into_raw(out).cast::<u8>().addr();
    u64::try_from(out_ptr).unwrap_or(0).wrapping_shl(32) | u64::try_from(out_len).unwrap_or(0)
}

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
