//! Medium, Unix. Retain while the WG03 contributor experiment exists.
//! RFC 0002 §3 requires a complete decision before the first replacement.
//! Compare independent native emissions and every entry in disposable trees.
#![cfg(unix)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "fixture setup fails loudly"
)]

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStderr, Command, Stdio},
    sync::OnceLock,
};

const XTASK: &str = env!("CARGO_BIN_EXE_xtask");
const REVISION: &str = "1234567890123456789012345678901234567890";
const PRODUCT: &str = "output/model.rs";
const META: &str = "output/model.sha.json";
const VECTOR: &str = "state/vector.json";
const JOURNAL: &str = "state/journal.json";
const OLD: &str = "type Parcel { count: Int! }\n";
const NEW: &str = "type Parcel { count: String! }\n";

fn digest(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut result = String::new();
    for byte in Sha256::digest(bytes) {
        write!(result, "{byte:02x}").unwrap();
    }
    result
}

fn compiler() -> &'static (PathBuf, String) {
    static WESLEY: OnceLock<(PathBuf, String)> = OnceLock::new();
    WESLEY.get_or_init(|| {
        let result = Command::new(XTASK)
            .arg("built-cli")
            .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap())
            .env("CARGO_NET_OFFLINE", "true")
            .output()
            .unwrap();
        assert!(result.status.success(), "{result:?}");
        let path = PathBuf::from(String::from_utf8(result.stdout).unwrap().trim_end());
        let pin = digest(&fs::read(&path).unwrap());
        (path, pin)
    })
}

type Tree = BTreeMap<String, Option<Vec<u8>>>;

fn snapshot(root: &Path) -> Tree {
    fn visit(root: &Path, dir: &Path, tree: &mut Tree) {
        for entry in fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            let name = path
                .strip_prefix(root)
                .unwrap()
                .to_str()
                .unwrap()
                .to_owned();
            let kind = entry.file_type().unwrap();
            assert!(kind.is_file() || kind.is_dir(), "{path:?}");
            let bytes = kind.is_file().then(|| fs::read(&path).unwrap());
            assert!(tree.insert(name, bytes).is_none());
            if kind.is_dir() {
                visit(root, &path, tree);
            }
        }
    }
    let mut tree = Tree::new();
    visit(root, root, &mut tree);
    assert!(!tree.is_empty());
    tree
}

// Independent disk oracle. The emitter writes outside the fixture. WG01
// provides the expected manifest for the same declared recipe and inputs.
fn expected(sdl: &str) -> Tree {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir(root.join("source")).unwrap();
    fs::write(root.join("source/input.graphql"), sdl).unwrap();
    fs::write(root.join("Cargo.lock"), "version = 4\n").unwrap();
    let recipe = json!({
        "root":"input.graphql", "documents":[{"path":"input.graphql","imports":[]}],
        "target":"le-binary-rust", "out":"model.rs", "metadataOut":"model.sha.json"
    });
    fs::write(root.join("recipe.json"), recipe.to_string()).unwrap();
    let (binary, pin) = compiler();
    let emitted = Command::new(binary)
        .current_dir(root)
        .env_clear()
        .args([
            "emit",
            "le-binary-rust",
            "--schema",
            "source/input.graphql",
            "--out",
            "model",
            "--metadata-out",
            "meta",
            "--human",
        ])
        .output()
        .unwrap();
    assert!(emitted.status.success(), "{emitted:?}");
    let vector = Command::new(XTASK)
        .current_dir(root)
        .env_clear()
        .args(["generation-inputs", "source", "recipe.json"])
        .arg(binary)
        .args([pin.as_str(), REVISION, "Cargo.lock", "."])
        .output()
        .unwrap();
    assert!(vector.status.success(), "{vector:?}");
    Tree::from([
        (PRODUCT.into(), Some(fs::read(root.join("model")).unwrap())),
        (META.into(), Some(fs::read(root.join("meta")).unwrap())),
        (VECTOR.into(), Some(vector.stdout)),
    ])
}

struct Run {
    dir: tempfile::TempDir,
    child: Child,
    signals: BufReader<ChildStderr>,
}

impl Run {
    fn start(options: &[&str]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("Cargo.lock"), "version = 4\n").unwrap();
        let (binary, pin) = compiler();
        let mut child = Command::new(XTASK)
            .env_clear()
            .current_dir(dir.path())
            .arg("generation-stage")
            .arg(binary)
            .args([pin.as_str(), REVISION, "Cargo.lock", ".", "--step"])
            .args(options)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let signals = BufReader::new(child.stderr.take().unwrap());
        let mut run = Self {
            dir,
            child,
            signals,
        };
        run.signal("seeded");
        run
    }

    fn root(&self) -> PathBuf {
        self.dir.path().join("fixture")
    }

    fn tree(&self) -> Tree {
        snapshot(self.dir.path())
    }

    fn signal(&mut self, phase: &str) {
        let mut line = String::new();
        self.signals.read_line(&mut line).unwrap();
        assert_eq!(line, format!("{phase}\n"), "expected WG03 barrier {phase}");
    }

    fn advance(&mut self, phase: &str) {
        self.child.stdin.as_mut().unwrap().write_all(b"\n").unwrap();
        self.signal(phase);
    }

    fn finish(&mut self, exit: i32, diagnostic: &str) -> Vec<u8> {
        use std::io::Read as _;
        self.child
            .stdin
            .take()
            .unwrap()
            .write_all(b"\n\n\n\n\n\n\n")
            .unwrap();
        let mut stderr = String::new();
        self.signals.read_to_string(&mut stderr).unwrap();
        let mut stdout = Vec::new();
        self.child
            .stdout
            .take()
            .unwrap()
            .read_to_end(&mut stdout)
            .unwrap();
        assert_eq!(self.child.wait().unwrap().code(), Some(exit), "{stderr}");
        assert!(
            stderr.contains(diagnostic),
            "{diagnostic:?} missing from {stderr}"
        );
        stdout
    }
}

fn assert_reasons(bytes: &[u8], last: &str) {
    let plan: Value = serde_json::from_slice(bytes).unwrap();
    assert_eq!(plan["blocked"], !matches!(last, "replace" | "create"));
    let rows: Vec<_> = plan["paths"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| json!([row["path"], row["reason"]]))
        .collect();
    assert_eq!(
        rows,
        [
            json!(["model.rs", "replace"]),
            json!(["model.sha.json", last])
        ]
    );
}

fn observed_journal(run: &Run) -> Value {
    let schema: Value = serde_json::from_str(include_str!(
        "../../schemas/xtask-generation-journal-v1.schema.json"
    ))
    .unwrap();
    let value = serde_json::from_slice(&fs::read(run.root().join(JOURNAL)).unwrap()).unwrap();
    jsonschema::validator_for(&schema)
        .unwrap()
        .validate(&value)
        .unwrap();
    value
}

#[test]
fn two_replacements_match_native_emission_and_preview_in_fresh_roots() {
    let old = expected(OLD);
    let new = expected(NEW);
    let mut preview = Run::start(&["--dry-run"]);
    let before = preview.tree();
    let plan = preview.finish(2, "pending");
    assert_reasons(&plan, "replace");
    assert_eq!(before, preview.tree());
    for _ in 0..2 {
        let mut run = Run::start(&[]);
        assert_eq!(before, run.tree());
        let mut after = before.clone();
        for path in [PRODUCT, META, VECTOR] {
            let name = format!("fixture/{path}");
            assert_ne!(old[path], new[path], "non-vacuous change at {path}");
            assert_eq!(after[&name], old[path]);
            after.insert(name, new[path].clone());
        }
        assert_eq!(run.finish(0, "prepared"), plan);
        assert_eq!(run.tree(), after);
    }
}

#[test]
fn a_last_target_conflict_preserves_every_byte() {
    for options in [&[][..], &["--dry-run"][..]] {
        let mut run = Run::start(options);
        fs::write(run.root().join(META), b"local edit\r\n").unwrap();
        fs::create_dir(run.root().join(".empty")).unwrap();
        fs::write(run.root().join(".sentinel"), b"outside").unwrap();
        let before = run.tree();
        assert_reasons(&run.finish(1, "generation ownership"), "conflict");
        assert_eq!(run.tree(), before);
    }
}

#[test]
fn creating_metadata_requires_an_unowned_destination_to_be_absent() {
    let mut clean = Run::start(&["--new-metadata"]);
    let mut after = clean.tree();
    assert!(!after.contains_key("fixture/output/model.sha.json"));
    for (path, bytes) in expected(NEW) {
        after.insert(format!("fixture/{path}"), bytes);
    }
    clean.advance("planned");
    clean.advance("prepared");
    let journal = observed_journal(&clean);
    assert_eq!(
        journal.pointer("/operations/1/oldSha256"),
        Some(&Value::Null)
    );
    assert_eq!(journal.pointer("/operations/1/backup"), Some(&Value::Null));
    assert_reasons(&clean.finish(0, VECTOR), "create");
    assert_eq!(clean.tree(), after);
    let mut collision = Run::start(&["--new-metadata"]);
    fs::write(collision.root().join(META), b"unowned").unwrap();
    let before = collision.tree();
    assert_reasons(&collision.finish(1, "generation ownership"), "unowned");
    assert_eq!(collision.tree(), before);
}

#[test]
fn writer_admission_is_exclusive_before_staging() {
    let mut run = Run::start(&[]);
    let competitor = File::open(run.root().join("state/writer.lock")).unwrap();
    competitor.try_lock().unwrap();
    let before = run.tree();
    run.finish(1, "writer lock");
    assert_eq!(run.tree(), before);
    drop(competitor);
}

#[test]
fn every_changed_fact_after_planning_invalidates_admission() {
    for path in [
        "fixture/source/input.graphql",
        "fixture/recipe.json",
        "Cargo.lock",
        "fixture/state/vector.json",
        "fixture/output/model.sha.json",
    ] {
        let mut run = Run::start(&[]);
        run.advance("planned");
        fs::write(run.dir.path().join(path), "edited").unwrap();
        let before = run.tree();
        run.finish(2, "changed");
        assert_eq!(run.tree(), before, "{path}");
    }
}

#[test]
fn an_empty_directory_added_under_lock_blocks_the_first_rename() {
    let mut run = Run::start(&[]);
    run.advance("planned");
    run.advance("prepared");
    fs::create_dir(run.root().join("output/.unexpected")).unwrap();
    let before = run.tree();
    run.finish(2, "changed");
    assert_eq!(run.tree(), before);
}

#[test]
fn a_last_minute_edit_after_staging_blocks_the_first_rename() {
    for path in [META, "output/.model.rs.new", "state/model.rs.old", JOURNAL] {
        let mut run = Run::start(&[]);
        run.advance("planned");
        run.advance("prepared");
        fs::write(run.root().join(path), "late").unwrap();
        let before = run.tree();
        run.finish(2, "changed");
        assert_eq!(run.tree(), before, "{path}");
    }
}

#[test]
fn unfinished_recovery_material_blocks_new_staging() {
    let mut run = Run::start(&[]);
    fs::write(run.root().join(JOURNAL), "{}\n").unwrap();
    let before = run.tree();
    run.finish(2, "unfinished");
    assert_eq!(run.tree(), before);
}

// Golden WG03 operation layout. Build identities from independent emissions.
// A process killed at a barrier cannot run any Drop-based recovery.
#[test]
fn an_interruption_retains_backups_until_after_manifest_replacement() {
    let old = expected(OLD);
    let new = expected(NEW);
    let mut operations = Vec::new();
    let mut prepared = Tree::new();
    for path in [PRODUCT, META, VECTOR] {
        let (dir, name) = path.split_once('/').unwrap();
        let backup = format!("state/{name}.old");
        let staged = format!("{dir}/.{name}.new");
        operations.push(json!({"path":path,"backup":backup,"staged":staged,"operation":"replace",
            "oldSha256":digest(old[path].as_ref().unwrap()), "newSha256":digest(new[path].as_ref().unwrap())}));
        prepared.insert(backup, old[path].clone());
        prepared.insert(staged, new[path].clone());
    }
    let mut journal = json!({"journalVersion":1,"operations":operations});
    journal.sort_all_objects();
    prepared.insert(JOURNAL.into(), Some(format!("{journal}\n").into_bytes()));
    for seed in 0..=3 {
        let mut run = Run::start(&[]);
        let mut wanted = snapshot(&run.root());
        wanted.extend(prepared.clone());
        run.advance("planned");
        run.advance("prepared");
        assert_eq!(observed_journal(&run), journal);
        let competitor = File::open(run.root().join("state/writer.lock")).unwrap();
        assert!(matches!(
            competitor.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        for path in [PRODUCT, META, VECTOR].into_iter().take(seed) {
            run.advance(path);
            let (dir, name) = path.split_once('/').unwrap();
            wanted.remove(&format!("{dir}/.{name}.new"));
            wanted.insert(path.into(), new[path].clone());
        }
        run.child.kill().unwrap();
        assert!(!run.child.wait().unwrap().success());
        competitor.try_lock().unwrap();
        assert_eq!(snapshot(&run.root()), wanted, "interruption seed {seed}");
    }
}

#[test]
fn a_local_edit_to_unchanged_metadata_also_blocks_replacement() {
    let mut run = Run::start(&[]);
    fs::write(run.root().join("source/input.graphql"), OLD).unwrap();
    let mut recipe: Value =
        serde_json::from_slice(&fs::read(run.root().join("recipe.json")).unwrap()).unwrap();
    recipe["codecImport"] = json!("crate::changed");
    fs::write(run.root().join("recipe.json"), recipe.to_string()).unwrap();
    fs::write(run.root().join(META), b"local metadata").unwrap();
    let before = run.tree();
    assert_reasons(&run.finish(1, "generation ownership"), "local-edit");
    assert_eq!(run.tree(), before);
}

#[test]
fn an_unexpected_empty_output_directory_blocks_the_plan() {
    let mut run = Run::start(&[]);
    fs::create_dir(run.root().join("output/empty")).unwrap();
    let before = run.tree();
    run.finish(2, "unexpected");
    assert_eq!(run.tree(), before);
}

#[test]
fn a_replaced_directory_with_identical_files_invalidates_the_plan() {
    let mut run = Run::start(&[]);
    run.advance("planned");
    let original = run.dir.path().join("original");
    fs::rename(run.root().join("output"), &original).unwrap();
    fs::create_dir(run.root().join("output")).unwrap();
    for file in ["model.rs", "model.sha.json"] {
        fs::rename(original.join(file), run.root().join("output").join(file)).unwrap();
    }
    let before = run.tree();
    run.finish(2, "changed");
    assert_eq!(run.tree(), before);
}

#[test]
fn the_fixture_never_adopts_an_existing_write_root() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("fixture")).unwrap();
    fs::write(dir.path().join("fixture/.private"), b"preserve").unwrap();
    fs::write(dir.path().join("Cargo.lock"), b"version = 4\n").unwrap();
    let before = snapshot(dir.path());
    let (binary, pin) = compiler();
    let result = Command::new(XTASK)
        .env_clear()
        .current_dir(dir.path())
        .arg("generation-stage")
        .arg(binary)
        .args([pin.as_str(), REVISION, "Cargo.lock", "."])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    assert!(String::from_utf8_lossy(&result.stderr).contains("create fixture"));
    assert_eq!(snapshot(dir.path()), before);
}

// Oracle: RFC 0002 §3. A writer may publish only the file it flushed. A
// byte-for-byte copy has a different identity even when its digest is equal.
enum Substitution {
    Copy,
    CopyWithNewMode,
    ModeOnly,
}

fn interrupt_after(boundaries: &[&str], relative: &str, action: Substitution) {
    use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};

    let mut run = Run::start(&[]);
    run.advance("planned");
    run.advance("prepared");
    for boundary in boundaries {
        run.advance(boundary);
    }
    let path = run.root().join(relative);
    let original = fs::metadata(&path).unwrap();
    let contents = run.tree();
    for name in [
        JOURNAL,
        "state/model.rs.old",
        "state/model.sha.json.old",
        "state/vector.json.old",
        META,
        VECTOR,
    ] {
        assert!(contents[&format!("fixture/{name}")].is_some(), "{name}");
    }
    let altered_mode = fs::Permissions::from_mode(original.permissions().mode() ^ 0o200);
    match action {
        Substitution::Copy | Substitution::CopyWithNewMode => {
            let copy = path.with_extension("substitute");
            fs::copy(&path, &copy).unwrap();
            if matches!(action, Substitution::CopyWithNewMode) {
                fs::set_permissions(&copy, altered_mode).unwrap();
            }
            fs::rename(copy, &path).unwrap();
        }
        Substitution::ModeOnly => fs::set_permissions(&path, altered_mode).unwrap(),
    }
    let swapped = fs::metadata(&path).unwrap();
    assert_eq!(
        original.ino() == swapped.ino(),
        matches!(action, Substitution::ModeOnly)
    );
    assert_eq!(
        original.mode() == swapped.mode(),
        matches!(action, Substitution::Copy)
    );
    assert_eq!(
        run.tree(),
        contents,
        "only identity or mode changed at {relative}"
    );
    run.finish(2, "changed");
    assert_eq!(
        run.tree(),
        contents,
        "retain every byte after substitution at {relative}"
    );
    let retained = fs::metadata(&path).unwrap();
    assert_eq!(
        (retained.ino(), retained.mode()),
        (swapped.ino(), swapped.mode())
    );
}

#[test]
#[ignore = "WG03 review F-1 red checkpoint"]
fn substituting_a_flushed_sibling_after_the_first_rename_stops_publication() {
    interrupt_after(
        &[PRODUCT],
        "output/.model.sha.json.new",
        Substitution::CopyWithNewMode,
    );
}

#[test]
#[ignore = "WG03 review F-1 red checkpoint"]
fn a_same_byte_replacement_of_an_already_published_file_stops_the_next_step() {
    interrupt_after(&[PRODUCT], PRODUCT, Substitution::Copy);
    interrupt_after(&[PRODUCT, META], PRODUCT, Substitution::Copy);
    interrupt_after(&[PRODUCT, META, VECTOR], VECTOR, Substitution::Copy);
}

#[test]
#[ignore = "WG03 review F-1 red checkpoint"]
fn same_byte_substitutions_of_recovery_material_prevent_cleanup() {
    for path in ["state/model.rs.old", "state/vector.json.old", JOURNAL] {
        interrupt_after(&[PRODUCT, META, VECTOR], path, Substitution::Copy);
    }
}

#[test]
#[ignore = "WG03 review F-1 red checkpoint"]
fn mode_changes_on_the_same_inode_invalidate_publication() {
    for path in [
        PRODUCT,
        "output/.model.sha.json.new",
        "state/.vector.json.new",
    ] {
        interrupt_after(&[PRODUCT], path, Substitution::ModeOnly);
    }
}
