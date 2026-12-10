# HOLMES — verification, case wesley-pr1130-r4 (initial inquiry, round 2, plain voice)

Target: flyingrobots/wesley#1130 at head `9d739797cc3ad0f8ab603abc8055494f3a407575` (tree `4f2863a6afe50ef7d54ab8ff4fb229157c76af87`), base `713a6cd0eee2cf7679d3d77de7baad80008f1822`. Reviewer basis: FRESH_AGENT, no prior-round findings seen, no PR comments read, no other role's directory read.

## Reading and execution basis

Read in full: the packet; `source/pr-1130-body.md` (sha256 `725d3612…2ded`), `source/pr-1130.diff` (`cb632aaf…c20f`), `source/issue-1120.json` (`9f12047c…b992`), `source/issue-1131.json` (`b06ddbf1…e00`), `source/issue-1136.json`, `source/pr-1130-checks.txt`; at the head: `AGENTS.md`, `docs/rust-standard.md`, `docs/testing-standard.md`, `xtask/src/packaged_tests.rs`, `xtask/tests/packaged_tests.rs`, relevant parts of `xtask/src/main.rs`, `xtask/src/preflight.rs` (via diff), `crates/wesley-cli-canon/Cargo.toml`, `src/lib.rs` header, `tests/canon_vectors.rs` header, `.cargo/config.toml`, `rust-toolchain.toml`, `xtask/Cargo.toml`, `.github/workflows/rust-native.yml` lines 16-75.

Environment: macOS Darwin 25.6.0 aarch64; `cargo 1.100.1 (3acc79c0c 2026-11-05) (Homebrew)`, no rustup on PATH (matches the `rust-toolchain.toml` pin 1.100.1); `/usr/bin/tar`. No sandbox, network available (all Cargo runs in the gate are `--offline`). Free disk before building: 115 GiB on the temp volume. `CARGO_TARGET_DIR=~/.local/state/baker-street/cases/wesley-pr1130-r4/holmes/target` for every run (outside the tree). Every run's script, stdout, stderr, exit and worktree diff are under `holmes/evidence/`.

Worktree: `tree-holmes`, detached at the head, clean at start. Mutations were applied in place, each recorded in `<label>-git-diff.patch`, and reverted with `git checkout -- <path>` / `git restore --source=HEAD`. End state: no tracked changes; two untracked files remain, `test/fixtures/cli-canon/qw.canon.json` and `test/fixtures/cli-canon/qw.canon.sha256`, re-created by the E12 base restore. They were left in place because the case rules forbid deletion. No HEAD build references them.

## Executions

| ID | What | Command (cwd tree-holmes unless stated) | Exit | Evidence |
| --- | --- | --- | --- | --- |
| E1 | xtask unit + integration tests at head | `bash holmes/evidence/e1-xtask-tests.sh` (`cargo test -p xtask --locked`) | 0, 11 s | `e1-test.out`, `e1-result.txt` |
| E2 | Gate at head, twice, TMPDIR in case dir | `bash holmes/evidence/e2-gate-head.sh e2` | 0 and 0, 13 s and 27 s, TMPDIR empty after each | `e2-run{1,2}.std{out,err}`, `e2-result.txt` |
| E3 | #1131 mutant: `include_str!("../../../schemas/wesley-cli-canon-v1.schema.json")` in `tests/canon_vectors.rs` | `gate-once.sh e3-mutant-schema-include` | 1, `couldn't read tests/../../../schemas/...` | `e3-mutant-schema-include.*` |
| E3c | Control: same mutant, workspace `cargo test -p wesley-cli-canon` | `workspace-canon-test.sh e3-control-workspace-mutant` | 0 (18 tests incl. `qw_canon_fixture_validates_against_draft_2020_12_schema`) | `e3-control-workspace-mutant.*` |
| E4 | Doc-example mutant: extra `include_str!("../../../schemas/…")` line in `src/lib.rs` doc example | `gate-once.sh e4-mutant-doctest-include` | 1, doctest `couldn't read src/../../../schemas/...` | `e4-mutant-doctest-include.*` |
| E5a | Gate at head with ambient `CARGO_BUILD_BUILD_DIR=holmes/evidence/e5-shared-build-dir` | `gate-once.sh e5a-head-shared-build-dir CARGO_BUILD_BUILD_DIR=…` | 0, 17 passed, 84 s | `e5a-*` |
| E5b | Same shared build dir, E3 mutant | `gate-once.sh e5b-mutant-shared-build-dir CARGO_BUILD_BUILD_DIR=…` | 1, `couldn't read` | `e5b-*` |
| E6 | Integration tests against the gate at `a25df6f0` (`git checkout a25df6f0 -- xtask/src/packaged_tests.rs`) | `xtask-integration.sh e6-integration-at-a25df6f0-gate` | 101: both tests FAILED at `xtask/tests/packaged_tests.rs:113` with `exit status: Some(0)` | `e6-*` |
| E7 | Integration tests with only `.env("CARGO_BUILD_BUILD_DIR", &build)` removed | `xtask-integration.sh e7-integration-mutant-no-build-dir-env` | 101: configuration test FAILED, file-beside test ok | `e7-*` |
| E8 | TMPDIR = nonexistent dir inside the workspace | `gate-once.sh e8-tmpdir-inside-workspace TMPDIR=tree-holmes/target` | 1: `cargo package` verification failed (`failed to download typenum v1.20.0 … --offline`) before the refusal was reached | `e8-*` |
| E8b | TMPDIR = existing dir inside the workspace (`tree-holmes/docs`) | `gate-once.sh e8b-tmpdir-inside-workspace TMPDIR=tree-holmes/docs` | 2: `the scratch directory …/docs/.tmpbSWy0n is inside the workspace; set TMPDIR to a directory outside it`; nothing left in `docs/` | `e8b-*` |
| E9 | #1120 acceptance command by hand: `cargo package -p wesley-cli-canon --locked`, `tar -xzf` to `holmes/evidence/e9/unpacked`, plain `cargo test` (fresh target) | `bash holmes/evidence/e9-acceptance-1120.sh` | package 0; test 0 (0+12+4+1 passed), 34 s, 86 crates compiled, fresh target 534 MB | `e9/` |
| E10 | SIGINT to the gate's process group 5 s into the unpacked build | `bash holmes/evidence/e10-interrupt.sh` | 130; `.tmpD5TiLj` (85 MB) left in TMPDIR | `e10-result.txt`, `e10-tmpdir/` |
| E11 | One full `cargo xtask preflight`, timestamped | `bash holmes/evidence/e11-preflight.sh` (background) | 0, 174 s total; gate step 30 s (1796888514 to 1796888544); TMPDIR empty after | `e11-preflight.log`, `e11-result.txt` |
| E12 | Gate (head xtask) on the unfixed crate: `git restore --source=713a6cd0 --worktree -- crates/wesley-cli-canon test/fixtures/cli-canon` | `gate-once.sh e12-gate-on-unfixed-crate` | 1: four `couldn't read` errors (qw.canon.json ×2, qw.canon.sha256, schemas/…schema.json) | `e12-*` |
| E13 | Hypothesis: shared global target-dir races the two integration tests' archives | `bash holmes/evidence/e13-shared-target-race.sh` (config `[build] target-dir` above TMPDIR, 5 repetitions) | 0 ×5; archive confirmed at shared path `e13-shared-target/package/wesley-cli-canon-0.0.0.crate` | `e13-*` |
| E14 | Unit mutant: `require_tests_ran` returns `Ok(1)` for any nonzero count | `xtask-unit.sh e14-unit-mutant-reports-one` | 101: `a_run_with_passed_tests_reports_their_number` FAILED, others ok | `e14-*` |

_Table 1. Executions. Paths are relative to `~/.local/state/baker-street/cases/wesley-pr1130-r4/`. The E2 to E12 gate runs were warm-cache on this machine; timings are single samples._

## Claims

| ID | Proposition (source) | Assessment | Basis | Evidence / reasoning | Limits |
| --- | --- | --- | --- | --- | --- |
| H-C-1 | #1120 Acceptance: `cargo package -p wesley-cli-canon` then `cargo test` in the unpacked tarball passes | SUPPORTED | EXECUTED | E9: exit 0, 17 tests (12+4+1 doc); network not forbidden, no `--offline` | One machine, one toolchain |
| H-C-2 | #1120 Outcome: the tests and the doc example compile from the packaged crate | SUPPORTED | EXECUTED, SOURCE | E9, E2; `git grep` finds no `include_str!` leaving the crate except in the excluded `tests/repository_schema.rs` | |
| H-C-3 | The package gains `tests/fixtures/qw.canon.{json,sha256}` and loses no file (PR Format) | SUPPORTED | EXECUTED, SOURCE, INFERENCE | `e9/package-list.txt` (18 entries) against `git ls-tree` of the crate at base (13 tracked files) | Base package list inferred, not run |
| H-C-4 | The fixtures moved as pure renames; `qw.graphql` stays; no other reader of the old path | SUPPORTED | SOURCE | diff `similarity index 100%`; `git grep "test/fixtures/cli-canon"` hits only `wesley-bin` `qw.graphql` and the CHANGELOG | |
| H-C-5 | The schema test still runs in the workspace | SUPPORTED | EXECUTED | E3c shows `qw_canon_fixture_validates_against_draft_2020_12_schema ... ok` | |
| H-C-6 | #1131 Acc. 1: the gate passes after the fix and names the number of tests from the archive | SUPPORTED | EXECUTED | E2, E11: `xtask: packaged wesley-cli-canon-0.4.0-alpha.2: 17 tests passed from the unpacked archive` | Counts passed tests, not run tests. The two are equal when the gate succeeds |
| H-C-7 | #1131 Acc. 2: the named mutant fails the gate with `couldn't read` | SUPPORTED | EXECUTED | E3 (exit 1); control E3c passes in the workspace, so the gate discriminates | |
| H-C-8 | #1131 edge: a doc example that includes a file outside the crate fails the gate | SUPPORTED | EXECUTED | E4 | |
| H-C-9 | #1131 Acc. 3: added time measured and stated against the 10-minute budget | UNRESOLVED (partly met) | SOURCE, EXECUTED | Body says "about 28 seconds" (Failure modes) and never mentions the 10-minute budget or the preflight total. Measured here: 30 s of a 174 s preflight (E11); xtask integration tests add ~1-6 s to `cargo test --workspace` (E1, E6) | See H-F-2 |
| H-C-10 | Gate red on the unfixed code: four `couldn't read` errors (Tests added, Table 2 row 1) | SUPPORTED | EXECUTED | E12 | Reproduced by restoring base crate files under head xtask, as the body describes |
| H-C-11 | The build directory is new on every run, and ambient `CARGO_BUILD_BUILD_DIR` no longer carries a build (Table 3) | SUPPORTED | EXECUTED | E5a/E5b on the real crate; E7 shows the build-dir env line is what the config test detects | Ambient `CARGO_BUILD_TARGET_DIR` row not re-run; ambient `CARGO_TARGET_DIR` was set in every run here and did not mask E3 |
| H-C-12 | Both integration tests were red at `a25df6f0` and green at the head | SUPPORTED | EXECUTED | E6 (both fail at the refusal assertion with exit 0), E1 (both pass) | |
| H-C-13 | A scratch directory inside the workspace is refused | SUPPORTED | EXECUTED | E8b (exit 2, message names TMPDIR). No automated test covers it, though #1131 lists it as a known failure mode | Refusal runs after `cargo package` |
| H-C-14 | Unit-test calibration as stated: `a_run_with_passed_tests_reports_their_number` and `output_without_a_result_line_counts_no_tests` "not shown red" | SUPPORTED (as disclosure) | SOURCE, EXECUTED | E14 now shows the first can fail; the second remains uncalibrated | See H-F-3 |
| H-C-15 | Preflight runs the step after the lean core check, so `rust-native.yml` runs it with no workflow change; docs/ci.md order matches | SUPPORTED | SOURCE, EXECUTED, REPORTED | `preflight.rs` diff; workflow line 70 `cargo xtask preflight`; E11 log order; `pr-1130-checks.txt` reports "Rust product preflight pass" | CI log not read |
| H-C-16 | `cargo xtask preflight` passes at the head (checklist) | SUPPORTED | EXECUTED | E11 exit 0, 174 s | Warm caches; `legacy-preflight` not run (no Node package or lockfile change in the diff) |
| H-C-17 | Cargo prints the `ignoring test repository_schema` warning each time it packages | SUPPORTED | EXECUTED | `e2-run2.stderr` | |
| H-C-18 | docs/ci.md: "It fails when a test or documentation example reads a file that the archive does not hold" | SUPPORTED within workspace-relative paths; overbroad as written | SOURCE, INFERENCE | Paths that climb above the workspace depth, and absolute paths, resolve outside the scratch layout. The PR body discloses the former, and the next ci.md sentence qualifies it ("stays in the workspace") | See H-F-4 |
| H-C-19 | CHANGELOG Added/Fixed entries describe the behavior | SUPPORTED | SOURCE, EXECUTED | Entries under `[Unreleased]` `### Added` and `### Fixed`; claims match E5, E6, E9 | |
| H-C-20 | crates/wesley-cli-canon/README.md: fixture path, and schema not in the package | SUPPORTED | EXECUTED | `e9/package-list.txt` | |
| H-C-21 | "Determinism: the gate uses no network and a build directory it owns" | SUPPORTED | SOURCE, EXECUTED | Both Cargo calls `--offline`; build dir is under the tempdir | Network is not blocked, only unused |
| H-C-22 | Kind of change "Bug fix" with a test observed red on unfixed code; test written after the fix | SUPPORTED as disclosed | SOURCE | Body states the order departs from AGENTS.md "write the test first"; red shown out of history (reproduced E12) | Procedural |
| H-C-23 | Binding Rust standard on new code: file limits, lints, no `unwrap`/`expect` outside tests | SUPPORTED | EXECUTED | E11 passes clippy `-D warnings` and `rust-file-limits` (183 files). `unwrap` appears only in the integration test | Function-size rule 6.2 by reading only: `run_packaged_tests` is about 50 logical lines, under the 60 maximum and over the 20 target |
| H-C-24 | Issue #1136 is a real follow-up, and `jsonschema` is compiled for nothing in the gate | SUPPORTED | SOURCE, EXECUTED | Manifest keeps `jsonschema` dev-dep; E9 compiled 86 crates | Not counted per dependency |

_Table 2. Claims. Each row splits one checkable proposition._

## Findings

**H-F-1. An interrupted gate leaves its scratch build in TMPDIR, and later runs never reclaim it.**
Related: H-C-21, `docs/rust-standard.md` §13 ("`Drop` is not relied on for anything that can fail"). Status CONFIRMED. Basis EXECUTED (E10) and SOURCE: `tempfile::tempdir()` cleanup runs only on `Drop`, which does not run on SIGINT, and each run picks a new random name.
Impact: a contributor presses Ctrl-C during preflight, so the per-user temp directory keeps a `.tmpXXXX` holding up to about 534 MB (the full build, E9). Each interruption adds another, until the OS temp cleaner runs. On normal success and failure the directory is removed (E2, E3, E8b, E11 all left TMPDIR empty). A removal failure on Drop would also be silent.
Severity: LOW (bounded disk use, outside the repository, no correctness effect). Prevalence: on every interrupted run. Origin: INTRODUCED. Intentionality: UNKNOWN. Disclosure: UNDISCLOSED (docs/ci.md and the body are silent on cleanup). Disposition: FOLLOW_UP.
Next check / repair: say in docs/ci.md where the scratch lives (`$TMPDIR/.tmp*`), its size and that an interrupted run leaves it. Optionally, give it a fixed recognizable prefix that the next run removes.

**H-F-2. #1131 Acceptance 3 is only partly met.**
Related: H-C-9. Status CONFIRMED. Basis SOURCE (body) and EXECUTED (E11).
Impact: the criterion asks that the added time be "stated in the pull request, against the 10 minute preflight budget in `docs/testing-standard.md` rule 9". The body gives "about 28 seconds" but names no budget and no preflight total, so the maintainer deciding the merge cannot see the comparison the issue asked for. That is a recorded acceptance criterion (a).
Measured here, warm cache: gate 30 s of a 174 s preflight. The new integration tests add 1 to 6 s to `cargo test --workspace`. The interrupt-free build costs 534 MB of transient disk per run.
Severity: LOW. Origin: INTRODUCED. Disclosure: N/A. Disposition: REQUIRED_REPAIR (PR_BODY, THIS_CHANGE: one sentence with the measured gate time, the preflight total and the 10-minute budget).

**H-F-3. One new unit assertion has never been shown able to fail.**
Related: H-C-14, testing-standard rule 4. Status CONFIRMED. Basis SOURCE and EXECUTED (E14).
The body discloses that `a_run_with_passed_tests_reports_their_number` and `output_without_a_result_line_counts_no_tests` were never shown red. E14 now shows the first is killed by a mutant returning `Ok(1)`. The second, an absence assertion, remains uncalibrated.
Impact: low. The gate's failure decision does not rest on it, because compile failure already fails through the `cargo test` exit status. Severity: LOW. Origin: INTRODUCED. Disclosure: DISCLOSED (PR body). Disposition: FOLLOW_UP (record a calibration, or accept it as an equivalent-mutant tax under rule 4).

**H-F-4. One docs/ci.md sentence is broader than the gate.**
Related: H-C-18. Status CONFIRMED. Basis SOURCE and INFERENCE.
The sentence "It fails when a test or documentation example reads a file that the archive does not hold" holds only for paths that stay within the workspace depth. An absolute path, or `../` deep enough to climb above the workspace root, resolves around the scratch directory or on the host and can pass. The PR body discloses the climbing case, and the following ci.md sentence qualifies it.
Impact: none identified for a realistic contributor. Severity: INFORMATIONAL. Disposition: FOLLOW_UP (optional wording: "reads a workspace file outside the crate").

**H-F-5 (HYPOTHESIS, NOT_REPRODUCED). The two integration tests may race on a shared archive path.**
Related: testing-standard rule 8 ("passes … in parallel with itself"). Basis EXECUTED (E13) and INFERENCE.
Under a user-level Cargo `build.target-dir`, both tests write `wesley-cli-canon-0.0.0.crate` to the same path (confirmed). The window between `cargo package` and `tar` could let one test unpack the other's archive. Five parallel repetitions did not reproduce it. The same applies to two concurrent real gates sharing a global target dir.
Severity: LOW if real (a false alarm, not a false pass). Disposition: FOLLOW_UP / INVESTIGATE only if flakes appear.

## Attempts

| ID | Hypothesis | Outcome |
| --- | --- | --- |
| H-A-1 | The gate passes a reintroduced out-of-crate include (test file) | NOT_REPRODUCED: gate fails (E3) |
| H-A-2 | The gate passes an out-of-crate include in the doc example | NOT_REPRODUCED: gate fails (E4) |
| H-A-3 | Ambient `CARGO_BUILD_BUILD_DIR` lets a stale build pass the mutant | NOT_REPRODUCED (E5a/b) |
| H-A-4 | The integration tests are not discriminating | NOT_REPRODUCED: red at `a25df6f0` (E6); the config test isolates the build-dir line (E7) |
| H-A-5 | The scratch-inside-workspace refusal does not fire | NOT_REPRODUCED (E8b). E8 showed that a nonexistent TMPDIR fails earlier, inside `cargo package`, with a misleading offline-download error; it still fails closed |
| H-A-6 | The scratch accumulates across runs | Normal runs: NOT_REPRODUCED (E2, E11). Interrupted runs: CONFIRMED_FINDING H-F-1 (E10) |
| H-A-7 | Shared-target race in the integration tests | NOT_REPRODUCED (E13) → H-F-5 |
| H-A-8 | The count-reporting unit test cannot fail | NOT_REPRODUCED: killed (E14) |

_Table 3. Attempts and outcomes._

## Disk and scratch

The gate's scratch is `tempfile::tempdir()` under `$TMPDIR`, which on this host is the per-user `$TMPDIR/…`. It holds `workspace/crates/<crate>-<ver>/` and a `target/` of about 534 MB (E9 build). It is removed on normal exit and on every error path (observed). It is not removed on SIGINT (85 MB left at 5 s, E10).

Workspace side: `<target>/package/` stays at 200 KB across runs (E2). It holds the `.crate` archive and the unpacked verification copy, overwritten each time.

Holmes's own usage: `holmes/target` 3.5 GB; `holmes/evidence` 1.3 GB, of which `e5-shared-build-dir` is 737 MB, `e9/fresh-target` 534 MB and `e10-tmpdir` 85 MB (kept as evidence). Both are outside the tree, so no `cargo clean` of the tree was needed.

## Coverage limits

- Not verified: Linux or Windows behaviour of the gate (`tar` and path semantics on Windows runners), and a cold-cache timing.
- Not re-run: the ambient `CARGO_BUILD_TARGET_DIR` row of Table 3, and the #1114 merge claims (excluded, and the body itself says they were not rechecked at `9d739797`).
- Not read: the PR comments, so the claims attributed to the comment for `642e0475` and to "the first pull request comment" were not checked against those comments. They were reproduced independently instead (E9, E12).
- Not run: `cargo xtask legacy-preflight`. The diff touches no Node package or lockfile.
- A rustup-managed host was not tested. Because the unpacked crate is outside the workspace, `rust-toolchain.toml` would not select the toolchain there, unless the rustup proxy's `RUSTUP_TOOLCHAIN` propagates. This host has no rustup.
