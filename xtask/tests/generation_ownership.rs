//! Medium. Keep while native ownership planning consumes WG01 vectors.
//! Oracle: RFC 0002 §2 table 2.1. Generate each side independently and compare
//! the complete fixture before and after each invocation, including refusals.
#![cfg(unix)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test setup fails loudly"
)]

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::OnceLock,
};

const XTASK: &str = env!("CARGO_BIN_EXE_xtask");
const REVISION: &str = "1234567890123456789012345678901234567890";
const PRODUCT: &str = "src/product.rs";
const RETIRED: &str = "retired.rs";
const OLD: &str = "crate::old";
const NEW: &str = "crate::new";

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

fn fixture() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for child in ["source", "output/src", "scratch"] {
        fs::create_dir_all(dir.path().join(child)).unwrap();
    }
    fs::write(
        dir.path().join("source/input.graphql"),
        "type Parcel { count: Int! }\n",
    )
    .unwrap();
    fs::write(dir.path().join("Cargo.lock"), "version = 4\n").unwrap();
    recipe(dir.path(), PRODUCT, NEW);
    dir
}

fn recipe(root: &Path, path: &str, import: &str) {
    let recipe = json!({
        "root":"input.graphql", "documents":[{"path":"input.graphql","imports":[]}],
        "target":"le-binary-rust", "out":path, "codecImport":import
    });
    fs::write(root.join("recipe.json"), recipe.to_string()).unwrap();
}

fn command(root: &Path, name: &str) -> Command {
    let (path, pin) = compiler();
    let mut cmd = Command::new(XTASK);
    cmd.current_dir(root)
        .env_clear()
        .args([name, "source", "recipe.json"])
        .arg(path)
        .args([pin, REVISION, "Cargo.lock", "scratch"]);
    cmd
}

fn freeze(root: &Path) -> Vec<u8> {
    let result = command(root, "generation-inputs").output().unwrap();
    assert!(result.status.success(), "{result:?}");
    result.stdout
}

// Direct emission supplies the observed bytes. Neither manifest nor planner
// may decide what is actually on disk.
fn emit(import: &str, file: &str) -> Vec<u8> {
    let dir = fixture();
    let result = Command::new(&compiler().0)
        .current_dir(dir.path())
        .env_clear()
        .args([
            "emit",
            "le-binary-rust",
            "--schema",
            "source/input.graphql",
            "--codec-import",
            import,
            "--out",
            "product",
            "--metadata-out",
            "meta",
        ])
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    fs::read(dir.path().join(file)).unwrap()
}

fn bytes(version: &str) -> &'static [u8] {
    static BEFORE: OnceLock<Vec<u8>> = OnceLock::new();
    static AFTER: OnceLock<Vec<u8>> = OnceLock::new();
    static METADATA: OnceLock<Vec<u8>> = OnceLock::new();
    match version {
        OLD => BEFORE.get_or_init(|| emit(OLD, "product")),
        NEW => AFTER.get_or_init(|| emit(NEW, "product")),
        "meta" => METADATA.get_or_init(|| emit(NEW, "meta")),
        "edit" => b"local\r\n",
        _ => panic!("unknown version {version}"),
    }
}

fn prior(root: &Path, path: &str, import: &str) -> String {
    recipe(root, path, import);
    let vector = freeze(root);
    fs::write(root.join("prior.json"), &vector).unwrap();
    recipe(root, PRODUCT, NEW);
    digest(&vector)
}

#[derive(Debug, PartialEq)]
enum Entry {
    Directory,
    File(Vec<u8>),
    Link(PathBuf),
}

fn snapshot(dir: &Path) -> BTreeMap<PathBuf, Entry> {
    let mut entries = BTreeMap::new();
    for child in fs::read_dir(dir).unwrap() {
        let path = child.unwrap().path();
        let kind = path.symlink_metadata().unwrap().file_type();
        let entry = if kind.is_dir() {
            entries.extend(snapshot(&path));
            Entry::Directory
        } else if kind.is_symlink() {
            Entry::Link(fs::read_link(&path).unwrap())
        } else {
            Entry::File(fs::read(&path).unwrap())
        };
        entries.insert(path, entry);
    }
    entries
}

fn plan(root: &Path, pin: Option<&str>) -> Output {
    let before = snapshot(root);
    let mut cmd = command(root, "generation-ownership");
    cmd.arg("output");
    if let Some(hash) = pin {
        cmd.args(["prior.json", hash]);
    }
    let result = cmd.output().unwrap();
    assert_eq!(snapshot(root), before, "plan changed the fixture");
    result
}

fn report(result: &Output, code: i32) -> Value {
    static REPORT: OnceLock<jsonschema::Validator> = OnceLock::new();
    assert_eq!(result.status.code(), Some(code), "{result:?}");
    let value: Value = serde_json::from_slice(&result.stdout).unwrap();
    let validator = REPORT.get_or_init(|| {
        let schema = include_str!("../../schemas/xtask-generation-ownership-v1.schema.json");
        jsonschema::validator_for(&serde_json::from_str(schema).unwrap()).unwrap()
    });
    validator.validate(&value).unwrap();
    assert_eq!(value["blocked"], code == 1);
    assert_eq!(value["event"], "generation.ownership");
    value
}

fn row(
    path: &str,
    reason: &str,
    recorded: Option<&str>,
    observed: Option<&str>,
    generated: Option<&str>,
) -> Value {
    let record = |v| json!({"target":"le-binary-rust","sha256":digest(bytes(v))});
    json!({"path":path,"reason":reason,"recorded":recorded.map(record),
        "diskSha256":observed.map(|v| digest(bytes(v))),"regenerated":generated.map(record)})
}

fn compare(path: &str, m: Option<&str>, d: Option<&str>, reason: &str, code: i32) {
    let dir = fixture();
    let root = dir.path();
    let pin = m.map(|import| prior(root, path, import));
    if let Some(version) = d {
        fs::write(root.join("output").join(path), bytes(version)).unwrap();
    }
    let proposed = freeze(root);
    let expected = if path == PRODUCT {
        vec![row(path, reason, m, d, Some(NEW))]
    } else {
        vec![
            row(path, reason, m, d, None),
            row(PRODUCT, "create", None, None, Some(NEW)),
        ]
    };
    let actual = report(&plan(root, pin.as_deref()), code);
    assert_eq!(actual["paths"], json!(expected), "{reason}");
    assert_eq!(actual["priorSha256"], json!(pin));
    assert_eq!(actual["proposedSha256"], digest(&proposed));
}

macro_rules! comparisons {
    ($($case:ident, $path:expr, $m:expr, $d:expr, $reason:literal, $code:literal;)+) => {
        $(
            #[test]
            fn $case() {
                compare($path, $m, $d, $reason, $code);
            }
        )+
    };
}

// M and D choose independent bytes. R always emits NEW at PRODUCT.
comparisons! {
    matching_bytes_are_preserved, PRODUCT, Some(NEW), Some(NEW), "preserve", 0;
    unchanged_old_bytes_can_be_replaced, PRODUCT, Some(OLD), Some(OLD), "replace", 0;
    local_edits_block_generation, PRODUCT, Some(NEW), Some("edit"), "local-edit", 1;
    stale_records_require_review, PRODUCT, Some(OLD), Some(NEW), "review", 1;
    three_different_values_conflict, PRODUCT, Some(OLD), Some("edit"), "conflict", 1;
    matching_unowned_bytes_require_adoption, PRODUCT, None, Some(NEW), "adopt", 1;
    unowned_overwrite_is_refused, PRODUCT, None, Some("edit"), "unowned", 1;
    missing_tracked_output_requires_restoration, PRODUCT, Some(NEW), None, "restore", 1;
    stale_missing_output_still_requires_restoration, PRODUCT, Some(OLD), None, "restore", 1;
    obsolete_files_require_explicit_prune, RETIRED, Some(OLD), Some(OLD), "prune", 1;
    edited_obsolete_files_are_protected, RETIRED, Some(OLD), Some("edit"), "edited-retired", 1;
    absent_obsolete_files_retire_the_record, RETIRED, Some(OLD), None, "retire", 0;
    unexpected_disk_entries_block_verification, RETIRED, None, Some("edit"), "unexpected", 1;
    new_destinations_can_be_created, PRODUCT, None, None, "create", 0;
}

#[test]
fn lockfile_drift_is_visible_across_fresh_roots_even_when_every_byte_matches() {
    let run = || {
        let dir = fixture();
        let root = dir.path();
        let pin = prior(root, PRODUCT, NEW);
        fs::write(root.join("output").join(PRODUCT), bytes(NEW)).unwrap();
        fs::write(root.join("Cargo.lock"), "version = 4\n# new pin\n").unwrap();
        let result = plan(root, Some(&pin));
        let value = report(&result, 0);
        assert_eq!(
            value["paths"],
            json!([row(PRODUCT, "preserve", Some(NEW), Some(NEW), Some(NEW))])
        );
        assert_eq!(value["inputChanges"], json!(["generator"]));
        assert_ne!(value["priorSha256"], value["proposedSha256"]);
        result.stdout
    };
    assert_eq!(run(), run());
}

#[test]
fn the_report_includes_nested_disk_only_files_in_sorted_order() {
    let dir = fixture();
    let root = dir.path();
    let pin = prior(root, PRODUCT, OLD);
    fs::write(root.join("output").join(PRODUCT), bytes(OLD)).unwrap();
    fs::create_dir_all(root.join("output/z/sub")).unwrap();
    for path in ["z/sub/last", "abc"] {
        fs::write(root.join("output").join(path), bytes("edit")).unwrap();
    }
    let observed = report(&plan(root, Some(&pin)), 1);
    assert_eq!(
        observed["paths"],
        json!([
            row("abc", "unexpected", None, Some("edit"), None),
            row(PRODUCT, "replace", Some(OLD), Some(OLD), Some(NEW)),
            row("z/sub/last", "unexpected", None, Some("edit"), None)
        ])
    );
}

fn refused(result: &Output, reason: &str) {
    assert_eq!(result.status.code(), Some(2), "{reason}: {result:?}");
    assert!(result.stdout.is_empty(), "{reason}: {result:?}");
    assert!(
        String::from_utf8_lossy(&result.stderr).contains(reason),
        "{reason}: {result:?}"
    );
}

fn forged(root: &Path, change: impl FnOnce(&mut Value)) -> String {
    let mut vector: Value = serde_json::from_slice(&freeze(root)).unwrap();
    change(&mut vector);
    vector.sort_all_objects();
    let text = format!("{vector}\n");
    fs::write(root.join("prior.json"), &text).unwrap();
    digest(text.as_bytes())
}

// WG01 joins dependencies before their importer with one LF. Leave the root
// empty so the merged SDL and emitted product still match the original fixture.
fn prior_with_import(root: &Path, import: &str) -> String {
    let source = fs::read_to_string(root.join("source/input.graphql")).unwrap();
    let imported = source.strip_suffix('\n').unwrap();
    forged(root, |vector| {
        vector["inputs"]["documents"] = json!({
            "input.graphql": {"imports":[import], "sha256":digest(b"")},
            (import): {"imports":[], "sha256":digest(imported.as_bytes())}
        });
        let pairs = json!([["input.graphql", ""], [import, imported]]);
        vector["sdlDigest"] = json!(digest(format!("{pairs}\n").as_bytes()));
    })
}

// RFC 0002 §2 requires a verifiable prior even when all three products agree.
#[test]
#[ignore = "WG02 #1176 F-1 until the graph validation fix"]
fn a_prior_document_used_as_a_directory_cannot_authorize_matching_output() {
    let dir = fixture();
    let root = dir.path();
    let pin = prior_with_import(root, "input.graphql/child");
    fs::write(root.join("output").join(PRODUCT), bytes(NEW)).unwrap();
    refused(&plan(root, Some(&pin)), "document path collision");
}

#[test]
#[ignore = "WG02 #1176 F-1 until the graph validation fix"]
fn a_prior_document_used_as_a_directory_is_refused_before_output_access() {
    let dir = fixture();
    let root = dir.path();
    let pin = prior_with_import(root, "input.graphql/child");
    fs::rename(root.join("output"), root.join("unavailable")).unwrap();
    refused(&plan(root, Some(&pin)), "document path collision");
}

#[test]
fn prior_documents_with_a_shared_filename_prefix_are_valid_siblings() {
    let dir = fixture();
    let root = dir.path();
    let pin = prior_with_import(root, "input.graphql-extra");
    fs::write(root.join("output").join(PRODUCT), bytes(NEW)).unwrap();
    let observed = report(&plan(root, Some(&pin)), 0);
    assert_eq!(
        observed["paths"],
        json!([row(PRODUCT, "preserve", Some(NEW), Some(NEW), Some(NEW))])
    );
}

#[test]
fn escaped_prior_paths_are_rejected_before_destination_access() {
    let dir = fixture();
    let root = dir.path();
    let pin = forged(root, |vector| {
        vector["files"] = json!({"../source/input.graphql": vector["files"][PRODUCT]});
        vector["inputs"]["options"]["out"] = json!("../source/input.graphql");
    });
    // Even a missing destination must not mask an invalid prior path.
    fs::rename(root.join("output"), root.join("unavailable")).unwrap();
    refused(&plan(root, Some(&pin)), "unsafe logical path");
}

#[test]
fn the_prior_digest_must_match_independent_evidence() {
    let dir = fixture();
    prior(dir.path(), PRODUCT, NEW);
    refused(&plan(dir.path(), Some(&"0".repeat(64))), "prior digest");
}

#[test]
fn prior_records_must_agree_with_their_declared_target() {
    let dir = fixture();
    let pin = forged(dir.path(), |vector| {
        vector["files"][PRODUCT]["target"] = json!("typescript");
    });
    refused(&plan(dir.path(), Some(&pin)), "target");
}

#[test]
fn an_incomplete_input_identity_cannot_grant_ownership() {
    let dir = fixture();
    let pin = forged(dir.path(), |vector| {
        vector["inputs"]["generator"]
            .as_object_mut()
            .unwrap()
            .remove("revision");
    });
    refused(&plan(dir.path(), Some(&pin)), "prior");
}

#[test]
fn case_collisions_across_disk_and_recipe_are_refused() {
    let dir = fixture();
    fs::write(dir.path().join("output/src/PRODUCT.rs"), "mine").unwrap();
    refused(&plan(dir.path(), None), "collision");
}

#[test]
fn a_directory_in_place_of_a_file_is_not_absence() {
    let dir = fixture();
    fs::create_dir(dir.path().join("output").join(PRODUCT)).unwrap();
    refused(&plan(dir.path(), None), "collision");
}

#[test]
fn linked_output_ancestors_are_refused() {
    let dir = fixture();
    let root = dir.path();
    fs::rename(root.join("output/src"), root.join("outside")).unwrap();
    std::os::unix::fs::symlink("../outside", root.join("output/src")).unwrap();
    refused(&plan(root, None), "link");
}

#[test]
fn hard_linked_files_cannot_be_admitted_as_outputs() {
    let dir = fixture();
    let root = dir.path();
    fs::hard_link(root.join("Cargo.lock"), root.join("output").join(PRODUCT)).unwrap();
    refused(&plan(root, None), "link");
}

#[test]
fn edited_metadata_blocks_a_safe_product_replacement() {
    let dir = fixture();
    let root = dir.path();
    let configure = |import| {
        recipe(root, PRODUCT, import);
        let path = root.join("recipe.json");
        let mut input: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        input["metadataOut"] = json!("z.json");
        fs::write(path, input.to_string()).unwrap();
    };
    configure(OLD);
    let recorded = freeze(root);
    fs::write(root.join("prior.json"), &recorded).unwrap();
    fs::write(root.join("output").join(PRODUCT), bytes(OLD)).unwrap();
    fs::write(root.join("output/z.json"), bytes("edit")).unwrap();
    configure(NEW);
    let observed = report(&plan(root, Some(&digest(&recorded))), 1);
    assert_eq!(
        observed["paths"],
        json!([
            row(PRODUCT, "replace", Some(OLD), Some(OLD), Some(NEW)),
            row(
                "z.json",
                "local-edit",
                Some("meta"),
                Some("edit"),
                Some("meta")
            )
        ])
    );
}

#[test]
fn repeated_keys_in_a_pinned_prior_are_refused() {
    let dir = fixture();
    let root = dir.path();
    let vector = String::from_utf8(freeze(root)).unwrap();
    let repeated = vector.replacen('{', r#"{"vectorVersion":1,"#, 1);
    fs::write(root.join("prior.json"), &repeated).unwrap();
    refused(&plan(root, Some(&digest(repeated.as_bytes()))), "prior");
}

#[test]
fn an_escaped_recipe_is_refused_before_destination_access() {
    let dir = fixture();
    let root = dir.path();
    recipe(root, "../source/input.graphql", NEW);
    fs::rename(root.join("output"), root.join("unavailable")).unwrap();
    refused(&plan(root, None), "unsafe logical path");
}
