//! Regression tests for development-history invocation identity and fault handling.
//!
//! Oracle (Testing Standard rule 6):
//! - Dirty working-tree edits and distinct executed commands must never collide on `inv`.
//! - Runner spawn failures must record a non-zero terminal status and structured error record.
//! - Interrupted wrappers whose descendants keep stdout/stderr open must still flush
//!   pre-interrupt partial diagnostics instead of dropping them on drain timeout.

#![cfg(unix)]

use serde_json::Value;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use tempfile::TempDir;

const XTASK_BIN: &str = env!("CARGO_BIN_EXE_xtask");

struct GitRepo {
    _root: TempDir,
    worktree: PathBuf,
}

impl GitRepo {
    fn create() -> Self {
        let root = tempfile::tempdir().expect("tempdir");
        let worktree = root.path().join("repo");
        fs::create_dir_all(&worktree).expect("create repo dir");
        run_git(&worktree, &["init", "-b", "main"]);
        run_git(&worktree, &["config", "user.name", "Wesley Test"]);
        run_git(
            &worktree,
            &["config", "user.email", "wesley-test@example.com"],
        );
        fs::write(worktree.join("tracked.txt"), "v0\n").expect("write tracked file");
        run_git(&worktree, &["add", "tracked.txt"]);
        run_git(&worktree, &["commit", "-m", "initial"]);
        Self {
            _root: root,
            worktree,
        }
    }
}

fn run_git(cwd: &Path, args: &[&str]) {
    let output = Command::new("git")
        .current_dir(cwd)
        .args(args)
        .output()
        .expect("spawn git");
    assert!(
        output.status.success(),
        "git {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn run_xtask(cwd: &Path, args: &[&str]) -> Output {
    Command::new(XTASK_BIN)
        .current_dir(cwd)
        .args(args)
        .env_remove("WESLEY_DEV_HISTORY")
        .env_remove("WESLEY_DEV_HISTORY_DIR")
        .env_remove("WESLEY_XTASK_TRIGGER")
        .env_remove("PARLEY_VOUS_HISTORY")
        .output()
        .expect("spawn xtask")
}

fn query_unfolded_heads(cwd: &Path) -> Vec<Value> {
    let query = run_xtask(
        cwd,
        &[
            "history",
            "query",
            "--view",
            "everything",
            "--no-fold",
            "--records",
            "50",
        ],
    );
    assert!(
        query.status.success(),
        "history query failed: {}",
        String::from_utf8_lossy(&query.stderr)
    );
    let lens: Value =
        serde_json::from_slice(&query.stdout).expect("single JSON lens on query stdout");
    let head_refs: Vec<String> = lens
        .get("records")
        .and_then(Value::as_array)
        .expect("lens.records array")
        .iter()
        .filter(|entry| entry.get("event").and_then(Value::as_str) == Some("receipt.head"))
        .map(|entry| {
            format!(
                "{}:{}",
                entry.get("run").and_then(Value::as_str).expect("run"),
                entry.get("seq").and_then(Value::as_u64).expect("seq")
            )
        })
        .collect();
    assert!(!head_refs.is_empty(), "expected at least one receipt head");

    let mut open_args = vec!["history", "open"];
    for id in &head_refs {
        open_args.push(id.as_str());
    }
    let opened = run_xtask(cwd, &open_args);
    assert!(
        opened.status.success(),
        "history open failed: {}",
        String::from_utf8_lossy(&opened.stderr)
    );
    String::from_utf8_lossy(&opened.stdout)
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str::<Value>(line).expect("opened JSONL"))
        .collect()
}

#[test]
fn dirty_tree_content_changes_produce_distinct_inv_hashes() {
    let repo = GitRepo::create();

    fs::write(repo.worktree.join("tracked.txt"), "edit-one\n").expect("first edit");
    let first = run_xtask(
        &repo.worktree,
        &["check", "--id", "dirty-id", "--", "node", "-e", ""],
    );
    assert!(first.status.success());

    // Edit the same already-modified file: git porcelain status is unchanged (` M tracked.txt`),
    // but content changed, so `inv` and `tree_state` must differ.
    fs::write(repo.worktree.join("tracked.txt"), "edit-two\n").expect("second edit");
    let second = run_xtask(
        &repo.worktree,
        &["check", "--id", "dirty-id", "--", "node", "-e", ""],
    );
    assert!(second.status.success());

    // Edit an untracked file twice and verify content changes also separate `inv`.
    fs::write(repo.worktree.join("untracked.txt"), "u1\n").expect("untracked v1");
    let third = run_xtask(
        &repo.worktree,
        &["check", "--id", "dirty-id", "--", "node", "-e", ""],
    );
    assert!(third.status.success());

    fs::write(repo.worktree.join("untracked.txt"), "u2\n").expect("untracked v2");
    let fourth = run_xtask(
        &repo.worktree,
        &["check", "--id", "dirty-id", "--", "node", "-e", ""],
    );
    assert!(fourth.status.success());

    let heads = query_unfolded_heads(&repo.worktree);
    assert_eq!(heads.len(), 4, "expected 4 distinct receipt heads");
    let invs: Vec<&str> = heads
        .iter()
        .map(|entry| {
            entry
                .pointer("/record/inv")
                .and_then(Value::as_str)
                .expect("receipt head inv")
        })
        .collect();
    let unique: std::collections::BTreeSet<&str> = invs.iter().copied().collect();
    assert_eq!(
        unique.len(),
        4,
        "each dirty content edit must yield a distinct inv hash: {invs:?}"
    );
}

#[test]
fn distinct_commands_under_same_check_id_produce_distinct_inv_hashes() {
    let repo = GitRepo::create();

    let first = run_xtask(
        &repo.worktree,
        &[
            "check",
            "--id",
            "shared-id",
            "--",
            "node",
            "-e",
            "console.log('alpha')",
        ],
    );
    assert!(first.status.success());

    let second = run_xtask(
        &repo.worktree,
        &[
            "check",
            "--id",
            "shared-id",
            "--",
            "node",
            "-e",
            "console.log('beta')",
        ],
    );
    assert!(second.status.success());

    let heads = query_unfolded_heads(&repo.worktree);
    assert_eq!(heads.len(), 2, "expected 2 receipt heads");
    let inv_a = heads[0]
        .pointer("/record/inv")
        .and_then(Value::as_str)
        .expect("first inv");
    let inv_b = heads[1]
        .pointer("/record/inv")
        .and_then(Value::as_str)
        .expect("second inv");
    assert_ne!(
        inv_a, inv_b,
        "different executed commands under the same check id must not collide on inv"
    );
}

#[test]
fn spawn_error_records_failed_receipt_status_and_error_record() {
    let repo = GitRepo::create();

    let missing = run_xtask(
        &repo.worktree,
        &[
            "check",
            "--id",
            "missing-tool",
            "--",
            "wesley-definitely-nonexistent-binary-1163",
        ],
    );
    assert!(
        !missing.status.success(),
        "missing executable must fail xtask check"
    );

    let query = run_xtask(
        &repo.worktree,
        &[
            "history",
            "query",
            "--view",
            "everything",
            "--no-fold",
            "--records",
            "50",
        ],
    );
    assert!(query.status.success());
    let lens: Value = serde_json::from_slice(&query.stdout).expect("query lens JSON");
    let records = lens
        .get("records")
        .and_then(Value::as_array)
        .expect("records array");

    let end_ref = records
        .iter()
        .find(|entry| entry.get("event").and_then(Value::as_str) == Some("end"))
        .expect("receipt must record an end event");
    let error_ref = records
        .iter()
        .find(|entry| entry.get("event").and_then(Value::as_str) == Some("error"))
        .expect("spawn failure must record an error event");

    let end_id = format!(
        "{}:{}",
        end_ref.get("run").and_then(Value::as_str).expect("run"),
        end_ref.get("seq").and_then(Value::as_u64).expect("seq")
    );
    let err_id = format!(
        "{}:{}",
        error_ref.get("run").and_then(Value::as_str).expect("run"),
        error_ref.get("seq").and_then(Value::as_u64).expect("seq")
    );
    let opened = run_xtask(&repo.worktree, &["history", "open", &end_id, &err_id]);
    assert!(opened.status.success());
    let opened_rows: Vec<Value> = String::from_utf8_lossy(&opened.stdout)
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).expect("opened JSONL"))
        .collect();
    assert_eq!(opened_rows.len(), 2);

    let end_status = opened_rows[0]
        .pointer("/record/status")
        .and_then(Value::as_u64)
        .expect("end.status");
    assert_ne!(
        end_status, 0,
        "spawn failure must finalize receipt with non-zero status: {}",
        opened_rows[0]
    );
    assert_eq!(
        opened_rows[1]
            .pointer("/record/code")
            .and_then(Value::as_str),
        Some("check.runner_error"),
        "spawn failure must emit structured check.runner_error record: {}",
        opened_rows[1]
    );
}

#[test]
fn sigint_with_pipe_holding_grandchild_preserves_partial_diagnostics() {
    let repo = GitRepo::create();

    // Wrapper spawns a detached sleep descendant inheriting stdout/stderr, prints a marker,
    // and then blocks. Killing only the direct child leaves the pipe open until drain timeout.
    let mut child = Command::new(XTASK_BIN)
        .current_dir(&repo.worktree)
        .args([
            "check",
            "--id",
            "grandchild-sigint",
            "--",
            "sh",
            "-c",
            "sleep 5 & echo GRANDCHILD_PARTIAL_MARKER; sleep 5",
        ])
        .env_remove("WESLEY_DEV_HISTORY")
        .env_remove("WESLEY_DEV_HISTORY_DIR")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn wrapper xtask");

    let pid = child.id();
    let stdout = child.stdout.take().expect("piped stdout");
    let mut reader = BufReader::new(stdout);
    let mut line = String::new();
    let mut saw_marker = false;
    while reader.read_line(&mut line).expect("read stdout") > 0 {
        if line.trim() == "GRANDCHILD_PARTIAL_MARKER" {
            saw_marker = true;
            break;
        }
        line.clear();
    }
    assert!(saw_marker, "must observe wrapper marker before SIGINT");

    let kill = Command::new("kill")
        .args(["-INT", &pid.to_string()])
        .status()
        .expect("send SIGINT");
    assert!(kill.success());

    let status = child.wait().expect("wait for interrupted xtask");
    assert!(
        !status.success(),
        "interrupted wrapper check must exit non-zero"
    );

    let query = run_xtask(
        &repo.worktree,
        &[
            "history",
            "query",
            "--view",
            "everything",
            "--no-fold",
            "--records",
            "50",
        ],
    );
    assert!(query.status.success());
    let lens: Value = serde_json::from_slice(&query.stdout).expect("query lens");
    let diag_ref = lens
        .get("records")
        .and_then(Value::as_array)
        .expect("records")
        .iter()
        .find(|entry| {
            matches!(
                entry.get("event").and_then(Value::as_str),
                Some("check.diagnostic" | "sidecar")
            )
        })
        .expect("interrupted wrapper must still record partial diagnostic");
    let diag_id = format!(
        "{}:{}",
        diag_ref.get("run").and_then(Value::as_str).expect("run"),
        diag_ref.get("seq").and_then(Value::as_u64).expect("seq")
    );
    let opened = run_xtask(&repo.worktree, &["history", "open", &diag_id]);
    assert!(opened.status.success());
    let row: Value = serde_json::from_slice(&opened.stdout).expect("opened diagnostic");
    let diag_body = row
        .get("held")
        .filter(|value| !value.is_null())
        .or_else(|| row.get("record"))
        .expect("diagnostic body");
    assert!(
        diag_body
            .get("output")
            .and_then(Value::as_str)
            .is_some_and(|text| text.contains("GRANDCHILD_PARTIAL_MARKER")),
        "timed-out interrupt drain must preserve pre-SIGINT output instead of discarding it: {diag_body}"
    );
}

#[test]
fn sigterm_flushes_partial_diagnostics_and_exits_nonzero() {
    let repo = GitRepo::create();

    let mut child = Command::new(XTASK_BIN)
        .current_dir(&repo.worktree)
        .args([
            "check",
            "--id",
            "sigterm-check",
            "--",
            "node",
            "-e",
            "process.stdout.write('SIGTERM_PARTIAL_MARKER\\n'); process.stdin.resume();",
        ])
        .env_remove("WESLEY_DEV_HISTORY")
        .env_remove("WESLEY_DEV_HISTORY_DIR")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn sigterm xtask");

    let pid = child.id();
    let stdout = child.stdout.take().expect("piped stdout");
    let _stdin = child.stdin.take().expect("keep stdin open until SIGTERM");
    let mut reader = BufReader::new(stdout);
    let mut line = String::new();
    let mut saw_marker = false;
    while reader.read_line(&mut line).expect("read stdout") > 0 {
        if line.trim() == "SIGTERM_PARTIAL_MARKER" {
            saw_marker = true;
            break;
        }
        line.clear();
    }
    assert!(saw_marker, "must observe marker before SIGTERM");

    let kill = Command::new("kill")
        .args(["-TERM", &pid.to_string()])
        .status()
        .expect("send SIGTERM");
    assert!(kill.success());

    let status = child.wait().expect("wait for terminated xtask");
    assert!(
        !status.success(),
        "SIGTERM-interrupted xtask check must exit non-zero"
    );

    let query = run_xtask(
        &repo.worktree,
        &[
            "history",
            "query",
            "--view",
            "everything",
            "--no-fold",
            "--records",
            "50",
        ],
    );
    assert!(query.status.success());
    let lens: Value = serde_json::from_slice(&query.stdout).expect("query lens");
    let diag_ref = lens
        .get("records")
        .and_then(Value::as_array)
        .expect("records")
        .iter()
        .find(|entry| {
            matches!(
                entry.get("event").and_then(Value::as_str),
                Some("check.diagnostic" | "sidecar")
            )
        })
        .expect("SIGTERM run must flush partial diagnostic");
    let diag_id = format!(
        "{}:{}",
        diag_ref.get("run").and_then(Value::as_str).expect("run"),
        diag_ref.get("seq").and_then(Value::as_u64).expect("seq")
    );
    let opened = run_xtask(&repo.worktree, &["history", "open", &diag_id]);
    assert!(opened.status.success());
    let row: Value = serde_json::from_slice(&opened.stdout).expect("opened diagnostic");
    let diag_body = row
        .get("held")
        .filter(|value| !value.is_null())
        .or_else(|| row.get("record"))
        .expect("diagnostic body");
    assert_eq!(
        diag_body.get("signal").and_then(Value::as_i64),
        Some(15),
        "SIGTERM diagnostic must record signal 15: {diag_body}"
    );
    assert!(
        diag_body
            .get("output")
            .and_then(Value::as_str)
            .is_some_and(|text| text.contains("SIGTERM_PARTIAL_MARKER")),
        "SIGTERM diagnostic must preserve pre-termination output: {diag_body}"
    );
}

#[test]
fn ambient_parley_vous_history_env_does_not_redirect_dev_history() {
    let repo = GitRepo::create();
    let product_history = repo._root.path().join("product-history");
    fs::create_dir_all(&product_history).expect("create product history dir");
    let dev_history = repo._root.path().join("custom-dev-history");

    let run = Command::new(XTASK_BIN)
        .current_dir(&repo.worktree)
        .args(["check", "--id", "isolated-env", "--", "node", "-e", ""])
        .env_remove("WESLEY_DEV_HISTORY")
        .env("WESLEY_DEV_HISTORY_DIR", &dev_history)
        .env("PARLEY_VOUS_HISTORY", &product_history)
        .output()
        .expect("spawn xtask");
    assert!(
        run.status.success(),
        "check must succeed: {}",
        String::from_utf8_lossy(&run.stderr)
    );

    let product_entries: Vec<_> = fs::read_dir(&product_history)
        .expect("read product history dir")
        .collect();
    assert!(
        product_entries.is_empty(),
        "dev-history must never write into ambient PARLEY_VOUS_HISTORY: {product_entries:?}"
    );

    let query = Command::new(XTASK_BIN)
        .current_dir(&repo.worktree)
        .args([
            "history",
            "query",
            "--view",
            "everything",
            "--no-fold",
            "--records",
            "50",
        ])
        .env("WESLEY_DEV_HISTORY_DIR", &dev_history)
        .env("PARLEY_VOUS_HISTORY", &product_history)
        .output()
        .expect("query dev history");
    assert!(query.status.success());
    let lens: Value = serde_json::from_slice(&query.stdout).expect("lens JSON");
    assert!(
        lens.get("records")
            .and_then(Value::as_array)
            .is_some_and(|rows| rows
                .iter()
                .any(|row| { row.get("event").and_then(Value::as_str) == Some("receipt.head") })),
        "dev-history receipt must land in WESLEY_DEV_HISTORY_DIR, not PARLEY_VOUS_HISTORY"
    );
}

#[test]
fn normal_exit_with_pipe_holding_descendant_completes_promptly() {
    let repo = GitRepo::create();
    let started = std::time::Instant::now();
    let out = run_xtask(
        &repo.worktree,
        &[
            "check",
            "--id",
            "detached-descendant",
            "--",
            "sh",
            "-c",
            "sleep 30 & printf 'DESCENDANT_READY\\n'; exit 1",
        ],
    );
    let elapsed = started.elapsed();
    assert!(!out.status.success(), "failing wrapper must exit non-zero");
    assert!(
        elapsed < std::time::Duration::from_secs(10),
        "pipe drain after direct child exit must be bounded instead of waiting 30s (took {elapsed:?})"
    );
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("DESCENDANT_READY"),
        "output emitted before direct child exit must still stream"
    );
}
