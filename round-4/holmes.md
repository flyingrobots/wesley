# HOLMES Report — Case `wesley-pr1130-r7` (Round 4)

- Role: SHA-lock HOLMES (Initial inquiry)
- Case ID: `wesley-pr1130-r7`
- Review series: `github:flyingrobots/wesley/pull/1130` (Round 4; prior case `wesley-pr1130-r6` at `fe7807f09dfb15ae34a480688380563884142876`)
- Review basis: `DELTA_ANCESTOR` from `fe7807f09dfb15ae34a480688380563884142876` to `16c6deac4f39969464947ffdf28caa962749689a`
- Target head: `16c6deac4f39969464947ffdf28caa962749689a`
- Merge base with PR base (`39d785a8`): `39d785a8f687e1a4708ec64187b2f83ce5592294`
- Sealed base (`origin/main` at case open): `abed40fd3d59ca08682624cb00b3747c11187e1d`
- Voice mode: `plain: true`

## Reading and Execution Basis

- **Source read:** `packets/holmes.md`, `evidence/case/pr-1130-body.md`, `evidence/case/pr-1130.json`, `evidence/case/prior-round-3-case.md`, `evidence/case/delta-16c6deac.patch`, and from the clean detached subject worktree at `16c6deac4f39969464947ffdf28caa962749689a`: `xtask/src/main.rs`, `xtask/src/packaged_tests.rs`, `xtask/tests/packaged_tests.rs`, `xtask/src/preflight.rs`, `xtask/Cargo.toml`, `xtask/rust-file-limits.toml`, `docs/ci.md`, `docs/rust-standard.md`, `docs/testing-standard.md`, `CHANGELOG.md` (lines 1–120), `crates/wesley-cli-canon/Cargo.toml`, `crates/wesley-cli-canon/README.md`, `crates/wesley-cli-canon/src/lib.rs`, `crates/wesley-cli-canon/tests/repository_schema.rs`, `crates/wesley-cli-canon/tests/canon_vectors.rs`, and `crates/wesley-cli-canon/tests/fixtures/qw.canon.sha256`.
- **Sibling isolation:** Did not read `watson/`, `moriarty/`, `blind_pass/`, `checker/`, or `front/`. Did not modify the primary repository checkout or write to GitHub.
- **Execution environment:** Local macOS host (`darwin 25.6.0`), `rustc 1.100.1 (20ddd0171 2026-11-25) (Homebrew)`, `cargo 1.100.1 (3acc79c0c 2026-11-05) (Homebrew)`, `bsdtar 3.5.3`, unsandboxed execution inside the clean detached subject worktree (`subject-wt/`). All Cargo invocations used a dedicated scratch `CARGO_TARGET_DIR` (`holmes/target`, 1.2 GiB peak), which was deleted after logs were captured. Cargo commands ran with `--locked`; the packaged-tests gate ran `cargo package` and `cargo test` with `--locked --offline` against the warm host Cargo cache. No network access was requested by any command.
- **Note on `xtask` test target:** `xtask` is a binary-only crate (`xtask/Cargo.toml` defines no `[lib]`; `cargo test --locked -p xtask --lib --no-run` exited non-zero with `error: no library targets found in package xtask`). The unit tests in `xtask/src/packaged_tests.rs` were executed via `cargo test --locked -p xtask --bin xtask packaged_tests -- --nocapture`.

## Evidence Manifest

| ID | Case-relative path | Bytes | SHA-256 | Basis / notes |
| --- | --- | ---: | --- | --- |
| `H-E-1` | `evidence/case/pr-1130-body.md` | 17,001 | `43a3755d0f80c3642a582222b9abd503085de1d6e3ee715ebf56c2d2ec1d3a09` | Supplied PR body snapshot |
| `H-E-2` | `evidence/case/pr-1130.json` | 20,472 | `01294da951d232efe9841cf989e58bb433356b5493f231bb62238a0cf419d86d` | Supplied PR metadata & check rollup |
| `H-E-3` | `evidence/case/prior-round-3-case.md` | 24,951 | `70a91c1c9e8739651da10cd1d83293d727a5e3b0bfb8e7d32f05b81d77641261` | Supplied Round 3 case (`wesley-pr1130-r6`) |
| `H-E-4` | `evidence/case/delta-16c6deac.patch` | 32,544 | `6ec1877042643eb609d79897c4e027369bade49536aeabf24228038fe1cd395b` | Supplied delta patch (`fe7807f0..16c6deac`) |
| `H-E-5` | `holmes/evidence/versions-and-fmt.log` | 208 | `87fafe6696ea14def27096dfcd72fc4deee3f23b97b41a07c69260210498f3b9` | EXECUTED: versions + `cargo fmt --all --check` (exit 0) |
| `H-E-6` | `holmes/evidence/xtask-unit-tests.log` | 4,754 | `42927a50b66446bc5a4c7fb0424af958a69750eae9e2acfdd813b09661b952a3` | EXECUTED: `cargo test --locked -p xtask --bin xtask packaged_tests -- --nocapture` (exit 0; 9 passed, 0 failed, 69 filtered out, 0.00s) |
| `H-E-7` | `holmes/evidence/xtask-integration-tests.log` | 789 | `9e8170843ea7b12c63bc6a28ebc0e0e3f06c745de3d847468191cd93c3f6e0b8` | EXECUTED: `cargo test --locked -p xtask --test packaged_tests -- --nocapture` (exit 0; 4 passed, 0 failed, 2.05s) |
| `H-E-8` | `holmes/evidence/xtask-clippy.log` | 3,582 | `b1cb9e5d4ef6f4d0dd9d0a1102d04e9db62b59db70e1909f39b6d0420f040b64` | EXECUTED: `cargo clippy --locked -p xtask --all-targets -- -D warnings` (exit 0) |
| `H-E-9` | `holmes/evidence/rust-file-limits.log` | 202 | `0703ec4297f5669509a08b6ec5b2b95b35a88b269b206b0499bcf1a16069708e` | EXECUTED: `cargo run --locked -p xtask -- rust-file-limits` (exit 0; 195 Rust files checked) |
| `H-E-10` | `holmes/evidence/docs-check.log` | 302 | `da78ce74e014b25e0e4740e12c249179ed312155f177c57c9bfa9de4543bf072` | EXECUTED: `cargo run --locked -p xtask -- docs-check` (exit 0) |
| `H-E-11` | `holmes/evidence/packaged-tests-gate.log` | 6,810 | `518bc0627f89ba82d216b08cb4f9d18379a154876ca06db47e6ae4c4f570fce0` | EXECUTED: `/usr/bin/time -p cargo run --locked -p xtask -- packaged-tests` (exit 0; 17 tests passed; real 12.47s) |
| `H-E-12` | `holmes/evidence/cli-canon-tests.log` | 3,426 | `47a9cb5355101c07d9f669e97d64384949a98babd9e9936dcabaebd4299b1b28` | EXECUTED: `cargo test --locked -p wesley-cli-canon` (exit 0; 18 passed: 12 + 4 + 1 + 1) |

## Claims

### `H-C-1` — Round 3 F-9 / R-5 (`docs/ci.md` L97)
- **Proposition:** `docs/ci.md#L97` at `16c6deac` narrows the packaged-tests failure claim to targets plain `cargo test` builds and paths that stay in the workspace, discloses that a relative path climbing above the workspace root or an absolute path is not caught by the unpack layout, and states "when no test passed".
- **Asserting source:** `evidence/case/pr-1130-body.md#L48`, commit `16c6deac` message, Round 3 repair `R-5` (`evidence/case/prior-round-3-case.md#L597-L607`).
- **Assessment:** `SUPPORTED`
- **Basis:** `SOURCE`, `EXECUTED`
- **Evidence:** `repo:docs/ci.md#L97@16c6deac4f39969464947ffdf28caa962749689a`, `repo:xtask/src/packaged_tests.rs#L76-L130@16c6deac4f39969464947ffdf28caa962749689a`, `H-E-10`, `H-E-11`.
- **Reasoning:** Line 97 reads: *"It fails when a test or documentation example among the targets plain `cargo test` builds reads a file outside the archive through a path that stays in the workspace, which the workspace tests cannot see, and when no test passed. A relative path that climbs above the workspace root or an absolute path is not caught by this layout."* This matches `Command::new("cargo").args(["test", "--locked", "--offline"])`, `unpack_into = scratch_root.join("workspace").join(workspace.parent_of(crate_name)?)`, and `require_tests_ran` checking `passed_test_count == 0`. Execution (`H-E-11`) also confirmed the documented success line `xtask: packaged wesley-cli-canon-0.4.0-alpha.2: 17 tests passed from the unpacked archive` and Cargo's `repository_schema` exclusion warning.
- **Limits:** Does not cover closing the above-workspace / absolute-path gap itself, which Round 3 `RUL-3` explicitly held out of scope.

### `H-C-2` — Round 3 F-12 / R-1 (Explicit `TempDir::close()` in `xtask/src/packaged_tests.rs`)
- **Proposition:** `xtask/src/packaged_tests.rs` at `16c6deac` closes its `tempfile::TempDir` explicitly via `close_scratch` / `finish_with_cleanup` rather than relying on `Drop`; a passing run returns a removal failure with the scratch path and `std::io::Error` source; a failing run preserves its original error and writes the removal error with the scratch path to `stderr`; two unit tests exercise both error paths and pass.
- **Asserting source:** `evidence/case/pr-1130-body.md#L45,L118`, commit `16c6deac` message, Round 3 repair `R-1` (`evidence/case/prior-round-3-case.md#L549-L560`).
- **Assessment:** `SUPPORTED`
- **Basis:** `SOURCE`, `EXECUTED`
- **Evidence:** `repo:xtask/src/packaged_tests.rs#L51-L61,L113-L116,L193-L218,L408-L468@16c6deac4f39969464947ffdf28caa962749689a`, `H-E-6`, `H-E-11`.
- **Reasoning:** In `run_packaged_tests`, no `?` or early return occurs between `tempfile::tempdir()` (`L51`) and `close_scratch(scratch, outcome)` (`L60`). `run_in_scratch` returns `Result<(), Error>` without touching `TempDir` ownership. `close_scratch` captures `scratch.path().to_path_buf()` and delegates to `finish_with_cleanup`, which always evaluates `close()` (`|| scratch.close()`). For `(Ok(()), Err(source))`, it returns `Error::with_source(format!("failed to remove scratch directory {}", scratch_path.display()), source)`. For `(Err(run_error), Err(source))`, it writes `xtask: failed to remove scratch directory <path>: <source>` to `stderr` (ignoring secondary write failures via `let _ = writeln!(...)` so no panic can mask `run_error`) and returns `Err(run_error)`. Both unit tests (`passing_run_reports_scratch_removal_failure_with_path_and_source`, `failing_run_keeps_its_own_error_and_prints_scratch_removal_error`) passed in `H-E-6`.
- **Limits:** `finish_with_cleanup` was tested with injected closures, not with an OS-level unwritable scratch directory during a live gate run. The one-line `docs/ci.md` addition suggested in R-1's edit prose was not added (`H-F-2`); `CHANGELOG.md#L28` was updated.

### `H-C-3` — Round 3 F-13 / R-2 (`cargo` / `tar` tool verification in `xtask/tests/packaged_tests.rs`)
- **Proposition:** `xtask/tests/packaged_tests.rs` at `16c6deac` verifies `cargo --version` and `tar --version` before executing `xtask packaged-tests`, panics with a message naming any missing or failing tool, and includes a passing test confirming both tools are reported by name when absent from `PATH`.
- **Asserting source:** `evidence/case/pr-1130-body.md#L47,L122`, commit `16c6deac` message, Round 3 repair `R-2` (`evidence/case/prior-round-3-case.md#L561-L572`).
- **Assessment:** `SUPPORTED`
- **Basis:** `SOURCE`, `EXECUTED`
- **Evidence:** `repo:xtask/tests/packaged_tests.rs#L87-L88,L138-L174@16c6deac4f39969464947ffdf28caa962749689a`, `H-E-7`.
- **Reasoning:** `packaged_tests` calls `require_tools()` at line 88 before spawning `env!("CARGO_BIN_EXE_xtask")`. `require_tools` invokes `require_tool_in_path(tool, None)` for `"cargo"` and `"tar"`, running `<tool> --version` and panicking with the formatted message on non-zero exit or spawn error. `missing_required_tool_on_path_is_reported_by_name` passes an empty `tempfile::TempDir` as `PATH` for both `"cargo"` and `"tar"` and asserts `Err(message)` containing the tool name. All 4 integration tests passed in `H-E-7` (`2.05s`).
- **Limits:** Tested on macOS only (`bsdtar 3.5.3`, `cargo 1.100.1`). The non-zero `--version` exit branch (`Ok(output) if !output.status.success()`) was checked by source inspection only.

### `H-C-4` — Round 3 F-18 / R-4 (`Error::WithSource` in `xtask/src/main.rs` and `xtask/src/packaged_tests.rs`)
- **Proposition:** `xtask/src/main.rs` adds `Error::WithSource` implementing `Display` and `std::error::Error::source` (exiting with `EXIT_FAILURE` = 1), and `xtask/src/packaged_tests.rs` uses `Error::with_source` at all five previously-stringified I/O and JSON error sites (plus the new scratch-removal error site), with unit tests verifying `.source()` downcasting.
- **Asserting source:** `evidence/case/pr-1130-body.md#L46,L117`, commit `16c6deac` message, Round 3 repair `R-4` (`evidence/case/prior-round-3-case.md#L585-L595`).
- **Assessment:** `SUPPORTED`
- **Basis:** `SOURCE`, `EXECUTED`
- **Evidence:** `repo:xtask/src/main.rs#L49-L52,L229-L276@16c6deac4f39969464947ffdf28caa962749689a`, `repo:xtask/src/packaged_tests.rs#L51-L52,L79-L80,L188-L190,L201-L207,L224-L227,L238-L241,L376-L435@16c6deac4f39969464947ffdf28caa962749689a`, `H-E-6`.
- **Reasoning:** All five Round 3 F-18 sites (`tempfile::tempdir` at L51–L52, `fs::create_dir_all` at L79–L80, `serde_json::from_slice` in `parse_workspace_metadata` at L188–L190, `path.canonicalize` in `require_outside_workspace` at L224–L227, `command.output` in `captured` at L238–L241) plus the new `finish_with_cleanup` site (L201–L207) now construct `Error::with_source(...)`. No remaining `Error::Usage` call in `xtask/src/packaged_tests.rs` stringifies an underlying `std::error::Error`. `Error::source` returns `Some(source.as_ref())` for `Error::WithSource`. Unit tests `packaged_tests_errors_preserve_their_underlying_source` and `passing_run_reports_scratch_removal_failure_with_path_and_source` execute and verify downcasting to `serde_json::Error` and `std::io::Error` (`H-E-6`).
- **Limits:** Pre-existing `Error::Usage(format!("... {source}"))` calls in `xtask/src/main.rs` (e.g., `run_command_with_label` at L161, invoked by `run_packaged_tests` at L35 for `cargo package`) remain unchanged, consistent with Round 3 `RUL-5` and `R-4` scope. Sites L51–L52 (`tempfile::tempdir`) and L79–L80 (`create_dir_all`) are verified by source inspection rather than direct fault injection.

### `H-C-5` — Round 3 F-15 / R-3 (PR body commit SHAs, `origin/main` merges, and test counts)
- **Proposition:** Every commit SHA, `origin/main` merge description, unit test count/name, and integration test count/name in `evidence/case/pr-1130-body.md` matches the repository history and source at `16c6deac4f39969464947ffdf28caa962749689a`.
- **Asserting source:** `evidence/case/pr-1130-body.md#L30-L56,L110-L125`.
- **Assessment:** `SUPPORTED`
- **Basis:** `SOURCE`, `EXECUTED`
- **Evidence:** `H-E-1`, `H-E-6`, `H-E-7`, and `git` verification in `subject-wt/`:
  - All 15 cited SHAs (`36822211`, `a9899a76`, `9a4f18e2`, `728a6f6e`, `642e0475`, `a25df6f0`, `9d739797`, `7dab12f6`, `fe7807f0`, `16c6deac`, `bcaf2735`, `a43f3e03`, `39d785a8`, `f52c9b4d`, `713a6cd0`) resolve in git history with matching subjects.
  - `bcaf2735^2` is `4a5d81b4` (`Merge pull request #1104`).
  - `a43f3e03^1` is `fe7807f0` and `a43f3e03^2` is `39d785a8` (`Merge pull request #1101`). `git merge-tree --write-tree fe7807f09dfb15ae34a480688380563884142876 39d785a8f687e1a4708ec64187b2f83ce5592294` produced tree `3f4180e48d079727b5a5fe7286020a0d3baa79fc`, identical to `a43f3e03^{tree}`, confirming a clean zero-conflict merge.
  - `xtask/src/packaged_tests.rs` contains exactly 9 `#[test]` functions, matching all 9 names listed in `pr-1130-body.md#L112-L118` and executed in `H-E-6`.
  - `xtask/tests/packaged_tests.rs` contains exactly 4 `#[test]` functions, matching all 4 names listed in `pr-1130-body.md#L122-L125` and executed in `H-E-7`.
- **Limits:** Does not re-verify the historical `#1114` trial merge at `36822211` or `7dab12f6` (`pr-1130-body.md#L151`), which is explicitly marked out of scope for this round.

### `H-C-6` — Gate and `wesley-cli-canon` execution at `16c6deac`
- **Proposition:** At `16c6deac4f39969464947ffdf28caa962749689a`, `cargo run --locked -p xtask -- packaged-tests` exits 0 and prints `xtask: packaged wesley-cli-canon-0.4.0-alpha.2: 17 tests passed from the unpacked archive`; `cargo test --locked -p wesley-cli-canon` exits 0 with 18 passing tests (including `repository_schema`).
- **Asserting source:** `evidence/case/pr-1130-body.md#L41,L104`, `repo:docs/ci.md#L97@16c6deac4f39969464947ffdf28caa962749689a`.
- **Assessment:** `SUPPORTED`
- **Basis:** `EXECUTED`
- **Evidence:** `H-E-11`, `H-E-12`.
- **Reasoning:** In `H-E-11`, the gate packaged 18 files (25.1 KiB compressed), logged Cargo's warning ignoring `tests/repository_schema.rs`, ran 0 lib unit + 12 `canon_validation` + 4 `canon_vectors` + 1 doc-test = 17 tests in the unpacked archive outside the workspace, printed the exact expected summary line, and exited 0 in `12.47s` real. In `H-E-12`, workspace `cargo test --locked -p wesley-cli-canon` ran 0 + 12 + 4 + 1 (`repository_schema`) + 1 (doc-test) = 18 passing tests and exited 0.
- **Limits:** Executed on one macOS host with a warm Cargo cache.

### `H-C-7` — PR body author-time red/timing figures and hosted CI status at `16c6deac`
- **Proposition:** `evidence/case/pr-1130-body.md` Table 1 timings, Table 3–4 historical red runs, and `16c6deac` red-to-green narratives are labeled as author-time observations, and hosted CI status checks in `evidence/case/pr-1130.json` all succeeded at `16c6deac`.
- **Asserting source:** `evidence/case/pr-1130-body.md#L58-L69,L99-L135,L156`, `evidence/case/pr-1130.json`.
- **Assessment:** `SUPPORTED` (for framing and reported hosted status); historical red runs and full `cargo xtask preflight` were not re-executed in this Holmes inquiry.
- **Basis:** `SOURCE`, `REPORTED`, `EXECUTED` (for local `packaged-tests` 12.47s and integration suite 2.05s)
- **Evidence:** `H-E-1`, `H-E-2`, `H-E-7`, `H-E-11`.
- **Reasoning:** `pr-1130-body.md#L135` explicitly qualifies the tests-added section as *"All of these are author-time observations."* Table 1 labels each measurement with commit SHA and machine (`7dab12f6`, `9d739797`, `16c6deac`). `evidence/case/pr-1130.json` (`headRefOid: 16c6deac4f39969464947ffdf28caa962749689a`) records 10 of 10 status checks (`Analyze (rust)`, `dependency-review`, `Repository hygiene preflight`, `Rust product preflight`, `Analyze (javascript-typescript)`, `Parser fuzz smoke`, `Minimum supported Rust`, `Windows artifact replacement`, `CodeQL`, `CodeRabbit`) as `COMPLETED` with conclusion `SUCCESS`. Local timing on this host (`2.05s` for the 4 integration tests, `12.47s` for `packaged-tests`) is consistent with staying well within the 10-minute preflight budget.
- **Limits:** Hosted CI logs and historical red-state mutations from `16c6deac` authoring were not re-run in this inquiry (`REPORTED` provenance retained).

### `H-C-8` — `CHANGELOG.md` entries for `#1120` and `#1131`
- **Proposition:** `CHANGELOG.md` at `16c6deac` has accurate entries under `### Added` (`#1131`, line 28) and `### Fixed` (`#1120`, line 104) matching the implemented behavior.
- **Asserting source:** `evidence/case/pr-1130-body.md#L50,L159`, `repo:CHANGELOG.md#L28,L104@16c6deac4f39969464947ffdf28caa962749689a`.
- **Assessment:** `SUPPORTED`
- **Basis:** `SOURCE`, `EXECUTED`
- **Evidence:** `repo:CHANGELOG.md#L28,L104@16c6deac4f39969464947ffdf28caa962749689a`, `repo:xtask/src/packaged_tests.rs@16c6deac4f39969464947ffdf28caa962749689a`, `repo:xtask/src/preflight.rs#L29@16c6deac4f39969464947ffdf28caa962749689a`, `repo:crates/wesley-cli-canon/Cargo.toml#L10@16c6deac4f39969464947ffdf28caa962749689a`, `H-E-11`.
- **Reasoning:** Line 28 accurately describes `cargo xtask packaged-tests`, its inclusion in `preflight`, isolated build dir, unpack depth, explicit scratch-directory cleanup, and preserved error sources for I/O and JSON failures. Line 104 accurately describes the moved `qw` fixtures (`crates/wesley-cli-canon/tests/fixtures/`) and excluded schema test (`tests/repository_schema.rs`).
- **Limits:** None within scope.

### `H-C-9` — `crates/wesley-cli-canon/README.md` claims
- **Proposition:** `crates/wesley-cli-canon/README.md` at `16c6deac` accurately names `tests/fixtures/qw.canon.json`, `tests/fixtures/qw.canon.sha256`, the SHA-256 fingerprint `81fcf1aa604d9161234cfe4e9e90e575e4ed69b3c770e7f7234785e75da70c5c`, and states that `schemas/wesley-cli-canon-v1.schema.json` is in the repository and not part of the packaged crate.
- **Asserting source:** `evidence/case/pr-1130-body.md#L35`, `repo:crates/wesley-cli-canon/README.md#L7,L18-L21@16c6deac4f39969464947ffdf28caa962749689a`.
- **Assessment:** `SUPPORTED`
- **Basis:** `SOURCE`, `EXECUTED`
- **Evidence:** `repo:crates/wesley-cli-canon/README.md#L1-L21@16c6deac4f39969464947ffdf28caa962749689a`, `repo:crates/wesley-cli-canon/tests/fixtures/qw.canon.sha256@16c6deac4f39969464947ffdf28caa962749689a`, `repo:crates/wesley-cli-canon/Cargo.toml#L10@16c6deac4f39969464947ffdf28caa962749689a`, `H-E-10`, `H-E-11`, `H-E-12`.
- **Reasoning:** Both fixture files exist under `crates/wesley-cli-canon/tests/fixtures/` and were removed from `test/fixtures/cli-canon/` (which retains only `qw.graphql`). `qw.canon.sha256` contains `81fcf1aa604d9161234cfe4e9e90e575e4ed69b3c770e7f7234785e75da70c5c`, and `qw_canon_fixture_decodes_canonicalizes_and_matches_golden_sha256` passed in both workspace and packaged runs (`H-E-11`, `H-E-12`). `schemas/wesley-cli-canon-v1.schema.json` exists in the repo root and is not in the crate directory.
- **Limits:** The README's "2,433 bytes" canonical byte length was not independently printed by `canon_vectors.rs` (only the domain-separated SHA-256 over those canonical bytes was asserted).

### `H-C-10` — `docs/rust-standard.md` compliance of code touched in `16c6deac`
- **Proposition:** All Rust files touched by `16c6deac` (`xtask/src/main.rs` added lines, `xtask/src/packaged_tests.rs`, `xtask/tests/packaged_tests.rs`) comply with `docs/rust-standard.md`.
- **Asserting source:** Acceptance criterion 3 (`AGENTS.md`, `docs/rust-standard.md`), `evidence/case/pr-1130-body.md#L158`.
- **Assessment:** `SUPPORTED`
- **Basis:** `SOURCE`, `EXECUTED`
- **Evidence:** `H-E-5`, `H-E-8`, `H-E-9`, `repo:xtask/rust-file-limits.toml@16c6deac4f39969464947ffdf28caa962749689a`, `repo:xtask/src/main.rs#L49-L52,L229-L276@16c6deac4f39969464947ffdf28caa962749689a`, `repo:xtask/src/packaged_tests.rs@16c6deac4f39969464947ffdf28caa962749689a`, `repo:xtask/tests/packaged_tests.rs@16c6deac4f39969464947ffdf28caa962749689a`.
- **Reasoning:**
  - Formatting (`cargo fmt --all --check`, `H-E-5`), Clippy (`cargo clippy --locked -p xtask --all-targets -- -D warnings`, `H-E-8`), and file-size/name gate (`cargo run --locked -p xtask -- rust-file-limits`, `H-E-9`) all exited 0.
  - Nonblank, non-comment line counts: `xtask/src/main.rs` = 253 (limit 500), `xtask/src/packaged_tests.rs` = 381 (limit 500; above the 300-line review-required threshold), `xtask/tests/packaged_tests.rs` = 191 (limit 750). `xtask/rust-file-limits.toml` has zero historical ceilings.
  - Non-test production lines in `xtask/src/packaged_tests.rs` (L1–L275) and lines added to `xtask/src/main.rs` contain zero `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `unreachable!`, `dbg!`, `unsafe`, `as` casts, `#[allow]`, `HashMap`, or `process::exit`.
  - Function parameters <= 5 (`run_in_scratch` has 5; `finish_with_cleanup` has 4), zero boolean parameters, function bodies <= 60 logical lines, nesting <= 3.
  - Error messages begin lowercase without trailing periods (rule 9.5), sources are preserved (rule 9.4), and `Drop` is no longer relied on for scratch removal (rule 13).
- **Limits:** Workspace-wide `--all-features` / `--no-default-features` / MSRV Clippy checks were not re-run in this bounded inquiry (reported green in hosted CI `H-E-2`). One misplaced comment was found in `xtask/tests/packaged_tests.rs` (`H-F-1`).

### `H-C-11` — `docs/testing-standard.md` compliance of the four new tests in `16c6deac`
- **Proposition:** The three new unit tests in `xtask/src/packaged_tests.rs` and one new integration test in `xtask/tests/packaged_tests.rs` comply with `docs/testing-standard.md`.
- **Asserting source:** Acceptance criterion 3 (`AGENTS.md`, `docs/testing-standard.md`).
- **Assessment:** `SUPPORTED`
- **Basis:** `SOURCE`, `EXECUTED`
- **Evidence:** `repo:xtask/src/packaged_tests.rs#L376-L468@16c6deac4f39969464947ffdf28caa962749689a`, `repo:xtask/tests/packaged_tests.rs#L5-L8,L87-L88,L138-L174@16c6deac4f39969464947ffdf28caa962749689a`, `H-E-6`, `H-E-7`.
- **Reasoning:** All four tests have behavior-shaped names (rule 3), execute code and assert observable outcomes (rules 1–2), assert error variants and downcast underlying sources (Rust standard §17), run hermetically without ambient network or unverified tools (rules 7–8), declare size class and budget in `xtask/tests/packaged_tests.rs` (rule 9: unit suite `0.00s`, integration suite `2.05s` vs 60s/test budget), and perform no string searches over docs, workflows, or source text.
- **Limits:** Author-time red-first observations for the four new tests (`pr-1130-body.md#L117-L122`) were not re-executed via deliberate mutations in this Holmes inquiry. In `packaged_tests_errors_preserve_their_underlying_source` (L387, L396), the nonexistent paths `/nonexistent-wesley-packaged-tests-path-for-source-check` and `/nonexistent-wesley-packaged-tests-bin` are static root-relative paths rather than children inside a `TempDir`; they perform read-only lookups and do not mutate disk.

### `H-C-12` — Clean textual mergeability against current `sealed_basis.base`
- **Proposition:** Head `16c6deac4f39969464947ffdf28caa962749689a` merges cleanly (textually) with `sealed_basis.base` (`abed40fd3d59ca08682624cb00b3747c11187e1d`, two commits ahead of `39d785a8` via PR #1147).
- **Asserting source:** Case header `sealed_basis` (`packets/holmes.md#L634-L640`).
- **Assessment:** `SUPPORTED`
- **Basis:** `EXECUTED`
- **Evidence:** `git merge-tree --write-tree 16c6deac4f39969464947ffdf28caa962749689a abed40fd3d59ca08682624cb00b3747c11187e1d` exited 0 with merged tree `84d34b40d343ac2e7a0f2c45cb136580fff928f6`.
- **Limits:** Textual merge check only; the merged tree was not compiled or tested.

## Findings

### `H-F-1` — Misplaced comment above `require_tool_in_path` in `xtask/tests/packaged_tests.rs`
- **Related claims / contracts:** `H-C-3`, `H-C-10`; `docs/rust-standard.md` §16.4 (comments explain why / invariants).
- **Status:** `CONFIRMED`
- **Basis:** `SOURCE`
- **Evidence:** `repo:xtask/tests/packaged_tests.rs#L134-L177@16c6deac4f39969464947ffdf28caa962749689a`, `evidence/case/delta-16c6deac.patch#L422-L466`.
- **Impact:** Trigger: contributor reads `xtask/tests/packaged_tests.rs` -> affected audience: contributor maintaining `packaged_tests` integration tests -> consequence: the 4-line comment at L134–L137 (*"The configuration file reaches only the run in the unpacked archive... with them this test cannot fail."*) sits directly above `fn require_tool_in_path` (L138), separated by 38 lines from `a_cargo_configuration_above_the_scratch_directory_does_not_carry_a_build_into_the_next_run` (L176–L199), which it actually documents.
- **Severity / rationale:** `LOW` — minor readability impairment; no behavioral or test-oracle effect.
- **Prevalence:** 1 occurrence in `xtask/tests/packaged_tests.rs`.
- **Origin:** `INTRODUCED` (in `16c6deac`, when `require_tool_in_path`, `require_tools`, and `missing_required_tool_on_path_is_reported_by_name` were inserted between the existing comment and test).
- **Intentionality:** `NO` (inferred from diff placement; comment text still says "this test" and refers to `.cargo/config.toml`).
- **Disclosure:** `UNDISCLOSED` (to repository maintainer / contributors).
- **Disposition:** `FOLLOW_UP` (fails the adverse-consequence rule for `REQUIRED_REPAIR`: violates no binding acceptance gate, causes no named audience to take a wrong action, and causes no loss of integrity, compatibility, or intended use).
- **Decision relevance:** Non-blocking for merge; may be moved back directly above line 176 in a follow-up (e.g., `#1142`) or if another edit touches this file.
- **Next check:** None required for merge.

### `H-F-2` — `docs/ci.md` does not mention scratch-directory cleanup failure (R-1 prose suggestion omitted)
- **Related claims / contracts:** `H-C-2`; Round 3 `R-1` (`evidence/case/prior-round-3-case.md#L551`), `AGENTS.md`.
- **Status:** `CONFIRMED`
- **Basis:** `SOURCE`
- **Evidence:** `repo:docs/ci.md#L97@16c6deac4f39969464947ffdf28caa962749689a`, `repo:CHANGELOG.md#L28@16c6deac4f39969464947ffdf28caa962749689a`, `evidence/case/pr-1130-body.md#L48`, `evidence/case/prior-round-3-case.md#L551`.
- **Impact:** Trigger: contributor reads `docs/ci.md#L97` -> affected audience: contributor running `cargo xtask preflight` -> consequence: `docs/ci.md#L97` does not state that a scratch-directory removal error fails a passing run or prints to `stderr` on a failing run. No false claim is made in `docs/ci.md`, `CHANGELOG.md#L28` records the change, and the PR body (`L48`) does not claim `docs/ci.md` mentions cleanup.
- **Severity / rationale:** `INFORMATIONAL` — no identified adverse consequence; `docs/ci.md` accurately describes the step's primary contract without falsely claiming cleanup errors are ignored.
- **Prevalence:** 1 documentation paragraph (`docs/ci.md#L97`).
- **Origin:** `INTRODUCED` (omission relative to Round 3 `R-1`'s edit suggestion "One line in docs/ci.md; CHANGELOG clause").
- **Intentionality:** `UNKNOWN` (PR body `L48` lists only the R-5 edits for `docs/ci.md` and commit `16c6deac` mentions only `CHANGELOG.md` for R-1/R-4).
- **Disclosure:** `DISCLOSED` (implicitly in commit `16c6deac` and PR body `L48`, which accurately state what `docs/ci.md` changed).
- **Disposition:** `ACCEPTED` (no adverse consequence identified; `INFORMATIONAL` findings cannot be `REQUIRED_REPAIR`).
- **Decision relevance:** None; F-12's binding contract (`docs/rust-standard.md` §13) and acceptance criterion 4 (truthfulness of `docs/ci.md`, `CHANGELOG.md`, and PR body) are both met.
- **Next check:** None required.

## Coverage Limits

- Executed on one macOS host (`darwin 25.6.0`, `rustc`/`cargo` `1.100.1`, `bsdtar 3.5.3`); Linux and Windows behavior at `16c6deac` is `REPORTED` via `evidence/case/pr-1130.json` only.
- Full `cargo xtask preflight`, `cargo test --release --workspace --all-features --locked`, `cargo xtask legacy-preflight`, and MSRV check were not re-executed in this bounded Holmes pass; targeted checks (`fmt`, `clippy -p xtask --all-targets`, `rust-file-limits`, `docs-check`, `xtask` unit and integration `packaged_tests`, `cargo xtask packaged-tests`, and `wesley-cli-canon` workspace tests) were executed and passed.
- Deliberate mutation tests against the four new tests added in `16c6deac` were not executed in this Holmes pass (author-time red demonstrations are `REPORTED`; mutation calibration may be checked separately if commissioned).
- Round 3 follow-up findings (`F-2`, `F-7`, `F-8`, `F-10`, `F-11`, `F-14`, `F-16`) were unchanged by `16c6deac` and remain tracked in `#1136` / `#1142`.

## Suggested Next Checks

- If desired, confirm red-to-green calibration on one or more of the four new `16c6deac` tests (e.g., mutating `finish_with_cleanup` to ignore `close()` errors or mutating `Error::source` to return `None`) via `run_mutant.py` in a dedicated adversarial/testing pass.
- No blocking defect was identified by this Holmes inquiry; leave adjudication to the front office.
