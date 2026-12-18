//! Regression tests for blind-pass findings (`BP-F-001`..`BP-F-005`) and drain-window interrupts.

#![cfg(unix)]

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{BufRead, BufReader};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};
use tempfile::TempDir;

const XTASK_BIN: &str = env!("CARGO_BIN_EXE_xtask");

fn xtask_cmd(cwd: &Path, history_dir: Option<&Path>) -> Command {
    let mut cmd = Command::new(XTASK_BIN);
    cmd.current_dir(cwd)
        .env_remove("WESLEY_DEV_HISTORY")
        .env_remove("WESLEY_DEV_HISTORY_DIR")
        .env_remove("PARLEY_VOUS_HISTORY")
        .env_remove("PARLEY_VOUS_HISTORY_DAYS")
        .env_remove("PARLEY_VOUS_SESSION");
    if let Some(dir) = history_dir {
        cmd.env("WESLEY_DEV_HISTORY_DIR", dir);
    }
    cmd
}

fn init_git_repo(dir: &Path) {
    for args in [
        &["init", "-q"][..],
        &["config", "user.name", "Wesley Test"][..],
        &["config", "user.email", "wesley@example.invalid"][..],
    ] {
        let status = Command::new("git")
            .current_dir(dir)
            .args(args)
            .status()
            .expect("run git setup");
        assert!(status.success(), "git {args:?} failed");
    }
    fs::write(dir.join("tracked.txt"), "initial\n").expect("write tracked file");
    for args in [
        &["add", "tracked.txt"][..],
        &["commit", "-q", "-m", "initial"][..],
    ] {
        let status = Command::new("git")
            .current_dir(dir)
            .args(args)
            .status()
            .expect("run git commit");
        assert!(status.success(), "git {args:?} failed");
    }
}

fn parse_single_json_line(output: &Output) -> Value {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "expected success, got {:?}\nstdout:\n{stdout}\nstderr:\n{stderr}",
        output.status.code()
    );
    let lines: Vec<&str> = stdout.lines().filter(|line| !line.is_empty()).collect();
    assert_eq!(lines.len(), 1, "expected 1 JSON line, got: {stdout}");
    serde_json::from_str(lines[0]).expect("parse JSON line")
}

fn latest_receipt_head(history_dir: &Path) -> Value {
    let receipts_dir = history_dir.join(".parley-vous").join("receipts");
    let mut paths: Vec<PathBuf> = fs::read_dir(&receipts_dir)
        .expect("read receipts dir")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("jsonl"))
        .collect();
    paths.sort();
    let newest = paths.pop().expect("at least one receipt");
    let raw = fs::read_to_string(&newest).expect("read newest receipt");
    let first = raw.lines().next().expect("receipt head line");
    serde_json::from_str(first).expect("parse receipt head")
}

fn repo_state_bucket(repo: &Path) -> String {
    let canonical = fs::canonicalize(repo).expect("canonicalize repo");
    let posix = canonical.to_string_lossy().replace('\\', "/");
    let digest = Sha256::digest(posix.as_bytes());
    let mut hex = String::with_capacity(16);
    for byte in digest.iter().take(8) {
        use std::fmt::Write as _;
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

#[test]
fn default_mode_state_fallback_does_not_collide_with_product_receipts() {
    let temp = TempDir::new().expect("tempdir");
    let repo = temp.path().join("repo");
    let xdg_state = temp.path().join("xdg-state");
    fs::create_dir_all(&repo).expect("create repo");
    init_git_repo(&repo);

    // Seed a valid product receipt in the XDG_STATE_HOME fallback directory for `repo`.
    let bucket = repo_state_bucket(&repo);
    let shared_receipts = xdg_state.join("parley-vous").join(&bucket).join("receipts");
    fs::create_dir_all(&shared_receipts).expect("create shared state receipts dir");

    // Generate one valid receipt in an isolated scratch dir and copy it into the product fallback.
    let scratch_store = temp.path().join("seed-store");
    let seed = xtask_cmd(&repo, Some(&scratch_store))
        .args(["check", "--id", "seed-product", "--", "sh", "-c", "exit 0"])
        .output()
        .expect("run seed check");
    assert!(seed.status.success());
    let seed_receipts_dir = scratch_store.join(".parley-vous").join("receipts");
    let seeded_file = fs::read_dir(&seed_receipts_dir)
        .expect("read seed receipts")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| path.extension().and_then(|ext| ext.to_str()) == Some("jsonl"))
        .expect("seeded receipt");
    fs::copy(
        &seeded_file,
        shared_receipts.join(seeded_file.file_name().expect("file name")),
    )
    .expect("copy product receipt into XDG_STATE_HOME bucket");

    // 1. Default-mode read with absent <repo>/.git/parley-vous-dev must NOT read product receipts.
    let query = xtask_cmd(&repo, None)
        .env("XDG_STATE_HOME", &xdg_state)
        .args(["history", "query", "--view", "everything", "--no-fold"])
        .output()
        .expect("run default-mode history query");
    let parsed = parse_single_json_line(&query);
    let records = parsed
        .get("records")
        .and_then(Value::as_array)
        .expect("records array");
    assert!(
        records.is_empty(),
        "default-mode history query leaked product XDG_STATE_HOME receipts: {parsed}"
    );

    // 2. Default-mode write with read-only <repo>/.git/parley-vous-dev must NOT write to XDG_STATE_HOME.
    let dev_root = repo.join(".git").join("parley-vous-dev");
    fs::create_dir_all(&dev_root).expect("create dev root");
    fs::set_permissions(&dev_root, fs::Permissions::from_mode(0o555)).expect("chmod 0555");

    let before_count = fs::read_dir(&shared_receipts)
        .expect("read shared receipts before")
        .filter_map(Result::ok)
        .count();
    let check = xtask_cmd(&repo, None)
        .env("XDG_STATE_HOME", &xdg_state)
        .args(["check", "--id", "ro-dev-root", "--", "sh", "-c", "exit 0"])
        .output()
        .expect("run default-mode check with read-only dev root");
    let _ = fs::set_permissions(&dev_root, fs::Permissions::from_mode(0o755));

    assert!(
        check.status.success(),
        "check must fail-open on ro dev root"
    );
    let after_count = fs::read_dir(&shared_receipts)
        .expect("read shared receipts after")
        .filter_map(Result::ok)
        .count();
    assert_eq!(
        before_count, after_count,
        "default-mode check wrote a dev-history receipt into shared product XDG_STATE_HOME"
    );
}

#[test]
fn tree_state_detects_dirty_submodule_under_diff_ignore_submodules_all() {
    let temp = TempDir::new().expect("tempdir");
    let upstream = temp.path().join("sub-upstream");
    let repo = temp.path().join("repo");
    let history = temp.path().join("history");
    fs::create_dir_all(&upstream).expect("create upstream");
    fs::create_dir_all(&repo).expect("create repo");
    init_git_repo(&upstream);
    init_git_repo(&repo);

    let add_sub = Command::new("git")
        .current_dir(&repo)
        .args([
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "add",
            "-q",
            upstream.to_str().expect("utf8 path"),
            "sub",
        ])
        .status()
        .expect("add submodule");
    assert!(add_sub.success(), "git submodule add failed");
    let commit_sub = Command::new("git")
        .current_dir(&repo)
        .args(["commit", "-q", "-m", "add submodule"])
        .status()
        .expect("commit submodule");
    assert!(commit_sub.success());

    let ignore_cfg = Command::new("git")
        .current_dir(&repo)
        .args(["config", "diff.ignoreSubmodules", "all"])
        .status()
        .expect("set diff.ignoreSubmodules=all");
    assert!(ignore_cfg.success());

    fs::write(repo.join("sub").join("tracked.txt"), "dirty-alpha\n").expect("dirty sub alpha");
    let out_a = xtask_cmd(&repo, Some(&history))
        .args(["check", "--id", "sub-ignore", "--", "sh", "-c", "exit 0"])
        .output()
        .expect("run check alpha");
    assert!(out_a.status.success());
    let head_a = latest_receipt_head(&history);

    fs::write(repo.join("sub").join("tracked.txt"), "dirty-beta\n").expect("dirty sub beta");
    let out_b = xtask_cmd(&repo, Some(&history))
        .args(["check", "--id", "sub-ignore", "--", "sh", "-c", "exit 0"])
        .output()
        .expect("run check beta");
    assert!(out_b.status.success());
    let head_b = latest_receipt_head(&history);

    let state_a = head_a["resolved"]["tree_state"]
        .as_str()
        .expect("tree_state a");
    let state_b = head_b["resolved"]["tree_state"]
        .as_str()
        .expect("tree_state b");
    assert!(
        state_a.starts_with("dirty:"),
        "expected dirty tree_state under diff.ignoreSubmodules=all, got {state_a}"
    );
    assert_ne!(state_a, state_b, "distinct dirty submodule edits collided");
    assert_ne!(head_a["inv"], head_b["inv"]);
}

#[test]
fn tree_state_frames_untracked_regular_files_against_nul_payload_collisions() {
    let temp = TempDir::new().expect("tempdir");
    let repo = temp.path().join("repo");
    let history = temp.path().join("history");
    fs::create_dir_all(&repo).expect("create repo");
    init_git_repo(&repo);

    let dir = repo.join("d");
    fs::create_dir_all(&dir).expect("create untracked dir");
    fs::write(dir.join("a"), b"X\0untracked\0d/b\0file\0Y").expect("write crafted file");
    let out_a = xtask_cmd(&repo, Some(&history))
        .args(["check", "--id", "framing", "--", "sh", "-c", "exit 0"])
        .output()
        .expect("run check crafted");
    assert!(out_a.status.success());
    let head_a = latest_receipt_head(&history);

    fs::write(dir.join("a"), b"X").expect("write a");
    fs::write(dir.join("b"), b"Y").expect("write b");
    let out_b = xtask_cmd(&repo, Some(&history))
        .args(["check", "--id", "framing", "--", "sh", "-c", "exit 0"])
        .output()
        .expect("run check split");
    assert!(out_b.status.success());
    let head_b = latest_receipt_head(&history);

    assert_ne!(
        head_a["resolved"]["tree_state"], head_b["resolved"]["tree_state"],
        "unframed untracked file bytes collided across file boundary"
    );
    assert_ne!(head_a["inv"], head_b["inv"]);
}

#[test]
fn truncation_marker_counts_trimmed_utf8_boundary_bytes() {
    let temp = TempDir::new().expect("tempdir");
    let repo = temp.path().join("repo");
    let history = temp.path().join("history");
    fs::create_dir_all(&repo).expect("create repo");
    init_git_repo(&repo);

    let payload_path = temp.path().join("emoji.bin");
    let mut payload = Vec::with_capacity(600_001);
    payload.push(b'x');
    for _ in 0..150_000 {
        payload.extend_from_slice("🚀".as_bytes());
    }
    assert_eq!(payload.len(), 600_001);
    fs::write(&payload_path, &payload).expect("write emoji payload");

    let run = xtask_cmd(&repo, Some(&history))
        .args([
            "check",
            "--id",
            "utf8-count",
            "--",
            "sh",
            "-c",
            &format!("cat '{}'; exit 1", payload_path.display()),
        ])
        .output()
        .expect("run failing check");
    assert_eq!(run.status.code(), Some(1));

    let query = xtask_cmd(&repo, Some(&history))
        .args(["history", "query", "--view", "everything", "--no-fold"])
        .output()
        .expect("query history");
    let qjson = parse_single_json_line(&query);
    let records = qjson["records"].as_array().expect("records");
    let diag_item = records
        .iter()
        .find(|item| item.get("event").and_then(Value::as_str) == Some("check.diagnostic"))
        .expect("check.diagnostic record");
    let run_id = diag_item["run"].as_str().expect("run id");
    let seq = diag_item["seq"].as_u64().expect("seq");
    let diag_ref = format!("{run_id}:{seq}");

    let open = xtask_cmd(&repo, Some(&history))
        .args(["history", "open", &diag_ref, "--bytes", "1000000"])
        .output()
        .expect("open diagnostic");
    let ojson = parse_single_json_line(&open);
    let diag_output = ojson["record"]["output"]
        .as_str()
        .expect("check.diagnostic payload lives under .record.output");
    assert!(
        !diag_output.contains('\u{FFFD}'),
        "captured UTF-8 contained replacement characters"
    );

    let marker_prefix = "\n... [dev-history truncated ";
    let marker_suffix = " of 600001 bytes] ...\n";
    let (head_part, rest) = diag_output
        .split_once(marker_prefix)
        .expect("truncation marker start");
    let (omitted_text, tail_part) = rest
        .split_once(marker_suffix)
        .expect("truncation marker suffix");
    let omitted: usize = omitted_text.parse().expect("parse omitted count");
    let retained_head = head_part.len();
    let retained_tail = tail_part.len();
    assert_eq!(
        retained_head + retained_tail + omitted,
        600_001,
        "marker omitted={omitted} plus retained={} must equal total 600001",
        retained_head + retained_tail
    );
}

#[test]
fn sigint_during_pipe_drain_reports_interruption() {
    let temp = TempDir::new().expect("tempdir");
    let repo = temp.path().join("repo");
    let history = temp.path().join("history");
    fs::create_dir_all(&repo).expect("create repo");
    init_git_repo(&repo);

    // Child spawns a background sleeper holding stdout open, prints READY, and exits 0 immediately.
    let mut child = xtask_cmd(&repo, Some(&history))
        .args([
            "check",
            "--id",
            "drain-sigint",
            "--",
            "sh",
            "-c",
            "(sleep 5) & echo DRAIN_READY; exit 0",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn xtask check");

    let mut reader = BufReader::new(child.stdout.take().expect("stdout"));
    let mut line = String::new();
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        line.clear();
        let bytes = reader.read_line(&mut line).expect("read stdout");
        assert!(bytes > 0, "child exited before printing DRAIN_READY");
        if line.contains("DRAIN_READY") {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "timed out waiting for DRAIN_READY"
        );
    }

    // Give the direct sh child a brief moment to exit 0 so xtask enters PIPE_DRAIN_TIMEOUT.
    std::thread::sleep(Duration::from_millis(150));
    let kill_status = Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .expect("send SIGINT");
    assert!(kill_status.success());

    let status = child.wait().expect("wait on xtask");
    assert_eq!(
        status.code(),
        Some(130),
        "SIGINT during pipe drain must exit 130, not 0"
    );
}
