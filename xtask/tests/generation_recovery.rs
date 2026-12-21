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

impl Paused {
    fn until(&mut self, label: &str) {
        let mut line = String::new();
        for _ in 0..160 {
            line.clear();
            self.signal.read_line(&mut line).unwrap();
            assert!(!line.is_empty(), "missing boundary {label}");
            if line.trim_end() == label {
                break;
            }
            self.child.stdin.as_mut().unwrap().write_all(b"\n").unwrap();
        }
        assert_eq!(line.trim_end(), label, "trace exceeded 160 events");
    }
}

#[test]
fn a_restore_interrupted_before_sync_requires_a_new_file_flush() {
    let site = Site::new(&[]);
    let before = site.interrupted(2);
    let mut first = Paused::start(site.command(RECOVER), "--trace");
    first.until("file-written");
    first.kill();
    let interrupted = site.tree();
    let mut second = Paused::start(site.command(RECOVER), "--trace");
    second.expect("resumed-file-synced");
    assert_eq!(site.tree(), interrupted);
    second.kill();
    site.run(RECOVER, 0, "");
    assert_eq!(site.tree(), before);
}

#[test]
fn an_interrupted_cleanup_can_only_retain_the_complete_new_set() {
    let expected = Site::new(&[]);
    expected.run(STAGE, 0, "");
    let site = Site::new(&[]);
    let mut stage = Paused::start(site.command(STAGE), "--trace");
    stage.until("removed");
    stage.kill();
    assert!(!site.path("state/model.rs.old").exists());
    assert!(site.path("state/journal.json").is_file());
    let mut recovery = Paused::start(site.command(RECOVER), "--trace");
    recovery.until("removed");
    recovery.kill();
    assert!(!site.path("state/model.sha.json.old").exists());
    assert!(site.path("state/journal.json").is_file());
    site.run(RECOVER, 0, "");
    assert_eq!(site.tree(), expected.tree());
}

#[test]
fn a_missing_backup_is_not_a_cleanup_receipt() {
    let site = Site::new(&[]);
    site.interrupted(3);
    fs::rename(
        site.path("state/model.rs.old"),
        site.dir.path().join("displaced"),
    )
    .unwrap();
    let edited = site.tree();
    site.run(RECOVER, 2, "changed");
    assert_eq!(site.tree(), edited);
}

#[test]
fn a_new_inode_with_identical_content_is_an_intervening_edit() {
    use std::os::unix::fs::MetadataExt as _;
    for path in [
        "fixture/output/model.rs",
        "fixture/state/model.rs.old",
        ".generation-recovery",
    ] {
        let site = Site::new(&[]);
        site.interrupted(1);
        let prior = site.tree();
        let file = site.dir.path().join(path);
        let inode = fs::metadata(&file).unwrap().ino();
        let swap = site.dir.path().join("swap");
        fs::copy(&file, &swap).unwrap();
        fs::rename(&swap, &file).unwrap();
        let replacement = fs::metadata(&file).unwrap().ino();
        assert_ne!(replacement, inode);
        assert_eq!(site.tree(), prior);
        site.run(RECOVER, 2, "changed");
        assert_eq!(site.tree(), prior);
        assert_eq!(fs::metadata(&file).unwrap().ino(), replacement);
    }
}

#[test]
fn a_reader_holds_a_shared_lock_and_discards_a_changed_snapshot() {
    let site = Site::new(&[]);
    site.run(STAGE, 0, "");
    let mut reader = Paused::start(site.command("generation-read"), "--step");
    reader.expect("reading");
    let parallel = site.run("generation-read", 0, "");
    assert_eq!(parallel.stdout, fs::read(site.path(VECTOR)).unwrap());
    site.run(RECOVER, 1, "writer lock");
    fs::write(site.path(META), "concurrent edit").unwrap();
    let edited = site.tree();
    reader
        .child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"\n")
        .unwrap();
    let result = reader.child.wait_with_output().unwrap();
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    assert_eq!(site.tree(), edited);
}

#[test]
fn an_aliased_writer_is_refused_before_lock_admission() {
    let site = Site::new(&[]);
    site.interrupted(1);
    let alias = site.dir.path().join("other");
    fs::hard_link(site.path("state/writer.lock"), &alias).unwrap();
    let foreign = File::open(alias).unwrap();
    foreign.try_lock().unwrap();
    let before = site.tree();
    site.run(RECOVER, 2, "changed");
    assert_eq!(site.tree(), before);
}

#[test]
fn a_torn_recovery_record_never_authorizes_cleanup() {
    let site = Site::new(&[]);
    site.interrupted(3);
    let progress = site.dir.path().join(".generation-recovery");
    let mut bytes = fs::read(&progress).unwrap();
    let schema: serde_json::Value = serde_json::from_str(include_str!(
        "../../schemas/xtask-generation-recovery-v1.schema.json"
    ))
    .unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    let records: Vec<serde_json::Value> = bytes
        .split_inclusive(|b| *b == b'\n')
        .map(|line| {
            let row = serde_json::from_slice(line).unwrap();
            validator.validate(&row).unwrap();
            assert_eq!(line, format!("{row}\n").as_bytes());
            row
        })
        .collect();
    // The normal seed has 7 provisional creations then 3 replacements.
    // Each gets an intent and a checkpoint in addition to the initial seal.
    assert_eq!(records.len(), 21);
    assert_eq!(
        records.last().unwrap().pointer("/1/0"),
        Some(&serde_json::json!([null, 10]))
    );
    assert_eq!(bytes.pop(), Some(b'\n'));
    fs::write(progress, bytes).unwrap();
    let edited = site.tree();
    site.run(RECOVER, 2, "changed");
    assert_eq!(site.tree(), edited);
}

#[test]
fn a_changed_mode_on_an_unsealed_restore_blocks_its_publication() {
    use std::os::unix::fs::PermissionsExt as _;
    let site = Site::new(&[]);
    site.interrupted(1);
    let mut worker = Paused::start(site.command(RECOVER), "--trace");
    worker.until("file-written");
    worker.kill();
    let sibling = site.path("output/.model.rs.new");
    let mode = fs::Permissions::from_mode(0o644);
    fs::set_permissions(&sibling, mode).unwrap();
    let before = site.tree();
    site.run(RECOVER, 2, "changed");
    assert_eq!(site.tree(), before);
    assert_eq!(
        fs::metadata(sibling).unwrap().permissions().mode() & 0o777,
        0o644
    );
}
