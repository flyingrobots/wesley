//! Acceptance and regression tests for `flyingrobots/wesley#1166`.
//!
//! Oracle:
//! - Parley-vous sidecar verification (`digest_mismatch`, `missing`) and `history open`
//!   refusal of invalid/path-traversal `<run>:<seq>` references (`#1166` / `P-7`).
//! - Fast-path `git_common_dir` resolution skipping full tree fingerprinting on
//!   `history query`, `history open`, explicit `WESLEY_DEV_HISTORY_DIR`, and
//!   `WESLEY_DEV_HISTORY=off`.
//! - Fail-open warning writes when stderr returns `EBADF`.
//! - Literal Unix backslash preservation in storage root paths.

#![cfg(unix)]

use serde_json::Value;
use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::thread;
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
        assert!(status.success(), "git setup failed: {args:?}");
    }
    fs::write(dir.join("seed.txt"), "seed\n").expect("write seed");
    for args in [
        &["add", "seed.txt"][..],
        &["commit", "-q", "-m", "initial"][..],
    ] {
        let status = Command::new("git")
            .current_dir(dir)
            .args(args)
            .status()
            .expect("run git commit");
        assert!(status.success(), "git commit failed: {args:?}");
    }
}

fn parse_single_json(output: &Output) -> Value {
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "expected exit 0, got {:?}\nstdout: {stdout}\nstderr: {stderr}",
        output.status.code()
    );
    serde_json::from_str(stdout.trim()).unwrap_or_else(|err| {
        panic!("expected JSON stdout, got `{stdout}`: {err}");
    })
}

fn find_sidecar_json(receipts_dir: &Path) -> PathBuf {
    let mut found = Vec::new();
    for entry in fs::read_dir(receipts_dir).expect("read receipts dir") {
        let path = entry.expect("receipt entry").path();
        if path.is_dir() {
            for sub in fs::read_dir(&path).expect("read run sidecar dir") {
                let sub_path = sub.expect("sidecar entry").path();
                if sub_path.extension().and_then(|e| e.to_str()) == Some("json") {
                    found.push(sub_path);
                }
            }
        }
    }
    assert_eq!(
        found.len(),
        1,
        "expected exactly one sidecar json file under {}, got {found:?}",
        receipts_dir.display()
    );
    found.remove(0)
}

fn find_sidecar_pointer_ref(history_dir: &Path) -> (String, PathBuf) {
    let receipts_dir = history_dir.join(".parley-vous").join("receipts");
    let sidecar_path = find_sidecar_json(&receipts_dir);
    let run_id = sidecar_path
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .expect("run id from sidecar parent dir")
        .to_owned();
    let receipt_path = receipts_dir.join(format!("{run_id}.jsonl"));
    let text = fs::read_to_string(&receipt_path).expect("read receipt jsonl");
    let mut sidecar_seq = None;
    for line in text.lines() {
        let parsed: Value = serde_json::from_str(line).expect("parse receipt line");
        if parsed["event"].as_str() == Some("sidecar") {
            sidecar_seq = parsed["seq"].as_u64();
        }
    }
    let seq = sidecar_seq.expect("expected sidecar record in receipt");
    (format!("{run_id}:{seq}"), sidecar_path)
}

fn emit_sidecar_receipt(repo: &Path, history: &Path) -> (String, PathBuf) {
    // Emit >64 KiB output so Parley-vous externalizes the diagnostic payload into a sidecar.
    let fail = xtask_cmd(repo, Some(history))
        .args([
            "check",
            "--id",
            "sidecar-tamper",
            "--",
            "/bin/sh",
            "-c",
            "yes 'sidecar payload line 0123456789abcdef' | head -n 2500; exit 1",
        ])
        .output()
        .expect("run failing sidecar command");
    assert_eq!(fail.status.code(), Some(1));
    find_sidecar_pointer_ref(history)
}

struct SpyGit {
    path_env: String,
    log_file: PathBuf,
}

impl SpyGit {
    fn install(base: &Path) -> Self {
        let spy_bin = base.join("spy-bin");
        let log_file = base.join("git-invocations.log");
        fs::create_dir_all(&spy_bin).expect("create spy bin");
        let real_git = String::from_utf8(
            Command::new("which")
                .arg("git")
                .output()
                .expect("locate git")
                .stdout,
        )
        .expect("utf8 git path")
        .trim()
        .to_owned();
        let spy_git = spy_bin.join("git");
        fs::write(
            &spy_git,
            format!(
                "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexec '{}' \"$@\"\n",
                log_file.display(),
                real_git
            ),
        )
        .expect("write spy git");
        fs::set_permissions(&spy_git, fs::Permissions::from_mode(0o755)).expect("chmod spy git");
        let orig_path = std::env::var("PATH").unwrap_or_default();
        Self {
            path_env: format!("{}:{orig_path}", spy_bin.display()),
            log_file,
        }
    }

    fn logged_calls(&self) -> Vec<String> {
        fs::read_to_string(&self.log_file)
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }
}

#[test]
fn history_open_reports_digest_mismatch_for_tampered_sidecar() {
    let temp = TempDir::new().expect("tempdir");
    let repo = temp.path().join("repo");
    let history = temp.path().join("history");
    fs::create_dir_all(&repo).expect("create repo");
    init_git_repo(&repo);

    let (sidecar_ref, sidecar_path) = emit_sidecar_receipt(&repo, &history);

    let open_intact = xtask_cmd(&repo, Some(&history))
        .args(["history", "open", &sidecar_ref])
        .output()
        .expect("open intact sidecar");
    let intact = parse_single_json(&open_intact);
    assert_eq!(intact["outcome"].as_str(), Some("opened"));
    assert_eq!(intact["sidecar"]["state"].as_str(), Some("intact"));
    assert!(intact["held"]["output"].as_str().is_some());

    let mut bytes = fs::read(&sidecar_path).expect("read sidecar");
    let last = bytes.last_mut().expect("non-empty sidecar");
    *last = if *last == b' ' { b'\n' } else { b' ' };
    fs::write(&sidecar_path, &bytes).expect("write tampered sidecar");

    let open_tampered = xtask_cmd(&repo, Some(&history))
        .args(["history", "open", &sidecar_ref])
        .output()
        .expect("open tampered sidecar");
    let tampered = parse_single_json(&open_tampered);
    assert_eq!(tampered["outcome"].as_str(), Some("sidecar_unavailable"));
    assert_eq!(
        tampered["sidecar"]["state"].as_str(),
        Some("digest_mismatch")
    );
    assert!(tampered.get("held").is_none());
}

#[test]
fn history_open_reports_missing_for_deleted_sidecar() {
    let temp = TempDir::new().expect("tempdir");
    let repo = temp.path().join("repo");
    let history = temp.path().join("history");
    fs::create_dir_all(&repo).expect("create repo");
    init_git_repo(&repo);

    let (sidecar_ref, sidecar_path) = emit_sidecar_receipt(&repo, &history);
    fs::remove_file(&sidecar_path).expect("remove sidecar");

    let open_missing = xtask_cmd(&repo, Some(&history))
        .args(["history", "open", &sidecar_ref])
        .output()
        .expect("open missing sidecar");
    let missing = parse_single_json(&open_missing);
    assert_eq!(missing["outcome"].as_str(), Some("sidecar_unavailable"));
    assert_eq!(missing["sidecar"]["state"].as_str(), Some("missing"));
    assert!(missing.get("held").is_none());
}

#[test]
fn history_open_refuses_path_traversal_specs() {
    let temp = TempDir::new().expect("tempdir");
    let repo = temp.path().join("repo");
    let history = temp.path().join("history");
    fs::create_dir_all(&repo).expect("create repo");
    fs::create_dir_all(history.join(".parley-vous/receipts")).expect("create receipts");
    init_git_repo(&repo);

    fs::write(
        history.join(".parley-vous/secret.jsonl"),
        "{\"event\":\"secret\",\"sentinel\":\"DO_NOT_READ\"}\n",
    )
    .expect("write secret sentinel");

    for bad_ref in [
        "../secret:0",
        "..:0",
        ".:0",
        "/etc/passwd:0",
        "foo/bar:0",
        "foo\\bar:0",
        "C:secret:0",
        "   :0",
        "run\nevil:0",
        "run\x07evil:0",
        ":0",
    ] {
        let output = xtask_cmd(&repo, Some(&history))
            .args(["history", "open", bad_ref])
            .output()
            .expect("run history open with invalid ref");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(
            output.status.code(),
            Some(2),
            "expected usage exit 2 for `{bad_ref}`, got {:?}\nstdout: {stdout}\nstderr: {stderr}",
            output.status.code()
        );
        assert!(
            stderr.contains("invalid run identifier"),
            "expected invalid run identifier message for `{bad_ref}`, got stderr: {stderr}"
        );
        assert!(
            !stdout.contains("DO_NOT_READ"),
            "traversal `{bad_ref}` leaked sentinel content"
        );
    }
}

#[test]
fn history_query_default_mode_only_resolves_git_common_dir() {
    let temp = TempDir::new().expect("tempdir");
    let repo = temp.path().join("repo");
    fs::create_dir_all(&repo).expect("create repo");
    init_git_repo(&repo);
    let spy = SpyGit::install(temp.path());

    let output = xtask_cmd(&repo, None)
        .env("PATH", &spy.path_env)
        .args(["history", "query", "--view", "everything"])
        .output()
        .expect("run default history query");
    assert!(
        output.status.success(),
        "default history query failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        spy.logged_calls(),
        vec!["rev-parse --git-common-dir".to_owned()],
        "default history query must only resolve git-common-dir and never fingerprint the tree"
    );
}

#[test]
fn history_open_default_mode_only_resolves_git_common_dir() {
    let temp = TempDir::new().expect("tempdir");
    let repo = temp.path().join("repo");
    fs::create_dir_all(&repo).expect("create repo");
    init_git_repo(&repo);
    let spy = SpyGit::install(temp.path());

    let output = xtask_cmd(&repo, None)
        .env("PATH", &spy.path_env)
        .args(["history", "open", "01NONEXISTENTRUN0000000000:0"])
        .output()
        .expect("run default history open");
    assert!(
        output.status.success(),
        "default history open failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        spy.logged_calls(),
        vec!["rev-parse --git-common-dir".to_owned()],
        "default history open must only resolve git-common-dir and never fingerprint the tree"
    );
}

#[test]
fn explicit_history_dir_skips_git_for_history_reads() {
    let temp = TempDir::new().expect("tempdir");
    let repo = temp.path().join("repo");
    let explicit_history = temp.path().join("explicit-history");
    fs::create_dir_all(&repo).expect("create repo");
    init_git_repo(&repo);
    let spy = SpyGit::install(temp.path());

    let query = xtask_cmd(&repo, Some(&explicit_history))
        .env("PATH", &spy.path_env)
        .args(["history", "query", "--view", "everything"])
        .output()
        .expect("run explicit history query");
    assert!(query.status.success());

    let open = xtask_cmd(&repo, Some(&explicit_history))
        .env("PATH", &spy.path_env)
        .args(["history", "open", "01NONEXISTENTRUN0000000000:0"])
        .output()
        .expect("run explicit history open");
    assert!(open.status.success());

    assert!(
        spy.logged_calls().is_empty(),
        "explicit WESLEY_DEV_HISTORY_DIR reads must spawn zero git commands, saw: {:?}",
        spy.logged_calls()
    );
}

#[test]
fn dev_history_off_skips_git_completely() {
    let temp = TempDir::new().expect("tempdir");
    let repo = temp.path().join("repo");
    fs::create_dir_all(&repo).expect("create repo");
    init_git_repo(&repo);
    let spy = SpyGit::install(temp.path());

    let output = xtask_cmd(&repo, None)
        .env("PATH", &spy.path_env)
        .env("WESLEY_DEV_HISTORY", "off")
        .args(["check", "--id", "off-fast", "--", "/bin/sh", "-c", "exit 0"])
        .output()
        .expect("run WESLEY_DEV_HISTORY=off check");
    assert!(output.status.success());
    assert!(
        spy.logged_calls().is_empty(),
        "WESLEY_DEV_HISTORY=off must spawn zero git commands, saw: {:?}",
        spy.logged_calls()
    );
}

#[test]
fn warn_degraded_does_not_panic_when_stderr_is_broken_pipe() {
    let temp = TempDir::new().expect("tempdir");
    let repo = temp.path().join("repo");
    let blocker = temp.path().join("not-a-dir");
    fs::create_dir_all(&repo).expect("create repo");
    fs::write(&blocker, "regular file blocking history root\n").expect("write blocker");

    // Attach a real pipe whose read end is closed so writing to stderr fails with EPIPE.
    // Rust's `eprintln!` panics with exit 101 on EPIPE, while ignored `writeln!` stays fail-open.
    let (read_end, write_end) = std::io::pipe().expect("create stderr pipe");
    drop(read_end);

    let output = xtask_cmd(&repo, Some(&blocker))
        .stderr(Stdio::from(write_end))
        .args([
            "check",
            "--id",
            "broken-pipe-stderr",
            "--",
            "/bin/sh",
            "-c",
            "exit 0",
        ])
        .output()
        .expect("run xtask with broken-pipe stderr");
    assert_eq!(
        output.status.code(),
        Some(0),
        "warn_degraded must remain fail-open and not panic (exit 101) when stderr returns EPIPE"
    );
}

fn read_single_receipt_records(history_dir: &Path) -> Vec<Value> {
    let receipts_dir = history_dir.join(".parley-vous").join("receipts");
    let mut files: Vec<PathBuf> = fs::read_dir(&receipts_dir)
        .expect("read receipts dir")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("jsonl"))
        .collect();
    assert_eq!(
        files.len(),
        1,
        "expected 1 receipt under {}",
        receipts_dir.display()
    );
    let text = fs::read_to_string(files.remove(0)).expect("read receipt jsonl");
    text.lines()
        .map(|line| serde_json::from_str(line).expect("parse receipt record"))
        .collect()
}

fn install_sigint_spy_git(base: &Path) -> String {
    let spy_bin = base.join("sigint-git-bin");
    fs::create_dir_all(&spy_bin).expect("create spy bin");
    let real_git = String::from_utf8(
        Command::new("which")
            .arg("git")
            .output()
            .expect("locate git")
            .stdout,
    )
    .expect("utf8 git path")
    .trim()
    .to_owned();
    let spy_git = spy_bin.join("git");
    fs::write(
        &spy_git,
        format!(
            "#!/bin/sh\nif [ \"$1\" = \"rev-parse\" ] && [ \"$2\" = \"HEAD\" ]; then\n  kill -INT \"$PPID\"\nfi\nexec '{}' \"$@\"\n",
            real_git
        ),
    )
    .expect("write sigint spy git");
    fs::set_permissions(&spy_git, fs::Permissions::from_mode(0o755)).expect("chmod spy git");
    format!(
        "{}:{}",
        spy_bin.display(),
        std::env::var("PATH").unwrap_or_default()
    )
}

#[test]
fn interruption_before_launch_records_no_diagnostics_remedy() {
    let temp = TempDir::new().expect("tempdir");
    let repo = temp.path().join("repo");
    let history = temp.path().join("history");
    let sentinel = temp.path().join("child-launched");
    fs::create_dir_all(&repo).expect("create repo");
    init_git_repo(&repo);
    let path_env = install_sigint_spy_git(temp.path());

    let output = xtask_cmd(&repo, Some(&history))
        .env("PATH", &path_env)
        .args([
            "check",
            "--id",
            "prelaunch-int",
            "--",
            "/bin/sh",
            "-c",
            &format!("touch '{}'", sentinel.display()),
        ])
        .output()
        .expect("run prelaunch-interrupted check");
    assert_eq!(output.status.code(), Some(130));
    assert!(
        !sentinel.exists(),
        "interrupted check must not launch child command"
    );

    let records = read_single_receipt_records(&history);
    assert!(
        !records
            .iter()
            .any(|r| r["event"].as_str() == Some("check.diagnostic")),
        "pre-launch interruption must not emit a check.diagnostic record: {records:?}"
    );
    let error = records
        .iter()
        .find(|r| r["event"].as_str() == Some("error"))
        .expect("expected error record");
    assert_eq!(error["code"].as_str(), Some("check.interrupted"));
    let remedy = error["remedy"].as_str().expect("error remedy");
    assert!(
        remedy.contains("before any diagnostics were captured"),
        "unexpected pre-launch remedy: {remedy}"
    );
    assert!(
        !remedy.contains("partial diagnostics were saved"),
        "pre-launch remedy must not claim diagnostics were saved: {remedy}"
    );
}

fn wait_for_path(path: &Path) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !path.exists() {
        assert!(
            Instant::now() < deadline,
            "timed out waiting for {}",
            path.display()
        );
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn interruption_after_capture_records_partial_diagnostics_remedy() {
    let temp = TempDir::new().expect("tempdir");
    let repo = temp.path().join("repo");
    let history = temp.path().join("history");
    let ready = temp.path().join("child-ready");
    fs::create_dir_all(&repo).expect("create repo");
    init_git_repo(&repo);

    let child = xtask_cmd(&repo, Some(&history))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .args([
            "check",
            "--id",
            "midrun-int",
            "--",
            "/bin/sh",
            "-c",
            &format!(
                "echo partial-diagnostic-line; touch '{}'; sleep 30",
                ready.display()
            ),
        ])
        .spawn()
        .expect("spawn midrun-interrupted check");

    wait_for_path(&ready);
    let kill = Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .expect("send SIGINT");
    assert!(kill.success());
    let output = child
        .wait_with_output()
        .expect("wait for interrupted xtask");
    assert_eq!(output.status.code(), Some(130));

    let records = read_single_receipt_records(&history);
    let diag = records
        .iter()
        .find(|r| r["event"].as_str() == Some("check.diagnostic"))
        .expect("expected check.diagnostic record");
    assert!(
        diag["output"]
            .as_str()
            .unwrap_or_default()
            .contains("partial-diagnostic-line"),
        "diagnostic record missing captured output: {diag}"
    );
    let error = records
        .iter()
        .find(|r| r["event"].as_str() == Some("error"))
        .expect("expected error record");
    assert_eq!(error["code"].as_str(), Some("check.interrupted"));
    let remedy = error["remedy"].as_str().expect("error remedy");
    assert!(
        remedy.contains("partial diagnostics were saved"),
        "unexpected mid-run remedy: {remedy}"
    );
}

#[test]
fn unix_storage_path_preserves_literal_backslashes() {
    let temp = TempDir::new().expect("tempdir");
    let repo = temp.path().join("repo");
    let backslash_history = temp.path().join(r"store\with\backslash");
    fs::create_dir_all(&repo).expect("create repo");
    init_git_repo(&repo);

    let fail = xtask_cmd(&repo, Some(&backslash_history))
        .args([
            "check",
            "--id",
            "backslash-check",
            "--",
            "/bin/sh",
            "-c",
            "echo backslash_fail; exit 3",
        ])
        .output()
        .expect("run check with backslash history root");
    assert_eq!(fail.status.code(), Some(3));

    let receipts_dir = backslash_history.join(".parley-vous").join("receipts");
    let receipt_count = fs::read_dir(&receipts_dir)
        .map(|entries| {
            entries
                .flatten()
                .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("jsonl"))
                .count()
        })
        .unwrap_or(0);
    assert_eq!(
        receipt_count,
        1,
        "expected 1 receipt under literal `{}`",
        receipts_dir.display()
    );
    assert!(
        !temp.path().join("store").exists(),
        "must not mangle literal Unix backslash into subdirectory `store/`"
    );

    let query = xtask_cmd(&repo, Some(&backslash_history))
        .args(["history", "query", "--view", "everything", "--no-fold"])
        .output()
        .expect("query backslash history root");
    let digest = parse_single_json(&query);
    let records = digest["records"].as_array().expect("records array");
    assert!(
        !records.is_empty(),
        "history query must read receipts from literal Unix backslash root: {digest}"
    );
}

#[test]
fn untracked_symlink_raw_non_utf8_target_changes_receipt_tree_state() {
    let temp = TempDir::new().expect("tempdir");
    let repo = temp.path().join("repo");
    let history_one = temp.path().join("history-one");
    let history_two = temp.path().join("history-two");
    fs::create_dir_all(&repo).expect("create repo");
    init_git_repo(&repo);

    let link_path = repo.join("raw-target-link");
    symlink(OsStr::from_bytes(b"target-\xff"), &link_path).expect("create first symlink");
    let first = xtask_cmd(&repo, Some(&history_one))
        .args([
            "check",
            "--id",
            "symlink-id",
            "--",
            "/bin/sh",
            "-c",
            "exit 0",
        ])
        .output()
        .expect("run check with first raw symlink target");
    assert_eq!(first.status.code(), Some(0));

    fs::remove_file(&link_path).expect("remove first symlink");
    symlink(OsStr::from_bytes(b"target-\xfe"), &link_path).expect("create second symlink");
    let second = xtask_cmd(&repo, Some(&history_two))
        .args([
            "check",
            "--id",
            "symlink-id",
            "--",
            "/bin/sh",
            "-c",
            "exit 0",
        ])
        .output()
        .expect("run check with second raw symlink target");
    assert_eq!(second.status.code(), Some(0));

    let head_one = read_single_receipt_records(&history_one)
        .into_iter()
        .find(|r| r["event"].as_str() == Some("receipt.head"))
        .expect("first receipt.head");
    let head_two = read_single_receipt_records(&history_two)
        .into_iter()
        .find(|r| r["event"].as_str() == Some("receipt.head"))
        .expect("second receipt.head");

    let tree_one = head_one["resolved"]["tree_state"]
        .as_str()
        .expect("first tree_state");
    let tree_two = head_two["resolved"]["tree_state"]
        .as_str()
        .expect("second tree_state");
    assert_ne!(
        tree_one, tree_two,
        "distinct raw non-UTF-8 symlink targets must produce distinct receipt tree_state hashes"
    );
    assert_ne!(
        head_one["inv"].as_str(),
        head_two["inv"].as_str(),
        "distinct raw non-UTF-8 symlink targets must produce distinct receipt inv hashes"
    );
}
