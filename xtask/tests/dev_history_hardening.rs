//! Acceptance and regression tests for `flyingrobots/wesley#1166`:
//! - Sidecar tamper (`digest_mismatch`), missing sidecar (`missing`), and `history open`
//!   path-traversal refusal (`P-7`).
//! - Fast-path `git_common_dir` resolution skipping full tree fingerprinting on
//!   `history query|open` and `WESLEY_DEV_HISTORY=off`.
//! - Broken-stderr-safe `warn_degraded` fail-open execution.
//! - Literal Unix backslash preservation in storage root paths.

#![cfg(unix)]

use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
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

#[test]
fn history_open_detects_tampered_and_missing_sidecars() {
    let temp = TempDir::new().expect("tempdir");
    let repo = temp.path().join("repo");
    let history = temp.path().join("history");
    fs::create_dir_all(&repo).expect("create repo");
    init_git_repo(&repo);

    // Emit >64 KiB output so Parley-vous externalizes the diagnostic payload into a sidecar.
    let fail = xtask_cmd(&repo, Some(&history))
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

    let (sidecar_ref, sidecar_path) = find_sidecar_pointer_ref(&history);

    // Intact baseline.
    let open_intact = xtask_cmd(&repo, Some(&history))
        .args(["history", "open", &sidecar_ref])
        .output()
        .expect("open intact sidecar");
    let intact = parse_single_json(&open_intact);
    assert_eq!(intact["outcome"].as_str(), Some("opened"));
    assert_eq!(intact["sidecar"]["state"].as_str(), Some("intact"));
    assert!(intact["held"]["output"].as_str().is_some());

    // Tamper 1 byte of the sidecar on disk -> digest_mismatch.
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

    // Delete sidecar -> missing.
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

    // Plant a file outside the receipts directory that a traversal would target.
    fs::write(
        history.join(".parley-vous/secret.jsonl"),
        "{\"event\":\"secret\",\"sentinel\":\"DO_NOT_READ\"}\n",
    )
    .expect("write secret sentinel");

    for bad_ref in [
        "../secret:0",
        ".:0",
        "/etc/passwd:0",
        "foo/bar:0",
        "foo\\bar:0",
        ":0",
    ] {
        let output = xtask_cmd(&repo, Some(&history))
            .args(["history", "open", bad_ref])
            .output()
            .expect("run history open with traversal ref");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(
            output.status.code(),
            Some(2),
            "expected usage exit 2 for `{bad_ref}`, got {:?}\nstdout: {stdout}\nstderr: {stderr}",
            output.status.code()
        );
        assert!(
            !stdout.contains("DO_NOT_READ"),
            "traversal `{bad_ref}` leaked sentinel content"
        );
    }
}

#[test]
fn history_query_and_dev_history_off_skip_tree_fingerprinting() {
    let temp = TempDir::new().expect("tempdir");
    let repo = temp.path().join("repo");
    let spy_bin = temp.path().join("spy-bin");
    let git_log = temp.path().join("git-invocations.log");
    fs::create_dir_all(&repo).expect("create repo");
    fs::create_dir_all(&spy_bin).expect("create spy bin");
    init_git_repo(&repo);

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
            git_log.display(),
            real_git
        ),
    )
    .expect("write spy git");
    fs::set_permissions(&spy_git, fs::Permissions::from_mode(0o755)).expect("chmod spy git");

    let orig_path = std::env::var("PATH").unwrap_or_default();
    let spy_path = format!("{}:{orig_path}", spy_bin.display());

    // 1. Default-mode `history query` should only resolve git-common-dir, never status/diff/ls-files.
    let query_default = xtask_cmd(&repo, None)
        .env("PATH", &spy_path)
        .args(["history", "query", "--view", "everything"])
        .output()
        .expect("run default history query");
    assert!(
        query_default.status.success(),
        "default history query failed: {}",
        String::from_utf8_lossy(&query_default.stderr)
    );
    let logged_default = fs::read_to_string(&git_log).unwrap_or_default();
    assert!(
        !logged_default.contains("status")
            && !logged_default.contains("diff")
            && !logged_default.contains("ls-files"),
        "history query must not run working-tree fingerprinting, saw git calls:\n{logged_default}"
    );

    // 2. Explicit WESLEY_DEV_HISTORY_DIR `history query` should spawn zero git commands.
    let explicit_history = temp.path().join("explicit-history");
    fs::write(&git_log, "").expect("clear git log");
    let query_explicit = xtask_cmd(&repo, Some(&explicit_history))
        .env("PATH", &spy_path)
        .args(["history", "query", "--view", "everything"])
        .output()
        .expect("run explicit history query");
    assert!(query_explicit.status.success());
    let logged_explicit = fs::read_to_string(&git_log).unwrap_or_default();
    assert!(
        logged_explicit.trim().is_empty(),
        "explicit WESLEY_DEV_HISTORY_DIR query should not invoke git, saw:\n{logged_explicit}"
    );

    // 3. WESLEY_DEV_HISTORY=off check should spawn zero git commands.
    fs::write(&git_log, "").expect("clear git log");
    let off_run = xtask_cmd(&repo, None)
        .env("PATH", &spy_path)
        .env("WESLEY_DEV_HISTORY", "off")
        .args(["check", "--id", "off-fast", "--", "/bin/sh", "-c", "exit 0"])
        .output()
        .expect("run WESLEY_DEV_HISTORY=off check");
    assert!(off_run.status.success());
    let logged_off = fs::read_to_string(&git_log).unwrap_or_default();
    assert!(
        logged_off.trim().is_empty(),
        "WESLEY_DEV_HISTORY=off should not invoke git, saw:\n{logged_off}"
    );
}

#[test]
fn warn_degraded_does_not_panic_when_stderr_is_closed() {
    let temp = TempDir::new().expect("tempdir");
    let repo = temp.path().join("repo");
    let blocker = temp.path().join("not-a-dir");
    fs::create_dir_all(&repo).expect("create repo");
    fs::write(&blocker, "regular file blocking history root\n").expect("write blocker");

    // Redirect fd 2 to a read-only descriptor so writing any warning to stderr fails with EBADF
    // instead of succeeding or reusing fd 2 for an unrelated opened file.
    let status = Command::new("/bin/sh")
        .current_dir(&repo)
        .env_remove("WESLEY_DEV_HISTORY")
        .env("WESLEY_DEV_HISTORY_DIR", &blocker)
        .args([
            "-c",
            "exec 2</dev/null; \"$1\" check --id closed-stderr -- /bin/sh -c 'exit 0'",
            "sh",
            XTASK_BIN,
        ])
        .status()
        .expect("run xtask with unwritable stderr");
    assert_eq!(
        status.code(),
        Some(0),
        "warn_degraded must remain fail-open and not panic (exit 101) when stderr is closed"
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

    // Receipts must live under the literal backslash path, never under mangled slash subdirectories.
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
