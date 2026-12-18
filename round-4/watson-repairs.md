<!-- Public copy: machine-local home path redacted; frozen original retained privately in local case store. -->

# Watson Recall — Repairs and Probe Triage (Case `wesley-pr1130-r7`)

## 1. Recall Header

- **Case ID:** `wesley-pr1130-r7` (Round 4 of `github:flyingrobots/wesley/pull/1130`)
- **Role / Phase:** Watson — Recall (continuation of the same agent context that authored `$TMPDIR/…`)
- **Frozen first deposition:** `$TMPDIR/…` (preserved unchanged)
- **Sealed target head:** `16c6deac4f39969464947ffdf28caa962749689a`
- **Voice:** `plain: true` (literal facts only)
- **Prior exposure / inputs read for recall:**
  - `$TMPDIR/…`
  - `$TMPDIR/…`
  - `$TMPDIR/…`
  - `$TMPDIR/…`
  - `$TMPDIR/…`
  - Subject worktree files at `16c6deac4f39969464947ffdf28caa962749689a` inspected during first deposition (`docs/ci.md`, `CHANGELOG.md`, `crates/wesley-cli-canon/README.md`, `xtask/src/main.rs`, `xtask/src/packaged_tests.rs`, `xtask/tests/packaged_tests.rs`, `docs/rust-standard.md`, `docs/testing-standard.md`).

---

## 2. Audience & Adverse-Consequence Audit (`F-19`..`F-23`)

Per `references/records.md`, a finding can be `REQUIRED_REPAIR` only when its status is `CONFIRMED` and its impact chain names at least one of:
- **(a)** a violation of a recorded contract or acceptance criterion;
- **(b)** a named audience that would take a wrong action because of it; or
- **(c)** a loss of integrity, security, compatibility, or essential intended use.

An `INFORMATIONAL` finding has no identified adverse consequence and cannot be `REQUIRED_REPAIR`.

### Per-finding check against (a), (b), (c)

| Finding | Local IDs | Severity / Status | (a) Contract / acceptance violated? | (b) Named audience taking wrong action? | (c) Integrity / compat / intended use loss? | Confirmed Disposition |
| --- | --- | --- | --- | --- | --- | --- |
| `F-19` | `H-F-1`, `W-F-1`, `M-F-1`, `BP-F-1` | `LOW` / `CONFIRMED` | No. Comment placement in `xtask/tests/packaged_tests.rs#L135-L138` does not violate any binding merge criterion or runtime/test-oracle contract. | No immediate wrong action. Only a future contributor refactoring `a_cargo_configuration_above_the_scratch_directory_does_not_carry_a_build_into_the_next_run` (`L178`) to use env vars could miss the detached comment 39 lines above, and the PR body also explains the constraint. | No. | `FOLLOW_UP` (`OPTIONAL_FOLLOW_UP`) |
| `F-20` | `H-F-2`, `W-F-2`, `M-F-2` | `LOW` / `CONFIRMED` | No. No claim in `docs/ci.md#L97` is false (acceptance criterion 4 holds). Round 3 `R-1` acceptance (`prior-round-3-case.md#L550`) required unit tests, red-first proof, and passing preflight; `docs/rust-standard.md` §13 is satisfied in code (`M-A-3`), and `CHANGELOG.md#L29` + PR body document cleanup. | No. On an actual cleanup failure, `stderr` prints `xtask: failed to remove scratch directory <path>: <os error>` and exits 1 (verified live in `M-A-3`), which is directly actionable without consulting `docs/ci.md`. | No. | `FOLLOW_UP` (`OPTIONAL_FOLLOW_UP`) |
| `F-21` | `BP-F-2` | `LOW` / `CONFIRMED` | No. `read_workspace()` (`xtask/src/packaged_tests.rs#L161-L168`) fails closed with exit 1 and prints the exact failing command label (`cargo metadata --format-version 1 --no-deps --locked`). | No. A contributor running standalone `cargo xtask packaged-tests` in a broken/non-workspace directory is not misled into a wrong action; they simply re-run the named command to read Cargo's stderr. Inside `preflight`, earlier Cargo steps already fail with diagnostics on manifest/lock errors. Same diagnostic-ergonomics family as `#1142` (`F-11`). | No. | `FOLLOW_UP` (`OPTIONAL_FOLLOW_UP`) |
| `F-22` | `M-F-3` | `LOW` / `CONFIRMED` | No. `crate::run_command` (`xtask/src/main.rs#L150-L161`) is pre-existing shared `xtask` code explicitly placed out of scope by Round 3 `RUL-5` and `R-4` ("Other xtask modules are not changed"). | No. `read_workspace()` spawns `cargo` first via `captured()` (`Error::WithSource`, exit 1), so missing `cargo` never reaches `run_command`. Triggering `F-22` requires `cargo` to vanish between two consecutive invocations, and stderr still names the failed spawn command and OS error. | No. | `FOLLOW_UP` (`OPTIONAL_FOLLOW_UP`) |
| `F-23` | `M-F-4`, `W-F-3`, `BP-F-3` | `INFORMATIONAL` / `CONFIRMED` | No. Production paths for `M-F-4` are verified live (`M-A-1` `P1c`, `M-A-3` `P2a`/`P2b`); `W-F-3` and `BP-F-3` are minor wording/count nuances with accurate underlying behavior and maintained docs. | No. | No. | `ACCEPTED` |

### Five-audience verification ("Do I need to do anything before merge?")

1. **Repository maintainer deciding the merge:** Nothing required before merge. All five Round 3 required repairs (`F-9`/`R-5`, `F-12`/`R-1`, `F-13`/`R-2`, `F-15`/`R-3`, `F-18`/`R-4`) are verified at `16c6deac4f39969464947ffdf28caa962749689a` across Holmes, Moriarty, Watson, and the Fresh Blind Code Pass. All four `FOLLOW_UP` items (`F-19`..`F-22`) are `LOW` and non-blocking; `F-23` is `INFORMATIONAL` and `ACCEPTED`.
2. **Contributor running `cargo xtask preflight`:** Nothing required beyond existing documented prerequisites (`tar` on `PATH`, `TMPDIR` outside workspace, offline Cargo cache). Error outputs at `16c6deac` are actionable and exit 1 for runtime I/O, JSON, and cleanup failures.
3. **Release operator packaging `wesley-cli-canon`:** Nothing required. `CHANGELOG.md` entries (`#1120`, `#1131`) and the documented `repository_schema` exclusion warning match actual packaging output (`H-E-11`, `BP-E-6`).
4. **Downstream consumer testing the `.crate` archive:** Nothing required. All 6 unpacked test configurations (`default`, `--release`, `--all-targets`, `--all-features`, `--no-default-features`, `--doc`) pass offline (`BP-A-10`), and `crates/wesley-cli-canon/README.md` accurately states what is in the archive vs the repository.
5. **Contributor adding tests or `include_str!` reads to the crate (or maintaining `xtask/tests/packaged_tests.rs`):** Crate guidance in `docs/ci.md#L97`, `tests/canon_vectors.rs`, and `tests/repository_schema.rs` is accurate and unambiguous. The detached comment in `xtask/tests/packaged_tests.rs#L135-L138` (`F-19`) is queued as optional follow-up `W-R-1`.

---

## 3. Repair Menu

### Required repairs

- **`REQUIRED_REPAIR`: NONE.** All five Round 3 required repairs (`F-9`/`R-5`, `F-12`/`R-1`, `F-13`/`R-2`, `F-15`/`R-3`, `F-18`/`R-4`) are confirmed resolved at head `16c6deac4f39969464947ffdf28caa962749689a`, and none of `F-19`..`F-23` meets the adverse-consequence bar for `REQUIRED_REPAIR`.

### Optional follow-up repairs (`FOLLOW_UP` / `OPTIONAL_FOLLOW_UP`, ordered by yield per effort)

#### `W-R-1` — Reattach explanatory comment to `a_cargo_configuration_above_the_scratch_directory_does_not_carry_a_build_into_the_next_run`
- **Finding IDs:** `F-19` (`H-F-1`, `W-F-1`, `M-F-1`, `BP-F-1`)
- **Type:** `TEST`
- **Concrete edit:** Move the 4-line comment at `repo:xtask/tests/packaged_tests.rs#L135-L138@16c6deac4f39969464947ffdf28caa962749689a` (`// The configuration file reaches only the run in the unpacked archive...`) down to immediately precede `#[test]` on `a_cargo_configuration_above_the_scratch_directory_does_not_carry_a_build_into_the_next_run` (`L177`).
- **Audience:** Contributor maintaining `xtask/tests/packaged_tests.rs`.
- **Rationale:** Restores the invariant warning directly above the test it documents and removes nonsensical prose from above `require_tool_in_path`, preventing future refactors from accidentally replacing `.cargo/config.toml` with environment variables that make the test unable to fail.
- **Effort range and assumptions:** Trivial (5 minutes, 4-line move, no logic change).
- **Disposition:** `FOLLOW_UP` (`OPTIONAL_FOLLOW_UP`)
- **Scope:** `FOLLOW_UP` (can be bundled into `#1142` or any next edit touching `xtask/tests/packaged_tests.rs`).
- **Dependencies:** None.
- **Acceptance check:** `cargo fmt --all --check`, `cargo clippy --locked -p xtask --all-targets -- -D warnings`, and `cargo test --locked -p xtask --test packaged_tests` pass; visual check confirms lines immediately precede `#[test] fn a_cargo_configuration_above_the_scratch_directory_does_not_carry_a_build_into_the_next_run`.
- **Validation:** `PROPOSED` (not implemented or executed; zero runtime change).

#### `W-R-2` — Replay `cargo metadata` stderr on failure in `read_workspace()`
- **Finding IDs:** `F-21` (`BP-F-2`)
- **Type:** `CODE` (with `TEST`)
- **Concrete edit:** In `repo:xtask/src/packaged_tests.rs#L166-L168@16c6deac4f39969464947ffdf28caa962749689a`, inside `if !output.status.success()`, write `eprint!("{}", String::from_utf8_lossy(&output.stderr));` before returning `Err(command_failed(label, &output))` (while keeping `stdout` silent on success so metadata JSON is not dumped). Add a focused regression test (see `W-P-6`).
- **Audience:** Contributor or CI operator running `cargo xtask packaged-tests`.
- **Rationale:** Preserves Cargo's actual diagnostic (e.g., missing `Cargo.toml`, malformed manifest, out-of-date `Cargo.lock`) on first failure instead of requiring a manual re-run of `cargo metadata`.
- **Effort range and assumptions:** Small (15–30 minutes including regression test); assumes `cargo metadata` continues printing errors to `stderr`.
- **Disposition:** `FOLLOW_UP` (`OPTIONAL_FOLLOW_UP`)
- **Scope:** `FOLLOW_UP` (fits naturally in `#1142` alongside `F-11` diagnostic improvements).
- **Dependencies:** None.
- **Acceptance check:** Regression test (`W-P-6`) observed red at `16c6deac` (already demonstrated by `BP-A-8`) and green after edit; `cargo xtask packaged-tests` still produces unchanged clean output on success; `cargo xtask preflight` passes.
- **Validation:** `PROPOSED` (red observed on `16c6deac` via `BP-A-8`; fix not implemented).

#### `W-R-3` — Document scratch-directory cleanup failure behavior in `docs/ci.md`
- **Finding IDs:** `F-20` (`H-F-2`, `W-F-2`, `M-F-2`)
- **Type:** `DOC`
- **Concrete edit:** Add one concise sentence to the `Packaged crate` bullet in `repo:docs/ci.md#L97@16c6deac4f39969464947ffdf28caa962749689a` stating that scratch-directory removal is checked explicitly: a removal error fails a passing run (naming the scratch path) and is printed to `stderr` alongside the primary error on a failing run.
- **Audience:** Contributor running `cargo xtask preflight`; release operator consulting `docs/ci.md`.
- **Rationale:** Aligns `docs/ci.md` with `CHANGELOG.md#L29` and Round 3 `R-1`'s documentation note; avoids surprise if a passing run exits 1 on cleanup failure.
- **Effort range and assumptions:** Trivial (10 minutes); can be written together with `#1142`'s documentation of Ctrl-C scratch leftovers (`F-7`).
- **Disposition:** `FOLLOW_UP` (`OPTIONAL_FOLLOW_UP`)
- **Scope:** `FOLLOW_UP` (batch with `#1142`).
- **Dependencies:** None.
- **Acceptance check:** Sentence matches `finish_with_cleanup` (`xtask/src/packaged_tests.rs#L193-L218`); `cargo xtask docs-check` and markdownlint pass.
- **Validation:** `PROPOSED` (not implemented).

#### `W-R-4` — Migrate pre-existing `xtask/src/main.rs` spawn helpers to `Error::with_source`
- **Finding IDs:** `F-22` (`M-F-3`)
- **Type:** `CODE` (with `TEST`)
- **Concrete edit:** Update `run_command_with_label` (`repo:xtask/src/main.rs#L157-L162@16c6deac4f39969464947ffdf28caa962749689a`), and optionally sibling `git_output` (`L112`) and `git_status_success` (`L129`), to map `Command::status`/`Command::output` spawn errors to `Error::with_source(format!("failed to spawn `{label}`"), source)` instead of `Error::Usage(...)`. Add a unit test on `run_command_with_label` spawning a nonexistent executable asserting `Error::WithSource` and `std::io::Error` source (`W-P-5`).
- **Audience:** Maintainers and contributors running any `cargo xtask` subcommand (including `packaged-tests`).
- **Rationale:** Eliminates pre-existing `docs/rust-standard.md` §9.4 debt in shared `xtask` command runners and ensures spawn errors exit `1` (`EXIT_FAILURE`) instead of `2` (`EXIT_USAGE`) with an inapplicable `--help` footer.
- **Effort range and assumptions:** Small-to-medium (30–60 minutes); requires auditing whether any existing `xtask` tests or scripts assert exit code `2` on spawn failure.
- **Disposition:** `FOLLOW_UP` (`OPTIONAL_FOLLOW_UP`)
- **Scope:** `FOLLOW_UP` (separate `xtask`-wide error-hygiene PR, consistent with Round 3 `RUL-5`).
- **Dependencies:** Audit of existing `xtask` unit/integration tests for `Error::Usage` assertions on spawn errors.
- **Acceptance check:** New unit test (`W-P-5`) red before change and green after; `cargo test --locked -p xtask` and `cargo xtask preflight` pass.
- **Validation:** `PROPOSED` (exit-2 behavior demonstrated live via corrected `P1d` in `M-A-2`; fix not implemented).

---

## 4. Probe Triage (`W-P-n`)

Canonical `records.md` destination enums (`PROMOTE`, `MINIMIZE_THEN_PROMOTE`, `RETAIN_IN_SPECIALIZED_SUITE`, `ARCHIVE`) are paired with operational triage labels (`ALREADY_COVERED`, `ARCHIVE_AS_EVIDENCE`, `ARCHIVE_FAULTY_PROBE`, `DISCARD_AS_REDUNDANT`, `OPTIONAL_GRADUATION_CANDIDATE`).

### `W-P-1` — Moriarty mutation calibration of the three new Round 3 test contracts
- **Originating attempt / artifacts:** `M-A-5` (`moriarty/probes/run_mutants.py`; `moriarty/mutants/{packaged-tests-swallows-close-error-in-finish,packaged-tests-stringifies-json-source,packaged-tests-tool-check-ignores-path-override}/{mutant.patch,result.json,stdout.txt,stderr.txt}`).
- **Intended contract:** Verify that the three new test contracts added in `16c6deac` (`finish_with_cleanup` removal-error return, `parse_workspace_metadata` source preservation, and `require_tool_in_path` missing-tool detection) fail diagnostically when their guarded behavior is broken (`docs/testing-standard.md` rule 4).
- **Disposition:** `PROMOTE` (`ALREADY_COVERED` — the maintained tests in `xtask/src/packaged_tests.rs` and `xtask/tests/packaged_tests.rs` already express and enforce all three contracts; archive mutant patches/results as round-4 calibration evidence).
- **Rationale & oracle check:** Each mutant was killed by its exact intended assertion (`expected removal failure to be returned`, `expected serde_json::Error source`, `expected an error naming \`cargo\` when absent from PATH`) in clean `git archive` fair copies; oracles follow directly from contract specifications and distinguish diagnostic red from setup failure.
- **Proposed suite / budget:** Already maintained in `xtask` unit suite (`0.00s`) and `xtask/tests/packaged_tests.rs` (`~2s`). No additional test needed.
- **Linked repairs:** None (verifies Round 3 `R-1`, `R-2`, `R-4`).
- **Validation and remaining work:** `VALIDATED` (mutation calibration executed at `16c6deac`, 3/3 killed).

### `W-P-2` — Moriarty faulty probes (archived with corrections)
- **Originating attempt / artifacts:**
  - `M-A-2` initial `P1d` in `moriarty/probes/run_probes.py` / `probe_results.txt` (shim called bare `rm -f` on stripped `PATH` without `/bin`, falling through to `exit 99`).
  - `M-A-6` initial `packaged-tests-tempdir-error-stringified` in `moriarty/mutants/packaged-tests-tempdir-error-stringified/` (shared `CARGO_TARGET_DIR` across `git archive` fair copies reused Mutant 3's compiled `tests/packaged_tests.rs` binary and produced a spurious failure unrelated to `expected_red`).
- **Intended contract:** N/A (faulty probe executions).
- **Disposition:** `ARCHIVE` (`ARCHIVE_FAULTY_PROBE`).
- **Rationale & oracle check:** Per `references/records.md`, faulty probes cannot establish product regressions and must be archived alongside their corrections (`MORIARTY.md#L257-L261`). Both were caught by checking failure output against `expected_red` and replaced by clean reruns (`W-P-4`, `W-P-5`).
- **Proposed suite / budget:** Evidence archive only; zero maintenance cost.
- **Linked repairs:** None.
- **Validation and remaining work:** `N/A` (archived with corrections).

### `W-P-3` — Moriarty live `Error::WithSource` (`P1a`, `P1b`, `P1c`, `P1e`) and tool-check (`P3a`, `P3b`) fault-injection probes
- **Originating attempt / artifacts:** `M-A-1` (`P1a` missing `cargo`, `P1b` missing `tar`, `P1c` nonexistent `TMPDIR`, `P1e` non-JSON `cargo metadata`) and `M-A-4` (`P3a` missing `tar`, `P3b` failing `tar --version`) in `moriarty/probes/run_probes.py` and `moriarty/probes/probe_results.txt`.
- **Intended contract:** Runtime exit code 1 (`EXIT_FAILURE`) and `xtask: <msg>: <source>` formatting without usage footer for `Error::WithSource` sites (`R-4`), and immediate tool-naming panic in `require_tools()` before spawning `xtask` (`R-2`).
- **Disposition:** `ARCHIVE` (`ARCHIVE_AS_EVIDENCE` / `DISCARD_AS_REDUNDANT` for the maintained suite).
- **Rationale & oracle check:** Oracles are contract-derived and clean (verified exit code, stderr prefix, absence of usage banner, immediate panic at `require_tools()`). However, `P1a`, `P1b`, and `P1e` duplicate the contracts already tested deterministically in `packaged_tests_errors_preserve_their_underlying_source`, and `P3a` duplicates `missing_required_tool_on_path_is_reported_by_name`. Maintaining Unix shell-shim / symlink-directory subprocess harnesses for `P1c` and `P3b` adds platform fragility (Windows `PATHEXT`/symlinks) without proportional regression value.
- **Proposed suite / budget:** Evidence archive only; existing `xtask` unit/integration tests retain coverage.
- **Linked repairs:** None.
- **Validation and remaining work:** `N/A` (investigative evidence archived).

### `W-P-4` — Moriarty live scratch-removal failure probes (`P2a`, `P2b`) and surviving wiring mutants (`M-A-6`)
- **Originating attempt / artifacts:** `M-A-3` (`P2a` passing run + `chmod 0555` removal failure, `P2b` failing run + `chmod 0555` removal failure in `moriarty/probes/run_probes.py`, `probe_results.txt`); `M-A-6` (`packaged-tests-drops-scratch-without-close` and `packaged-tests-tempdir-error-stringified-clean` in `moriarty/mutants/`).
- **Intended contract:** `run_packaged_tests` calls `close_scratch` -> `TempDir::close()` rather than dropping `TempDir` silently (`docs/rust-standard.md` §13), and `tempfile::tempdir()` preserves its `io::Error` source (`docs/rust-standard.md` §9.4).
- **Disposition:** `ARCHIVE` (`ARCHIVE_AS_EVIDENCE`, with `OPTIONAL_GRADUATION_CANDIDATE` note only if `#1142` later adds OS-gated cleanup integration tests).
- **Rationale & oracle check:** `P2a`/`P2b` cleanly verified live `TempDir::close()` wiring on macOS, and the `M-A-6` surviving mutants document the exact coverage boundary (`F-23`). Promoting `P2a`/`P2b` into `xtask/tests/packaged_tests.rs` is not recommended by default: `chmod 0555` is Unix-only, ineffective under `root` in some containers, and risks leaving unwritable scratch directories on test abort, while `finish_with_cleanup` already has fast deterministic unit tests (`0.00s`).
- **Proposed suite / budget:** Evidence archive; if ever graduated under `#1142`, gate `#[cfg(unix)]` with non-root guard and guaranteed permission-restoring RAII teardown (large test budget, <= 60s).
- **Linked repairs:** None (`F-23` is `ACCEPTED`).
- **Validation and remaining work:** `PROPOSED` if ever graduated; otherwise `N/A` (archived as evidence).

### `W-P-5` — Moriarty corrected `P1d` probe (`crate::run_command` spawn error returns exit 2)
- **Originating attempt / artifacts:** `M-A-2` corrected standalone Python probe using `/bin/rm -f` in a self-deleting `cargo` shim (`MORIARTY.md#L73-L86`).
- **Intended contract:** Spawning a missing executable through `xtask`'s `run_command_with_label` preserves `std::io::Error` via `Error::WithSource` and exits 1 (`EXIT_FAILURE`) instead of 2 (`EXIT_USAGE`).
- **Disposition:** `MINIMIZE_THEN_PROMOTE` (`OPTIONAL_GRADUATION_CANDIDATE`, `FOLLOW_UP` tied to `W-R-4`; archive the original self-deleting shim probe as evidence).
- **Rationale & oracle check:** The self-deleting shim was necessary only to reach `run_command` through `packaged-tests` after `cargo metadata` succeeded, and is too fragile for a maintained test. Minimizing to a direct unit test calling `run_command_with_label("/nonexistent-...", &[], "...")` (or an empty `PATH`) removes all shell/timing fragility, isolates setup from failure, and verifies both `Error::WithSource` variant and `source().downcast_ref::<std::io::Error>()`.
- **Proposed suite / budget:** `xtask/src/main.rs` `#[cfg(test)]` (small test, < 100 ms).
- **Linked repairs:** `W-R-4` (`F-22`).
- **Validation and remaining work:** `PROPOSED` (`FOLLOW_UP`; extract and observe red against current `Error::Usage` before applying `W-R-4`).

### `W-P-6` — Blind Pass `cargo metadata` failure diagnostic probe (`BP-A-8`)
- **Originating attempt / artifacts:** `BP-A-8` (`BLIND_PASS.md#L244-L250`: `xtask packaged-tests` invoked with `cwd` = empty non-workspace directory `not_a_ws`).
- **Intended contract:** When `cargo metadata` fails in `read_workspace()`, `xtask packaged-tests` fails closed AND surfaces Cargo's stderr diagnostic (`docs/rust-standard.md` §9.3).
- **Disposition:** `MINIMIZE_THEN_PROMOTE` (`OPTIONAL_GRADUATION_CANDIDATE`, `FOLLOW_UP` tied to `W-R-2` under `#1142`).
- **Rationale & oracle check:** Clean, portable, hermetic oracle (runs `env!("CARGO_BIN_EXE_xtask") packaged-tests` with `current_dir` set to an empty `TempDir`, asserts `!status.success()` AND stderr contains `"Cargo.toml"` / Cargo's error text). Distinguishes setup from diagnostic failure and runs in < 1 second without packaging or compiling any crate.
- **Proposed suite / budget:** `xtask/tests/packaged_tests.rs` (medium test, < 5 s, fits cleanly within suite budget).
- **Linked repairs:** `W-R-2` (`F-21`).
- **Validation and remaining work:** `PROPOSED` (`FOLLOW_UP`; red already observed on `16c6deac` in `BP-A-8`; verify green after `W-R-2`).

### `W-P-7` — Blind Pass `TMPDIR`-inside-workspace refusal and cleanup probe (`BP-A-7`)
- **Originating attempt / artifacts:** `BP-A-7` (`BLIND_PASS.md#L236-L242`: stand-in workspace with `TMPDIR=<ws>/inside_tmp`, asserting exit 2, message naming `TMPDIR`, and `INSIDE_TMP_REMAINING: []`).
- **Intended contract:** `require_outside_workspace` refuses a scratch directory inside the workspace AND `close_scratch` removes the empty scratch directory created there before returning the refusal (`xtask/src/packaged_tests.rs#L51-L60,L70,L223-L236`).
- **Disposition:** `MINIMIZE_THEN_PROMOTE` (`OPTIONAL_GRADUATION_CANDIDATE`, `FOLLOW_UP` — consolidates with Round 3 `P-3` / `F-8` under `#1142`, adding the zero-residual-directory assertion).
- **Rationale & oracle check:** Hermetic, fast (fails before `tar` or `cargo test`), independent contract oracle. Note Windows uses `TEMP`/`TMP` alongside `TMPDIR`, so a cross-platform test should set all three (`TMPDIR`, `TMP`, `TEMP`) just as existing tests in `xtask/tests/packaged_tests.rs#L190-L193` do.
- **Proposed suite / budget:** `xtask/tests/packaged_tests.rs` (medium test, < 5 s) under `#1142`.
- **Linked repairs:** Tracked in `#1142` (`F-8`, Round 3 `P-3`).
- **Validation and remaining work:** `PROPOSED` (`FOLLOW_UP`; requires mutation calibration against a stub skipping `require_outside_workspace` when promoted).

### `W-P-8` — Blind Pass packaged-target, environment-isolation, and downstream-matrix probes (`BP-A-1`..`BP-A-6`, `BP-A-10`)
- **Originating attempt / artifacts:** `BLIND_PASS.md#L183-L235,L260-L266`:
  - `BP-A-1`: `examples/demo.rs` reading outside crate (`include_str!`).
  - `BP-A-2`: `#[cfg(test)]` unit test in `src/lib.rs` reading outside crate (`include_str!`).
  - `BP-A-3`: runtime `std::fs::read_to_string` (`../../outside.txt` and `CARGO_MANIFEST_DIR/../../outside.txt` with planted file in `TMPDIR`).
  - `BP-A-4`: zero-test and ignored-only-test stand-in crates.
  - `BP-A-5`: `CARGO_TERM_COLOR=always` on real `cargo xtask packaged-tests`.
  - `BP-A-6`: ambient `CARGO_BUILD_BUILD_DIR`, relative `CARGO_TARGET_DIR=rel-target`, and shared `CARGO_BUILD_TARGET_DIR`.
  - `BP-A-10`: 6-variant downstream `cargo test` matrix (`default`, `--release`, `--all-targets`, `--all-features`, `--no-default-features`, `--doc`) on unpacked `wesley-cli-canon-0.4.0-alpha.2.crate`.
- **Intended contract:** End-to-end verification that plain `cargo test` in the unpacked crate covers examples, unit tests, runtime reads, zero/ignored-only tests, colored output, ambient Cargo env vars, and downstream consumer flag combinations.
- **Disposition:** `ARCHIVE` (`ARCHIVE_AS_EVIDENCE` / `DISCARD_AS_REDUNDANT` for maintained suite; `BP-A-4`'s zero-passed-test contract is already `PROMOTE`d at unit level in `a_run_in_which_no_test_passed_is_refused_and_names_the_crate`).
- **Rationale & oracle check:** All 7 probes passed with clean contract oracles and strengthen confidence at `16c6deac`, but each spawns full `cargo package` + `cargo test` subprocesses. Promoting them into `xtask/tests/packaged_tests.rs` would add ~10–15 seconds per preflight run to exercise Cargo's own target discovery and env precedence rather than distinct `xtask` code paths not already covered by the 3 existing stand-in integration tests and 9 unit tests.
- **Proposed suite / budget:** Evidence archive only; zero added preflight latency.
- **Linked repairs:** None.
- **Validation and remaining work:** `N/A` (archived as round-4 evidence).

### `W-P-9` — Blind Pass source-only inspection checks (`BP-A-9`, `BP-A-11`)
- **Originating attempt / artifacts:** `BP-A-9` (`BLIND_PASS.md#L252-L258`: comment placement in `xtask/tests/packaged_tests.rs`) and `BP-A-11` (`BLIND_PASS.md#L268-L274`: line-by-line PR body and documentation fact-check).
- **Intended contract:** Comment accuracy and documentation truthfulness.
- **Disposition:** `ARCHIVE` (`ARCHIVE_AS_EVIDENCE`).
- **Rationale & oracle check:** Source-only review checks, not executable probes; `AGENTS.md` and `docs/testing-standard.md` explicitly forbid automated tests that search prose or source text for strings.
- **Proposed suite / budget:** Evidence archive only.
- **Linked repairs:** `W-R-1` (`F-19`); `F-23` is `ACCEPTED`.
- **Validation and remaining work:** `N/A`.

---

## 5. Limits

- All repair proposals (`W-R-1`..`W-R-4`) and optional probe graduations (`W-P-5`..`W-P-7`) are `PROPOSED` and unimplemented; no files in `$TMPDIR/…` or `<subject-repo>` were modified.
- Execution evidence cited in this recall (`HOLMES.md`, `MORIARTY.md`, `BLIND_PASS.md`) comes from a single local macOS host (`darwin 25.6.0`, Rust `1.100.1`, `bsdtar 3.5.3`); Linux, Windows, and MSRV `1.88` remain `REPORTED` via `evidence/case/pr-1130.json`.
- Prior Round 3 follow-up items (`F-2`, `F-7`, `F-8`, `F-10`, `F-11`, `F-14`, `F-16`) tracked in `#1136` and `#1142` remain unchanged and outside this round's repair scope.
