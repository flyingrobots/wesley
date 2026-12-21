//! Unix process recovery, RFC 0002 §4. Keep while the fixture protocol exists.
//! Large (30 s per schedule group). An actual killed child cannot run destructors.
//! Compare every entry with a tree captured before staging, including absence.
#![cfg(unix)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test setup fails loudly"
)]

use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStderr, Command, Output, Stdio},
    sync::OnceLock,
};

const XTASK: &str = env!("CARGO_BIN_EXE_xtask");
const REVISION: &str = "0123456789012345678901234567890123456789";
const PRODUCT: &str = "output/model.rs";
const META: &str = "output/model.sha.json";
const VECTOR: &str = "state/vector.json";
const STAGE: &str = "generation-stage";
const RECOVER: &str = "generation-recover";

type Tree = BTreeMap<PathBuf, Option<Vec<u8>>>;

fn snapshot(root: &Path) -> Tree {
    fn walk(root: &Path, directory: &Path, tree: &mut Tree) {
        for entry in fs::read_dir(directory).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            let kind = entry.file_type().unwrap();
            assert!(kind.is_dir() || kind.is_file(), "{path:?}");
            let name = path.strip_prefix(root).unwrap().to_owned();
            let bytes = kind.is_file().then(|| fs::read(&path).unwrap());
            assert!(tree.insert(name, bytes).is_none());
            if kind.is_dir() {
                walk(root, &path, tree);
            }
        }
    }
    let mut tree = Tree::new();
    walk(root, root, &mut tree);
    assert!(tree.contains_key(Path::new("fixture/state/vector.json")));
    tree
}

fn build() -> &'static (PathBuf, String) {
    static COMPILER: OnceLock<(PathBuf, String)> = OnceLock::new();
    COMPILER.get_or_init(|| {
        let result = Command::new(XTASK)
            .arg("built-cli")
            .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap())
            .env("CARGO_NET_OFFLINE", "true")
            .output()
            .unwrap();
        assert!(result.status.success(), "{result:?}");
        let binary = PathBuf::from(String::from_utf8(result.stdout).unwrap().trim_end());
        use std::fmt::Write as _;
        let mut pin = String::new();
        for byte in Sha256::digest(fs::read(&binary).unwrap()) {
            write!(pin, "{byte:02x}").unwrap();
        }
        (binary, pin)
    })
}

struct Site {
    dir: tempfile::TempDir,
    seed: &'static [&'static str],
}

impl Site {
    fn new(seed: &'static [&'static str]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("Cargo.lock"), "version = 4\n").unwrap();
        Self { dir, seed }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join("fixture").join(name)
    }

    fn tree(&self) -> Tree {
        snapshot(self.dir.path())
    }

    fn command(&self, command: &str) -> Command {
        let mut child = Command::new(XTASK);
        child.current_dir(self.dir.path()).env_clear().arg(command);
        if command == "generation-read" {
            child.arg(".");
        } else {
            let (binary, pin) = build();
            child
                .arg(binary)
                .args([pin.as_str(), REVISION, "Cargo.lock", "."])
                .args(self.seed);
        }
        child
    }

    fn run(&self, command: &str, code: i32, message: &str) -> Output {
        let result = self.command(command).output().unwrap();
        let diagnostic = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(code), "{command}: {diagnostic}");
        assert!(
            diagnostic.contains(message),
            "{command}: missing {message:?} in {diagnostic}"
        );
        result
    }

    fn interrupted(&self, seed: usize) -> Tree {
        let mut stage = Paused::start(self.command(STAGE), "--step");
        stage.expect("seeded");
        let before = self.tree();
        stage.advance("planned");
        stage.advance("prepared");
        for name in [PRODUCT, META, VECTOR].into_iter().take(seed) {
            stage.advance(name);
        }
        stage.kill();
        assert_ne!(self.tree(), before, "interruption seed {seed}");
        before
    }
}

struct Paused {
    child: Child,
    signal: BufReader<ChildStderr>,
}

impl Paused {
    fn start(mut command: Command, option: &str) -> Self {
        let mut child = command
            .arg(option)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let signal = BufReader::new(child.stderr.take().unwrap());
        Self { child, signal }
    }

    fn expect(&mut self, phase: &str) {
        let mut line = String::new();
        self.signal.read_line(&mut line).unwrap();
        assert_eq!(line, format!("{phase}\n"), "expected barrier {phase}");
    }

    fn advance(&mut self, phase: &str) {
        self.child.stdin.as_mut().unwrap().write_all(b"\n").unwrap();
        self.expect(phase);
    }

    fn kill(mut self) {
        use std::os::unix::process::ExitStatusExt as _;
        self.child.kill().unwrap();
        assert_eq!(self.child.wait().unwrap().signal(), Some(9));
    }
}

#[test]
#[ignore = "WG04 #1178 recovery implementation follows"]
fn restart_restores_the_prior_set_at_each_replacement_boundary() {
    for seed in 0..=3 {
        for options in [&[][..], &["--new-metadata"][..]] {
            eprintln!("restart seed {seed} {options:?}");
            let site = Site::new(options);
            let before = site.interrupted(seed);
            let restored = site.run(RECOVER, 0, "");
            assert_eq!(site.tree(), before);
            assert_eq!(restored.stdout, fs::read(site.path(VECTOR)).unwrap());
            assert_eq!(site.run("generation-read", 0, "").stdout, restored.stdout);
            assert_eq!(site.tree(), before);
        }
    }
}

#[test]
#[ignore = "WG04 #1178 recovery implementation follows"]
fn an_intervening_edit_blocks_recovery_before_the_first_effect() {
    for name in [
        PRODUCT,
        META,
        VECTOR,
        "state/model.rs.old",
        "output/.model.sha.json.new",
        "state/journal.json",
        "source/input.graphql",
    ] {
        let site = Site::new(&[]);
        site.interrupted(1);
        fs::write(site.path(name), b"intervening edit").unwrap();
        let edited = site.tree();
        let result = site.run(RECOVER, 2, "changed");
        assert!(result.stdout.is_empty());
        assert_eq!(site.tree(), edited, "{name}");
    }
}

#[test]
#[ignore = "WG04 #1178 recovery implementation follows"]
fn recovery_respects_the_original_writer_lock() {
    let site = Site::new(&[]);
    site.interrupted(2);
    let lock = File::open(site.path("state/writer.lock")).unwrap();
    lock.try_lock().unwrap();
    let before = site.tree();
    site.run(RECOVER, 1, "writer lock");
    assert_eq!(site.tree(), before);
    drop(lock);
    site.run(RECOVER, 0, "");
}

#[test]
#[ignore = "WG04 #1178 recovery implementation follows"]
fn a_reader_refuses_an_unfinished_transaction_after_process_death() {
    let site = Site::new(&[]);
    site.interrupted(1);
    let before = site.tree();
    assert!(
        site.run("generation-read", 2, "unfinished")
            .stdout
            .is_empty()
    );
    assert_eq!(site.tree(), before);
}

#[test]
#[ignore = "WG04 #1178 recovery implementation follows"]
fn rollback_itself_can_be_interrupted_after_each_restoration() {
    for seed in 0..=3 {
        let site = Site::new(&["--new-metadata"]);
        let before = site.interrupted(3);
        let mut recovery = Paused::start(site.command(RECOVER), "--step");
        recovery.expect("rollback");
        for name in [PRODUCT, META, VECTOR].into_iter().take(seed) {
            recovery.advance(name);
        }
        recovery.kill();
        site.run(RECOVER, 0, "");
        assert_eq!(site.tree(), before, "stacked fault {seed}");
    }
}
