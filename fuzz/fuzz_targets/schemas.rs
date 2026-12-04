//! Exercise GraphQL SDL lowering at the public text boundary.
#![no_main]

use libfuzzer_sys::fuzz_target;
use wesley_core::lower_schema_sdl;

fuzz_target!(|data: &[u8]| {
    if let Ok(source) = std::str::from_utf8(data) {
        drop(lower_schema_sdl(source));
    }
});
