//! RFC 0002 §§2–6. Large Unix process tests. Keep while the override command exists.
//! Compare every entry to the fixture before publication or immediately after an
//! intervention. Process interruption tests do not exercise device persistence.
use super::{META, PRODUCT, Paused, RECOVER, STAGE, Site, Tree, VECTOR, digest, fs};
use serde_json::{Value, json};
use std::{
    os::unix::fs::MetadataExt as _,
    path::Path,
    process::{Command, Output},
};

const OVERRIDE: &str = "generation-override";
const SOURCE: &str = "source/input.graphql";
const EDIT: &[u8] = b"retained local edit\0\xff";
const NEXT: &[u8] = b"later local edit\0\x80";

struct Edited {
    site: Site,
    clean: Tree,
    retained: tempfile::TempDir,
}

fn checked(result: Output, code: i32, diagnostic: &str) -> Vec<u8> {
    // Temporary active red checkpoint for #1180. Any different failure or
    // unexpected pass must fail this test. Remove when the command lands.
    let missing =
        b"unknown xtask command `generation-override`\nRun `cargo xtask --help` for usage.\n";
    assert!(
        result.status.code() != Some(2) || !result.stdout.is_empty() || result.stderr != missing,
        "WG06 checkpoint matched the exact absent-command response"
    );
    let observed = String::from_utf8_lossy(&result.stderr);
    assert_eq!(result.status.code(), Some(code), "{observed}");
    assert!(
        observed.contains(diagnostic),
        "expected {diagnostic:?}, saw {observed:?}"
    );
    if code != 0 {
        assert!(result.stdout.is_empty(), "unexpected receipt {result:?}");
    }
    result.stdout
}

fn identity(path: &Path) -> (u64, u64, u32) {
    let meta = fs::symlink_metadata(path).unwrap();
    (meta.dev(), meta.ino(), meta.mode())
}

impl Edited {
    fn new(paths: &[&str]) -> Self {
        let site = Site::new(&[]);
        let seed = site.command(STAGE).arg("--dry-run").output().unwrap();
        assert_eq!(seed.status.code(), Some(2), "{seed:?}");
        assert!(String::from_utf8_lossy(&seed.stderr).contains("generation changes pending"));
        fs::write(site.path(SOURCE), b"type Parcel { count: Int! }\n").unwrap();
        let clean = site.tree();
        for path in paths {
            fs::write(site.path(path), EDIT).unwrap();
        }
        let retained = tempfile::tempdir().unwrap();
        for (path, copy) in [
            (PRODUCT, "model.rs"),
            (META, "model.sha.json"),
            (VECTOR, "vector.json"),
        ] {
            fs::copy(site.path(path), retained.path().join(copy)).unwrap();
        }
        Self {
            site,
            clean,
            retained,
        }
    }

    fn preview(&self, paths: &[&str]) -> Output {
        self.site
            .command(OVERRIDE)
            .arg("preview")
            .args(paths)
            .output()
            .unwrap()
    }

    fn review(&self, paths: &[&str]) -> Value {
        let before = self.site.tree();
        let bytes = checked(self.preview(paths), 0, "");
        assert_eq!(self.site.tree(), before);
        fs::write(self.retained.path().join("review.json"), &bytes).unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    fn pin(&self) -> String {
        digest(&self.retained.path().join("review.json"))
    }

    fn command(&self, action: &str) -> Command {
        let mut command = self.site.command(OVERRIDE);
        command
            .arg(action)
            .arg(self.pin())
            .arg(self.retained.path().canonicalize().unwrap());
        command
    }

    fn finish(&self, action: &str, expected: &str) -> Value {
        let bytes = checked(self.command(action).output().unwrap(), 0, "");
        let receipt: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(receipt["outcome"], expected);
        assert_eq!(receipt["reviewSha256"], self.pin());
        receipt
    }

    fn refused(&self, mut command: Command) {
        let before = self.site.tree();
        let identities = || {
            before
                .keys()
                .map(|name| identity(&self.site.dir.path().join(name)))
                .collect::<Vec<_>>()
        };
        let initial = identities();
        checked(command.output().unwrap(), 2, "changed");
        assert_eq!(self.site.tree(), before);
        assert_eq!(identities(), initial);
    }
}

#[test]
#[should_panic(expected = "WG06 checkpoint matched the exact absent-command response")]
fn only_the_listed_edit_is_replaced_and_the_receipt_identifies_its_bytes() {
    for path in [PRODUCT, META] {
        let case = Edited::new(&[path]);
        let other = if path == PRODUCT { META } else { PRODUCT };
        let untouched = identity(&case.site.path(other));
        let prior = digest(&case.site.path(VECTOR));
        let observed = digest(&case.site.path(path));
        let review = case.review(&[path]);
        assert_eq!(review["plan"]["blocked"], true);
        assert_eq!(review["plan"]["priorSha256"], prior);
        assert_eq!(review["plan"]["proposedSha256"], prior);
        let receipt = case.finish("--force", "installed");
        assert_eq!(case.site.tree(), case.clean);
        assert_eq!(untouched, identity(&case.site.path(other)));
        let effects = json!([{"path":path,"observedSha256":observed,"replacementSha256":digest(&case.site.path(path))}]);
        assert_eq!(review["replacements"], effects);
        assert_eq!(receipt["replacements"], effects);
        assert_eq!(receipt["vectorSha256"], prior);
        assert_eq!(
            case.site.run("generation-read", 0, "").stdout,
            fs::read(case.site.path(VECTOR)).unwrap()
        );
    }
}

#[test]
#[should_panic(expected = "WG06 checkpoint matched the exact absent-command response")]
fn a_second_edit_after_review_invalidates_the_whole_plan() {
    let case = Edited::new(&[PRODUCT, META]);
    case.review(&[PRODUCT, META]);
    fs::write(case.site.path(META), NEXT).unwrap();
    case.refused(case.command("--force"));
}

#[test]
#[should_panic(expected = "WG06 checkpoint matched the exact absent-command response")]
fn a_same_byte_inode_swap_invalidates_the_review() {
    let case = Edited::new(&[PRODUCT]);
    case.review(&[PRODUCT]);
    let separate = case.retained.path().join("swap");
    fs::write(&separate, EDIT).unwrap();
    fs::rename(&separate, case.site.path(PRODUCT)).unwrap();
    case.refused(case.command("--force"));
}

#[test]
#[should_panic(expected = "WG06 checkpoint matched the exact absent-command response")]
fn changing_the_retained_copy_cannot_reauthorize_a_later_edit() {
    let case = Edited::new(&[PRODUCT]);
    case.review(&[PRODUCT]);
    fs::write(case.retained.path().join("model.rs"), NEXT).unwrap();
    fs::write(case.site.path(PRODUCT), NEXT).unwrap();
    case.refused(case.command("--force"));
}

#[test]
#[should_panic(expected = "WG06 checkpoint matched the exact absent-command response")]
fn an_unowned_destination_blocks_the_whole_review() {
    let case = Edited::new(&[PRODUCT]);
    fs::write(case.site.path("output/extra"), b"unowned").unwrap();
    let before = case.site.tree();
    checked(
        case.preview(&[PRODUCT, "output/extra"]),
        2,
        "override rejected",
    );
    assert_eq!(case.site.tree(), before);
    checked(case.preview(&[PRODUCT]), 2, "override rejected");
    assert_eq!(case.site.tree(), before);
}

#[test]
#[should_panic(expected = "WG06 checkpoint matched the exact absent-command response")]
fn all_different_content_is_a_conflict_even_if_explicitly_listed() {
    let case = Edited::new(&[PRODUCT]);
    fs::write(case.site.path(SOURCE), b"type Parcel { count: String! }\n").unwrap();
    let before = case.site.tree();
    checked(case.preview(&[PRODUCT]), 2, "override rejected");
    assert_eq!(case.site.tree(), before);
}

#[test]
#[should_panic(expected = "WG06 checkpoint matched the exact absent-command response")]
fn only_the_exact_nonempty_local_edit_set_can_be_reviewed() {
    let case = Edited::new(&[META]);
    let before = case.site.tree();
    for paths in [
        &[][..],
        &[META, META],
        &[PRODUCT],
        &[PRODUCT, META],
        &["../state/vector.json"],
        &[VECTOR],
    ] {
        checked(case.preview(paths), 2, "override rejected");
        assert_eq!(case.site.tree(), before, "{paths:?}");
    }
    fs::write(case.site.path(PRODUCT), EDIT).unwrap();
    checked(case.preview(&[META]), 2, "override rejected");
}

#[test]
#[should_panic(expected = "WG06 checkpoint matched the exact absent-command response")]
fn a_change_under_lock_prevents_the_next_rename() {
    for pause in ["planned", "prepared", PRODUCT] {
        let case = Edited::new(&[PRODUCT, META]);
        case.review(&[PRODUCT, META]);
        let mut writer = Paused::start(case.command("--force"), "--step");
        writer.until(pause);
        fs::write(case.site.path(META), NEXT).unwrap();
        let observed = case.site.tree();
        writer.release(pause).unwrap();
        let status = writer.finish_with_diagnostics();
        assert_eq!(status.code(), Some(2), "{pause} {}", writer.transcript);
        assert!(
            writer.transcript.contains("changed"),
            "{}",
            writer.transcript
        );
        assert_eq!(case.site.tree(), observed, "{pause}");
    }
}

#[test]
#[should_panic(expected = "WG06 checkpoint matched the exact absent-command response")]
fn a_second_interruption_still_restores_exact_edited_bytes() {
    let case = Edited::new(&[PRODUCT, META]);
    case.review(&[PRODUCT, META]);
    let edited = case.site.tree();
    let mut writer = Paused::start(case.command("--force"), "--step");
    writer.until(VECTOR);
    writer.kill();
    let interrupted = case.site.tree();
    case.site.run("generation-read", 2, "unfinished");
    case.site.run(RECOVER, 2, "changed");
    assert_eq!(case.site.tree(), interrupted);
    let mut rollback = Paused::start(case.command("recover"), "--step");
    rollback.until(PRODUCT);
    rollback.kill();
    case.finish("recover", "restored-edits");
    assert_eq!(case.site.tree(), edited);
    case.site.run("generation-read", 2, "changed");
}

#[test]
#[should_panic(expected = "WG06 checkpoint matched the exact absent-command response")]
fn only_the_cleanup_rename_commits_a_reviewed_edit() {
    for (seed, phase) in [(0, "cleanup-intent-synced"), (1, "renamed")] {
        let case = Edited::new(&[PRODUCT]);
        case.review(&[PRODUCT]);
        let edited = case.site.tree();
        let mut writer = Paused::start(case.command("--force"), "--trace");
        writer.until(VECTOR);
        writer.release(phase).unwrap();
        writer.until(phase);
        writer.kill();
        case.site.run("generation-read", 2, "unfinished");
        if seed == 0 {
            case.finish("recover", "restored-edits");
            assert_eq!(case.site.tree(), edited, "cut {seed}");
        } else {
            case.finish("recover", "installed");
            assert_eq!(case.site.tree(), case.clean, "cut {seed}");
            case.site.run("generation-read", 0, "");
        }
    }
}

#[test]
#[should_panic(expected = "WG06 checkpoint matched the exact absent-command response")]
fn a_different_pin_or_rewritten_review_authorizes_nothing() {
    let case = Edited::new(&[PRODUCT]);
    let mut review = case.review(&[PRODUCT]);
    let mut wrong = case.site.command(OVERRIDE);
    wrong
        .arg("--force")
        .arg("f".repeat(64))
        .arg(case.retained.path().canonicalize().unwrap());
    case.refused(wrong);
    review["replacements"][0]["path"] = json!("output/extra");
    fs::write(
        case.retained.path().join("review.json"),
        serde_json::to_vec(&review).unwrap(),
    )
    .unwrap();
    case.refused(case.command("--force"));
}

#[test]
#[should_panic(expected = "WG06 checkpoint matched the exact absent-command response")]
fn a_changed_approval_during_publication_preserves_the_interrupted_state() {
    let case = Edited::new(&[PRODUCT, META]);
    case.review(&[PRODUCT, META]);
    let mut writer = Paused::start(case.command("--force"), "--step");
    writer.until(PRODUCT);
    let approval = case.retained.path().join("review.json");
    let bytes = fs::read(&approval).unwrap();
    fs::write(&approval, b"{}\n").unwrap();
    let interrupted = case.site.tree();
    writer.release(PRODUCT).unwrap();
    assert_eq!(
        writer.finish_with_diagnostics().code(),
        Some(2),
        "{}",
        writer.transcript
    );
    assert!(writer.transcript.contains("changed"));
    assert_eq!(case.site.tree(), interrupted);
    case.refused(case.command("recover"));
    fs::write(&approval, bytes).unwrap();
    case.finish("recover", "restored-edits");
}

#[test]
#[should_panic(expected = "WG06 checkpoint matched the exact absent-command response")]
fn a_link_to_identical_retained_bytes_is_not_a_tracked_destination() {
    let case = Edited::new(&[PRODUCT]);
    case.review(&[PRODUCT]);
    let path = case.site.path(PRODUCT);
    let saved = case.retained.path().join("model.rs");
    let outside = tempfile::tempdir().unwrap();
    fs::rename(&path, outside.path().join("old")).unwrap();
    std::os::unix::fs::symlink(&saved, &path).unwrap();
    let original = identity(&path);
    checked(case.command("--force").output().unwrap(), 2, "");
    assert_eq!(original, identity(&path));
    assert_eq!(fs::read_link(path).unwrap(), saved);
    assert_eq!(fs::read(saved).unwrap(), EDIT);
}
