//! Real process cuts at restart and commit boundaries in the native fixture.
//! A process kill does not model lost device writes or power failure.
use super::{META, Paused, RECOVER, STAGE, Site, VECTOR, fs};

const LOG: &str = ".generation-recovery";
const MARKER: &str = "state/.generation-cleanup";

fn stop_after_vector(site: &Site, barrier: &str) {
    let mut writer = Paused::start(site.command(STAGE), "--trace");
    writer.until(VECTOR);
    writer.release(barrier).unwrap();
    writer.until(barrier);
    writer.kill();
}

fn check_read(site: &Site) {
    let report = site.run(RECOVER, 0, "");
    let reader = site.run("generation-read", 0, "");
    assert_eq!(reader.stdout, report.stdout);
    assert_eq!(reader.stdout, fs::read(site.path(VECTOR)).unwrap());
}

fn check_refusal(site: &Site) {
    let edited = site.tree();
    site.run("generation-read", 2, "unfinished");
    site.run(RECOVER, 2, "changed");
    assert_eq!(site.tree(), edited);
}

#[test]
fn rename_verification_and_its_checkpoint_have_different_last_records() {
    let site = Site::new(&[]);
    let mut writer = Paused::start(site.command(STAGE), "--trace");
    writer.until(VECTOR);
    writer.advance("record-written");
    writer.advance("cleanup-intent-synced");
    writer.advance("renamed");
    writer.advance("directory-synced");
    writer.advance("cleanup-verified");
    let records = || {
        fs::read_to_string(site.dir.path().join(LOG))
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
            .collect::<Vec<_>>()
    };
    let intent = records();
    assert_eq!(intent.len(), 22);
    assert_eq!(intent[21][1][0], serde_json::json!([null, 10]));
    assert!(intent[21][1][2].is_string());
    writer.advance("record-written");
    let written = records();
    writer.advance("record-synced");
    let synced = records();
    assert_eq!(synced, written);
    assert_eq!(synced.len(), 23);
    assert_eq!(&synced[..22], intent);
    assert_eq!(synced[22][1][0], serde_json::json!([null, 11]));
    assert!(synced[22][1][2].is_null());
    writer.kill();
    check_read(&site);
}

#[test]
fn losing_the_first_synced_cleanup_intent_cannot_select_rollback() {
    let site = Site::new(&[]);
    stop_after_vector(&site, "cleanup-verified");
    let log = site.dir.path().join(LOG);
    let content = fs::read(&log).unwrap();
    let rows: Vec<_> = content.split_inclusive(|c| *c == b'\n').collect();
    assert_eq!(rows.len(), 22);
    fs::write(log, rows[..21].concat()).unwrap();
    check_refusal(&site);
}

#[test]
fn repeated_rollback_and_cleanup_interruptions_do_not_grow_the_log() {
    for barrier in ["rollback", "record-synced"] {
        let site = Site::new(&[]);
        let expected = if barrier == "rollback" {
            site.interrupted(1)
        } else {
            let complete = Site::new(&[]);
            complete.run(STAGE, 0, "");
            let mut writer = Paused::start(site.command(STAGE), "--trace");
            writer.until("removed");
            writer.kill();
            complete.tree()
        };
        let mut prior = None;
        for seed in 0..4 {
            let mut worker = Paused::start(site.command(RECOVER), "--trace");
            worker.until(barrier);
            worker.kill();
            let content = fs::read(site.dir.path().join(LOG)).unwrap();
            if let Some(bytes) = prior.replace(content.clone()) {
                assert_eq!(bytes.len(), content.len(), "seed {seed} at {barrier}");
                assert_eq!(content, bytes);
            }
        }
        check_read(&site);
        assert_eq!(site.tree(), expected);
    }
}

#[test]
fn a_cut_after_the_first_file_sync_before_parent_sync_recovers() {
    let site = Site::new(&[]);
    let mut writer = Paused::start(site.command(STAGE), "--trace");
    writer.expect("seeded");
    let old = site.tree();
    writer.advance("planned");
    writer.advance("record-written");
    writer.advance("record-file-synced");
    writer.kill();
    check_read(&site);
    assert_eq!(site.tree(), old);
}

#[test]
fn each_restart_directory_sync_is_an_independent_cut() {
    for phase in [
        "restart-output-synced",
        "restart-state-synced",
        "restart-parent-synced",
    ] {
        let site = Site::new(&[]);
        let prior = site.interrupted(1);
        let mut restart = Paused::start(site.command(RECOVER), "--trace");
        restart.until(phase);
        restart.kill();
        check_read(&site);
        assert_eq!(site.tree(), prior, "cut {phase}");
    }
}

#[test]
fn the_witness_rename_is_the_commit_boundary() {
    let baseline = Site::new(&[]);
    baseline.run(STAGE, 0, "");
    let new = baseline.tree();
    let old = {
        let original = Site::new(&[]);
        original.interrupted(0)
    };
    for barrier in [
        "record-written",
        "cleanup-intent-synced",
        "renamed",
        "directory-synced",
        "cleanup-verified",
        "record-synced",
    ] {
        let site = Site::new(&[]);
        stop_after_vector(&site, barrier);
        let committed = !matches!(barrier, "record-written" | "cleanup-intent-synced");
        assert_eq!(site.path(MARKER).exists(), committed);
        check_read(&site);
        assert_eq!(
            &site.tree(),
            if committed { &new } else { &old },
            "cut {barrier}"
        );
    }
}

#[test]
fn missing_or_byte_identically_replaced_commit_witness_blocks_restart() {
    for barrier in [
        "renamed",
        "directory-synced",
        "cleanup-verified",
        "record-synced",
        "removed",
    ] {
        for replace in [false, true] {
            let site = Site::new(&[]);
            stop_after_vector(&site, barrier);
            let marker = site.path(MARKER);
            let original = site.dir.path().join("displaced");
            fs::rename(&marker, &original).unwrap();
            if replace {
                fs::copy(original, marker).unwrap();
            }
            check_refusal(&site);
        }
    }
}

#[test]
fn interrupted_witness_retirement_keeps_the_verified_new_set() {
    let site = Site::new(&[]);
    let mut stage = Paused::start(site.command(STAGE), "--trace");
    stage.until("removed");
    for _ in 0..2 {
        assert!(site.path(MARKER).exists());
        stage.release("removed").unwrap();
        stage.until("removed");
    }
    stage.kill();
    assert!(!site.path(MARKER).exists());
    assert!(site.path("state/journal.json").exists());
    assert!(site.path(META).exists());
    check_read(&site);
    let complete = Site::new(&[]);
    complete.run(STAGE, 0, "");
    assert_eq!(site.tree(), complete.tree());
}

#[test]
fn only_a_precommit_prefix_can_lose_the_unsatisfied_intent_and_restore() {
    let baseline = Site::new(&[]);
    let prior = baseline.interrupted(0);
    for phase in ["cleanup-intent-synced", "renamed", "directory-synced"] {
        let site = Site::new(&[]);
        stop_after_vector(&site, phase);
        let log = site.dir.path().join(LOG);
        let content = fs::read(&log).unwrap();
        let rows: Vec<_> = content.split_inclusive(|byte| *byte == b'\n').collect();
        assert_eq!(rows.len(), 22);
        fs::write(log, rows[..21].concat()).unwrap();
        if phase == "cleanup-intent-synced" {
            check_read(&site);
            assert_eq!(site.tree(), prior);
        } else {
            check_refusal(&site);
        }
    }
}

#[test]
fn a_foreign_or_modified_witness_never_authorizes_cleanup() {
    use std::os::unix::fs::PermissionsExt as _;
    let foreign = Site::new(&[]);
    stop_after_vector(&foreign, "cleanup-intent-synced");
    fs::copy(foreign.path("state/vector.json.old"), foreign.path(MARKER)).unwrap();
    check_refusal(&foreign);
    let modified = Site::new(&[]);
    stop_after_vector(&modified, "renamed");
    fs::set_permissions(modified.path(MARKER), fs::Permissions::from_mode(0o644)).unwrap();
    check_refusal(&modified);
    let aliased = Site::new(&[]);
    stop_after_vector(&aliased, "renamed");
    fs::hard_link(aliased.path(MARKER), aliased.dir.path().join("alias")).unwrap();
    let before = aliased.tree();
    aliased.run(RECOVER, 2, "linked or special output");
    assert_eq!(aliased.tree(), before);
}

#[test]
fn retries_of_a_pending_restore_reuse_the_intent_exactly() {
    let site = Site::new(&[]);
    let old = site.interrupted(1);
    let mut rollback = Paused::start(site.command(RECOVER), "--trace");
    rollback.until("rollback");
    rollback.release("record-written").unwrap();
    rollback.until("record-written");
    rollback.kill();
    let before = site.tree();
    for _ in 0..3 {
        let mut retry = Paused::start(site.command(RECOVER), "--trace");
        retry.until("rollback");
        retry.advance("record-synced");
        retry.kill();
        assert_eq!(site.tree(), before);
    }
    check_read(&site);
    assert_eq!(site.tree(), old);
}
