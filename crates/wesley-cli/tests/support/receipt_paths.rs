//! Keep a test child’s working directory and fallback receipts inside its fixture.
use std::{path::Path, process::Command};

pub(super) fn use_fixture(command: &mut Command, directory: &Path) {
    command
        .current_dir(directory)
        .env("XDG_STATE_HOME", directory.join("state"))
        .env("HOME", directory);
}
