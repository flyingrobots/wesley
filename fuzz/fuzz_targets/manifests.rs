//! Exercise project-manifest loading at the public text boundary.
#![no_main]

use libfuzzer_sys::fuzz_target;
use wesley_core::load_project_manifest;

fuzz_target!(|data: &[u8]| {
    if let Ok(source) = std::str::from_utf8(data) {
        drop(load_project_manifest(source));
    }
});
