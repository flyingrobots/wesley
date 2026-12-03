//! Linear-memory ABI for the browser host.
use crate::{compile_sdl, serialize_err};

const MAX_SCHEMA_BYTES: usize = 1_048_576;

/// Allocate `len` bytes in WASM linear memory for host writes.
///
/// Returns a null pointer if the one MiB input limit is exceeded or allocation fails.
#[expect(unsafe_code, reason = "C ABI export required by wasm32 host")]
// SAFETY: This ABI name is unique in the WebAssembly module.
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
/// A non-null, nonempty buffer must be live, exclusively owned by the caller,
/// and allocated by this module with exact length `len`. Do not use it again after this call.
#[expect(unsafe_code, reason = "C ABI deallocation for wasm32 host")]
// SAFETY: This ABI name is unique in the WebAssembly module.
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
/// A non-null input within the size limit must refer to `len` readable,
/// initialized bytes in a single allocation that remains live and unchanged
/// for the duration of the call. The bytes may contain invalid UTF-8.
#[expect(unsafe_code, reason = "C ABI entry point for wasm32 host")]
// SAFETY: This ABI name is unique in the WebAssembly module.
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
