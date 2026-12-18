//! Integration tests for Parley-vous development-history instrumentation in `xtask`.
//!
//! Oracle (Testing Standard rule 6):
//! - Acceptance contract in GitHub issue #1163 (reproducing the #1111 intermittent-failure
//!   investigation across worktrees and triggers with cold context recovery).
//! - Parley-vous receipt, sidecar, shared-history, query, and open contracts (`parley-vous-core`).

#[cfg(unix)]
use serde_json::Value;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use tempfile::TempDir;

const XTASK_BIN: &str = env!("CARGO_BIN_EXE_xtask");

struct RepoFixture {
    _root: TempDir,
    main_worktree: PathBuf,
    #[cfg_attr(
        not(unix),
        expect(dead_code, reason = "only used by Unix receipt tests")
    )]
    linked_worktree: PathBuf,
    #[cfg_attr(
        not(unix),
        expect(dead_code, reason = "only used by Unix receipt tests")
    )]
    head_sha: String,
    #[cfg_attr(
        not(unix),
        expect(dead_code, reason = "only used by Unix receipt tests")
    )]
    git_common_dir: PathBuf,
}

impl RepoFixture {
    fn create() -> Self {
        let root = tempfile::tempdir().expect("tempdir for git fixture");
        let main_worktree = root.path().join("repo-main");
        let linked_worktree = root.path().join("repo-wt2");
        fs::create_dir_all(&main_worktree).expect("create main worktree dir");

        run_git(&main_worktree, &["init", "-b", "main"]);
        run_git(&main_worktree, &["config", "user.name", "Wesley Test"]);
        run_git(
            &main_worktree,
            &["config", "user.email", "wesley-test@example.com"],
        );
        fs::write(main_worktree.join("README.md"), "pilot fixture\n").expect("write README");
        run_git(&main_worktree, &["add", "README.md"]);
        run_git(&main_worktree, &["commit", "-m", "initial commit"]);

        let head_sha = git_stdout(&main_worktree, &["rev-parse", "HEAD"]);
        run_git(
            &main_worktree,
            &[
                "worktree",
                "add",
                "--detach",
                linked_worktree.to_str().expect("utf8 linked worktree path"),
                &head_sha,
            ],
        );

        let common = git_stdout(&main_worktree, &["rev-parse", "--git-common-dir"]);
        let git_common_dir = if Path::new(&common).is_absolute() {
            PathBuf::from(common)
        } else {
            main_worktree.join(common)
        };
        let git_common_dir = fs::canonicalize(git_common_dir).expect("canonical git common dir");

        Self {
            _root: root,
            main_worktree,
            linked_worktree,
            head_sha,
            git_common_dir,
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

fn git_stdout(cwd: &Path, args: &[&str]) -> String {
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
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

fn run_xtask(cwd: &Path, args: &[&str], envs: &[(&str, &str)]) -> Output {
    let mut command = Command::new(XTASK_BIN);
    command
        .current_dir(cwd)
        .args(args)
        .env_remove("WESLEY_DEV_HISTORY")
        .env_remove("WESLEY_DEV_HISTORY_DIR")
        .env_remove("WESLEY_XTASK_TRIGGER")
        .env_remove("PARLEY_VOUS_HISTORY");
    for (key, value) in envs {
        command.env(key, value);
    }
    command.output().expect("spawn xtask")
}

#[cfg(unix)]
fn parse_single_json_line(output: &Output) -> Value {
    assert!(
        output.status.success(),
        "xtask failed ({}): stderr={}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<&str> = stdout
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    assert_eq!(
        lines.len(),
        1,
        "expected one JSON line on stdout, got {}: {stdout}",
        lines.len()
    );
    let first = lines.first().expect("checked len == 1");
    serde_json::from_str(first).expect("valid JSON line on stdout")
}

#[cfg(unix)]
fn parse_jsonl(output: &Output) -> Vec<Value> {
    assert!(
        output.status.success(),
        "xtask failed ({}): stderr={}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).expect("valid JSONL line"))
        .collect()
}

#[cfg(unix)]
fn extract_record_ids(lens: &Value) -> Vec<(String, u64, String)> {
    lens.get("records")
        .and_then(Value::as_array)
        .expect("lens.records array")
        .iter()
        .map(|entry| {
            let run = entry
                .get("run")
                .and_then(Value::as_str)
                .expect("record.run")
                .to_owned();
            let seq = entry
                .get("seq")
                .and_then(Value::as_u64)
                .expect("record.seq");
            let event = entry
                .get("event")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            (run, seq, event)
        })
        .collect()
}

#[cfg(unix)]
#[test]
fn intermittent_failure_is_recoverable_from_cold_history() {
    let fixture = RepoFixture::create();
    let script_path = fixture._root.path().join("flaky-check.mjs");
    let state_path = fixture._root.path().join("flaky-state.txt");
    fs::write(
        &script_path,
        r#"
import { existsSync, writeFileSync } from 'node:fs';
const stateFile = process.argv[2];
if (!existsSync(stateFile)) {
  writeFileSync(stateFile, 'failed-once\n');
  console.log('running 2 tests');
  console.log('test stable_lexer_ok ... ok');
  console.log('test flaky_parser_roundtrip ... FAILED');
  console.error('thread \'flaky_parser_roundtrip\' panicked at assertion left == right');
  const padding = 'diagnostic-detail-line-0123456789abcdef\n'.repeat(1900);
  process.stderr.write(padding);
  console.log('test result: FAILED. 1 passed; 1 failed; 0 ignored');
  process.exitCode = 1;
} else {
  console.log('running 2 tests');
  console.log('test stable_lexer_ok ... ok');
  console.log('test flaky_parser_roundtrip ... ok');
  console.log('test result: ok. 2 passed; 0 failed; 0 ignored');
}
"#,
    )
    .expect("write flaky script");

    let script_str = script_path.to_str().expect("utf8 script path");
    let state_str = state_path.to_str().expect("utf8 state path");

    // 1. Original failing pre-push run in the primary worktree (>70 KiB diagnostic output).
    let fail_run = run_xtask(
        &fixture.main_worktree,
        &[
            "check",
            "--id",
            "flaky-suite",
            "--",
            "node",
            script_str,
            state_str,
        ],
        &[("WESLEY_XTASK_TRIGGER", "pre-push")],
    );
    assert!(
        !fail_run.status.success(),
        "first intermittent run must fail"
    );
    assert!(
        String::from_utf8_lossy(&fail_run.stdout).contains("flaky_parser_roundtrip ... FAILED"),
        "live stdout must still carry failing test line"
    );

    // 2. First retry passes from the linked worktree under a manual trigger.
    let retry_wt2 = run_xtask(
        &fixture.linked_worktree,
        &[
            "check",
            "--id",
            "flaky-suite",
            "--",
            "node",
            script_str,
            state_str,
        ],
        &[("WESLEY_XTASK_TRIGGER", "manual")],
    );
    assert!(
        retry_wt2.status.success(),
        "second run in linked worktree must pass: {}",
        String::from_utf8_lossy(&retry_wt2.stderr)
    );

    // 3. Second retry passes back in the primary worktree under pre-push trigger.
    let retry_main = run_xtask(
        &fixture.main_worktree,
        &[
            "check",
            "--id",
            "flaky-suite",
            "--",
            "node",
            script_str,
            state_str,
        ],
        &[("WESLEY_XTASK_TRIGGER", "pre-push")],
    );
    assert!(
        retry_main.status.success(),
        "third run in primary worktree must pass: {}",
        String::from_utf8_lossy(&retry_main.stderr)
    );

    // Product history separation: neither worktree contains `.parley-vous`, and git stays clean.
    assert!(
        !fixture.main_worktree.join(".parley-vous").exists(),
        "primary worktree must stay free of dev-history `.parley-vous`"
    );
    assert!(
        !fixture.linked_worktree.join(".parley-vous").exists(),
        "linked worktree must stay free of dev-history `.parley-vous`"
    );
    assert_eq!(
        git_stdout(&fixture.main_worktree, &["status", "--porcelain"]),
        ""
    );
    assert_eq!(
        git_stdout(&fixture.linked_worktree, &["status", "--porcelain"]),
        ""
    );
    assert!(
        fixture
            .git_common_dir
            .join("parley-vous-dev")
            .join(".parley-vous")
            .join("receipts")
            .exists(),
        "shared dev receipts must live under <git-common-dir>/parley-vous-dev"
    );

    // Cold recovery from the linked worktree with zero prior knowledge of run IDs.
    let timeline_out = run_xtask(
        &fixture.linked_worktree,
        &[
            "history",
            "query",
            "--view",
            "everything",
            "--no-fold",
            "--records",
            "200",
        ],
        &[],
    );
    let timeline_lens = parse_single_json_line(&timeline_out);
    assert_eq!(
        timeline_lens.pointer("/_schema/id").and_then(Value::as_str),
        Some("parley-vous.lens")
    );
    let timeline_records = extract_record_ids(&timeline_lens);
    let head_ids: Vec<String> = timeline_records
        .iter()
        .filter(|(_, _, event)| event == "receipt.head")
        .map(|(run, seq, _)| format!("{run}:{seq}"))
        .collect();
    assert_eq!(
        head_ids.len(),
        3,
        "timeline must preserve all 3 runs (1 failure + 2 passing retries) as the denominator; saw {timeline_records:?}"
    );

    let mut open_heads_args = vec!["history", "open"];
    let head_refs: Vec<&str> = head_ids.iter().map(String::as_str).collect();
    open_heads_args.extend(head_refs);
    let opened_heads = parse_jsonl(&run_xtask(&fixture.linked_worktree, &open_heads_args, &[]));
    let mut invs = Vec::new();
    let mut triggers = Vec::new();
    let mut worktrees = Vec::new();
    for entry in &opened_heads {
        assert_eq!(entry.get("outcome").and_then(Value::as_str), Some("opened"));
        let record = entry.get("record").expect("opened head record");
        assert_eq!(
            record.pointer("/resolved/git/head").and_then(Value::as_str),
            Some(fixture.head_sha.as_str()),
            "receipt head must attribute source revision"
        );
        invs.push(
            record
                .get("inv")
                .and_then(Value::as_str)
                .expect("receipt head inv")
                .to_owned(),
        );
        triggers.push(
            record
                .pointer("/resolved/trigger")
                .and_then(Value::as_str)
                .expect("receipt head trigger")
                .to_owned(),
        );
        worktrees.push(
            record
                .pointer("/resolved/git/worktree")
                .and_then(Value::as_str)
                .expect("receipt head worktree")
                .to_owned(),
        );
    }
    assert_eq!(invs.len(), 3);
    assert!(
        invs.iter().all(|inv| inv == &invs[0]),
        "retries at the same commit across worktrees and triggers must share one inv: {invs:?}"
    );
    assert!(triggers.iter().any(|trigger| trigger == "pre-push"));
    assert!(triggers.iter().any(|trigger| trigger == "manual"));
    assert!(
        worktrees.iter().any(|wt| wt.contains("repo-main"))
            && worktrees.iter().any(|wt| wt.contains("repo-wt2")),
        "heads must distinguish primary and linked worktrees: {worktrees:?}"
    );

    // Failures view surfaces the failing run and its diagnostic sidecar.
    let failures_out = run_xtask(
        &fixture.linked_worktree,
        &[
            "history",
            "query",
            "--view",
            "what-failed",
            "--records",
            "100",
        ],
        &[],
    );
    let failures_lens = parse_single_json_line(&failures_out);
    let failure_records = extract_record_ids(&failures_lens);
    let error_ref = failure_records
        .iter()
        .find(|(_, _, event)| event == "error")
        .expect("failures lens must include structured error record");
    let failed_run_id = error_ref.0.clone();

    let diag_ref = timeline_records
        .iter()
        .find(|(run, _, event)| {
            run == &failed_run_id && (event == "sidecar" || event == "check.diagnostic")
        })
        .expect("failed run must record a diagnostic artifact or sidecar event");

    let error_id = format!("{}:{}", error_ref.0, error_ref.1);
    let diag_id = format!("{}:{}", diag_ref.0, diag_ref.1);
    let opened_fail = parse_jsonl(&run_xtask(
        &fixture.linked_worktree,
        &["history", "open", &error_id, &diag_id],
        &[],
    ));
    assert_eq!(opened_fail.len(), 2);

    let opened_error = &opened_fail[0];
    assert_eq!(
        opened_error.get("outcome").and_then(Value::as_str),
        Some("opened")
    );
    let error_body = opened_error.get("record").expect("error record");
    assert_eq!(
        error_body.get("code").and_then(Value::as_str),
        Some("check.failed")
    );
    let failing_tests = error_body
        .get("failing_tests")
        .and_then(Value::as_array)
        .expect("structured failing_tests array");
    assert!(
        failing_tests
            .iter()
            .filter_map(Value::as_str)
            .any(|name| name == "flaky_parser_roundtrip"),
        "error record must identify flaky_parser_roundtrip: {error_body}"
    );

    let opened_diag = &opened_fail[1];
    assert_eq!(
        opened_diag.get("outcome").and_then(Value::as_str),
        Some("opened")
    );
    assert_eq!(
        opened_diag
            .pointer("/sidecar/state")
            .and_then(Value::as_str),
        Some("intact"),
        ">64 KiB diagnostic must be stored and verified as an intact Parley-vous sidecar: {opened_diag}"
    );
    let diag_record = opened_diag
        .get("held")
        .filter(|value| !value.is_null())
        .or_else(|| opened_diag.get("record"))
        .expect("diagnostic payload");
    let captured_text = diag_record
        .get("output")
        .and_then(Value::as_str)
        .expect("diagnostic output string");
    assert!(
        captured_text.len() > 65_536,
        "recovered sidecar diagnostic must preserve >64 KiB output, got {} bytes",
        captured_text.len()
    );
    assert!(
        captured_text.contains("flaky_parser_roundtrip ... FAILED"),
        "recovered diagnostic must preserve failing test output"
    );
    assert!(
        captured_text.contains("panicked at assertion left == right"),
        "recovered diagnostic must preserve stderr panic output"
    );
}

#[cfg(unix)]
#[test]
fn passing_check_omits_raw_output_artifact() {
    let fixture = RepoFixture::create();
    let pass_run = run_xtask(
        &fixture.main_worktree,
        &[
            "check",
            "--id",
            "verbose-pass",
            "--",
            "node",
            "-e",
            "process.stdout.write('PASSING_NOISE_MARKER\\n'.repeat(1000));",
        ],
        &[],
    );
    assert!(
        pass_run.status.success(),
        "passing check must exit 0: {}",
        String::from_utf8_lossy(&pass_run.stderr)
    );

    let timeline_lens = parse_single_json_line(&run_xtask(
        &fixture.main_worktree,
        &[
            "history",
            "query",
            "--view",
            "everything",
            "--no-fold",
            "--records",
            "50",
        ],
        &[],
    ));
    let records = extract_record_ids(&timeline_lens);
    assert!(
        records.iter().any(|(_, _, event)| event == "receipt.head"),
        "passing run must still record structured receipt head"
    );
    assert!(
        records.iter().any(|(_, _, event)| event == "end"),
        "passing run must record terminal end event"
    );
    assert!(
        !records
            .iter()
            .any(|(_, _, event)| event == "check.diagnostic" || event == "sidecar"),
        "passing run must discard raw output by default: {records:?}"
    );
}

#[test]
fn check_streams_live_output_before_exit() {
    let fixture = RepoFixture::create();
    let mut child = Command::new(XTASK_BIN)
        .current_dir(&fixture.main_worktree)
        .args([
            "check",
            "--id",
            "live-stream",
            "--",
            "node",
            "-e",
            "process.stdout.write('LIVE_' + 'BEFORE_EXIT\\n'); process.stdin.resume(); process.stdin.once('data', () => { process.stdout.write('AFTER_' + 'UNLOCK\\n'); process.exit(0); });",
        ])
        .env_remove("WESLEY_DEV_HISTORY")
        .env_remove("WESLEY_DEV_HISTORY_DIR")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn live-streaming xtask");

    let stdout = child.stdout.take().expect("piped stdout");
    let mut stdin = child.stdin.take().expect("piped stdin");
    let mut reader = BufReader::new(stdout);
    let mut saw_live = false;
    let mut line = String::new();
    while reader.read_line(&mut line).expect("read stdout line") > 0 {
        if line.trim() == "LIVE_BEFORE_EXIT" {
            saw_live = true;
            break;
        }
        line.clear();
    }
    assert!(
        saw_live,
        "child output must stream to stdout before child exits"
    );

    // Child is still blocked on stdin; unlock it now.
    stdin.write_all(b"go\n").expect("unlock child via stdin");
    drop(stdin);

    let mut rest = String::new();
    while reader.read_line(&mut line).expect("read remaining stdout") > 0 {
        rest.push_str(&line);
        line.clear();
    }
    let status = child.wait().expect("wait for xtask");
    assert!(status.success(), "unlocked check must succeed");
    assert!(rest.contains("AFTER_UNLOCK"));
}

#[cfg(unix)]
#[test]
fn sigint_flushes_partial_diagnostics_and_exits_nonzero() {
    let fixture = RepoFixture::create();
    let mut child = Command::new(XTASK_BIN)
        .current_dir(&fixture.main_worktree)
        .args([
            "check",
            "--id",
            "sigint-check",
            "--",
            "node",
            "-e",
            "process.stdout.write('PARTIAL_' + 'DIAG_MARKER\\n'); process.stdin.resume();",
        ])
        .env_remove("WESLEY_DEV_HISTORY")
        .env_remove("WESLEY_DEV_HISTORY_DIR")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn sigint xtask");

    let pid = child.id();
    let stdout = child.stdout.take().expect("piped stdout");
    let _stdin = child.stdin.take().expect("keep stdin open until SIGINT");
    let mut reader = BufReader::new(stdout);
    let mut line = String::new();
    let mut saw_partial = false;
    while reader.read_line(&mut line).expect("read stdout line") > 0 {
        if line.trim() == "PARTIAL_DIAG_MARKER" {
            saw_partial = true;
            break;
        }
        line.clear();
    }
    assert!(saw_partial, "must observe partial marker before SIGINT");

    let kill_status = Command::new("kill")
        .args(["-INT", &pid.to_string()])
        .status()
        .expect("send SIGINT");
    assert!(kill_status.success(), "kill -INT must succeed");

    let status = child.wait().expect("wait for interrupted xtask");
    assert!(
        !status.success(),
        "interrupted xtask check must exit non-zero"
    );

    let timeline_lens = parse_single_json_line(&run_xtask(
        &fixture.main_worktree,
        &[
            "history",
            "query",
            "--view",
            "everything",
            "--no-fold",
            "--records",
            "50",
        ],
        &[],
    ));
    let records = extract_record_ids(&timeline_lens);
    let diag_ref = records
        .iter()
        .find(|(_, _, event)| event == "check.diagnostic" || event == "sidecar")
        .expect("interrupted run must flush partial diagnostic artifact");
    let diag_id = format!("{}:{}", diag_ref.0, diag_ref.1);
    let opened = parse_jsonl(&run_xtask(
        &fixture.main_worktree,
        &["history", "open", &diag_id],
        &[],
    ));
    let diag_record = opened[0]
        .get("held")
        .filter(|value| !value.is_null())
        .or_else(|| opened[0].get("record"))
        .expect("opened partial diagnostic");
    assert!(
        diag_record
            .get("output")
            .and_then(Value::as_str)
            .is_some_and(|text| text.contains("PARTIAL_DIAG_MARKER")),
        "partial diagnostic must preserve pre-SIGINT output: {diag_record}"
    );
}

#[test]
fn unwritable_history_root_warns_without_changing_passing_exit_status() {
    let fixture = RepoFixture::create();
    let blocker_file = fixture._root.path().join("not-a-directory");
    fs::write(&blocker_file, "blocks mkdir\n").expect("create blocker file");
    let blocker_str = blocker_file.to_str().expect("utf8 blocker path");

    let output = run_xtask(
        &fixture.main_worktree,
        &[
            "check",
            "--id",
            "pass-under-fault",
            "--",
            "node",
            "-e",
            "process.exit(0)",
        ],
        &[("WESLEY_DEV_HISTORY_DIR", blocker_str)],
    );
    assert!(
        output.status.success(),
        "broken history sink must never fail a passing check: stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("dev-history"),
        "broken history sink must emit a visible stderr warning, got: {stderr}"
    );
}

#[test]
fn unwritable_history_root_warns_without_changing_failing_exit_status() {
    let fixture = RepoFixture::create();
    let blocker_file = fixture._root.path().join("not-a-directory");
    fs::write(&blocker_file, "blocks mkdir\n").expect("create blocker file");
    let blocker_str = blocker_file.to_str().expect("utf8 blocker path");

    let output = run_xtask(
        &fixture.main_worktree,
        &[
            "check",
            "--id",
            "fail-under-fault",
            "--",
            "node",
            "-e",
            "process.exit(1)",
        ],
        &[("WESLEY_DEV_HISTORY_DIR", blocker_str)],
    );
    assert!(
        !output.status.success(),
        "broken history sink must preserve a failing check's non-zero exit status"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("dev-history"),
        "broken history sink must emit a visible stderr warning, got: {stderr}"
    );
}

#[cfg(not(unix))]
#[test]
fn non_unix_host_warns_and_preserves_check_exit_status() {
    let fixture = RepoFixture::create();
    let check_out = run_xtask(
        &fixture.main_worktree,
        &[
            "check",
            "--id",
            "windows-pass",
            "--",
            "node",
            "-e",
            "process.exitCode = 0;",
        ],
        &[],
    );
    assert!(
        check_out.status.success(),
        "non-Unix fail-open check must preserve exit 0: stderr={}",
        String::from_utf8_lossy(&check_out.stderr)
    );
    assert!(
        String::from_utf8_lossy(&check_out.stderr).contains("dev-history"),
        "non-Unix host must emit degraded dev-history warning"
    );

    let query_out = run_xtask(&fixture.main_worktree, &["history", "query"], &[]);
    assert!(
        !query_out.status.success(),
        "history query must report unsupported non-Unix host"
    );
}
