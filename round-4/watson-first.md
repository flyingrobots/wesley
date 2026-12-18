# Watson First Deposition — Case wesley-pr1130-r7

- **Case ID:** `wesley-pr1130-r7` (Round 4 of `github:flyingrobots/wesley/pull/1130`)
- **Role / Phase:** Watson — First deposition (Initial inquiry)
- **Target:** `flyingrobots/wesley` PR #1130 at head `16c6deac4f39969464947ffdf28caa962749689a`
- **Review basis:** `DELTA_ANCESTOR` from `fe7807f09dfb15ae34a480688380563884142876` to `16c6deac4f39969464947ffdf28caa962749689a`, plus full re-check of Round 3 documentation and usability findings
- **Plain voice:** `true`
- **Prior exposure:** Case packet (`$TMPDIR/…`), Round 3 case record (`$TMPDIR/…`), PR #1130 body snapshot and metadata JSON, and delta patch (`fe7807f0..16c6deac`). No sibling role files (`holmes`, `moriarty`, `blind_pass`, `checker`, `front`) were read.
- **Execution performed:** None for product probes or tests (per First deposition rules: no probes run, no repairs prescribed). Read-only `git log`, `git show --no-patch/--stat`, and `git diff` commands were run in `$TMPDIR/…` solely to verify commit hashes and diff scope cited in the PR body.

---

## 1. Available Material Inspected

### Case evidence artifacts
- `$TMPDIR/…`
- `$TMPDIR/…`
- `$TMPDIR/…`
- `$TMPDIR/…`

### Subject worktree files at `16c6deac4f39969464947ffdf28caa962749689a`
- `repo:docs/ci.md#L1-L157@16c6deac4f39969464947ffdf28caa962749689a`
- `repo:CHANGELOG.md#L1-L160@16c6deac4f39969464947ffdf28caa962749689a`
- `repo:crates/wesley-cli-canon/README.md#L1-L21@16c6deac4f39969464947ffdf28caa962749689a`
- `repo:crates/wesley-cli-canon/Cargo.toml#L1-L28@16c6deac4f39969464947ffdf28caa962749689a`
- `repo:crates/wesley-cli-canon/src/lib.rs#L1-L43@16c6deac4f39969464947ffdf28caa962749689a`
- `repo:crates/wesley-cli-canon/tests/canon_vectors.rs#L1-L170@16c6deac4f39969464947ffdf28caa962749689a`
- `repo:crates/wesley-cli-canon/tests/repository_schema.rs#L1-L31@16c6deac4f39969464947ffdf28caa962749689a`
- `repo:xtask/src/main.rs#L1-L277@16c6deac4f39969464947ffdf28caa962749689a`
- `repo:xtask/src/packaged_tests.rs#L1-L469@16c6deac4f39969464947ffdf28caa962749689a`
- `repo:xtask/src/preflight.rs#L1-L71@16c6deac4f39969464947ffdf28caa962749689a`
- `repo:xtask/Cargo.toml#L1-L25@16c6deac4f39969464947ffdf28caa962749689a`
- `repo:xtask/tests/packaged_tests.rs#L1-L240@16c6deac4f39969464947ffdf28caa962749689a`
- `repo:docs/rust-standard.md#L140-L259,L300-L399@16c6deac4f39969464947ffdf28caa962749689a`
- `repo:docs/testing-standard.md#L120-L239@16c6deac4f39969464947ffdf28caa962749689a`

---

## 2. Per-Audience Reader Assessment

### 2.1 Repository maintainer deciding the merge
- **Do I need to change anything?** No external migration or workflow change is needed to merge; PR #1130 is self-contained, merges cleanly with `origin/main` through `39d785a8` (#1101), and wires `packaged-tests` directly into `cargo xtask preflight`. Follow-on debt (`jsonschema` dev-dependency in #1136; Ctrl-C scratch leftovers, quiet build output, and untested refusals in #1142) is filed and linked.
- **Can I tell from this?** Yes. The PR body accurately states the commit sequence through `16c6deac`, both `origin/main` merges (`bcaf2735`, `a43f3e03`), the exact unit test count (9) and integration test count (4) with matching names, the narrowed invariant (targets built by plain `cargo test`, paths staying in the workspace), and the commit provenance of every timing entry in Table 1. One caveat is noted in `W-F-2` below: Round 3 R-1's edit field listed "One line in `docs/ci.md`; `CHANGELOG` clause", and `16c6deac` added the `CHANGELOG.md` clause and PR body summary but left `docs/ci.md` without a scratch-cleanup line.

### 2.2 Contributor running `cargo xtask preflight`
- **Do I need to change anything?** Ensure `tar` is on `PATH` and `TMPDIR` (on Unix) points outside the workspace; expect roughly 26-30 seconds of additional preflight time; expect Cargo's `warning: ignoring test repository_schema as tests/repository_schema.rs is not included in the published package` during packaging.
- **Can I tell from this?** Yes for almost all cases. `docs/ci.md` L15 and L97 list `cargo xtask packaged-tests` in preflight order, explain the `tar` and offline cache prerequisites, explain the `repository_schema` packaging warning, and accurately state both what the step catches and what it does not catch (paths climbing above the workspace root, absolute paths, targets plain `cargo test` does not build). Runtime error messages are actionable:
  - I/O and JSON failures now exit 1 (`EXIT_FAILURE`) and print `xtask: <message>: <source>` without the misleading `Run cargo xtask --help for usage.` line (`repo:xtask/src/main.rs#L49-L52@16c6deac4f39969464947ffdf28caa962749689a`).
  - A scratch directory inside the workspace exits 2 and tells the user to set `TMPDIR` outside the workspace (`repo:xtask/src/packaged_tests.rs#L230-L233@16c6deac4f39969464947ffdf28caa962749689a`).
  - Scratch-directory removal failures name the scratch path and underlying `io::Error`, failing a passing run or printing to `stderr` while preserving the primary error on a failing run (`repo:xtask/src/packaged_tests.rs#L193-L218@16c6deac4f39969464947ffdf28caa962749689a`). `docs/ci.md` does not mention this cleanup failure mode (`W-F-2`), though the runtime stderr output itself is self-explanatory.

### 2.3 Release operator packaging `wesley-cli-canon`
- **Do I need to change anything?** No change to release scripts or workflows. Expect the Cargo exclusion warning for `tests/repository_schema.rs` during `cargo package` (documented as intentional in `docs/ci.md` L97, `crates/wesley-cli-canon/Cargo.toml` L9-10, and the PR body). Note that PR #1114 overlap was checked by `git merge-tree` at `7dab12f6` and `16c6deac` added no new files outside the `7dab12f6` touched-file set.
- **Can I tell from this?** Yes. `CHANGELOG.md` entries for #1120 (L104) and #1131 (L29) accurately describe both the crate fix and the new gate for release notes.

### 2.4 Downstream consumer testing the `.crate` archive
- **Do I need to change anything?** No special setup is needed to run `cargo test` from the `.crate` archive; the fixtures are now inside the archive at `tests/fixtures/qw.canon.json` and `tests/fixtures/qw.canon.sha256`, and the repository-only schema test is excluded from the package.
- **Can I tell from this?** Yes. `crates/wesley-cli-canon/README.md` L7 and L18 state clearly that the JSON Schema lives in the Wesley repository and is not part of the packaged crate, while both `qw` fixture files are at `tests/fixtures/` inside the packaged crate.

### 2.5 Contributor adding tests or `include_str!` reads to the crate (or maintaining `xtask/tests/packaged_tests.rs`)
- **Do I need to change anything?** Keep any file read by tests, examples, or doc examples inside `crates/wesley-cli-canon/` unless the test file is explicitly excluded from the package like `tests/repository_schema.rs`. Do not assume `cargo xtask packaged-tests` catches bench targets, non-default features, absolute paths, or relative paths climbing above the workspace root.
- **Can I tell from this?** For `crates/wesley-cli-canon`, yes: `docs/ci.md` L97, `tests/canon_vectors.rs` L4-5, and `tests/repository_schema.rs` L4-7 are clear and consistent. For `xtask/tests/packaged_tests.rs`, there is one maintenance hazard: the comment explaining why `a_cargo_configuration_above_the_scratch_directory_does_not_carry_a_build_into_the_next_run` must use a config file instead of environment variables was detached from that test by `16c6deac` and left above `require_tool_in_path` (`W-F-1`).

---

## 3. Claims and Round 3 Repair Check (`W-C-n`)

| ID | Scoped proposition | Asserting source | Assessment | Basis | Evidence |
| --- | --- | --- | --- | --- | --- |
| `W-C-1` | `docs/ci.md` L97 resolves Round 3 F-9/R-5 by narrowing the failure claim to targets plain `cargo test` builds and paths staying in the workspace, disclosing the remaining gap (climbing above workspace root / absolute paths), and changing "no test ran" to "no test passed". | `pr-1130-body.md#L48`, `prior-round-3-case.md#L596-L605` | `SUPPORTED` | `SOURCE` | `repo:docs/ci.md#L97@16c6deac4f39969464947ffdf28caa962749689a` |
| `W-C-2` | PR #1130 body resolves Round 3 F-15/R-3 by bringing commit lists, `origin/main` merges (`bcaf2735`, `a43f3e03`), test counts (9 unit, 4 integration) and exact names, Table 1 commit-tagged timings, and Table 3 head reference up to `16c6deac`. | `pr-1130-body.md#L39-L68,L100-L126`, `prior-round-3-case.md#L574-L584` | `SUPPORTED` | `SOURCE` | `pr-1130-body.md`, `git log --first-parent 16c6deac`, `repo:xtask/src/packaged_tests.rs#L288-L468@16c6deac4f39969464947ffdf28caa962749689a`, `repo:xtask/tests/packaged_tests.rs#L166-L240@16c6deac4f39969464947ffdf28caa962749689a` |
| `W-C-3` | `CHANGELOG.md` Unreleased entries for #1120 (L104) and #1131 (L29) and `crates/wesley-cli-canon/README.md` accurately describe head `16c6deac`. | `repo:CHANGELOG.md#L29,L104@16c6deac4f39969464947ffdf28caa962749689a`, `repo:crates/wesley-cli-canon/README.md#L7,L18@16c6deac4f39969464947ffdf28caa962749689a` | `SUPPORTED` | `SOURCE` | `repo:xtask/src/packaged_tests.rs@16c6deac4f39969464947ffdf28caa962749689a`, `repo:crates/wesley-cli-canon/Cargo.toml#L9-L10@16c6deac4f39969464947ffdf28caa962749689a` |
| `W-C-4` | `xtask/src/main.rs` formats `Error::WithSource` cleanly (`xtask: {message}: {source}`), exits with `EXIT_FAILURE` (1) without usage text, and implements `Display` and `std::error::Error::source`; all five pre-existing I/O and JSON error sites (plus the new cleanup error site) in `xtask/src/packaged_tests.rs` use `Error::with_source`. | `pr-1130-body.md#L46-L47` | `SUPPORTED` | `SOURCE` | `repo:xtask/src/main.rs#L49-L52,L229-L277@16c6deac4f39969464947ffdf28caa962749689a`, `repo:xtask/src/packaged_tests.rs#L52,L80,L190,L201,L226,L240@16c6deac4f39969464947ffdf28caa962749689a` |
| `W-C-5` | `xtask/tests/packaged_tests.rs` module doc comment accurately describes the 4 tests and `--version` tool checks, and its missing-tool messages name the missing tool (`cargo` or `tar`). | `pr-1130-body.md#L48`, `repo:xtask/tests/packaged_tests.rs#L1-L8,L139-L175@16c6deac4f39969464947ffdf28caa962749689a` | `SUPPORTED` | `SOURCE` | `repo:xtask/tests/packaged_tests.rs#L1-L8,L88,L139-L175@16c6deac4f39969464947ffdf28caa962749689a` (Note: runtime execution not verified by Watson; see `W-F-1` for detached inline comment at L135-138.) |
| `W-C-6` | Round 3 R-1's edit specification included "One line in `docs/ci.md`; `CHANGELOG` clause", and `16c6deac` updated `CHANGELOG.md` L29 but did not add a scratch-cleanup note to `docs/ci.md` L97. | `prior-round-3-case.md#L552-L558` | `SUPPORTED` (gap confirmed) | `SOURCE` | `delta-16c6deac.patch#L70-L76`, `repo:docs/ci.md#L97@16c6deac4f39969464947ffdf28caa962749689a`, `repo:CHANGELOG.md#L29@16c6deac4f39969464947ffdf28caa962749689a` |

---

## 4. Findings (`W-F-n`)

### `W-F-1` — Detached invariant comment in `xtask/tests/packaged_tests.rs`

- **Related claims/contracts:** `docs/rust-standard.md` §16.4 ("Comments explain why, invariants, non-obvious ordering, and format constraints"); readability and maintainability of `xtask/tests/packaged_tests.rs` after R-2.
- **Status:** `CONFIRMED`
- **Basis:** `SOURCE`
- **Evidence:**
  - `repo:xtask/tests/packaged_tests.rs#L135-L178@16c6deac4f39969464947ffdf28caa962749689a`
  - `$TMPDIR/…`
  - Exact lines at `L135-L139`:
    ```rust
    // The configuration file reaches only the run in the unpacked archive. The
    // same settings given as environment variables also reach `cargo package`,
    // whose verification build rewrites this stand-in's library and so hides a
    // reused build; with them this test cannot fail.
    fn require_tool_in_path(tool: &str, path_env: Option<&std::ffi::OsStr>) -> Result<(), String> {
    ```
  - Prior to `16c6deac`, lines 135-138 sat immediately above `#[test] fn a_cargo_configuration_above_the_scratch_directory_does_not_carry_a_build_into_the_next_run()` (now at L177-178). Commit `16c6deac` inserted `require_tool_in_path`, `require_tools`, and `missing_required_tool_on_path_is_reported_by_name` (L139-175) between the comment and the test.
- **Impact:**
  - **Trigger:** A contributor reads `require_tool_in_path` (L139) or reads/refactors `a_cargo_configuration_above_the_scratch_directory_does_not_carry_a_build_into_the_next_run` (L178).
  - **Affected audience/state:** Contributor maintaining `xtask/tests/packaged_tests.rs`.
  - **Consequence:** The comment now annotates `require_tool_in_path`, where "The configuration file", `cargo package`, and "with them this test cannot fail" are false/nonsensical; conversely, `a_cargo_configuration_above_the_scratch_directory_does_not_carry_a_build_into_the_next_run` loses the inline warning explaining why it must use `.cargo/config.toml` rather than environment variables. A contributor simplifying that test to use `CARGO_BUILD_BUILD_DIR`/`CARGO_TARGET_DIR` env vars would miss the warning and could silently make the test unable to fail on a reused build.
- **Severity / rationale:** `LOW`. No runtime impact at `16c6deac`; localized comment misplacement in a single test file with a bounded future maintenance hazard.
- **Prevalence:** 1 occurrence in `xtask/tests/packaged_tests.rs`.
- **Origin:** `INTRODUCED` (in `16c6deac`).
- **Intentionality:** `NO` (unintended insertion point when adding R-2 helpers/test).
- **Disclosure by audience:** `UNDISCLOSED` to all audiences.
- **Disposition:** `FOLLOW_UP` (provisional; note that under the adverse-consequence rule (b), a future contributor refactoring the test could take a wrong action because the warning is detached, so the front office may adjudicate `REQUIRED_REPAIR` vs `FOLLOW_UP`—either way it is a 4-line comment move).
- **Decision relevance:** Does not break any runtime behavior or documented user-facing claim; minor maintenance hazard introduced by `16c6deac`.
- **Next check:** None required to confirm (established by source inspection).

### `W-F-2` — `docs/ci.md` omits scratch-directory cleanup failure behavior listed in Round 3 R-1's edit field

- **Related claims/contracts:** Acceptance criterion 5 ("Round 3 required repairs F-9/R-5, F-12/R-1, F-13/R-2, F-18/R-4, and F-15/R-3 are verified at head `16c6deac4f39969464947ffdf28caa962749689a`"); `prior-round-3-case.md#L550-L559` (R-1); `AGENTS.md` ("When behavior changes, change the page that describes it in the same pull request").
- **Status:** `CONFIRMED`
- **Basis:** `SOURCE`
- **Evidence:**
  - `$TMPDIR/…`: R-1 `edit` specifies `"One line in docs/ci.md; CHANGELOG clause."` while R-1 `acceptance` specifies `"Unit tests green; red shown against the ignoring form; preflight passes."`
  - `repo:CHANGELOG.md#L29@16c6deac4f39969464947ffdf28caa962749689a`: adds `"scratch-directory cleanup is checked explicitly instead of relying on Drop"`.
  - `repo:docs/ci.md#L97@16c6deac4f39969464947ffdf28caa962749689a`: does not mention scratch-directory cleanup or that a removal failure fails a passing run.
  - `repo:xtask/src/packaged_tests.rs#L60,L113-L116,L193-L218@16c6deac4f39969464947ffdf28caa962749689a`: a passing run whose `TempDir::close()` fails returns `Err(Error::WithSource)` and exits 1; a failing run preserves its own error and prints the removal failure with path to `stderr`.
- **Impact:**
  - **Trigger:** A contributor or release operator reads `docs/ci.md` L97 for the failure conditions of `cargo xtask packaged-tests`, or encounters a scratch-directory removal failure after all 17 tests pass.
  - **Affected audience/state:** Contributor running `cargo xtask preflight` / release operator consulting `docs/ci.md`.
  - **Consequence:** `docs/ci.md` L97 does not disclose that scratch-directory removal failure fails a passing run. However, `docs/ci.md` L97 does not make a false counter-claim (it does not say cleanup errors are ignored), and on an actual failure `stderr` prints `xtask: failed to remove scratch directory <path>: <source>` and exits 1, which is directly actionable without consulting `docs/ci.md`. No named audience is likely to take a wrong action from this omission alone.
- **Severity / rationale:** `LOW` (minor documentation omission relative to R-1's edit list; low operational consequence because the runtime error message is explicit and `CHANGELOG.md` + PR body document it).
- **Prevalence:** 1 documentation section (`docs/ci.md` L97).
- **Origin:** `INTRODUCED` (omitted while applying R-1 in `16c6deac`).
- **Intentionality:** `UNKNOWN`.
- **Disclosure by audience:** `DISCLOSED` in `CHANGELOG.md` L29 and PR body L46; `UNDISCLOSED` in `docs/ci.md` L97.
- **Disposition:** `FOLLOW_UP` (provisional: fails adverse-consequence (b) and (c); under (a), R-1's own `acceptance` line did not list `docs/ci.md`, though R-1's `edit` line did—left to front-office adjudication whether R-1's `edit` clause binds as acceptance criterion 5 or is follow-up alongside #1142's Ctrl-C cleanup note).
- **Decision relevance:** Depends on whether the front office treats R-1's `"One line in docs/ci.md"` as part of acceptance criterion 5 or accepts `CHANGELOG.md` + runtime stderr clarity as sufficient for R-1.
- **Next check:** None required to confirm (established by source inspection).

### `W-F-3` — Minor wording difference between `docs/ci.md` ("when no test passed") and `require_tests_ran` failure text ("cargo test passed without running a test")

- **Related claims/contracts:** Consistency between `docs/ci.md` L97 and `xtask/src/packaged_tests.rs` L126.
- **Status:** `CONFIRMED`
- **Basis:** `SOURCE`
- **Evidence:**
  - `repo:docs/ci.md#L97@16c6deac4f39969464947ffdf28caa962749689a`: `"...and when no test passed."`
  - `repo:xtask/src/packaged_tests.rs#L118-L130@16c6deac4f39969464947ffdf28caa962749689a`: `failures: vec!["cargo test passed without running a test".to_string()]` when `passed_test_count(cargo_test_stdout) == 0`.
- **Impact:**
  - **Trigger:** A packaged crate exits 0 from `cargo test` with 0 passed tests (for example, all tests are `#[ignore]` or filtered out).
  - **Affected audience/state:** Contributor inspecting the failure output of `cargo xtask packaged-tests`.
  - **Consequence:** The message says `"cargo test passed without running a test"`, which matches the case where tests are absent or ignored (ignored tests are not run), and only differs slightly in phrasing from `docs/ci.md`'s `"when no test passed"`. No wrong action or impairment identified.
- **Severity / rationale:** `INFORMATIONAL` (no identified adverse consequence).
- **Prevalence:** 1 error string in `xtask/src/packaged_tests.rs`.
- **Origin:** `PRE_EXISTING` (from `642e0475`, exposed by `docs/ci.md` update in `16c6deac`).
- **Intentionality:** `NO`.
- **Disclosure by audience:** `DISCLOSED` in source.
- **Disposition:** `ACCEPTED` (no adverse consequence).
- **Decision relevance:** None.
- **Next check:** None.

---

## 5. Additional Non-Defect Usability Observations

1. **Output ordering on passing-run cleanup failure (`repo:xtask/src/packaged_tests.rs#L60,L109@16c6deac4f39969464947ffdf28caa962749689a`):** `run_in_scratch` prints `xtask: packaged <unpacked_name>: <passed> tests passed from the unpacked archive` to `stdout` before `close_scratch` runs. If removal fails, `stderr` prints `xtask: failed to remove scratch directory <path>: <source>` and the process exits 1. For a human reader this clearly communicates both that the tests passed and why the step still exited 1; callers must check exit status rather than only grepping stdout.
2. **Missing path in `create_dir_all` error (`repo:xtask/src/packaged_tests.rs#L79-L80@16c6deac4f39969464947ffdf28caa962749689a`):** `std::fs::create_dir_all(&unpack_into)` wraps its `io::Error` as `"failed to create a scratch directory"` without naming `unpack_into`, unlike `require_outside_workspace` (L226) and `finish_with_cleanup` (L201) which include the path. Still actionable via the preserved `io::Error`.
3. **Debug formatting of exit code in `require_tool_in_path` (`repo:xtask/tests/packaged_tests.rs#L147-L150@16c6deac4f39969464947ffdf28caa962749689a`):** Prints `(exit {:?})` (e.g., `(exit Some(1))` or `(exit None)`), slightly raw in a panic message but unambiguously names the tool and `--version` command.
4. **Shared `run_command` spawn path (`repo:xtask/src/packaged_tests.rs#L35@16c6deac4f39969464947ffdf28caa962749689a`, `repo:xtask/src/main.rs#L161@16c6deac4f39969464947ffdf28caa962749689a`):** `run_packaged_tests` calls pre-existing `crate::run_command("cargo", &["package", ...])`, whose spawn failure still maps to `Error::Usage`. Because `read_workspace()` runs first (L25) and spawns `cargo` via `captured()` using `Error::WithSource`, a missing `cargo` binary still fails with `Error::WithSource` and exit 1.
5. **PR body #1114 overlap note (`pr-1130-body.md#L151`):** `git merge-tree` against #1114 is explicitly scoped to `7dab12f6`. Commit `16c6deac` modified only files already touched at `7dab12f6` (`CHANGELOG.md`, `docs/ci.md`, `xtask/src/main.rs`, `xtask/src/packaged_tests.rs`, `xtask/tests/packaged_tests.rs`), so it did not invalidate the file-overlap list.

---

## 6. Limits

- This is a simulated reader assessment based strictly on source inspection (`SOURCE`); it is not an empirical usability study.
- Per First deposition rules, no tests, cargo commands, or probes were executed; runtime behavior, test pass/fail results, mutant calibration, and hosted CI logs are outside Watson's first-read basis.
- PR #1114's branch contents and issues #1120, #1131, #1136, and #1142 were not fetched directly; assessment of Round 3 findings relies on `$TMPDIR/…` and the artifacts listed in Section 1.
- No Repair Menu is produced here; repair proposals and probe dispositions belong to recall.
