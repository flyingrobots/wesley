//! Keep a sibling child from inheriting a writable fixture executable.
//! Retain while parallel Unix tests create and launch private executables.

use std::{
    fs, io,
    os::unix::fs::PermissionsExt,
    path::Path,
    process::{Command, Output, Stdio},
    sync::Mutex,
};

// One lock per integration test process. A descriptor marked close-on-exec
// can still be inherited between fork and exec, causing ETXTBSY on Linux.
// Resolve the compiler OnceLock before writing. Its initializer may launch
// a child. While holding this lock, do only executable I/O or spawn. Never
// initialize the compiler, wait for children or drain their pipes under it.
static LAUNCH: Mutex<()> = Mutex::new(());

pub(super) fn write_executable(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let _writer = LAUNCH.lock().unwrap();
    fs::write(path, bytes)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))
}

pub(super) trait FixtureCommand {
    fn fixture_output(&mut self) -> io::Result<Output>;
}

impl FixtureCommand for Command {
    fn fixture_output(&mut self) -> io::Result<Output> {
        self.stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let child = {
            let _launcher = LAUNCH.lock().unwrap();
            self.spawn()?
        };
        child.wait_with_output()
    }
}
