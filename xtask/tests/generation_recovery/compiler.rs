//! Each process builds to a private destination using the existing build
//! cache. Only live fixtures share a pinned executable, never a Cargo alias.
use super::{Paused, XTASK};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, Mutex, OnceLock, Weak},
};

pub(super) struct Compiler {
    _target: Target,
    pub(super) path: PathBuf,
    pub(super) pin: String,
}

pub(super) struct Lease(Arc<OnceLock<Compiler>>);

impl Lease {
    pub(super) fn acquire() -> Self {
        // Serialize only the handoff. Run Cargo and hash outside the mutex.
        // The last concurrent site drops the disposable output directory.
        static LIVE: Mutex<Weak<OnceLock<Compiler>>> = Mutex::new(Weak::new());
        let mut live = LIVE.lock().unwrap();
        let slot = live.upgrade().unwrap_or_default();
        *live = Arc::downgrade(&slot);
        Self(slot)
    }

    pub(super) fn compiler(&self) -> &Compiler {
        self.0.get_or_init(|| {
            let target = Target::new();
            let path = target.build();
            let pin = super::digest(&path);
            Compiler {
                _target: target,
                path,
                pin,
            }
        })
    }
}

struct Target {
    output: tempfile::TempDir,
    cache: PathBuf,
}

fn run(command: &mut Command) -> Vec<u8> {
    let result = command
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap())
        .env("CARGO_NET_OFFLINE", "true")
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    result.stdout
}

fn directories(command: &mut Command) -> (PathBuf, PathBuf) {
    let bytes = run(command.args(["metadata", "--locked", "--format-version=1", "--no-deps"]));
    let paths: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let directory = |key: &str| {
        let path = paths[key]
            .as_str()
            .unwrap_or_else(|| panic!("Cargo did not report {key}"));
        Path::new(path).canonicalize().unwrap()
    };
    (directory("target_directory"), directory("build_directory"))
}

impl Target {
    fn new() -> Self {
        // Cargo does not export an outer --target-dir to nested invocations.
        // Its integration-test scratch directory belongs to the actual build
        // tree even when a profile or a split target directory moves XTASK.
        let scratch = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .canonicalize()
            .unwrap();
        let output = tempfile::tempdir_in(&scratch).unwrap();
        let cache = scratch.parent().unwrap().to_path_buf();
        let private = Self { output, cache };
        // A Cargo that ignores build-dir would trigger a cold build. Check
        // both effective paths with the same environment before building.
        let (actual, reused) = directories(private.configure(&mut Command::new("cargo")));
        assert_eq!(actual, private.output.path().canonicalize().unwrap());
        assert_eq!(reused, private.cache);
        private
    }

    fn configure<'a>(&self, cmd: &'a mut Command) -> &'a mut Command {
        cmd.env("CARGO_TARGET_DIR", self.output.path())
            .env("CARGO_BUILD_BUILD_DIR", &self.cache)
    }

    fn build(&self) -> PathBuf {
        let stdout = run(self.configure(Command::new(XTASK).arg("built-cli")));
        let binary = PathBuf::from(String::from_utf8(stdout).unwrap().trim_end());
        let path = binary.canonicalize().unwrap();
        assert!(path.starts_with(self.output.path().canonicalize().unwrap()));
        path
    }
}

const CHILD: &str = "WESLEY_TEST_RECOVERY_SITE_BARRIERS";

pub(super) fn barrier(label: &str) {
    if env::var_os(CHILD).as_deref() == Some(std::ffi::OsStr::new("1")) {
        eprintln!("{label}");
        let mut signal = String::new();
        std::io::stdin().read_line(&mut signal).unwrap();
        assert_eq!(signal, "\n");
    }
}

#[derive(Clone, Copy)]
enum Gap {
    First,
    Second,
}

const SITE_CONTROL: &str = "distinct_sites_keep_the_compiler_outside_the_fixture_at_distinct_paths";

fn first_site(mut command: Command) -> Paused {
    command.env(CHILD, "1").args(["--exact", SITE_CONTROL]);
    let mut worker = Paused::start(command, "--nocapture");
    worker.expect("first-site");
    worker
}

fn finish_sites(mut worker: Paused) {
    worker.release("resume sites").unwrap();
    let status = worker.finish_with_diagnostics();
    assert!(status.success(), "{status}: {}", worker.transcript);
}

#[test]
fn an_outer_target_override_never_populates_the_nested_default() {
    // An outer --target-dir does not propagate to a nested Cargo process.
    // Reproduce its missing default without depending on the checkout layout.
    let sandbox = tempfile::tempdir().unwrap();
    let absent = sandbox.path().join("target");
    let mut command = Command::new(env::current_exe().unwrap());
    command
        .env_remove("CARGO_TARGET_DIR")
        .env("CARGO_BUILD_TARGET_DIR", &absent);
    let mut worker = first_site(command);
    assert!(!absent.try_exists().unwrap());
    worker.advance("second-site");
    assert!(!absent.try_exists().unwrap());
    finish_sites(worker);
    assert!(!absent.try_exists().unwrap());
}

fn exercise(gap: Gap) {
    let target = Target::new();
    let shared = target.build();
    let displaced = target.output.path().join("displaced");
    let mut command = Command::new(env::current_exe().unwrap());
    target.configure(&mut command);
    // Hold the gap open across actual first use or later acquisition. Both
    // moves are confined to this test's disposable output, never the cache.
    if matches!(gap, Gap::First) {
        fs::rename(&shared, &displaced).unwrap();
    }
    let mut worker = first_site(command);
    if matches!(gap, Gap::Second) {
        fs::rename(&shared, &displaced).unwrap();
    }
    let absent = !shared.try_exists().unwrap();
    worker.advance("second-site");
    let still_absent = !shared.try_exists().unwrap();
    assert_eq!(target.build(), shared);
    finish_sites(worker);
    assert!(
        absent && still_absent,
        "acquisition reused the shared Cargo output"
    );
}

#[test]
fn first_use_is_independent_of_the_shared_executable_gap() {
    exercise(Gap::First);
}

#[test]
fn later_sites_are_independent_of_the_shared_executable_gap() {
    exercise(Gap::Second);
}
