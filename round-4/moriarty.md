<!-- Public copy: machine-local home path redacted; frozen original retained privately in local case store. -->

# Moriarty report — Case wesley-pr1130-r7 (Round 4)

- Role: Moriarty (`plain: true`)
- Target: `flyingrobots/wesley` PR #1130 at head `16c6deac4f39969464947ffdf28caa962749689a`
- Review basis: `DELTA_ANCESTOR` from `fe7807f09dfb15ae34a480688380563884142876` to `16c6deac4f39969464947ffdf28caa962749689a` (merge-base `39d785a8f687e1a4708ec64187b2f83ce5592294`)
- Scope: Round 3 repairs (`F-9`/`R-5`, `F-12`/`R-1`, `F-13`/`R-2`, `F-15`/`R-3`, `F-18`/`R-4`) and touched contracts, tests, and documentation in `16c6deac4f39969464947ffdf28caa962749689a`

## Execution and isolation basis

- Host: local macOS (`darwin 25.6.0`), `rustc 1.100.1 (20ddd0171 2026-11-25) (Homebrew)`, `cargo 1.100.1 (3acc79c0c 2026-11-05) (Homebrew)`.
- Isolation: unsandboxed local execution. Subject worktree `$TMPDIR/…` was verified clean before and after (`git status --short` empty, `HEAD = 16c6deac4f39969464947ffdf28caa962749689a`). All builds, probes, stand-in workspaces, and `git archive` mutant fair copies wrote only inside `$TMPDIR/…` via `CARGO_TARGET_DIR` and `TMPDIR`. No writes were made to `<subject-repo>`, `subject-wt`, or GitHub.
- Network policy: Cargo commands used `--offline` (local Cargo cache) or `--locked` against local workspace/stand-in crates with no network access.
- Sibling separation: no sibling directories (`holmes`, `watson`, `blind_pass`, `checker`, `front`) were read.
- Limits on validity: single macOS host and Cargo 1.100.1 only; Linux, Windows, and MSRV (`1.88`) were not executed.

## Evidence manifest

| ID | Locator / path | SHA-256 / object ID | Notes |
| --- | --- | --- | --- |
| E-1 | `$TMPDIR/…` | `43a3755d0f80c3642a582222b9abd503085de1d6e3ee715ebf56c2d2ec1d3a09` | Supplied PR body snapshot |
| E-2 | `$TMPDIR/…` | `70a91c1c9e8739651da10cd1d83293d727a5e3b0bfb8e7d32f05b81d77641261` | Supplied Round 3 case record |
| E-3 | `$TMPDIR/…` | `6ec1877042643eb609d79897c4e027369bade49536aeabf24228038fe1cd395b` | Supplied delta patch |
| E-4 | `repo:xtask/src/main.rs@16c6deac4f39969464947ffdf28caa962749689a` | commit `16c6deac4f39969464947ffdf28caa962749689a` | `Error::WithSource`, `Display`, `Error::source`, `main()`, `run_command` |
| E-5 | `repo:xtask/src/packaged_tests.rs@16c6deac4f39969464947ffdf28caa962749689a` | commit `16c6deac4f39969464947ffdf28caa962749689a` | Gate implementation and 9 unit tests |
| E-6 | `repo:xtask/tests/packaged_tests.rs@16c6deac4f39969464947ffdf28caa962749689a` | commit `16c6deac4f39969464947ffdf28caa962749689a` | Tool checks and 4 integration tests |
| E-7 | `repo:docs/ci.md@16c6deac4f39969464947ffdf28caa962749689a`, `repo:CHANGELOG.md@16c6deac4f39969464947ffdf28caa962749689a`, `repo:docs/rust-standard.md@16c6deac4f39969464947ffdf28caa962749689a`, `repo:docs/testing-standard.md@16c6deac4f39969464947ffdf28caa962749689a`, `repo:xtask/src/preflight.rs@16c6deac4f39969464947ffdf28caa962749689a`, `repo:Cargo.toml@16c6deac4f39969464947ffdf28caa962749689a`, `repo:xtask/Cargo.toml@16c6deac4f39969464947ffdf28caa962749689a`, `repo:crates/wesley-cli-canon/Cargo.toml@16c6deac4f39969464947ffdf28caa962749689a`, `repo:crates/wesley-cli-canon/README.md@16c6deac4f39969464947ffdf28caa962749689a` | commit `16c6deac4f39969464947ffdf28caa962749689a` | Contracts, standards, manifests, docs |
| E-8 | `$TMPDIR/…` | `18713e42146b0acfe212ecd2e3f2a9a2c3e44e48aaf3aca6b673b873a5e5970b` | Live probe script (P1, P2, P3) |
| E-9 | `$TMPDIR/…` | `49fe57983dd26feddcda48c27b31d6d18fc78c9911181c006d5055b22bdee480` | Captured output of P1, P2, P3 |
| E-10 | `$TMPDIR/…` | `a84ce984ba815109bf4d4eead8663952028ec74cd0a98e53c397d8b5f60d177c` | Fair-copy mutant runner |
| E-11 | `$TMPDIR/…` | see per-attempt table below | Mutant diffs, results, and stdout/stderr |

## Baseline checks executed at `16c6deac`

All executed in `$TMPDIR/…` with `CARGO_TARGET_DIR=$TMPDIR/…`:

1. `cargo test -p xtask --locked packaged_tests -- --nocapture`: exit 0, 9 unit tests in `xtask/src/packaged_tests.rs` passed (`0.00s`).
2. `cargo test -p xtask --test packaged_tests --locked -- --nocapture`: exit 0, 4 integration tests in `xtask/tests/packaged_tests.rs` passed (`2.55s`).
3. `cargo clippy -p xtask --all-targets --locked -- -D warnings`: exit 0, 0 warnings.
4. `cargo fmt --all --check`: exit 0.
5. `cargo run --locked -p xtask -- rust-file-limits`: exit 0 (`xtask: checked 195 Rust source files`).
6. `cargo run --locked -p xtask -- packaged-tests`: exit 0; final line `xtask: packaged wesley-cli-canon-0.4.0-alpha.2: 17 tests passed from the unpacked archive`; printed expected warning `warning: ignoring test \`repository_schema\` as \`tests/repository_schema.rs\` is not included in the published package`.

## Attempts

### M-A-1 — `Error::WithSource` source chaining, `main()` formatting, and exit code (`F-18`/`R-4`)

- **Hypothesis**: At least one I/O or JSON error site in `xtask/src/packaged_tests.rs` still stringifies its error into `Error::Usage`, drops `source()`, or returns `EXIT_USAGE` (`2`) instead of `EXIT_FAILURE` (`1`).
- **Attacked contract**: `docs/rust-standard.md` §9.4 ("Preserve sources. Never stringify an error early"); Round 3 `R-4`; `xtask/src/main.rs` exit-code contract (`EXIT_FAILURE = 1` vs `EXIT_USAGE = 2`).
- **Method / setup / inputs / oracle / control**:
  - Source audit of every `Error::` construction in `repo:xtask/src/packaged_tests.rs@16c6deac4f39969464947ffdf28caa962749689a` and `Error::WithSource` implementation in `repo:xtask/src/main.rs#L49-L52,L226-L277@16c6deac4f39969464947ffdf28caa962749689a`.
  - Live probes against the compiled `xtask` binary on a zero-dependency stand-in workspace (`probes/run_probes.py`):
    - `P1a`: empty `PATH` (missing `cargo` at `cargo metadata` -> `captured`).
    - `P1b`: `PATH` containing symlinks to `cargo` and `rustc` only, omitting `tar` (missing `tar` at unpack -> `captured`).
    - `P1c`: `TMPDIR` set to nonexistent directory (`tempfile::tempdir()`).
    - `P1e`: `cargo` shim printing `NOT JSON AT ALL` for `cargo metadata` (`parse_workspace_metadata`).
  - Oracle: exit code must be `1` (`EXIT_FAILURE`), stderr must begin with `xtask: <context>: <underlying cause>` and must not print `Run \`cargo xtask --help\` for usage.`.
- **Outcome**: `NOT_REPRODUCED`.
  - All 5 previously stringified sites (`L51-52`, `L79-80`, `L189-190`, `L225-226`, `L240-241`) plus the new scratch-removal site (`L201-207`) use `Error::with_source`. `impl std::error::Error for Error` returns `Some(source.as_ref())` for `Error::WithSource`.
  - Live results (`probe_results.txt`):
    - `P1a`: exit `1`, stderr `xtask: failed to spawn \`cargo metadata --format-version 1 --no-deps --locked\`: No such file or directory (os error 2)`.
    - `P1b`: exit `1`, stderr `xtask: failed to spawn \`tar -xzf wesley-cli-canon-0.0.0.crate -C <scratch directory>\`: No such file or directory (os error 2)`.
    - `P1c`: exit `1`, stderr `xtask: failed to create a scratch directory: No such file or directory (os error 2) at path "..."`.
    - `P1e`: exit `1`, stderr ``xtask: `cargo metadata --format-version 1 --no-deps --locked` did not print JSON: expected value at line 1 column 1``.
  - `preflight::run()` propagates `packaged_tests::run()?` directly to `main()`.
- **Finding IDs**: none (see `M-A-2` for the pre-existing `run_command` helper in `main.rs`).
- **Artifacts**: `E-8`, `E-9`.
- **Limits**: `fs::create_dir_all` (`L79-80`) was verified by source inspection only; `require_outside_workspace` canonicalize error was verified by unit test and source inspection.

### M-A-2 — Pre-existing `run_command` spawn path reachable from `run_packaged_tests`

- **Hypothesis**: `run_packaged_tests` still reaches a stringified `Error::Usage` spawn error via `crate::run_command("cargo", &["package", ...])` (`xtask/src/packaged_tests.rs:35` -> `xtask/src/main.rs:157-161`), returning exit code `2` (`EXIT_USAGE`) with usage text and `source() == None`. Also check `parent_of` (`L152`) for discarded error sources.
- **Attacked contract**: `docs/rust-standard.md` §9.4; `xtask` exit-code contract (`EXIT_FAILURE` vs `EXIT_USAGE`).
- **Method / setup / inputs / oracle / control**:
  - `P1d` (fixed command using `/bin/rm -f`): stand-in workspace with a `cargo` shim on `PATH` that deletes itself during `cargo metadata` and `exec`s real `cargo metadata`, so `cargo metadata` succeeds and the immediately following `run_command("cargo", &["package", ...])` fails to spawn `cargo`.
  - Source inspection of `repo:xtask/src/main.rs#L150-L171@16c6deac4f39969464947ffdf28caa962749689a` and `repo:xtask/src/packaged_tests.rs#L35,L148-L159@16c6deac4f39969464947ffdf28caa962749689a`.
- **Outcome**: `CONFIRMED_FINDING`.
  - `P1d` exited `2` (`EXIT_USAGE`), stderr:
    ```text
    failed to spawn `cargo package -p wesley-cli-canon --locked --offline --allow-dirty`: No such file or directory (os error 2)
    Run `cargo xtask --help` for usage.
    ```
  - Source inspection also confirms `parent_of` (`L152`) calls `.strip_prefix(&self.root).ok()`, discarding `std::path::StripPrefixError` (a `std::error::Error` carrying only `"prefix not found"`) before returning `Error::Usage(...)`.
- **Finding IDs**: `M-F-3`.
- **Artifacts**: inline Python run for `P1d` (after initial `P1d` in `run_probes.py` failed to locate `rm` on stripped `PATH` and returned exit `99` from the shim; see Faulty-probe corrections).
- **Limits**: Triggering `run_command`'s spawn error requires `cargo` to disappear or become unexecutable between `read_workspace()` and `run_command()`, and `run_command` is pre-existing shared code outside R-4's stated scope ("Other xtask modules are not changed").

### M-A-3 — `close_scratch` / `finish_with_cleanup` early-return and live removal failure (`F-12`/`R-1`)

- **Hypothesis**: Either (a) an early `?` return in `run_packaged_tests` drops `scratch` without calling `close_scratch`, or (b) a real `TempDir::close()` failure on a passing run is swallowed, or (c) a real `TempDir::close()` failure on a failing run overwrites the original test failure error or omits the scratch path on stderr.
- **Attacked contract**: `docs/rust-standard.md` §13 ("`Drop` is not relied on for anything that can fail"); Round 3 `R-1`.
- **Method / setup / inputs / oracle / control**:
  - Control-flow audit of `run_packaged_tests` (`L32-L61`), `run_in_scratch` (`L63-L111`), `close_scratch` (`L113-L116`), and `finish_with_cleanup` (`L193-L218`).
  - Live probes on compiled `xtask` (`probes/run_probes.py`):
    - `P2a` (passing run + removal failure): stand-in crate test creates `<CARGO_TARGET_DIR>/locked_subdir/pinned.txt`, runs `chmod 0555` on `locked_subdir`, and passes (`1 passed`). Oracle: `xtask` exits `1` (not `0`), stderr names the exact scratch path and `Permission denied`.
    - `P2b` (failing run + removal failure): same `chmod 0555` setup followed by `panic!("deliberate test failure")`. Oracle: `xtask` exits `1`, stderr prints BOTH `xtask: failed to remove scratch directory <path>: Permission denied ...` AND `xtask: \`cargo test ...\` failed with exit code 101` (preserving original `CommandFailed`).
  - Cleanup: `finally` block restored `0700`/`0600` permissions and removed temporary probe directories.
- **Outcome**: `NOT_REPRODUCED`.
  - Control-flow audit: zero `?` operators exist between `let scratch = tempfile::tempdir()...?;` (`L51-52`) and `close_scratch(scratch, outcome)` (`L60`). All fallible steps after creation live inside `run_in_scratch(...)`, whose `Result` is passed directly to `close_scratch`.
  - `P2a`: exit `1`; stderr ended with `xtask: failed to remove scratch directory $TMPDIR/… Permission denied (os error 13) at path "$TMPDIR/…"`. (Note: stdout printed `xtask: packaged wesley-cli-canon-0.0.0: 1 tests passed from the unpacked archive` before `close_scratch` ran.)
  - `P2b`: exit `1`; stderr ended with both:
    ```text
    xtask: failed to remove scratch directory $TMPDIR/… Permission denied (os error 13) at path "$TMPDIR/…"
    xtask: `cargo test --locked --offline (in the unpacked wesley-cli-canon-0.0.0)` failed with exit code 101
    ```
- **Finding IDs**: none.
- **Artifacts**: `E-8`, `E-9`.
- **Limits**: Tested Unix `EACCES` via `chmod 0555`; Windows open-handle removal errors and `SIGINT` interruption (tracked separately in `#1142` / `F-7`) were not tested.

### M-A-4 — `xtask/tests/packaged_tests.rs` tool-presence check (`F-13`/`R-2`)

- **Hypothesis**: `require_tools()` / `require_tool_in_path()` fails to detect missing or broken `cargo`/`tar` on `PATH` before spawning `xtask`, or fails without naming the tool.
- **Attacked contract**: `docs/testing-standard.md` rule 8 ("No dependence on a tool the harness did not verify is present"); Round 3 `R-2`.
- **Method / setup / inputs / oracle / control**:
  - Executed the compiled `xtask` integration test binary (`packaged_tests-598dbf3bf9936d18`) directly (`probes/run_probes.py`):
    - `P3a`: `PATH` containing only a symlink to `cargo` (omitting `tar`), running `a_file_beside_the_scratch_directory_does_not_stand_in_for_a_workspace_file`.
    - `P3b`: `PATH` containing a symlink to `cargo` plus a fake `tar` script exiting `1`.
  - Oracle: test fails immediately in `require_tools()` (`xtask/tests/packaged_tests.rs:159`), naming `tar`, without spawning `xtask`.
- **Outcome**: `NOT_REPRODUCED`.
  - `P3a`: exit `101` in `0.01s`; panicked at `xtask/tests/packaged_tests.rs:159:13` with ``required tool `tar` is not available on PATH: No such file or directory (os error 2)``.
  - `P3b`: exit `101` in `0.22s`; panicked at `xtask/tests/packaged_tests.rs:159:13` with ``required tool `tar` failed `tar --version` (exit Some(1))``.
- **Finding IDs**: none.
- **Artifacts**: `E-8`, `E-9`.
- **Limits**: `cargo` missing on `PATH` was verified through `missing_required_tool_on_path_is_reported_by_name` and mutant `M4` (`M-A-5`); Windows `PATHEXT` / `PATH` resolution was not tested.

### M-A-5 — Mutant calibration of the three new Round 3 test contracts

- **Hypothesis**: Any of the three new test contracts added in `16c6deac` passes vacuously when its guarded behavior is broken.
- **Attacked contract**: `docs/testing-standard.md` rule 4 ("Every assertion must be shown able to fail").
- **Method / setup / inputs / oracle / control**:
  - Exported `git archive` fair copies of `16c6deac4f39969464947ffdf28caa962749689a` via `probes/run_mutants.py` and ran targeted `cargo test -p xtask --locked --offline`:
    1. `packaged-tests-swallows-close-error-in-finish` (patch SHA-256 `13c28253c6d73941c4b3b517c8cb3e9d12f8c26e8cb2225c5d6071331ffeb7d2`): change `(Ok(()), Err(source)) => ...` in `finish_with_cleanup` to `(Ok(()), Err(_source)) => Ok(())`.
    2. `packaged-tests-stringifies-json-source` (patch SHA-256 `c8d95021288d24cc04f64efe6f8aeba61668233b274634119afc6f0c7ba416cb`): change `parse_workspace_metadata` back to `Error::Usage(format!(...))`.
    3. `packaged-tests-tool-check-ignores-path-override` (patch SHA-256 `2c2ccb2ed447d173f0bdc8858a643c0469b030cb9abac9e8e423282f83774e70`): replace `if let Some(path) = path_env { command.env("PATH", path); }` in `require_tool_in_path` with `let _ = path_env;`.
  - Oracle: each mutant must fail with the exact diagnostic assertion naming the broken contract.
- **Outcome**: `NOT_REPRODUCED` (all 3 mutants **KILLED** for `expected_red`).
  - `packaged-tests-swallows-close-error-in-finish`: exit `101`; `passing_run_reports_scratch_removal_failure_with_path_and_source` failed with `expected removal failure to be returned: ()`.
  - `packaged-tests-stringifies-json-source`: exit `101`; `packaged_tests_errors_preserve_their_underlying_source` failed with `expected serde_json::Error source, got Usage("`cargo metadata` did not print JSON: expected ident at line 1 column 2")`.
  - `packaged-tests-tool-check-ignores-path-override`: exit `101`; `missing_required_tool_on_path_is_reported_by_name` failed with `expected an error naming \`cargo\` when absent from PATH, got Ok(())`.
- **Finding IDs**: none.
- **Artifacts**: `E-10`, `$TMPDIR/…`.
- **Limits**: Finite set of 3 targeted faults; does not prove absence of surviving mutants elsewhere (see `M-A-6`).

### M-A-6 — Mutant probes of wiring between `close_scratch` / `tempfile::tempdir()` and the test suite

- **Hypothesis**: Mutating `close_scratch` to drop `TempDir` instead of calling `scratch.close()`, or stringifying `tempfile::tempdir()`'s error back to `Error::Usage`, survives all 9 unit tests and all 4 integration tests.
- **Attacked contract**: Test coverage of `R-1` (`close_scratch` wiring) and `R-4` (`tempfile::tempdir()` error site).
- **Method / setup / inputs / oracle / control**:
  - Exported `git archive` fair copies of `16c6deac4f39969464947ffdf28caa962749689a` and ran both `--bin xtask packaged_tests` (9 unit tests) and `--test packaged_tests` (4 integration tests):
    1. `packaged-tests-drops-scratch-without-close` (patch SHA-256 `d68389590ece3d23c8e948a0f42d5636fa39821ef56d0bbeb10364ee0e85aafc`): mutate `close_scratch` to `drop(scratch); finish_with_cleanup(&path, outcome, || Ok(()), &mut std::io::stderr())`.
    2. `packaged-tests-tempdir-error-stringified` (clean isolated run in `mutant-target-m5`, patch SHA-256 `b795bd7a92885a048a2297df5b2fc6184808b6e4e0d6a4f836d15f5fad99b4b1`): mutate `tempfile::tempdir()` error mapping (`L51-52`) back to `Error::Usage(format!(...))`.
- **Outcome**: `CONFIRMED_FINDING` (both mutants **SURVIVED**).
  - `packaged-tests-drops-scratch-without-close`: unit exit `0` (9/9 passed), integration exit `0` (4/4 passed).
  - `packaged-tests-tempdir-error-stringified` (clean run): unit exit `0` (9/9 passed), integration exit `0` (4/4 passed).
- **Finding IDs**: `M-F-4` (coverage note; production code itself is verified compliant by `M-A-1` and `M-A-3`).
- **Artifacts**: `$TMPDIR/…`, `$TMPDIR/…`.
- **Limits**: Initial run of `packaged-tests-tempdir-error-stringified` was contaminated by a shared `CARGO_TARGET_DIR` (see Faulty-probe corrections); verdict relies solely on the clean isolated run.

### M-A-7 — Binding Rust and Testing Standards audit on files changed in `16c6deac`

- **Hypothesis**: Changes in `16c6deac` introduce a violation of `docs/rust-standard.md` (§3.1, §6.1, §6.2, §9.1, §13) or a code-hygiene/readability defect in `xtask/src/main.rs`, `xtask/src/packaged_tests.rs`, or `xtask/tests/packaged_tests.rs`.
- **Attacked contract**: `docs/rust-standard.md` (§3.1, §6.1, §6.2, §9.1, §13), `docs/testing-standard.md` (rule 18).
- **Method / setup / inputs / oracle / control**:
  - Ran `cargo clippy -p xtask --all-targets --locked -- -D warnings`, `cargo fmt --all --check`, `cargo xtask rust-file-limits`, plus extra diagnostic `cargo clippy -p xtask --all-targets --locked -- -W clippy::pedantic -W clippy::nursery -W clippy::unwrap_used -W clippy::expect_used -W clippy::panic`.
  - Counted physical and nonblank/non-comment lines and inspected every function and comment in the three touched Rust files.
- **Outcome**: `CONFIRMED_FINDING` (one comment-placement defect in `xtask/tests/packaged_tests.rs`; zero violations of binding Rust standards §3.1, §6.1, §6.2, §9.1, §13).
  - Line counts (total / nonblank-noncomment): `xtask/src/main.rs` 277 / 253 (<= 500); `xtask/src/packaged_tests.rs` 469 / 381 (above 300 review threshold, <= 500 max); `xtask/tests/packaged_tests.rs` 240 / 191 (<= 750 test max).
  - Function limits (§6.2): `run_in_scratch` has 5 parameters (at limit 5), 0 boolean parameters, ~38 logical lines (<= 60); `finish_with_cleanup` has 4 parameters; `require_tool_in_path` has 2 parameters.
  - Non-test `unwrap`/`expect`/`panic!` (§9.1): 0 in `xtask/src/packaged_tests.rs` and `xtask/src/main.rs`. All `unwrap`/`unwrap_err`/`expect_err`/`panic!` calls introduced in `16c6deac` are inside `#[cfg(test)] mod tests` or `xtask/tests/packaged_tests.rs`, which §9.1 allows ("forbidden outside tests").
  - Detached comment found at `repo:xtask/tests/packaged_tests.rs#L133-L138@16c6deac4f39969464947ffdf28caa962749689a`: the 4-line comment explaining why `a_cargo_configuration_above_the_scratch_directory_does_not_carry_a_build_into_the_next_run` uses a config file rather than environment variables now sits immediately above `fn require_tool_in_path`, separated from its test (`L177`) by 39 lines of tool-check code and `missing_required_tool_on_path_is_reported_by_name`.
- **Finding IDs**: `M-F-1`.
- **Artifacts**: `E-4`, `E-5`, `E-6`, `E-7`.
- **Limits**: Extra `clippy::pedantic`/`nursery` warnings were inspected only for touched files (`xtask/src/main.rs`, `xtask/src/packaged_tests.rs`, `xtask/tests/packaged_tests.rs`); non-test code added in `16c6deac` triggered zero `pedantic`, `unwrap_used`, `expect_used`, or `panic` warnings.

### M-A-8 — Documentation, changelog, and PR body claim audit (`F-9`/`R-5`, `F-15`/`R-3`, `R-1`)

- **Hypothesis**: A claim in `docs/ci.md` L97, `CHANGELOG.md`, or `pr-1130-body.md` remains overstated, contradictory, or mismatched with head `16c6deac4f39969464947ffdf28caa962749689a`, or an expected documentation update from Round 3 is missing.
- **Attacked contract**: Acceptance criterion 4 ("Claims in the PR body, CHANGELOG.md, docs/ci.md and the crate README are true of the head"); `AGENTS.md` documentation rule; Round 3 `R-1`, `R-3`, `R-5`.
- **Method / setup / inputs / oracle / control**:
  - Clause-by-clause comparison of `repo:docs/ci.md#L97@16c6deac4f39969464947ffdf28caa962749689a`, `repo:CHANGELOG.md#L28,L104@16c6deac4f39969464947ffdf28caa962749689a`, and `pr-1130-body.md` against `git log`, `xtask/src/packaged_tests.rs`, `xtask/tests/packaged_tests.rs`, and live `cargo xtask packaged-tests` output.
  - Verified unpack-depth arithmetic: `crates/wesley-cli-canon/Cargo.toml` -> `parent_of` = `crates` (depth 1) -> `unpack_into` = `<scratch>/workspace/crates` -> unpacked crate at `<scratch>/workspace/crates/wesley-cli-canon-0.4.0-alpha.2`, so `../../../` from `src/lib.rs` or `tests/*.rs` lands at `<scratch>/workspace` (empty except `crates/`).
- **Outcome**: `CONFIRMED_FINDING` (one omission in `docs/ci.md` L97 relative to Round 3 `R-1`; zero false or overstated claims found).
  - Every claim written in `docs/ci.md` L97 matches the code: narrowed to "targets plain `cargo test` builds" and "a path that stays in the workspace", explicitly states "A relative path that climbs above the workspace root or an absolute path is not caught by this layout", and says "when no test passed".
  - Every commit hash (`16c6deac`, `a43f3e03`, `39d785a8`, `bcaf2735`), test count (9 unit tests, 4 integration tests), and repair summary in `pr-1130-body.md` matches the checked-out head `16c6deac`.
  - Omission: Round 3 `R-1` specified "One line in docs/ci.md; CHANGELOG clause" for explicit `TempDir::close()` error reporting. `CHANGELOG.md` L28 includes the clause, but `docs/ci.md` L97 does not mention scratch-directory removal failures failing a passing run or printing to stderr on a failing run.
- **Finding IDs**: `M-F-2`.
- **Artifacts**: `E-1`, `E-2`, `E-3`, `E-7`.
- **Limits**: `pr-1130-body.md` Table 1 cold/hosted timings (`26.0 s`, `30.4 s`, `233 s`) and `#1114` trial-merge note at `7dab12f6` are explicitly dated to earlier commits and were not re-measured.

## Findings

### M-F-1 — Detached explanatory comment above `require_tool_in_path` in `xtask/tests/packaged_tests.rs`

- **Related claims / contracts**: `docs/testing-standard.md` rule 18 ("Test code is production code"); `docs/rust-standard.md` §16.4 (comments explain why/invariants).
- **Status**: `CONFIRMED`
- **Basis**: `SOURCE`
- **Evidence**: `repo:xtask/tests/packaged_tests.rs#L133-L138,L176-L199@16c6deac4f39969464947ffdf28caa962749689a`; `delta-16c6deac.patch#L425-L468`.
- **Impact**: A contributor reading `xtask/tests/packaged_tests.rs` -> encounters a 4-line comment about Cargo configuration files and `cargo package` verification builds attached directly above `fn require_tool_in_path` -> minor confusion when maintaining either `require_tool_in_path` or `a_cargo_configuration_above_the_scratch_directory_does_not_carry_a_build_into_the_next_run` (39 lines lower, now uncommented).
- **Severity / rationale**: `LOW` — purely a comment-placement error; zero runtime or test-behavior effect.
- **Prevalence**: Always visible to any reader of `xtask/tests/packaged_tests.rs`.
- **Origin**: `INTRODUCED` (introduced by `16c6deac4f39969464947ffdf28caa962749689a`).
- **Intentionality**: `NO` (inadvertent insertion point).
- **Disclosure**: `UNDISCLOSED` to all audiences.
- **Disposition**: `FOLLOW_UP` (does not violate a binding contract or cause a wrong user action under the adverse-consequence rule; trivial 4-line move if another commit lands).
- **Decision relevance**: Does not prevent scoped READY.
- **Next check**: None required unless another edit is made to `xtask/tests/packaged_tests.rs`.

### M-F-2 — `docs/ci.md` L97 omits scratch-directory cleanup failure behavior requested by Round 3 `R-1`

- **Related claims / contracts**: Round 3 `R-1` (`prior-round-3-case.md#L552`: "One line in docs/ci.md; CHANGELOG clause"); `AGENTS.md` ("When behavior changes, change the page that describes it in the same pull request").
- **Status**: `CONFIRMED`
- **Basis**: `SOURCE`, `EXECUTED` (`M-A-3` `P2a`/`P2b`).
- **Evidence**: `repo:docs/ci.md#L97@16c6deac4f39969464947ffdf28caa962749689a`, `repo:CHANGELOG.md#L28@16c6deac4f39969464947ffdf28caa962749689a`, `prior-round-3-case.md#L550-L560`.
- **Impact**: A contributor reading `docs/ci.md` L97 -> is not told in advance that a scratch-directory removal error fails a passing `packaged-tests` run (or prints the retained scratch path to stderr on a failing run) -> mild surprise if cleanup fails, mitigated because stderr itself prints the exact error and path (`xtask: failed to remove scratch directory <path>: <os error>`). No statement in `docs/ci.md` L97 is false or contradicted.
- **Severity / rationale**: `LOW` — documentation omission only; stderr diagnostics are self-explanatory and `CHANGELOG.md` L28 records the change.
- **Prevalence**: Only relevant if scratch-directory removal fails or a reader audits `docs/ci.md` against `R-1`.
- **Origin**: `INTRODUCED` (omitted when applying `R-1` in `16c6deac4f39969464947ffdf28caa962749689a`).
- **Intentionality**: `UNKNOWN`.
- **Disclosure**: `DISCLOSED` in `CHANGELOG.md` L28 and `pr-1130-body.md` L44; `UNDISCLOSED` in `docs/ci.md` L97.
- **Disposition**: `FOLLOW_UP` (front office to adjudicate whether `R-1`'s `"One line in docs/ci.md"` is a required obligation or satisfied by `CHANGELOG.md` + `docs/ci.md` having no false claim).
- **Decision relevance**: Depends on whether front office treats `R-1`'s `docs/ci.md` sentence as binding for acceptance criterion 5; `docs/ci.md` L97 contains no false claim.
- **Next check**: Front-office adjudication of `R-1` completeness.

### M-F-3 — Pre-existing `crate::run_command` called by `run_packaged_tests` still stringifies spawn errors into `Error::Usage` (exit 2)

- **Related claims / contracts**: `docs/rust-standard.md` §9.4; Round 3 `F-18`/`R-4` (note: `R-4` explicitly scoped changes to the five sites in `xtask/src/packaged_tests.rs` and stated "Other xtask modules are not changed").
- **Status**: `CONFIRMED`
- **Basis**: `SOURCE`, `EXECUTED` (`M-A-2` `P1d`).
- **Evidence**: `repo:xtask/src/packaged_tests.rs#L35,L152@16c6deac4f39969464947ffdf28caa962749689a`; `repo:xtask/src/main.rs#L150-L171@16c6deac4f39969464947ffdf28caa962749689a`; `P1d` output (`exit: 2`, `Run \`cargo xtask --help\` for usage.`).
- **Impact**: If `cargo` fails to spawn at `run_command("cargo", &["package", ...])` after already succeeding at `cargo metadata` -> `xtask packaged-tests` -> exits `2` (`EXIT_USAGE`) with usage banner and loses the `io::Error` source instead of exiting `1` (`EXIT_FAILURE`) via `Error::WithSource`. (Separately, `parent_of` at `L152` discards `StripPrefixError` via `.ok()`.)
- **Severity / rationale**: `LOW` — requires `cargo` to vanish or lose execute permission mid-run between two consecutive `cargo` invocations, and `run_command` is pre-existing shared `xtask` debt explicitly left out of `R-4`.
- **Prevalence**: Rare race/environment perturbation; cannot trigger from a missing `cargo` at startup because `read_workspace()` invokes `cargo` first via `captured()` (`Error::WithSource`, exit `1`).
- **Origin**: `PRE_EXISTING` (`run_command_with_label` in `xtask/src/main.rs`; `parent_of` in `9d739797`).
- **Intentionality**: `YES` with respect to scoping (Round 3 `R-4` intentionally kept other `xtask` modules unchanged).
- **Disclosure**: `DISCLOSED` as pre-existing `xtask` debt in Round 3 `F-18` / `R-4`.
- **Disposition**: `FOLLOW_UP` (consistent with Round 3 `RUL-5`).
- **Decision relevance**: Does not prevent scoped READY under Round 3 `RUL-5` / `R-4` scope.
- **Next check**: Track under workspace-wide `xtask` error cleanup if/when other `xtask` modules adopt `Error::WithSource`.

### M-F-4 — Bounded test-coverage note: two mutants (`close_scratch` wiring and `tempfile::tempdir()` error site) survive unit and integration suites

- **Related claims / contracts**: Round 3 `R-1` (requested unit tests on the pure decision function `finish_with_cleanup`), Round 3 `R-4` (requested a unit test asserting `source()` reachability); `docs/testing-standard.md` rule 4.
- **Status**: `CONFIRMED`
- **Basis**: `EXECUTED` (`M-A-6`), `SOURCE`.
- **Evidence**:
  - `packaged-tests-drops-scratch-without-close` (patch SHA-256 `d68389590ece3d23c8e948a0f42d5636fa39821ef56d0bbeb10364ee0e85aafc`): 9/9 unit tests and 4/4 integration tests passed.
  - `packaged-tests-tempdir-error-stringified` (clean isolated run, patch SHA-256 `b795bd7a92885a048a2297df5b2fc6184808b6e4e0d6a4f836d15f5fad99b4b1`): 9/9 unit tests and 4/4 integration tests passed.
- **Impact**: A future refactor that accidentally drops `TempDir` inside `close_scratch` (while leaving `finish_with_cleanup` intact) or reverts `tempfile::tempdir()` / `fs::create_dir_all` (`L51-52`, `L79-80`) to `Error::Usage` -> automated `xtask` test suite -> would not fail CI. Current production code at `16c6deac` behaves correctly on both paths, verified live in `M-A-1` (`P1c`) and `M-A-3` (`P2a`, `P2b`).
- **Severity / rationale**: `INFORMATIONAL` — no current product defect; the tests satisfy the specifications in Round 3 `R-1` and `R-4`.
- **Prevalence**: N/A (coverage boundary, not a runtime failure at `16c6deac`).
- **Origin**: `INTRODUCED` (test design in `16c6deac`, following `R-1` and `R-4`).
- **Intentionality**: `YES` for `finish_with_cleanup` (explicitly requested as pure-function unit tests by `R-1`); `UNKNOWN` for testing 3 of 5 sites in `packaged_tests_errors_preserve_their_underlying_source`.
- **Disclosure**: `UNDISCLOSED` (PR body lists the 9 unit tests accurately without claiming every call site is individually mutated).
- **Disposition**: `ACCEPTED` (coverage note, no adverse consequence at `16c6deac`; analogous to Round 3 `RUL-4`).
- **Decision relevance**: Does not prevent scoped READY.
- **Next check**: Optional future hardening under `#1142` if real-`TempDir` cleanup or `TMPDIR`-failure integration tests are added.

## Faulty-probe corrections

1. **Initial `P1d` in `probes/run_probes.py`**: The self-deleting `cargo` shim invoked `rm -f` while `PATH` contained only the shim directory (omitting `/bin`), so `rm` failed to run, the shim remained on disk, and the subsequent `cargo package` invocation ran the shim's `exit 99` fallback instead of failing to spawn. Corrected by running a standalone Python probe using `/bin/rm -f`, which deleted the shim and produced the true `run_command` spawn error (`exit: 2`, usage banner). Original `probe_results.txt` retained unaltered.
2. **Initial `packaged-tests-tempdir-error-stringified` in `probes/run_mutants.py`**: All 5 mutants in `run_mutants.py` shared `CARGO_TARGET_DIR=$TMPDIR/…`. Because `git archive` assigns every extracted file the commit timestamp, Mutant 4 (`packaged-tests-tool-check-ignores-path-override`) left a newer compiled `tests/packaged_tests.rs` binary in `mutant-target`, and Mutant 5 (which did not modify `xtask/tests/packaged_tests.rs`) reused that stale binary and spuriously failed `missing_required_tool_on_path_is_reported_by_name`. Inspecting `also_stdout.txt` caught the mismatch against `expected_red`. Corrected by re-running Mutant 5 in a fresh isolated target directory (`mutant-target-m5`, saved under `mutants/packaged-tests-tempdir-error-stringified-clean/`), where all 9 unit tests and all 4 integration tests passed. Original contaminated artifacts retained under `mutants/packaged-tests-tempdir-error-stringified/` and excluded from verdict.

## Limits and untried vectors

- Full `cargo xtask preflight` and `cargo xtask legacy-preflight` were not re-run in this Moriarty session (targeted `xtask` unit/integration tests, `clippy`, `fmt`, `rust-file-limits`, and `cargo xtask packaged-tests` were run).
- Platform matrix: executed only on macOS (`darwin 25.6.0`) with Rust `1.100.1`; Linux, Windows (including Windows `PATH`/`PATHEXT` handling in `require_tool_in_path` and Windows open-handle `TempDir::close()` failure), and MSRV `1.88` were not tested.
- `fs::create_dir_all(&unpack_into)` (`xtask/src/packaged_tests.rs:79-80`) error preservation was verified by source inspection, not live fault injection.
- Pre-existing follow-ups tracked in `#1136` and `#1142` (`F-2`, `F-7`, `F-8`, `F-10`, `F-11`, `F-14`, `F-16`) were out of scope for this delta attack and were not re-tested.
