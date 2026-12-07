//! Scratch paths for CLI integration tests.

pub(super) fn temp_dir(label: &str) -> tempfile::TempDir {
    tempfile::Builder::new()
        .prefix(label)
        .tempdir()
        .expect("create an owned test directory")
}
