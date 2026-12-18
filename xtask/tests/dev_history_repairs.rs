//! Regression tests for Baker Street round-1 repairs (`R-1`..`R-6`, `R-8`).
//!
//! Oracle (Testing Standard rule 6):
//! - Child non-zero exit codes and `128 + signal` codes propagate verbatim from `xtask`.
//! - Double-`SIGINT` during drain/flush never aborts the receipt before partial diagnostics and `end`.
//! - `history query` and `history open` are pure reads: no self-audit receipts, succeed on `0555`.
//! - `BoundedCapture` preserves interior multi-byte UTF-8 across ring-buffer wraps and extracts
//!   failing tests from the omitted middle of >512 KiB output.
//! - Ambient `PARLEY_VOUS_HISTORY_DAYS` cannot delete dev-history daily segments.
//! - `tree_state` / `Question::inv` separates dirty edits under `status.showUntrackedFiles=no`,
//!   unreadable vs empty untracked files, untracked nested Git repos, and dirty submodules.
//! - `--help` exits `0` on `check`, `history query`, and `history open`, and `WESLEY_DEV_HISTORY=off`
//!   disables recording without blocking read-only `history query`.

#![cfg(unix)]

use serde_json::Value;
use std::fs;
use std::io::{BufRead, BufReader};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::thread;
use std::time::Duration;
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

    fn dev_root(&self) -> PathBuf {
        self.worktree.join(".git").join("parley-vous-dev")
    }
}

struct ModeGuard {
    entries: Vec<(PathBuf, u32)>,
}

impl ModeGuard {
    fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    fn set_mode(&mut self, path: &Path, mode: u32) {
        let orig = fs::metadata(path)
            .expect("stat before chmod")
            .permissions()
            .mode();
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("chmod");
        self.entries.push((path.to_path_buf(), orig));
    }

    fn lock_tree_readonly(&mut self, root: &Path) {
        let mut dirs = Vec::new();
        let mut files = Vec::new();
        collect_tree(root, &mut dirs, &mut files);
        for file in files {
            self.set_mode(&file, 0o444);
        }
        // Lock children before parents so traversal succeeds.
        for dir in dirs.into_iter().rev() {
            self.set_mode(&dir, 0o555);
        }
    }
}

impl Drop for ModeGuard {
    fn drop(&mut self) {
        for (path, orig) in self.entries.iter().rev() {
            let _ = fs::set_permissions(path, fs::Permissions::from_mode(*orig));
        }
    }
}

fn collect_tree(dir: &Path, dirs: &mut Vec<PathBuf>, files: &mut Vec<PathBuf>) {
    dirs.push(dir.to_path_buf());
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_tree(&path, dirs, files);
        } else if path.is_file() {
            files.push(path);
        }
    }
}

fn is_root_user() -> bool {
    Command::new("id")
        .arg("-u")
        .output()
        .ok()
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .is_some_and(|uid| uid.trim() == "0")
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

fn base_xtask_cmd(cwd: &Path, args: &[&str]) -> Command {
    let mut cmd = Command::new(XTASK_BIN);
    cmd.current_dir(cwd)
        .args(args)
        .env_remove("WESLEY_DEV_HISTORY")
        .env_remove("WESLEY_DEV_HISTORY_DIR")
        .env_remove("WESLEY_XTASK_TRIGGER")
        .env_remove("PARLEY_VOUS_HISTORY")
        .env_remove("PARLEY_VOUS_HISTORY_DAYS");
    cmd
}

fn run_xtask(cwd: &Path, args: &[&str]) -> Output {
    base_xtask_cmd(cwd, args).output().expect("spawn xtask")
}

fn send_signal(pid: u32, sig: &str) {
    let status = Command::new("kill")
        .args([sig, &pid.to_string()])
        .status()
        .expect("spawn kill");
    assert!(status.success(), "kill {sig} {pid} failed");
}

fn receipt_jsonl_files(dev_root: &Path) -> Vec<PathBuf> {
    let dir = dev_root.join(".parley-vous").join("receipts");
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("jsonl"))
        .collect();
    files.sort();
    files
}

fn read_jsonl_events(path: &Path) -> Vec<Value> {
    fs::read_to_string(path)
        .expect("read receipt jsonl")
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).expect("parse receipt jsonl"))
        .collect()
}

fn query_lens(cwd: &Path, extra_args: &[&str]) -> Value {
    let mut args = vec![
        "history",
        "query",
        "--view",
        "everything",
        "--no-fold",
        "--records",
        "200",
    ];
    args.extend_from_slice(extra_args);
    let output = run_xtask(cwd, &args);
    assert!(
        output.status.success(),
        "history query failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("utf8 stdout");
    serde_json::from_str(stdout.trim()).expect("parse lens json")
}

fn latest_check_inv(cwd: &Path, dev_root: &Path, check_id: &str) -> (String, bool) {
    let before: std::collections::BTreeSet<PathBuf> =
        receipt_jsonl_files(dev_root).into_iter().collect();
    let out = run_xtask(
        cwd,
        &["check", "--id", check_id, "--", "sh", "-c", "exit 0"],
    );
    assert!(
        out.status.success(),
        "check {check_id} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let newest = receipt_jsonl_files(dev_root)
        .into_iter()
        .find(|path| !before.contains(path))
        .expect("new receipt file created by check");
    let events = read_jsonl_events(&newest);
    let head = events
        .iter()
        .find(|rec| rec["event"] == "receipt.head")
        .expect("receipt.head record");
    let inv = head["inv"].as_str().expect("inv string").to_owned();
    let dirty = head["resolved"]["git"]["dirty"]
        .as_bool()
        .expect("dirty bool");
    (inv, dirty)
}

fn utc_date_days_ago(days_ago: u64) -> String {
    let now_secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock after epoch")
        .as_secs();
    let days = i64::try_from(now_secs.div_euclid(86_400))
        .expect("days fit i64")
        .saturating_sub(i64::try_from(days_ago).expect("days_ago fits i64"));
    // Howard Hinnant's civil_from_days algorithm (UTC).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe.div_euclid(1460) + doe.div_euclid(36_524) - doe.div_euclid(146_096))
        .div_euclid(365);
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe.div_euclid(4) - yoe.div_euclid(100));
    let mp = (5 * doy + 2).div_euclid(153);
    let d = doy - (153 * mp + 2).div_euclid(5) + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    format!("{year:04}-{m:02}-{d:02}")
}

#[test]
fn exit_codes_are_preserved_verbatim_across_failures_and_signals() {
    let repo = GitRepo::create();

    for expected in [42_i32, 2_i32, 127_i32] {
        let script = format!("exit {expected}");
        let output = run_xtask(
            &repo.worktree,
            &["check", "--id", "exit-code", "--", "sh", "-c", &script],
        );
        assert_eq!(
            output.status.code(),
            Some(expected),
            "expected exit code {expected}, got {:?}",
            output.status
        );
    }

    let mut child = base_xtask_cmd(
        &repo.worktree,
        &[
            "check",
            "--id",
            "sigterm-code",
            "--",
            "sh",
            "-c",
            "printf '%s%s\\n' SIGTERM_ READY; sleep 30",
        ],
    )
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .expect("spawn xtask");

    let stdout = child.stdout.take().expect("piped stdout");
    let mut reader = BufReader::new(stdout);
    let mut line = String::new();
    while reader.read_line(&mut line).expect("read stdout") > 0 {
        if line.trim() == "SIGTERM_READY" {
            break;
        }
        line.clear();
    }
    send_signal(child.id(), "-TERM");
    let status = child.wait().expect("wait xtask");
    assert_eq!(
        status.code(),
        Some(143),
        "SIGTERM interruption must exit 143, got {status:?}"
    );
}

#[test]
fn double_sigint_during_drain_still_flushes_diagnostics_and_terminates_receipt() {
    let repo = GitRepo::create();
    let mut child = base_xtask_cmd(
        &repo.worktree,
        &[
            "check",
            "--id",
            "double-sigint",
            "--",
            "sh",
            "-c",
            "echo PARTIAL_DIAGNOSTIC_LINE; (sleep 5) & printf '%s%s\\n' DRAIN_ READY; sleep 30",
        ],
    )
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .expect("spawn xtask");

    let stdout = child.stdout.take().expect("piped stdout");
    let mut reader = BufReader::new(stdout);
    let mut line = String::new();
    while reader.read_line(&mut line).expect("read stdout") > 0 {
        if line.trim() == "DRAIN_READY" {
            break;
        }
        line.clear();
    }

    send_signal(child.id(), "-INT");
    thread::sleep(Duration::from_millis(250));
    send_signal(child.id(), "-INT");

    let status = child.wait().expect("wait xtask");
    assert_eq!(
        status.code(),
        Some(130),
        "double SIGINT must still exit 130 cleanly"
    );

    let files = receipt_jsonl_files(&repo.dev_root());
    assert_eq!(files.len(), 1, "expected exactly one receipt file");
    let events = read_jsonl_events(&files[0]);
    let names: Vec<&str> = events
        .iter()
        .filter_map(|record| record["event"].as_str())
        .collect();
    assert!(
        names.contains(&"receipt.head"),
        "missing receipt.head in {names:?}"
    );
    assert!(
        names.contains(&"check.diagnostic"),
        "missing check.diagnostic in {names:?}"
    );
    assert!(
        names.contains(&"error"),
        "missing error record in {names:?}"
    );
    assert!(
        names.contains(&"end"),
        "missing terminal end record in {names:?}"
    );
    let diag = events
        .iter()
        .find(|record| record["event"] == "check.diagnostic")
        .expect("check.diagnostic record");
    assert!(
        diag["output"]
            .as_str()
            .is_some_and(|text| text.contains("PARTIAL_DIAGNOSTIC_LINE")),
        "expected PARTIAL_DIAGNOSTIC_LINE in {diag}"
    );
}

#[test]
fn history_query_and_open_are_pure_reads_without_self_pollution_or_writes() {
    let repo = GitRepo::create();
    let pass = run_xtask(
        &repo.worktree,
        &["check", "--id", "seed-pass", "--", "sh", "-c", "exit 0"],
    );
    assert!(pass.status.success());

    let before_files = receipt_jsonl_files(&repo.dev_root());
    assert_eq!(before_files.len(), 1);

    let q1 = query_lens(&repo.worktree, &[]);
    let q2 = query_lens(&repo.worktree, &[]);
    assert_eq!(
        q1["records"].as_array().map(Vec::len),
        q2["records"].as_array().map(Vec::len),
        "repeated history query must not grow its own timeline"
    );
    let runs2 = q2["runs"].as_array().expect("runs array");
    assert!(
        runs2
            .iter()
            .all(|run| run["tool"].as_str() != Some("wesley-xtask-history")),
        "history query must not emit wesley-xtask-history self-audit receipts: {runs2:?}"
    );
    assert_eq!(
        receipt_jsonl_files(&repo.dev_root()).len(),
        before_files.len(),
        "history query must not write receipt files"
    );

    let run_id = runs2[0]["run"].as_str().expect("run id");
    let open_ref = format!("{run_id}:0");
    let opened = run_xtask(&repo.worktree, &["history", "open", &open_ref]);
    assert!(
        opened.status.success(),
        "history open failed: {}",
        String::from_utf8_lossy(&opened.stderr)
    );
    assert_eq!(
        receipt_jsonl_files(&repo.dev_root()).len(),
        before_files.len(),
        "history open must not write receipt files"
    );

    if !is_root_user() {
        let mut guard = ModeGuard::new();
        guard.lock_tree_readonly(&repo.dev_root());

        let ro_query = run_xtask(
            &repo.worktree,
            &["history", "query", "--view", "everything", "--no-fold"],
        );
        assert!(
            ro_query.status.success(),
            "history query must succeed on read-only store: {}",
            String::from_utf8_lossy(&ro_query.stderr)
        );
        let ro_open = run_xtask(&repo.worktree, &["history", "open", &open_ref]);
        assert!(
            ro_open.status.success(),
            "history open must succeed on read-only store: {}",
            String::from_utf8_lossy(&ro_open.stderr)
        );
    }
}

#[test]
fn bounded_capture_preserves_multibyte_utf8_across_wrap_and_middle_failing_tests() {
    let repo = GitRepo::create();

    for pad in [0_usize, 1_usize, 2_usize] {
        let check_id = format!("utf8-wrap-{pad}");
        let script = format!(
            "node -e '\
const fs = require(\"node:fs\");\
const writeAll = (buf) => {{ let off = 0; while (off < buf.length) off += fs.writeSync(1, buf, off, buf.length - off); }};\
const pad = \"a\".repeat({pad});\
writeAll(Buffer.from(pad + \"h\".repeat(140000) + \"\\n\"));\
writeAll(Buffer.from(\"test middle::omitted_failure_{pad} ... FAILED\\n\"));\
writeAll(Buffer.from(\"m\".repeat(160000) + \"\\n\"));\
const marker = Buffer.from(\"\\u2716 wrap test case \" + \"\\u2716 \".repeat(40) + \"(1.2ms)\\n\");\
for (let i = 0; i < 3600; i++) writeAll(marker);\
process.exit(1);\
'"
        );
        let out = run_xtask(
            &repo.worktree,
            &["check", "--id", &check_id, "--", "sh", "-c", &script],
        );
        assert_eq!(out.status.code(), Some(1));

        let lens = query_lens(&repo.worktree, &[]);
        let records = lens["records"].as_array().expect("records array");
        let diag_ref = records
            .iter()
            .rev()
            .find(|rec| rec["event"].as_str() == Some("check.diagnostic"))
            .expect("check.diagnostic entry in lens");
        let run = diag_ref["run"].as_str().expect("run");
        let seq = diag_ref["seq"].as_u64().expect("seq");
        let open_out = run_xtask(
            &repo.worktree,
            &["history", "open", &format!("{run}:{seq}")],
        );
        assert!(open_out.status.success());
        let opened: Value = serde_json::from_str(
            String::from_utf8(open_out.stdout)
                .expect("utf8 open")
                .trim(),
        )
        .expect("parse opened json");
        let payload = opened.get("held").unwrap_or(&opened["record"]);
        assert_eq!(
            payload["truncated"].as_bool(),
            Some(true),
            "pad={pad}: expected >512 KiB output to trigger head+tail truncation"
        );
        let text = payload["output"].as_str().expect("diagnostic output text");
        assert!(
            !text.contains('\u{FFFD}'),
            "pad={pad}: interior multi-byte UTF-8 corrupted into U+FFFD"
        );
        let failing: Vec<&str> = payload["failing_tests"]
            .as_array()
            .expect("failing_tests array")
            .iter()
            .filter_map(Value::as_str)
            .collect();
        let expected_mid = format!("middle::omitted_failure_{pad}");
        assert!(
            failing.contains(&expected_mid.as_str()),
            "pad={pad}: expected omitted-middle failure {expected_mid} in {failing:?}"
        );
    }
}

#[test]
fn ambient_parley_vous_history_days_does_not_delete_dev_history_segments() {
    let repo = GitRepo::create();
    let history_dir = repo.dev_root().join("history");
    fs::create_dir_all(&history_dir).expect("create history dir");
    let aged_name = format!("{}.jsonl", utc_date_days_ago(8));
    let aged_segment = history_dir.join(aged_name);
    fs::write(&aged_segment, "{\"event\":\"seed\"}\n").expect("seed aged segment");
    let touch = Command::new("touch")
        .args(["-t", "202001010000"])
        .arg(&aged_segment)
        .status()
        .expect("spawn touch");
    assert!(touch.success(), "touch backdate failed");

    let output = base_xtask_cmd(
        &repo.worktree,
        &["check", "--id", "retain-aged", "--", "sh", "-c", "exit 0"],
    )
    .env("PARLEY_VOUS_HISTORY_DAYS", "3")
    .output()
    .expect("spawn xtask");
    assert!(output.status.success());
    assert!(
        aged_segment.exists(),
        "ambient PARLEY_VOUS_HISTORY_DAYS must not delete dev-history daily segments"
    );
}

#[test]
fn tree_state_separates_show_untracked_no_and_unreadable_vs_empty() {
    let repo = GitRepo::create();
    let dev_root = repo.dev_root();
    run_git(
        &repo.worktree,
        &["config", "status.showUntrackedFiles", "no"],
    );

    fs::write(repo.worktree.join("u.txt"), "alpha\n").expect("write alpha");
    let (inv_alpha, dirty_alpha) = latest_check_inv(&repo.worktree, &dev_root, "untracked-no-a");
    assert!(dirty_alpha, "untracked file must mark tree dirty");

    fs::write(repo.worktree.join("u.txt"), "beta\n").expect("write beta");
    let (inv_beta, dirty_beta) = latest_check_inv(&repo.worktree, &dev_root, "untracked-no-a");
    assert!(dirty_beta);
    assert_ne!(
        inv_alpha, inv_beta,
        "status.showUntrackedFiles=no must not collide inv across untracked edits"
    );

    if !is_root_user() {
        let target = repo.worktree.join("u.txt");
        fs::write(&target, "").expect("write empty");
        let (inv_empty, _) = latest_check_inv(&repo.worktree, &dev_root, "empty-vs-unreadable");

        let mut guard = ModeGuard::new();
        guard.set_mode(&target, 0o000);
        let (inv_unreadable, _) =
            latest_check_inv(&repo.worktree, &dev_root, "empty-vs-unreadable");
        assert_ne!(
            inv_empty, inv_unreadable,
            "unreadable untracked file must not collide with empty readable file"
        );
    }
}

#[test]
fn tree_state_separates_untracked_nested_repo_and_dirty_submodule() {
    let repo = GitRepo::create();
    let dev_root = repo.dev_root();

    let nested = repo.worktree.join("nested");
    fs::create_dir_all(&nested).expect("create nested dir");
    run_git(&nested, &["init", "-b", "main"]);
    run_git(&nested, &["config", "user.name", "Wesley Test"]);
    run_git(
        &nested,
        &["config", "user.email", "wesley-test@example.com"],
    );
    fs::write(nested.join("inner.txt"), "v1\n").expect("write inner v1");
    run_git(&nested, &["add", "inner.txt"]);
    run_git(&nested, &["commit", "-m", "nested init"]);
    let (inv_nested_1, _) = latest_check_inv(&repo.worktree, &dev_root, "nested-repo");

    fs::write(nested.join("inner.txt"), "v2\n").expect("write inner v2");
    let (inv_nested_2, _) = latest_check_inv(&repo.worktree, &dev_root, "nested-repo");
    assert_ne!(
        inv_nested_1, inv_nested_2,
        "edits inside an untracked nested git repo must change inv"
    );
    fs::remove_dir_all(&nested).expect("remove nested repo");

    let sub_src = repo._root.path().join("sub-origin");
    fs::create_dir_all(&sub_src).expect("create sub origin");
    run_git(&sub_src, &["init", "-b", "main"]);
    run_git(&sub_src, &["config", "user.name", "Wesley Test"]);
    run_git(
        &sub_src,
        &["config", "user.email", "wesley-test@example.com"],
    );
    fs::write(sub_src.join("sub.txt"), "base\n").expect("write sub base");
    run_git(&sub_src, &["add", "sub.txt"]);
    run_git(&sub_src, &["commit", "-m", "sub init"]);

    run_git(
        &repo.worktree,
        &[
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "add",
            sub_src.to_str().expect("utf8 sub_src"),
            "submod",
        ],
    );
    run_git(&repo.worktree, &["commit", "-m", "add submodule"]);

    let sub_file = repo.worktree.join("submod").join("sub.txt");
    fs::write(&sub_file, "edit-a\n").expect("write sub edit-a");
    let (inv_sub_a, dirty_a) = latest_check_inv(&repo.worktree, &dev_root, "dirty-submod");
    assert!(dirty_a);

    fs::write(&sub_file, "edit-b\n").expect("write sub edit-b");
    let (inv_sub_b, dirty_b) = latest_check_inv(&repo.worktree, &dev_root, "dirty-submod");
    assert!(dirty_b);
    assert_ne!(
        inv_sub_a, inv_sub_b,
        "distinct edits inside a dirty submodule must change inv"
    );
}

#[test]
fn help_flags_exit_zero_and_dev_history_off_allows_readonly_queries() {
    let repo = GitRepo::create();

    for help_args in [
        vec!["check", "--help"],
        vec!["history", "query", "--help"],
        vec!["history", "open", "--help"],
    ] {
        let out = run_xtask(&repo.worktree, &help_args);
        assert!(
            out.status.success(),
            "`xtask {}` must exit 0, got {:?}: {}",
            help_args.join(" "),
            out.status,
            String::from_utf8_lossy(&out.stderr)
        );
    }

    let seed = run_xtask(
        &repo.worktree,
        &["check", "--id", "seed-for-off", "--", "sh", "-c", "exit 0"],
    );
    assert!(seed.status.success());

    let query_off = base_xtask_cmd(
        &repo.worktree,
        &["history", "query", "--view", "everything", "--no-fold"],
    )
    .env("WESLEY_DEV_HISTORY", "off")
    .output()
    .expect("spawn xtask history query with WESLEY_DEV_HISTORY=off");
    assert!(
        query_off.status.success(),
        "WESLEY_DEV_HISTORY=off must disable recording without blocking read-only history query: {}",
        String::from_utf8_lossy(&query_off.stderr)
    );
    let lens: Value = serde_json::from_str(
        String::from_utf8(query_off.stdout)
            .expect("utf8 stdout")
            .trim(),
    )
    .expect("parse lens");
    assert!(
        !lens["records"].as_array().expect("records").is_empty(),
        "expected seeded run in read-only query under WESLEY_DEV_HISTORY=off"
    );
}
