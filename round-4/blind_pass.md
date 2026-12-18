<!-- Public copy: machine-local home path redacted; frozen original retained privately in local case store. -->

# Fresh Blind Code Pass — `flyingrobots/wesley` PR #1130 (`16c6deac4f39969464947ffdf28caa962749689a`)

**Phase:** Explicitly commissioned fresh blind code pass (combined Holmes + Moriarty, zero prior findings).
**Voice:** `plain: true` (literal facts only).
**Case ID:** `wesley-pr1130-r7`
**Date:** 2026-12-17 (UTC-8)
**Local IDs:** `BP-C-n` (claims), `BP-A-n` (attempts), `BP-F-n` (findings).

---

## 1. Reading, execution, and isolation basis

### What was read

- Role packets: `$TMPDIR/…`, `$TMPDIR/…`.
- PR body snapshot: `$TMPDIR/…`.
- Governing standards in `subject-wt`: `Agents.md`, `docs/rust-standard.md`, `docs/testing-standard.md`.
- Full PR commit log and diff (`39d785a8f687e1a4708ec64187b2f83ce5592294...16c6deac4f39969464947ffdf28caa962749689a`) and commit `16c6deac` diff on `xtask/tests/packaged_tests.rs`.
- Complete files in `subject-wt`:
  - `xtask/src/packaged_tests.rs`
  - `xtask/tests/packaged_tests.rs`
  - `xtask/src/main.rs`
  - `xtask/src/preflight.rs`
  - `xtask/src/rust_file_limits.rs`
  - `xtask/Cargo.toml`, `xtask/rust-file-limits.toml`
  - `crates/wesley-cli-canon/Cargo.toml`, `crates/wesley-cli-canon/README.md`, `crates/wesley-cli-canon/src/lib.rs`, `crates/wesley-cli-canon/tests/canon_validation.rs`, `crates/wesley-cli-canon/tests/canon_vectors.rs`, `crates/wesley-cli-canon/tests/repository_schema.rs`, `crates/wesley-cli-canon/tests/fixtures/qw.canon.sha256`
  - `Cargo.toml`, `.cargo/config.toml`, `rust-toolchain.toml`, `.github/workflows/rust-native.yml`
  - `CHANGELOG.md` (lines 1–80 and diff hunks), `docs/ci.md`.
- Repository-wide searches in `subject-wt` for `qw.canon|cli-canon|wesley-cli-canon`, `packaged-tests|packaged_tests`, `Error::` across `xtask/`, and `include_str|include_bytes|CARGO_MANIFEST_DIR|read_to_string|File::open|\.\./` across `crates/wesley-cli-canon/`.

### Blindness preserved

- Did NOT read `$TMPDIR/…`, `prior-round-3-case.md`, or `delta-16c6deac.patch`.
- Did NOT invoke `gh` or access GitHub PR comments/reviews.
- Did NOT modify `<subject-repo>` or `$TMPDIR/…` (`git status --porcelain` in `subject-wt` confirmed clean).

### Execution and isolation controls

- **Host:** macOS (`darwin 25.6.0`), `rustc 1.100.1 (20ddd0171 2026-11-25) (Homebrew)`, `cargo 1.100.1 (3acc79c0c 2026-11-05) (Homebrew)`, `bsdtar 3.5.3 - libarchive 3.7.4`.
- **Isolation:** Unsandboxed local macOS execution; no container or network namespace isolation. All Cargo runs used `--locked` and `CARGO_TARGET_DIR=$TMPDIR/…` (or ephemeral scratch target directories under `$TMPDIR/…`). All probes ran against the read-only detached worktree `$TMPDIR/…` or ephemeral `tempfile.TemporaryDirectory` workspaces under `$TMPDIR/…`.
- **Network policy:** No network commands invoked; `cargo package` and `cargo test` inside `packaged-tests` ran with `--offline`.
- **Cleanup:** Every temporary probe directory created under `$TMPDIR/…` was removed upon probe completion; `CARGO_TARGET_DIR=$TMPDIR/…` remains as commissioned.
- **Validity note:** Local macOS execution validates macOS + `bsdtar` + Rust 1.100.1 behavior; it does not directly exercise Linux GNU `tar`, Windows `tar.exe`/NTFS, or MSRV 1.88.

---

## 2. Evidence manifest

| ID | Locator | Identity / Digest | Size / Notes |
| --- | --- | --- | --- |
| E-1 | `flyingrobots/wesley` detached worktree `$TMPDIR/…` | HEAD `16c6deac4f39969464947ffdf28caa962749689a`; merge-base `39d785a8f687e1a4708ec64187b2f83ce5592294`; base `abed40fd3d59ca08682624cb00b3747c11187e1d` | Clean (`git status --porcelain` empty); 14 files changed (+808 / -29) |
| E-2 | `$TMPDIR/…` | SHA-256 `43a3755d0f80c3642a582222b9abd503085de1d6e3ee715ebf56c2d2ec1d3a09` | 17,001 bytes |
| E-3 | `CARGO_TARGET_DIR=$TMPDIR/… cargo test --locked -p wesley-cli-canon` (cwd `subject-wt`) | Exit 0 | 0 unit + 12 `canon_validation` + 4 `canon_vectors` + 1 `repository_schema` + 1 doc-test = 18 workspace tests passed (13.43s compile) |
| E-4 | `CARGO_TARGET_DIR=$TMPDIR/… cargo test --locked -p xtask` (cwd `subject-wt`) | Exit 0 | 78 unit tests (including all 9 in `packaged_tests::tests`) + 1 `bench_ir` + 4 `packaged_tests` integration tests (1.28s) + 5 `rust_file_limits` = 88 tests passed |
| E-5 | `cargo fmt --all --check`; `cargo clippy -p xtask -p wesley-cli-canon --all-targets --locked -- -D warnings`; `cargo run --locked -p xtask -- rust-file-limits`; `cargo run --locked -p xtask -- docs-check` | Exit 0 (all four) | 0 clippy warnings; 195 Rust source files passed `rust-file-limits`; `docs-check` passed all 3 guards |
| E-6 | `/usr/bin/time -p cargo run --locked -p xtask -- packaged-tests` (cwd `subject-wt`) | Exit 0 | `real 17.46s`; `Packaged 18 files, 108.5KiB (25.1KiB compressed)`; printed `xtask: packaged wesley-cli-canon-0.4.0-alpha.2: 17 tests passed from the unpacked archive` |
| E-7 | `tar -tzf .../target/package/wesley-cli-canon-0.4.0-alpha.2.crate` | Exit 0 | Confirmed 18 archive entries including `Cargo.lock`, `tests/fixtures/qw.canon.json`, `tests/fixtures/qw.canon.sha256`, `tests/canon_validation.rs`, `tests/canon_vectors.rs`, and excluding `tests/repository_schema.rs` |
| E-8 | Strict Clippy (`-W clippy::pedantic -W clippy::nursery -W clippy::unwrap_used -W clippy::expect_used -W clippy::panic -W clippy::indexing_slicing -W clippy::arithmetic_side_effects`) on `xtask --bin xtask` and `xtask --test packaged_tests` | Exit 0 | Zero `unwrap_used`/`expect_used`/`panic`/`indexing_slicing`/`arithmetic_side_effects` warnings in non-test `xtask/src/packaged_tests.rs` or added lines of `xtask/src/main.rs`/`preflight.rs`; zero pedantic/nursery warnings in `xtask/tests/packaged_tests.rs` |

---

## 3. Claims (`BP-C-n`)

### BP-C-1
- **Proposition:** `wesley-cli-canon` integration tests and documentation example compile and pass from the packaged `.crate` archive without reading files outside the archive.
- **Asserting source:** Acceptance criterion 1 (Issue #1120); `pr-1130-body.md#L22-L37`; `CHANGELOG.md#L104`.
- **Assessment:** SUPPORTED
- **Basis:** SOURCE, EXECUTED
- **Evidence:**
  - `repo:crates/wesley-cli-canon/Cargo.toml#L9-L10@16c6deac4f39969464947ffdf28caa962749689a` (`exclude = ["tests/repository_schema.rs"]`)
  - `repo:crates/wesley-cli-canon/src/lib.rs#L11@16c6deac4f39969464947ffdf28caa962749689a` (`include_str!("../tests/fixtures/qw.canon.json")`)
  - `repo:crates/wesley-cli-canon/tests/canon_validation.rs#L9@16c6deac4f39969464947ffdf28caa962749689a`, `repo:crates/wesley-cli-canon/tests/canon_vectors.rs#L17-L18@16c6deac4f39969464947ffdf28caa962749689a`
  - E-6 (`cargo xtask packaged-tests` passed 17 tests from unpacked archive), E-7 (`tar -tzf` listing), `BP-A-10` (unpacked `.crate` passed `cargo test` with default, `--release`, `--all-targets`, `--all-features`, `--no-default-features`, `--doc`).
- **Reasoning:** Both `qw.canon.json` and `qw.canon.sha256` were renamed (100% similarity) into `crates/wesley-cli-canon/tests/fixtures/`, the repository-schema test was isolated in excluded `tests/repository_schema.rs`, and grep over `crates/wesley-cli-canon/` shows no remaining external file reads in packaged files.
- **Limits:** Verified on macOS with Rust 1.100.1 offline. `test/fixtures/cli-canon/qw.graphql` remains in place and is still referenced by `crates/wesley-bin/tests/cli/cli_canon.rs#L51,L247`.

### BP-C-2
- **Proposition:** The schema-validation test `qw_canon_fixture_validates_against_draft_2020_12_schema` still runs unchanged in the workspace build and validates `tests/fixtures/qw.canon.json` against `schemas/wesley-cli-canon-v1.schema.json`.
- **Asserting source:** `pr-1130-body.md#L14,L35`; `docs/ci.md#L97`.
- **Assessment:** SUPPORTED
- **Basis:** SOURCE, EXECUTED
- **Evidence:** `repo:crates/wesley-cli-canon/tests/repository_schema.rs#L14-L31@16c6deac4f39969464947ffdf28caa962749689a`; E-3 (`tests/repository_schema.rs`: `1 passed`).
- **Reasoning:** Diff confirms the test body moved verbatim from `tests/canon_vectors.rs` to `tests/repository_schema.rs` with only the `QW_CANON_JSON` path updated to `fixtures/qw.canon.json`.
- **Limits:** None within scope.

### BP-C-3
- **Proposition:** `cargo xtask packaged-tests` is wired into `cargo xtask preflight` after `lean_core::run()`, so the hosted product workflow (`rust-native.yml`) executes it without a workflow edit.
- **Asserting source:** Acceptance criterion 2 (Issue #1131); `pr-1130-body.md#L49`; `docs/ci.md#L15,L97`.
- **Assessment:** SUPPORTED
- **Basis:** SOURCE
- **Evidence:** `repo:xtask/src/main.rs#L86,L194@16c6deac4f39969464947ffdf28caa962749689a`; `repo:xtask/src/preflight.rs#L27-L30@16c6deac4f39969464947ffdf28caa962749689a`; `repo:.github/workflows/rust-native.yml#L67-L70@16c6deac4f39969464947ffdf28caa962749689a`.
- **Reasoning:** `preflight::run()` calls `cargo test --workspace`, then `lean_core::run()?`, then `packaged_tests::run()?`, and `rust-native.yml` runs `cargo xtask preflight`.
- **Limits:** Full `cargo xtask preflight` (including `docs-replay` / Node) was not executed in this pass.

### BP-C-4
- **Proposition:** `cargo xtask packaged-tests` fails whenever a target built by plain `cargo test` (unit test, integration test, example, or documentation example) reads a file outside the archive via a workspace-relative path, or when zero tests pass.
- **Asserting source:** Acceptance criterion 2 (Issue #1131); `docs/ci.md#L97`; `pr-1130-body.md#L40-L44`.
- **Assessment:** SUPPORTED
- **Basis:** SOURCE, EXECUTED
- **Evidence:** `repo:xtask/src/packaged_tests.rs#L63-L130,L245-L274@16c6deac4f39969464947ffdf28caa962749689a`; E-4 (4 integration tests + 9 unit tests passing); `BP-A-1` through `BP-A-6` (all 6 adversarial mutant probes failed with exit 1 and expected diagnostics).
- **Reasoning:** `require_success` checks `cargo test` exit status before `require_tests_ran` checks `passed_test_count > 0`; unpacking into `<scratch>/workspace/<crate_parent>/` ensures workspace-relative paths terminate inside an empty directory; setting both `CARGO_TARGET_DIR` and `CARGO_BUILD_BUILD_DIR` to `<scratch>/target` forces a fresh build.
- **Limits:** As disclosed in `docs/ci.md#L97`, bench targets, non-default features, absolute paths, and relative paths climbing above the workspace root are not caught by this layout.

### BP-C-5
- **Proposition:** `cargo xtask packaged-tests` refuses a scratch directory inside the workspace and cleans up its scratch directory explicitly via `TempDir::close()`, returning removal errors on a passing run and logging removal errors to stderr while preserving the run error on a failing run.
- **Asserting source:** `pr-1130-body.md#L40,L45`; `CHANGELOG.md#L29`.
- **Assessment:** SUPPORTED
- **Basis:** SOURCE, EXECUTED
- **Evidence:** `repo:xtask/src/packaged_tests.rs#L51-L60,L113-L116,L193-L236,L409-L468@16c6deac4f39969464947ffdf28caa962749689a`; E-4 (`passing_run_reports_scratch_removal_failure_with_path_and_source` and `failing_run_keeps_its_own_error_and_prints_scratch_removal_error` pass); `BP-A-7` (`TMPDIR` inside workspace refused with exit 2 and left zero residual directories).
- **Reasoning:** `run_packaged_tests` unconditionally passes `scratch` and `outcome` to `close_scratch` -> `finish_with_cleanup`, matching all four `(outcome, close())` arms. `require_outside_workspace` canonicalizes both paths before `starts_with`.
- **Limits:** On Ctrl-C / `SIGINT`, the process exits before `close_scratch` runs (explicitly disclosed in `pr-1130-body.md#L95` as tracked in #1142).

### BP-C-6
- **Proposition:** `Error::WithSource` implements `Display` and `std::error::Error::source` and preserves the underlying error source at all I/O and JSON error sites in `xtask/src/packaged_tests.rs`.
- **Asserting source:** `pr-1130-body.md#L46`; `CHANGELOG.md#L29`.
- **Assessment:** SUPPORTED (for the behavioral claim in `CHANGELOG.md`); REFUTED in part for the exact site count "five" in `pr-1130-body.md#L46` (actual count is six; see `BP-F-3`).
- **Basis:** SOURCE, EXECUTED
- **Evidence:** `repo:xtask/src/main.rs#L49-L52,L229-L277@16c6deac4f39969464947ffdf28caa962749689a`; `repo:xtask/src/packaged_tests.rs#L52,L80,L190,L201,L226,L241@16c6deac4f39969464947ffdf28caa962749689a`; E-4 (`packaged_tests_errors_preserve_their_underlying_source` passes).
- **Reasoning:** Every direct I/O and JSON error in `xtask/src/packaged_tests.rs` (6 sites: `tempdir`, `create_dir_all`, `from_slice`, `close`, `canonicalize`, `Command::output`) constructs `Error::with_source`. One indirect spawn call (`crate::run_command("cargo", &["package", ...])` at L35) goes through pre-existing `xtask/src/main.rs#L161`, which maps spawn failure to `Error::Usage` without `source`; however, `cargo` was already spawned by `read_workspace()` on the line before.
- **Limits:** `packaged_tests_errors_preserve_their_underlying_source` tests 3 of the 6 sites (`from_slice`, `canonicalize`, `Command::output`) and `passing_run_reports_scratch_removal_failure_with_path_and_source` tests a 4th (`finish_with_cleanup`); `tempdir` and `create_dir_all` are verified by source inspection.

### BP-C-7
- **Proposition:** `xtask/tests/packaged_tests.rs` verifies `cargo --version` and `tar --version` before running `packaged-tests` and names any missing tool.
- **Asserting source:** `pr-1130-body.md#L47`; `xtask/tests/packaged_tests.rs#L5-L8`.
- **Assessment:** SUPPORTED
- **Basis:** SOURCE, EXECUTED
- **Evidence:** `repo:xtask/tests/packaged_tests.rs#L87-L88,L138-L174@16c6deac4f39969464947ffdf28caa962749689a`; E-4 (`missing_required_tool_on_path_is_reported_by_name` passes).
- **Reasoning:** `packaged_tests()` calls `require_tools()`, which calls `require_tool_in_path(tool, None)` for `["cargo", "tar"]`, panicking with an error naming `tool` on spawn failure or non-zero exit.
- **Limits:** Note `BP-F-1`: commit `16c6deac` inserted `require_tool_in_path`, `require_tools`, and `missing_required_tool_on_path_is_reported_by_name` underneath a 4-line comment belonging to the next test.

### BP-C-8
- **Proposition:** Added preflight cost is stated against the 10-minute developer preflight budget in `docs/testing-standard.md` rule 9, and actual runtime stays well within budget.
- **Asserting source:** Acceptance criterion 2 (Issue #1131); `pr-1130-body.md#L56-L70`.
- **Assessment:** SUPPORTED
- **Basis:** SOURCE, EXECUTED
- **Evidence:** `pr-1130-body.md#L58-L68` (reports 26.0s local, 30.4s CI, 2.00s integration tests, 43s incremental / 233s cold preflight); E-6 (observed 17.46s real for `cargo xtask packaged-tests` alone on this macOS host); E-4 (observed 1.28s for the 4 integration tests).
- **Reasoning:** Observed runtime is ~17.5s (~3% of the 600s budget), corroborating the PR's stated ~30s budget impact.
- **Limits:** Hosted Linux CI timing (30.4s) and full cold preflight timing (233s) are REPORTED by the author and were not rerun on CI here.

### BP-C-9
- **Proposition:** All new and changed Rust code complies with `Agents.md` and `docs/rust-standard.md` (formatting, workspace lints, no panics/unwraps in non-test code, file-size limits, function-size/parameter/nesting limits, forbidden filenames, error-source preservation, no reliance on `Drop` for fallible cleanup, no new dependencies).
- **Asserting source:** Acceptance criterion 3; `pr-1130-body.md#L158`.
- **Assessment:** SUPPORTED
- **Basis:** SOURCE, EXECUTED
- **Evidence:**
  - E-5 (`cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo xtask rust-file-limits` all exit 0).
  - E-8 (strict Clippy confirms zero `unwrap_used`, `expect_used`, `panic`, `indexing_slicing`, `arithmetic_side_effects`, `unsafe`, or `as` casts in all non-test code of `xtask/src/packaged_tests.rs` and added lines of `xtask/src/main.rs` and `xtask/src/preflight.rs`).
  - Line counts (nonblank, non-comment): `xtask/src/packaged_tests.rs` = 381 (≤ 500; above 300 review threshold, reviewed in full; 192 lines are `#[cfg(test)]`); `xtask/tests/packaged_tests.rs` = 191 (≤ 750); `xtask/src/main.rs` = 253 (≤ 500); `xtask/src/preflight.rs` = 64 (≤ 500); `crates/wesley-cli-canon/tests/repository_schema.rs` = 18 (≤ 750).
  - Function sizes: largest function in new code is `run_in_scratch` at 37 nonblank non-comment lines (≤ 60), 5 parameters (≤ 5), 0 boolean parameters, max nesting depth 2 (≤ 3).
  - No `Cargo.lock` or dependency additions (`xtask/Cargo.toml` unchanged).
- **Reasoning:** Every enforceable and review-based rule in `docs/rust-standard.md` is met. Two minor non-workspace-gated pedantic/nursery lints exist in `xtask/src/packaged_tests.rs` (`pub(crate) fn run` at L24 and `unwrap_or(i32::from(EXIT_FAILURE))` at L258), both matching existing `xtask` conventions (`xtask/src/main.rs#L118,L168`, `xtask/src/preflight.rs#L8`).
- **Limits:** MSRV 1.88 check (`cargo +1.88.0 check`) was not run; source inspection shows only stable APIs predating Rust 1.88.

### BP-C-10
- **Proposition:** All new and changed tests comply with `docs/testing-standard.md` (contract boundaries, behavioral names, calibration, declared oracles, hermeticity, size class & budget, no prose/source string-search tests).
- **Asserting source:** Acceptance criterion 3.
- **Assessment:** SUPPORTED
- **Basis:** SOURCE, EXECUTED
- **Evidence:** `repo:xtask/tests/packaged_tests.rs#L1-L240@16c6deac4f39969464947ffdf28caa962749689a`, `repo:xtask/src/packaged_tests.rs#L276-L469@16c6deac4f39969464947ffdf28caa962749689a`, `repo:crates/wesley-cli-canon/tests/repository_schema.rs#L1-L31@16c6deac4f39969464947ffdf28caa962749689a`; `pr-1130-body.md#L10-L14,L98-L134`; E-4.
- **Reasoning:** Integration tests invoke the compiled `xtask` binary on owned temp workspaces with scrubbed Cargo env vars and verified tools (`cargo`, `tar`), declare `Size class: large` and `Budget: 60 seconds per test`, and execute in 1.28s. No test searches Markdown, workflow YAML, or source files. Bug-fix red evidence and mutation calibration are documented candidly (including honestly noting the two unit tests not calibrated by stub/mutant).
- **Limits:** Historical author-time red runs on `f52c9b4d` / `a25df6f0` / `a9899a76` / `728a6f6e` are REPORTED; our own independent red-detection probes are recorded in `BP-A-1`..`BP-A-6`.

### BP-C-11
- **Proposition:** Claims in `docs/ci.md`, `CHANGELOG.md`, and `crates/wesley-cli-canon/README.md` are accurate at head `16c6deac4f39969464947ffdf28caa962749689a`.
- **Asserting source:** Acceptance criterion 4.
- **Assessment:** SUPPORTED
- **Basis:** SOURCE, EXECUTED
- **Evidence:** `repo:docs/ci.md#L15,L97@16c6deac4f39969464947ffdf28caa962749689a`; `repo:CHANGELOG.md#L29,L104@16c6deac4f39969464947ffdf28caa962749689a`; `repo:crates/wesley-cli-canon/README.md#L7,L18-L21@16c6deac4f39969464947ffdf28caa962749689a`; E-5 (`docs-check` passed), E-6, E-7.
- **Reasoning:** Every sentence of `docs/ci.md#L97` (step order, scratch isolation, `CARGO_TARGET_DIR` + `CARGO_BUILD_BUILD_DIR`, depth-mirrored unpack, plain `cargo test` scope, explicit disclaimer of above-workspace/absolute paths, exact success count format, `tar` + offline cache requirement, `repository_schema.rs` exclusion warning), both `CHANGELOG.md` entries, and `crates/wesley-cli-canon/README.md` match observed code and output.
- **Limits:** External GitHub blob URL in `crates/wesley-cli-canon/README.md#L7` was checked against the local path `schemas/wesley-cli-canon-v1.schema.json` (exists) and `docs-check`, not fetched over HTTPS.

### BP-C-12
- **Proposition:** Claims in `pr-1130-body.md` are accurate at head `16c6deac4f39969464947ffdf28caa962749689a`.
- **Asserting source:** Acceptance criterion 4; `pr-1130-body.md`.
- **Assessment:** REFUTED (on two minor counts only; all behavioral, architectural, and test claims are SUPPORTED)
- **Basis:** SOURCE
- **Evidence:** `pr-1130-body.md#L46` ("all five I/O and JSON error sites" vs 6 `Error::with_source` sites in `repo:xtask/src/packaged_tests.rs#L52,L80,L190,L201,L226,L241@16c6deac4f39969464947ffdf28caa962749689a`); `pr-1130-body.md#L92` ("Both Cargo commands use `--offline`" vs 3 Cargo commands where `cargo metadata --format-version 1 --no-deps --locked` at L162 omits `--offline`, though `--no-deps` performs no network access). See `BP-F-3`.
- **Reasoning:** Minor prose/count imprecision in the PR description; does not affect code behavior or maintained repository documentation.
- **Limits:** Historical trial-merge claims with PR #1114 (`pr-1130-body.md#L151`) and historical CI/author timings are REPORTED and were not re-verified.

---

## 4. Adversarial attempts (`BP-A-n`)

### BP-A-1 — Example target reading outside the crate
- **Hypothesis:** Plain `cargo test` might skip compiling `examples/*.rs`, letting an example with `include_str!("../../../outside.txt")` bypass the gate despite `pr-1130-body.md#L27` claiming examples are covered.
- **Attacked contract:** `pr-1130-body.md#L27`; `docs/ci.md#L97`.
- **Method / setup / oracle:** Built a temporary stand-in workspace with `crates/wesley-cli-canon/examples/demo.rs` containing `const _X: &str = include_str!("../../../outside.txt"); fn main() {}` and a passing `tests/t.rs`. Ran built `xtask packaged-tests`. Oracle: non-zero exit with `couldn't read` and `outside.txt` in output.
- **Outcome:** NOT_REPRODUCED (safeguard held: exit 1, both `outside.txt` and `couldn't read` present).
- **Finding IDs:** NONE.
- **Limits:** Tested on stand-in workspace with Cargo 1.100.1 on macOS.

### BP-A-2 — Unit test in `src/lib.rs` reading outside the crate
- **Hypothesis:** A `#[cfg(test)]` unit test inside `src/lib.rs` reading `../../../outside.txt` might bypass `cargo package`'s verification build and also bypass `packaged-tests`.
- **Attacked contract:** Issue #1131 gate; `docs/ci.md#L97`.
- **Method / setup / oracle:** Stand-in workspace with `#[cfg(test)] mod tests { const _X: &str = include_str!("../../../outside.txt"); #[test] fn u() {} }` in `src/lib.rs`. Ran `xtask packaged-tests`. Oracle: non-zero exit naming `outside.txt` and `couldn't read`.
- **Outcome:** NOT_REPRODUCED (safeguard held: exit 1, both `outside.txt` and `couldn't read` present).
- **Finding IDs:** NONE.
- **Limits:** Same as `BP-A-1`.

### BP-A-3 — Runtime `std::fs::read_to_string` reading outside the crate (including with planted file beside `TMPDIR`)
- **Hypothesis:** A test reading `../../outside.txt` or `concat!(env!("CARGO_MANIFEST_DIR"), "/../../outside.txt")` at runtime (not compile time) might succeed when a file named `outside.txt` exists beside the scratch directory in `TMPDIR`.
- **Attacked contract:** `docs/ci.md#L97`; depth-mirrored unpack isolation.
- **Method / setup / oracle:** Two probes on stand-in workspace: (a) relative `std::fs::read_to_string("../../outside.txt").unwrap()`; (b) `CARGO_MANIFEST_DIR` + `"/../../outside.txt"` with `outside.txt` planted in a custom `TMPDIR`. Ran `xtask packaged-tests`. Oracle: non-zero exit with `rt ... FAILED`.
- **Outcome:** NOT_REPRODUCED (safeguard held in both probes: exit 1, `rt ... FAILED` present).
- **Finding IDs:** NONE.
- **Limits:** Relative paths climbing strictly above the workspace root (e.g., `../../../../outside.txt` from `tests/t.rs`) are explicitly outside the stated contract in `docs/ci.md#L97`.

### BP-A-4 — Zero-test and ignored-only-test crates
- **Hypothesis:** A packaged crate with no tests or only `#[ignore]` tests causes `cargo test` to exit 0 and might silently pass the gate.
- **Attacked contract:** `docs/ci.md#L97` ("fails ... when no test passed"); `xtask/src/packaged_tests.rs#L122-L130`.
- **Method / setup / oracle:** Two probes on stand-in workspace: (a) no `tests/` file; (b) `tests/t.rs` containing only `#[test] #[ignore] fn skipped() {}`. Ran `xtask packaged-tests`. Oracle: non-zero exit with `without running a test`.
- **Outcome:** NOT_REPRODUCED (safeguard held in both probes: exit 1, `without running a test` present).
- **Finding IDs:** NONE.
- **Limits:** Same as `BP-A-1`.

### BP-A-5 — `CARGO_TERM_COLOR=always` breaking `passed_test_count` parsing
- **Hypothesis:** Setting `CARGO_TERM_COLOR=always` might inject ANSI escape codes into `libtest`'s `test result: ok. N passed;` line, causing `line.strip_prefix("test result: ok. ")` to return 0 and falsely fail a healthy crate.
- **Attacked contract:** `xtask/src/packaged_tests.rs#L267-L274` (`passed_test_count`).
- **Method / setup / oracle:** Ran `CARGO_TERM_COLOR=always CARGO_TARGET_DIR=.../target cargo run --locked -p xtask -- packaged-tests` in `subject-wt`. Oracle: exit 0 with `17 tests passed from the unpacked archive`.
- **Outcome:** NOT_REPRODUCED (safeguard held: exit 0, `17 tests passed from the unpacked archive`; `libtest` does not emit ANSI escapes on piped stdout under `CARGO_TERM_COLOR=always`).
- **Finding IDs:** NONE.
- **Limits:** Did not test an explicit `CARGO_TEST` wrapper passing `-- --color always` to `libtest`.

### BP-A-6 — Ambient `CARGO_BUILD_BUILD_DIR`, `CARGO_BUILD_TARGET_DIR`, and relative `CARGO_TARGET_DIR`
- **Hypothesis:** (a) With `CARGO_BUILD_BUILD_DIR` set and a fresh `CARGO_TARGET_DIR`, `cargo package` might place the `.crate` archive in `build-dir/package/` instead of `target_directory/package/`, causing `tar` to fail with ENOENT. (b) A relative `CARGO_TARGET_DIR=rel-target` might break `archive` path resolution. (c) `CARGO_BUILD_TARGET_DIR` might allow stale artifact reuse on a mutant.
- **Attacked contract:** `xtask/src/packaged_tests.rs#L46-L49,L103-L104`; `docs/ci.md#L97`; `pr-1130-body.md#L88`.
- **Method / setup / oracle:**
  - (a) Created fresh `probe_builddir` and `probe_fresh_target`, ran `xtask packaged-tests` on `subject-wt`, verified exit 0 and `probe_fresh_target/package/wesley-cli-canon-0.4.0-alpha.2.crate` created (26 KiB).
  - (b) Ran `xtask packaged-tests` on stand-in workspace with `CARGO_TARGET_DIR=rel-target`.
  - (c) Ran clean then mutated stand-in workspace with shared `CARGO_BUILD_TARGET_DIR`.
- **Outcome:** NOT_REPRODUCED (all three safeguards held: (a) exit 0, `.crate` written to `target_directory/package/`; (b) exit 0, `1 tests passed`; (c) clean exit 0, mutant exit 1 with `outside.txt` in stderr).
- **Finding IDs:** NONE.
- **Limits:** Verified on Cargo 1.100.1 on macOS.

### BP-A-7 — `TMPDIR` inside workspace refusal and scratch cleanup
- **Hypothesis:** Setting `TMPDIR` inside the workspace might either fail to refuse or leak the created `.tmp*` directory when `require_outside_workspace` returns `Err`.
- **Attacked contract:** `xtask/src/packaged_tests.rs#L51-L60,L70,L223-L236`.
- **Method / setup / oracle:** Created stand-in workspace with `ws/inside_tmp`, ran `xtask packaged-tests` with `TMPDIR=<ws>/inside_tmp`. Checked exit code, stderr message, and directory contents of `ws/inside_tmp` afterward.
- **Outcome:** NOT_REPRODUCED (safeguard held: exit 2, stderr reported `the scratch directory ... is inside the workspace; set TMPDIR to a directory outside it`, `INSIDE_TMP_REMAINING: []`).
- **Finding IDs:** NONE.
- **Limits:** Unix `TMPDIR` path; Windows `TEMP`/`TMP` not executed.

### BP-A-8 — `cargo metadata` failure diagnostic preservation
- **Hypothesis:** Because `read_workspace()` captures `cargo metadata` output without calling `require_success`, a failing `cargo metadata` invocation silently discards Cargo's `stderr` diagnostic.
- **Attacked contract:** `xtask/src/packaged_tests.rs#L161-L168`; `docs/rust-standard.md` Rule 9.3 (actionable errors).
- **Method / setup / oracle:** Ran `xtask packaged-tests` with `cwd` set to an empty non-workspace directory (`not_a_ws`). Inspected exit code, stdout, and stderr.
- **Outcome:** CONFIRMED_FINDING (exit 1; stderr contained only ``xtask: `cargo metadata --format-version 1 --no-deps --locked` failed with exit code 101``, completely omitting Cargo's `error: could not find Cargo.toml in ...` diagnostic).
- **Finding IDs:** `BP-F-2`.
- **Limits:** Same behavior occurs on any `cargo metadata` failure (e.g., stale `Cargo.lock` with `--locked`, invalid `Cargo.toml`).

### BP-A-9 — Comment placement and readability in `xtask/tests/packaged_tests.rs`
- **Hypothesis:** Round-3 insertions in `16c6deac` may have separated existing explanatory comments from the items they document.
- **Attacked contract:** `docs/rust-standard.md` Rule 16.4 (accurate comments) and `docs/testing-standard.md` Rule 18 (maintainable test code).
- **Method / setup / oracle:** Source inspection of `xtask/tests/packaged_tests.rs` and `git show 16c6deac -- xtask/tests/packaged_tests.rs`.
- **Outcome:** CONFIRMED_FINDING (lines 134–137 explain `.cargo/config.toml` vs env vars for `a_cargo_configuration_above_the_scratch_directory_does_not_carry_a_build_into_the_next_run` at line 177, but now sit directly above `fn require_tool_in_path` at line 138).
- **Finding IDs:** `BP-F-1`.
- **Limits:** Source-only inspection; no behavioral impact.

### BP-A-10 — Downstream consumer test matrix on unpacked `wesley-cli-canon` `.crate`
- **Hypothesis:** A downstream consumer running non-default `cargo test` flags (`--release`, `--all-targets`, `--all-features`, `--no-default-features`, `--doc`) on the unpacked `.crate` archive might hit a missing file or compilation error.
- **Attacked contract:** Acceptance criterion 1 (Issue #1120); downstream consumer audience.
- **Method / setup / oracle:** Unpacked `wesley-cli-canon-0.4.0-alpha.2.crate` into a clean temp dir and ran all 6 `cargo test --locked --offline` variants against an isolated target dir. Oracle: exit 0 and expected test counts on every variant.
- **Outcome:** NOT_REPRODUCED (all 6 variants exited 0: default = 17 passed, `--release` = 17 passed, `--all-targets` = 16 passed [cargo skips doc-tests with `--all-targets`], `--all-features` = 17 passed, `--no-default-features` = 17 passed, `--doc` = 1 passed).
- **Finding IDs:** NONE.
- **Limits:** Executed on macOS Rust 1.100.1 offline.

### BP-A-11 — PR body and documentation fact-check against source
- **Hypothesis:** Specific counts and assertions in `pr-1130-body.md`, `docs/ci.md`, `CHANGELOG.md`, and `crates/wesley-cli-canon/README.md` may have drifted during iterative commits through `16c6deac`.
- **Attacked contract:** Acceptance criterion 4.
- **Method / setup / oracle:** Line-by-line comparison of every factual claim in all four texts against source at `16c6deac` and executed command outputs.
- **Outcome:** CONFIRMED_FINDING (maintained docs `docs/ci.md`, `CHANGELOG.md`, and `README.md` are accurate; `pr-1130-body.md` has two minor count inaccuracies at L46 and L92).
- **Finding IDs:** `BP-F-3`.
- **Limits:** Author-reported historical timings and PR #1114 trial-merge results were not re-executed.

---

## 5. Findings (`BP-F-n`)

No CRITICAL, HIGH, or MODERATE findings were identified. Zero `REQUIRED_REPAIR` findings were identified.

### BP-F-1
- **Related claims / contracts:** `BP-C-7`, `BP-C-10`; `docs/rust-standard.md` Rule 16.4; `docs/testing-standard.md` Rule 18.
- **Status:** CONFIRMED
- **Basis:** SOURCE
- **Evidence:** `repo:xtask/tests/packaged_tests.rs#L134-L177@16c6deac4f39969464947ffdf28caa962749689a` (introduced by commit `16c6deac`).
- **Impact:** Trigger: contributor reads or modifies `xtask/tests/packaged_tests.rs` -> Affected audience/state: contributor maintaining the packaged-tests integration suite -> Consequence: lines 134–137 (`// The configuration file reaches only the run in the unpacked archive...`) sit directly above `fn require_tool_in_path` (unrelated to Cargo configuration) instead of `a_cargo_configuration_above_the_scratch_directory_does_not_carry_a_build_into_the_next_run` at line 177. No runtime or test-oracle effect.
- **Severity / rationale:** LOW — minor code-readability defect only; does not alter compilation, execution, or assertions.
- **Prevalence:** 1 occurrence in `xtask/tests/packaged_tests.rs`.
- **Origin:** INTRODUCED (in `16c6deac`).
- **Intentionality:** NO (insertion point artifact when adding `require_tool_in_path`).
- **Disclosure:** UNDISCLOSED to all audiences.
- **Disposition:** FOLLOW_UP (under the adverse-consequence rule, a misplaced comment does not violate a recorded merge contract, cause a wrong operational action, or impair integrity/compatibility/essential use).
- **Decision relevance:** Does not prevent merge; trivial 4-line comment move if bundled with any later touch.
- **Next check:** If moved, verify comment immediately precedes `#[test] fn a_cargo_configuration_above_the_scratch_directory_does_not_carry_a_build_into_the_next_run`.

### BP-F-2
- **Related claims / contracts:** `BP-C-4`, `BP-C-9`; `docs/rust-standard.md` Rule 9.3.
- **Status:** CONFIRMED
- **Basis:** SOURCE, EXECUTED (`BP-A-8`)
- **Evidence:** `repo:xtask/src/packaged_tests.rs#L161-L168@16c6deac4f39969464947ffdf28caa962749689a`; `BP-A-8` observed stderr: ``xtask: `cargo metadata --format-version 1 --no-deps --locked` failed with exit code 101`` with Cargo's own stderr omitted.
- **Impact:** Trigger: `cargo metadata --format-version 1 --no-deps --locked` exits non-zero (e.g., stale `Cargo.lock`, syntax error in `Cargo.toml`, or wrong working directory) -> Affected audience/state: contributor or CI operator running `cargo xtask packaged-tests` -> Consequence: Cargo's underlying diagnostic message is discarded; the operator still gets exit code 1 and the exact failing command label, but must re-run `cargo metadata` manually to see why it failed.
- **Severity / rationale:** LOW — bounded diagnostic ergonomics impairment on a rare failure path (in `preflight`, earlier Cargo commands already validate the workspace and manifests before `packaged-tests` runs); failure detection itself is intact.
- **Prevalence:** Every non-zero exit of `cargo metadata` in `read_workspace()`.
- **Origin:** INTRODUCED (in `9a4f18e2`).
- **Intentionality:** UNKNOWN (omitting `require_success` avoids dumping metadata JSON on success, and likely omitted stderr replay on the error branch unintentionally).
- **Disclosure:** UNDISCLOSED to all audiences.
- **Disposition:** FOLLOW_UP (fails closed with exit 1 and names the exact command; does not violate acceptance criteria or induce a wrong action).
- **Decision relevance:** Does not prevent merge; printing `eprint!("{}", String::from_utf8_lossy(&output.stderr))` inside `if !output.status.success()` is a 1-line follow-up.
- **Next check:** None required for merge.

### BP-F-3
- **Related claims / contracts:** `BP-C-6`, `BP-C-12`; Acceptance criterion 4.
- **Status:** CONFIRMED
- **Basis:** SOURCE
- **Evidence:**
  - `pr-1130-body.md#L46` states `Error::WithSource` is "used at all five I/O and JSON error sites in `xtask/src/packaged_tests.rs`", whereas `repo:xtask/src/packaged_tests.rs@16c6deac4f39969464947ffdf28caa962749689a` uses `Error::with_source` at 6 sites (L52, L80, L190, L201, L226, L241) and calls `crate::run_command` (L35 -> `xtask/src/main.rs#L161`, which uses `Error::Usage` on spawn failure).
  - `pr-1130-body.md#L92` states "Both Cargo commands use `--offline`", whereas `packaged_tests.rs` runs three Cargo commands (`cargo metadata --format-version 1 --no-deps --locked` at L162, plus `cargo package ... --offline` and `cargo test ... --offline`).
- **Impact:** Trigger: maintainer reads PR description -> Affected audience/state: repository maintainer -> Consequence: minor numeric imprecision in PR prose only; maintained docs (`docs/ci.md`, `CHANGELOG.md`, `crates/wesley-cli-canon/README.md`) are accurate, and `cargo metadata --no-deps` does not use the network. No adverse operational consequence identified.
- **Severity / rationale:** INFORMATIONAL — no identified adverse consequence.
- **Prevalence:** 2 sentences in `pr-1130-body.md`.
- **Origin:** INTRODUCED.
- **Intentionality:** NO.
- **Disclosure:** UNDISCLOSED.
- **Disposition:** ACCEPTED (informational finding with no adverse consequence; cannot be `REQUIRED_REPAIR`).
- **Decision relevance:** Does not prevent merge.
- **Next check:** None required.

---

## 6. Coverage limits and untried vectors

1. **Full `cargo xtask preflight` and `legacy-preflight`:** Not run in this blind pass; we ran `cargo fmt --all --check`, `cargo clippy -p xtask -p wesley-cli-canon --all-targets --locked -- -D warnings`, `cargo xtask rust-file-limits`, `cargo xtask docs-check`, `cargo test --locked -p wesley-cli-canon`, `cargo test --locked -p xtask`, and `cargo xtask packaged-tests`. `docs-replay`, Bats suites, workspace release tests, and `pnpm` checks were not executed.
2. **Cross-platform / MSRV:** Not executed on Linux (`ubuntu-latest` GNU `tar`), Windows (`tar.exe` / NTFS), or Rust 1.88 MSRV. (Note: Windows CI in `.github/workflows/rust-native.yml` does not run `cargo xtask preflight` or `cargo test -p xtask`, and GNU `tar` under MSYS2 on Windows can misparse `C:\...` drive-letter archive paths without `--force-local`, though Windows built-in `bsdtar` handles them.)
3. **Concurrent `packaged-tests` invocations in one workspace:** Source analysis notes `cargo package` writes `<target_directory>/package/<crate>-<version>.crate` and `tar` reads it after Cargo releases its lock; concurrent runs in the same workspace are not expected in CI or preflight and were not stress-tested.
4. **External URL resolution:** The GitHub blob URL in `crates/wesley-cli-canon/README.md#L7` was verified against the checked-in file path, not fetched over the network.
5. **Suggested next check (optional, non-blocking):** Confirm hosted CI (`rust-native.yml` and `preflight.yml`) is green at `16c6deac4f39969464947ffdf28caa962749689a`.
