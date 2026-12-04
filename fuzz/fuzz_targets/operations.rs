//! Exercise GraphQL operation selection parsing at the public text boundary.
#![no_main]

use libfuzzer_sys::fuzz_target;
use wesley_core::resolve_operation_selections;

fuzz_target!(|data: &[u8]| {
    if let Ok(source) = std::str::from_utf8(data) {
        drop(resolve_operation_selections(source));
    }
});
