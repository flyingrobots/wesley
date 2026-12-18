# Decision Check — Case `wesley-pr1130-r7` (Round 4)

## 1. Check Header

- **Case ID:** `wesley-pr1130-r7` (Round 4 of `github:flyingrobots/wesley/pull/1130`)
- **Target:** GitHub PR `flyingrobots/wesley#1130` (`fix(cli-canon): build the crate tests from the packaged crate`) at head `16c6deac4f39969464947ffdf28caa962749689a`
- **Checked draft:** `$TMPDIR/…` and `$TMPDIR/…` (edition 2; `case-input-sha256: 454a0780adf7adac5d7dae3df9b677eb986d7c9ee27cf7746039594cf8c9b672`)
- **Actual reviewer basis:** `FRESH_AGENT`
- **Prior exposure:** None (fresh subagent context; zero prior exposure to Round 1–4 drafting or sibling deliberations prior to reading the supplied packet, frozen testimonies, and subject worktree).
- **Author overlap:** None (authored no commits on PR #1130, no Round 4 role testimony, and no edition of `case.json` or `CASE_FILE.md`).
- **Plain voice:** `true`
- **Cross-examination sampling:** Not assigned in `packets/checker.md`; all mandatory checks (decision obligations, round-budget override, Round 3 repairs, Round 4 findings, material reassurances, repair proposals, probe dispositions, and draft decision) were checked directly against source bytes and captured artifacts.
- **Exact draft decision:** `READY`
- **Recommendation:** `revise and recheck`

> **Summary of recommendation:** The substantive `READY` decision for PR #1130 at `16c6deac4f39969464947ffdf28caa962749689a` holds: all five Round 3 required repairs are verified against source and execution artifacts, no open CRITICAL/HIGH/MODERATE or `REQUIRED_REPAIR` finding exists, and `F-19`..`F-23` are properly classified (`FOLLOW_UP` / `ACCEPTED`). However, edition 2 of `case.json` / `CASE_FILE.md` contains four case-record factual and schema defects that must be corrected before issuing: (1) `W-P-9` fabricates descriptions of `BP-A-9` and `BP-A-11`, (2) `W-P-8` attributes symlink and error-preservation probes never executed in `BP-A-1..BP-A-6, BP-A-10`, (3) `notes.coverage_limits` overstates Windows hosted CI coverage (the Windows workflow job does not run `xtask` or `wesley-cli-canon`), and (4) `W-P-1`..`W-P-4`, `W-P-8`, and `W-P-9` use non-canonical probe disposition enums, plus `F-20` cites blank `CHANGELOG.md#L28` instead of `L29`. No original testimony or repository code needs re-adjudication; revise `case.json` to edition 3 and recheck.

---

## 2. Materials Inspected and Direct Verification

### Case artifacts read
- `$TMPDIR/…`
- `$TMPDIR/…` and `$TMPDIR/…`
- `$TMPDIR/…`
- `$TMPDIR/…`
- `$TMPDIR/…`
- `$TMPDIR/…`
- `$TMPDIR/…`
- `$TMPDIR/…`
- `$TMPDIR/…`
- `$TMPDIR/…`
- `$TMPDIR/…`
- `$TMPDIR/…`

### Underlying source and execution artifacts spot-checked directly
- `subject-wt` files at `16c6deac4f39969464947ffdf28caa962749689a`:
  - `xtask/src/packaged_tests.rs`, `xtask/tests/packaged_tests.rs`, `xtask/src/main.rs`, `xtask/src/preflight.rs`
  - `docs/ci.md`, `CHANGELOG.md` (lines 1–120), `docs/rust-standard.md` (§8–§16), `docs/testing-standard.md` (rules 5–12)
  - `crates/wesley-cli-canon/README.md`, `crates/wesley-cli-canon/Cargo.toml`
  - `.github/workflows/rust-native.yml`
- Captured execution logs & mutant artifacts:
  - `holmes/evidence/packaged-tests-gate.log`, `holmes/evidence/xtask-unit-tests.log`, `holmes/evidence/xtask-integration-tests.log`
  - `moriarty/probes/probe_results.txt`
  - `moriarty/mutants/*/{result.json,stdout.txt}` and both `packaged-tests-tempdir-error-stringified*/mutant.patch`
- Read-only `git` verification in `$TMPDIR/…`:
  - `git status --short` (empty; clean detached worktree)
  - `git rev-parse HEAD` -> `16c6deac4f39969464947ffdf28caa962749689a`
  - `git merge-base HEAD 39d785a8f687e1a4708ec64187b2f83ce5592294` -> `39d785a8f687e1a4708ec64187b2f83ce5592294`
  - `git merge-base HEAD abed40fd3d59ca08682624cb00b3747c11187e1d` -> `39d785a8f687e1a4708ec64187b2f83ce5592294`
  - `git merge-base --is-ancestor fe7807f09dfb15ae34a480688380563884142876 HEAD` -> exit `0` (`YES`)
  - `git show --no-patch --format="%h %s"` on all 15 commit SHAs cited in `pr-1130-body.md` -> all 15 resolve with matching subjects
  - `git merge-tree --write-tree 16c6deac4f39969464947ffdf28caa962749689a abed40fd3d59ca08682624cb00b3747c11187e1d` -> exit `0`, tree `84d34b40d343ac2e7a0f2c45cb136580fff928f6`

---

## 3. Checked IDs and Per-ID Results

### 3.1 Protocol, Header, and Round-Budget Override

| Checked ID | Subject | Result | Evidence and Verification |
| --- | --- | --- | --- |
| `HEADER-BASIS` | `sealed_basis` and `review_basis` (`DELTA_ANCESTOR`, `fe7807f0` -> `16c6deac`) | `HOLDS` | Direct `git` checks in `subject-wt` confirmed clean HEAD `16c6deac4f39969464947ffdf28caa962749689a`, merge-base `39d785a8f687e1a4708ec64187b2f83ce5592294` (matching `pr-1130.json` `baseRefOid`), clean textual merge with `abed40fd3d59ca08682624cb00b3747c11187e1d`, and `fe7807f09dfb15ae34a480688380563884142876` is an ancestor of `16c6deac`. |
| `ROUND-BUDGET` | Round-budget override (`round: 4 > round_budget: 3`) | `HOLDS` | `prior-round-3-case.md#L64-L81` records `CRITICAL: 0`, `HIGH: 0`, `MODERATE: 0`, `LOW: 16`, `INFORMATIONAL: 2`, `UNKNOWN: 0`; all five Round 3 required repairs (`F-9`, `F-12`, `F-13`, `F-15`, `F-18`) were `LOW`. Under `references/records.md#L326-L330`, continuing past `round_budget` is permitted when no CRITICAL or HIGH finding is open and the case records that it exceeded the budget and why (`header.round_budget_note` does so accurately). |

### 3.2 Round 3 Required Repairs (Acceptance Criterion 5)

| Checked ID | Repair | Result | Evidence and Verification |
| --- | --- | --- | --- |
| `F-9` / `R-5` | Narrow `docs/ci.md#L97` claim and disclose above-workspace / absolute-path limit | `HOLDS` | Direct read of `repo:docs/ci.md#L97@16c6deac4f39969464947ffdf28caa962749689a` confirms exact wording: *"It fails when a test or documentation example among the targets plain `cargo test` builds reads a file outside the archive through a path that stays in the workspace, which the workspace tests cannot see, and when no test passed. A relative path that climbs above the workspace root or an absolute path is not caught by this layout."* Matches `xtask/src/packaged_tests.rs#L76-L130` (`cargo test --locked --offline`, depth-mirrored `unpack_into`, `passed_test_count == 0`). Also closes `F-17`'s "no test ran" wording item. |
| `F-12` / `R-1` | Explicit `TempDir::close()` in `xtask/src/packaged_tests.rs` (`docs/rust-standard.md` §13) | `HOLDS` | Direct read of `repo:xtask/src/packaged_tests.rs#L51-L61,L113-L116,L193-L218,L409-L468@16c6deac4f39969464947ffdf28caa962749689a` confirms zero `?` operators between `tempfile::tempdir()` (`L51`) and `close_scratch(scratch, outcome)` (`L60`). `finish_with_cleanup` unconditionally invokes `close()`, returns `Error::with_source` naming `scratch_path` on `(Ok(()), Err(source))`, and writes the error + path to `stderr` while returning `run_error` on `(Err(run_error), Err(source))`. Verified executed in `holmes/evidence/xtask-unit-tests.log` (both unit tests passed), `moriarty/mutants/packaged-tests-swallows-close-error-in-finish/stdout.txt` (mutant killed by exact assertion), and `moriarty/probes/probe_results.txt` (`P2a`/`P2b` live `chmod 0555` removal failures). `CHANGELOG.md#L29` documents explicit cleanup. Omitted `docs/ci.md` sentence is separately tracked as `F-20`. |
| `F-13` / `R-2` | `cargo`/`tar --version` check in `xtask/tests/packaged_tests.rs` (`docs/testing-standard.md` rule 8) | `HOLDS` | Direct read of `repo:xtask/tests/packaged_tests.rs#L87-L88,L138-L174@16c6deac4f39969464947ffdf28caa962749689a` confirms `packaged_tests()` calls `require_tools()` at `L88` before spawning `xtask`, checking `["cargo", "tar"]` via `<tool> --version` and panicking with the tool name on spawn failure or non-zero exit. Verified executed in `holmes/evidence/xtask-integration-tests.log` (4/4 passed including `missing_required_tool_on_path_is_reported_by_name`), `moriarty/mutants/packaged-tests-tool-check-ignores-path-override/stdout.txt` (mutant killed by exact assertion), and `moriarty/probes/probe_results.txt` (`P3a`/`P3b` panicked at `L159` naming `tar`). |
| `F-18` / `R-4` | `Error::WithSource` in `xtask/src/main.rs` and all 5 I/O & JSON sites in `xtask/src/packaged_tests.rs` (`docs/rust-standard.md` §9.4) | `HOLDS` | Direct read of `repo:xtask/src/main.rs#L49-L52,L229-L277@16c6deac4f39969464947ffdf28caa962749689a` confirms `Error::WithSource`, `Display`, `std::error::Error::source` returning `Some(source.as_ref())`, and `EXIT_FAILURE` (1) without usage banner. Direct read of `repo:xtask/src/packaged_tests.rs#L51-L52,L79-L80,L189-L190,L201-L207,L224-L227,L238-L241,L376-L406` confirms all 5 refactored sites plus the new cleanup error site use `Error::with_source`, with zero remaining stringified `std::error::Error` calls into `Error::Usage`. Verified executed in `holmes/evidence/xtask-unit-tests.log`, `moriarty/mutants/packaged-tests-stringifies-json-source/stdout.txt` (mutant killed), and `moriarty/probes/probe_results.txt` (`P1a`/`P1b`/`P1c`/`P1e` all exit 1 with clean stderr). Pre-existing `main.rs` helpers stayed untouched per Round 3 `RUL-5`. |
| `F-15` / `R-3` | PR body commits, `origin/main` merges, test counts/names, timings, and hosted CI | `HOLDS` | Verified `evidence/case/pr-1130-body.md` against `git` and `subject-wt`: all 15 cited SHAs resolve with matching subjects; merges `bcaf2735` and `a43f3e03` (`39d785a8`) match git history; all 9 unit test names and 4 integration test names match source 1-for-1; Table 1 timings are commit-tagged; author-time observations are explicitly labeled; `evidence/case/pr-1130.json` confirms `headRefOid: 16c6deac4f39969464947ffdf28caa962749689a` with 10/10 checks `SUCCESS`. Minor phrasing counts ("five" vs 6 `Error::with_source` sites; "Both" vs 3 cargo invocations) are recorded in `F-23`. |

### 3.3 Round 4 Findings (`F-19`..`F-23`), Rulings (`RL-1`, `RL-2`), and Adverse-Consequence Rule

| Checked ID | Disposition / Severity | Result | Evidence and Verification |
| --- | --- | --- | --- |
| `F-19` | `FOLLOW_UP` / `LOW` / `CONFIRMED` | `HOLDS` | Confirmed directly at `repo:xtask/tests/packaged_tests.rs#L134-L138,L176-L177@16c6deac4f39969464947ffdf28caa962749689a`: the 4-line `.cargo/config.toml` comment sits above `fn require_tool_in_path` instead of `#[test] fn a_cargo_configuration_above_the_scratch_directory_does_not_carry_a_build_into_the_next_run`. Fails adverse-consequence rule for `REQUIRED_REPAIR`: violates no binding acceptance gate, induces no immediate wrong action, and impairs neither runtime integrity nor test oracle. Properly listed in `Batched follow-ups`. |
| `F-20` | `FOLLOW_UP` / `LOW` / `CONFIRMED` | `FAILS` *(citation erratum only; disposition HOLDS)* | **Substance & disposition hold:** `docs/ci.md#L97` omits mention of scratch-directory removal failure, contains no false claim (acceptance criterion 4 holds), Round 3 `R-1` acceptance (`prior-round-3-case.md#L550`) did not require a `docs/ci.md` line, and runtime stderr prints the exact path and OS error (`P2a`/`P2b`). `FOLLOW_UP` (`LOW`) is sound under the adverse-consequence rule. **Citation error in `case.json`:** `case.json#L87,L95` cites `repo:CHANGELOG.md#L28@16c6deac4f39969464947ffdf28caa962749689a`, which is a blank line; the actual `#1131` changelog entry is on **line 29** (`repo:CHANGELOG.md#L29@16c6deac4f39969464947ffdf28caa962749689a`). |
| `F-21` | `FOLLOW_UP` / `LOW` / `CONFIRMED` | `HOLDS` | Confirmed directly at `repo:xtask/src/packaged_tests.rs#L161-L168@16c6deac4f39969464947ffdf28caa962749689a` and `BLIND_PASS.md` `BP-A-8`: `read_workspace()` returns `Err(command_failed(label, &output))` without printing `output.stderr`. Fails closed with exit 1 and names the exact failing command (`cargo metadata --format-version 1 --no-deps --locked`). Fails adverse-consequence rule for `REQUIRED_REPAIR` (same diagnostic-ergonomics family as `#1142`/`F-11`). `FOLLOW_UP` (`LOW`) holds. |
| `F-22` | `FOLLOW_UP` / `LOW` / `CONFIRMED` | `HOLDS` | Confirmed directly at `repo:xtask/src/main.rs#L150-L161@16c6deac4f39969464947ffdf28caa962749689a` and `repo:xtask/src/packaged_tests.rs#L35@16c6deac4f39969464947ffdf28caa962749689a`, plus Moriarty corrected `P1d`. Pre-existing shared `xtask` helper explicitly placed outside PR #1130 scope by Round 3 `RUL-5` / `R-4`, and unreachable from a missing `cargo` at startup because `read_workspace()` spawns `cargo` first via `captured()` (`Error::WithSource`, exit 1). `FOLLOW_UP` (`LOW`) holds. |
| `F-23` | `ACCEPTED` / `INFORMATIONAL` / `CONFIRMED` | `HOLDS` | Combines `M-F-4` (2 surviving wiring mutants whose live production paths passed in `P1c` and `P2a`/`P2b`), `W-F-3` ("when no test passed" vs "cargo test passed without running a test"), and `BP-F-3` (5 refactored + 1 new = 6 `Error::with_source` sites; 3 cargo invocations where 2 pass `--offline` and `cargo metadata --no-deps` requires no network). Under `references/records.md#L220-L221`, `INFORMATIONAL` findings have no identified adverse consequence and cannot be `REQUIRED_REPAIR`; `ACCEPTED` holds. *(Minor note: `F-23.sources` lists only `packaged_tests.rs#L51-L116`, omitting `L126`, `docs/ci.md#L97`, and `pr-1130-body.md#L46,L92`.)* |
| `RL-1` | Ruling: Round 3 required repairs verified | `HOLDS` | Supported by source inspection, Holmes logs, Moriarty live probes and mutant kills, Watson, and Fresh Blind Pass. |
| `RL-2` | Ruling: Round 4 findings non-blocking; Watson recall | `HOLDS` | Supported by `WATSON_REPAIRS.md` and direct adverse-consequence verification above. |

### 3.4 Material Reassurances and Coverage Limits

| Checked ID | Reassurance / Note | Result | Evidence and Verification |
| --- | --- | --- | --- |
| `REASSURE-CI-WIN` | `notes.coverage_limits[0]`: *"Local execution ran on macOS arm64 with Rust 1.100.1; Linux and Windows execution relies on reported hosted CI checks (10/10 green at 16c6deac)."* | `FAILS` | Direct read of `repo:.github/workflows/rust-native.yml#L153-L168@16c6deac4f39969464947ffdf28caa962749689a` proves the hosted Windows job (`Windows artifact replacement`) runs ONLY `wesley-bin` (`artifact_windows`, `cli emit_destination`) and `wesley-core` tests (`directive_definitions`, `enum_directives`, `ir_json_contract`, `parser_corpus`). It does **not** run `cargo xtask preflight`, `cargo xtask packaged-tests`, `cargo test -p xtask`, or `cargo test -p wesley-cli-canon` (also explicitly flagged in `BLIND_PASS.md#L334`). Hosted CI covers Linux (`ubuntu-latest`) for `packaged-tests`, `xtask`, and `wesley-cli-canon` (10/10 checks green in `pr-1130.json`), plus Linux MSRV `check`; **Windows execution of the changed `xtask` gate and `wesley-cli-canon` is untested** (neither locally nor in hosted CI). Overstating Windows CI coverage is a material reassurance failure in `CASE_FILE.md`. Additionally, local full `cargo xtask preflight` and `legacy-preflight` were not re-executed in Round 4 (targeted checks ran locally; full preflight/hygiene rely on reported hosted Linux CI). |
| `REASSURE-RED` | `notes.coverage_limits[1]`: *"Author-time RED runs remain REPORTED provenance."* | `HOLDS` | Accurately distinguishes author-time red runs (`REPORTED`) from Round 4 `EXECUTED` mutant kills (`M-A-5`) and adversarial probes (`BP-A-1`..`BP-A-6`). |
| `REASSURE-SCOPE` | `notes.coverage_limits[2]`: *"Paths climbing above the workspace root or absolute paths remain disclosed out-of-scope limits of the unpack-depth layout."* | `HOLDS` | Verified in `repo:docs/ci.md#L97@16c6deac4f39969464947ffdf28caa962749689a` and `prior-round-3-case.md#L420` (`RUL-3`). |
| `REASSURE-BLIND` | `notes.fresh_blind_pass` & `notes.watson_recall` | `HOLDS` | Verified against `BLIND_PASS.md` (zero prior findings read; zero blocking findings) and `WATSON_REPAIRS.md` (same-agent recall preserving frozen `WATSON_FIRST.md`). |
| `COVERAGE-MATRIX` | `coverage_matrix: []` | `HOLDS` | Stateful code review remains N/A (same as Round 3 `prior-round-3-case.md#L53`: no polling, retries, saved evidence, readiness decisions, or recovery commands in the changed code). |

### 3.5 Repairs and New Claims in Proposed Repairs

- **`REQUIRED_REPAIR` count:** `0` (`path_to_ready: []`). Verified: no finding meets the adverse-consequence rule for `REQUIRED_REPAIR`.
- **Optional follow-up repair proposals (`WATSON_REPAIRS.md` `W-R-1`..`W-R-4`):**
  - `W-R-1` (`F-19`): Moving the 4-line comment above `#[test] fn a_cargo_configuration_above_the_scratch_directory_does_not_carry_a_build_into_the_next_run` is sound and introduces no new guarantee. *(Minor note: `WATSON_REPAIRS.md#L60` cites `L135-L138` and `L177`; actual lines in `subject-wt/xtask/tests/packaged_tests.rs` are `L134-L137` and `L176`/`L177`. `case.json` `F-19` already has the correct `L134-L138` and `L176-L178`.)*
  - `W-R-2` (`F-21`): Replaying `output.stderr` via `eprint!("{}", String::from_utf8_lossy(&output.stderr))` before returning `Err(command_failed(label, &output))` in `read_workspace()` (`L166-L168`) matches `require_success()` (`L247`) and invents no new claim.
  - `W-R-3` (`F-20`): One-sentence addition to `docs/ci.md#L97` matches `finish_with_cleanup` (`L193-L218`) accurately.
  - `W-R-4` (`F-22`): Migrating `run_command_with_label` (and optionally `git_output`/`git_status_success`) in `xtask/src/main.rs` accurately notes the dependency on auditing existing `xtask` tests for exit-2 assertions.

### 3.6 Probe Dispositions (`W-P-1`..`W-P-9`)

Per `references/records.md#L258-L265`, canonical probe disposition enums are `PROMOTE`, `MINIMIZE_THEN_PROMOTE`, `RETAIN_IN_SPECIALIZED_SUITE`, and `ARCHIVE`.

| Probe ID | Draft Disposition / Status | Result | Evidence and Verification |
| --- | --- | --- | --- |
| `W-P-1` | `ALREADY_COVERED` / `VALIDATED` | `FAILS` *(enum schema only; substance HOLDS)* | Verified all 3 calibration mutants (`packaged-tests-swallows-close-error-in-finish`, `packaged-tests-stringifies-json-source`, `packaged-tests-tool-check-ignores-path-override`) exited `101` with exact diagnostic `expected_red` failures in `moriarty/mutants/*/stdout.txt`. Substance (`VALIDATED`, already covered by maintained tests) holds, but `"ALREADY_COVERED"` is not a canonical `records.md` enum (`WATSON_REPAIRS.md#L118` used canonical `PROMOTE`). |
| `W-P-2` | `ARCHIVE_FAULTY_PROBE` / `ARCHIVED` | `FAILS` *(enum schema only; substance HOLDS)* | Verified Moriarty initial `P1d` (`moriarty/probes/probe_results.txt`) and contaminated Mutant 5 (`moriarty/mutants/packaged-tests-tempdir-error-stringified/result.json`) are preserved unaltered with explicit corrections (`MORIARTY.md#L257-L261`) and excluded from verdicts. Canonical enum is `"ARCHIVE"` (not `"ARCHIVE_FAULTY_PROBE"`). *(Hygiene note: faulty `packaged-tests-tempdir-error-stringified` and clean rerun `packaged-tests-tempdir-error-stringified-clean` share `"name": "packaged-tests-tempdir-error-stringified"` with two different `patch_sha256` values — `fd036401...` vs `b795bd7a...` — due to `diff -u` header timestamps/paths on identical code hunks; noted per `records.md#L409-L410`.)* |
| `W-P-3` | `ARCHIVE_AS_EVIDENCE` / `ARCHIVED` | `FAILS` *(enum schema only; substance HOLDS)* | Verified `P1a`, `P1b`, `P1c`, `P1e`, `P3a`, `P3b` in `moriarty/probes/probe_results.txt`; archiving as investigative evidence is sound. Canonical enum is `"ARCHIVE"`. |
| `W-P-4` | `ARCHIVE_AS_EVIDENCE` / `ARCHIVED` | `FAILS` *(enum schema only; substance HOLDS)* | Verified `P2a`/`P2b` in `moriarty/probes/probe_results.txt` and surviving wiring mutants (`packaged-tests-drops-scratch-without-close`, `packaged-tests-tempdir-error-stringified-clean`) in `moriarty/mutants/*/result.json`. Archiving to avoid platform-fragile `chmod 0555` tests in default preflight is sound. Canonical enum is `"ARCHIVE"` (also note the clean rerun is the clean rerun of Mutant 5, not a separate "Mutant 6"). |
| `W-P-5` | `MINIMIZE_THEN_PROMOTE` / `PROPOSED` | `HOLDS` | Canonical enum; properly `PROPOSED` and linked to optional follow-up `W-R-4`/`F-22`; does not block `READY`. |
| `W-P-6` | `MINIMIZE_THEN_PROMOTE` / `PROPOSED` | `HOLDS` | Canonical enum; properly `PROPOSED` and linked to optional follow-up `W-R-2`/`F-21` (batchable into `#1142`); does not block `READY`. |
| `W-P-7` | `MINIMIZE_THEN_PROMOTE` / `PROPOSED` | `HOLDS` | Canonical enum; properly `PROPOSED` and consolidates with Round 3 `P-3`/`F-8` under `#1142`; does not block `READY`. |
| `W-P-8` | `ARCHIVE_AS_EVIDENCE` / `ARCHIVED` | `FAILS` *(factual misdescription + enum schema)* | **Factual contradiction:** `case.json#L271` describes `BP-A-1..BP-A-6, BP-A-10` as *"Adversarial archive/symlink/config/path/error-preservation probes"*. Direct read of `BLIND_PASS.md#L183-L235,L260-L266` and `WATSON_REPAIRS.md#L180-L195` shows **zero symlink probes and zero error-preservation probes** in `BP-A-1..BP-A-6, BP-A-10` (they tested `examples/demo.rs` outside read, `src/lib.rs` unit-test outside read, runtime `std::fs::read_to_string` outside read, zero/ignored-only tests, `CARGO_TERM_COLOR=always`, ambient `CARGO_BUILD_BUILD_DIR`/`CARGO_TARGET_DIR`/`CARGO_BUILD_TARGET_DIR`, and the 6-variant downstream `.crate` test matrix). Archiving is sound, but the rationale must match what was actually executed and use canonical enum `"ARCHIVE"`. |
| `W-P-9` | `ARCHIVE_AS_EVIDENCE` / `ARCHIVED` | `FAILS` *(fabricated probe descriptions + enum schema)* | **Factual contradiction:** `case.json#L279` describes `BP-A-9, BP-A-11` as *"Source audits (clean merge against abed40fd, std/dependency/clippy hygiene)"*. Direct read of `BLIND_PASS.md#L252-L258,L268-L274` and `WATSON_REPAIRS.md#L196-L202` shows `BP-A-9` was **comment placement and readability in `xtask/tests/packaged_tests.rs`** (which raised `BP-F-1`/`F-19`) and `BP-A-11` was **PR body and documentation fact-check against source** (which raised `BP-F-3`/`F-23`). Clean merge against `abed40fd` was Holmes `H-C-12`, not a Blind Pass probe. Archiving is sound, but the rationale must describe `BP-A-9` and `BP-A-11` accurately and use canonical enum `"ARCHIVE"`. |

### 3.7 Draft Decision Check

| Checked ID | Subject | Result | Evidence and Verification |
| --- | --- | --- | --- |
| `DECISION` | Draft decision: `READY` | `HOLDS` *(substantively; blocked from immediate issue only by case-record errata `CE-1`..`CE-4` below)* | Checked against acceptance criteria 1–5 and `references/records.md#L291-L330`: (a) zero `CRITICAL`, `HIGH`, or `MODERATE` findings (`0/0/0`); (b) zero `REQUIRED_REPAIR` or `INVESTIGATE` findings (`path_to_ready: []`); (c) all five Round 3 required repairs (`F-9`, `F-12`, `F-13`, `F-15`, `F-18`) are verified at `16c6deac4f39969464947ffdf28caa962749689a`; (d) `F-19`..`F-22` are `LOW` `FOLLOW_UP` (listed under `Batched follow-ups`) and `F-23` is `INFORMATIONAL` `ACCEPTED`; (e) round-budget override (`4 > 3`) is permitted and recorded. Once the four case-record inaccuracies in `case.json` are corrected (edition 3) and rechecked, `READY` is fully warranted. |

---

## 4. Incomplete Checks and Decision Relevance

1. **Windows execution of `xtask packaged-tests` and `wesley-cli-canon`:** Not executed locally (macOS host) and **not executed by hosted Windows CI** (`repo:.github/workflows/rust-native.yml#L153-L168@16c6deac4f39969464947ffdf28caa962749689a` runs only `wesley-bin` and `wesley-core` tests on Windows). Decision relevance: does not block scoped `READY` (consistent with Round 3's accepted coverage limit and repository CI scope), **provided** `notes.coverage_limits` discloses this limit accurately instead of claiming Windows execution is covered by hosted CI.
2. **Full local `cargo xtask preflight` and `cargo xtask legacy-preflight`:** Not re-executed locally in Round 4 (targeted `fmt`, `clippy`, `rust-file-limits`, `docs-check`, `xtask` unit/integration, `wesley-cli-canon`, and `packaged-tests` ran locally); hosted Linux CI (`Rust product preflight` and `Repository hygiene preflight`) reported `SUCCESS` at `16c6deac` (`evidence/case/pr-1130.json`). Decision relevance: non-blocking once noted in `coverage_limits`.
3. **MSRV (`1.88`) and Linux (`ubuntu-latest`) execution:** Relies on reported hosted CI checks (`Minimum supported Rust`, `Rust product preflight`) at `16c6deac`. Decision relevance: non-blocking; accurately scoped as `REPORTED`.

---

## 5. Proposed Errata and Required Revisions Before Issue

Do not alter original testimonies (`HOLMES.md`, `WATSON_FIRST.md`, `WATSON_REPAIRS.md`, `MORIARTY.md`, `BLIND_PASS.md`). Update `front/case.json`, append corresponding errata entries (or record the edition 2 -> edition 3 corrections), rebuild edition 3 via `scripts/build_case.py`, and recheck:

1. **`CE-1` (Fix `W-P-9` rationale and enum in `case.json`):**
   - **Original assertion (edition 2):** `W-P-9` describes `BP-A-9, BP-A-11` as `"Source audits (clean merge against abed40fd, std/dependency/clippy hygiene)"` with disposition `"ARCHIVE_AS_EVIDENCE"`.
   - **Correction:** Change disposition to canonical `"ARCHIVE"` (optional operational note `ARCHIVE_AS_EVIDENCE` in `rationale`/`notes`) and correct rationale to describe what `BP-A-9` and `BP-A-11` actually checked: *"Source-only inspection checks (BP-A-9 comment placement in xtask/tests/packaged_tests.rs; BP-A-11 PR body and documentation fact-check against source) archived as Round 4 verification evidence; AGENTS.md and docs/testing-standard.md forbid prose/source string-search tests."*
   - **Affected decision:** None (case-record accuracy only; `READY` unchanged).

2. **`CE-2` (Fix `W-P-8` rationale and enum in `case.json`):**
   - **Original assertion (edition 2):** `W-P-8` describes `BP-A-1..BP-A-6, BP-A-10` as `"Adversarial archive/symlink/config/path/error-preservation probes"` with disposition `"ARCHIVE_AS_EVIDENCE"`.
   - **Correction:** Change disposition to canonical `"ARCHIVE"` and correct rationale to describe the actual probes executed in `BLIND_PASS.md`: *"Adversarial packaged-target, environment-isolation, and downstream-matrix probes (example/unit/runtime outside reads, zero/ignored-only tests, CARGO_TERM_COLOR=always, ambient CARGO_BUILD_BUILD_DIR/CARGO_TARGET_DIR/CARGO_BUILD_TARGET_DIR, and 6-variant downstream .crate cargo test matrix) that all passed at 16c6deac; redundant with maintained unit/integration coverage or unsuitable for default preflight runtime."*
   - **Affected decision:** None (case-record accuracy only; `READY` unchanged).

3. **`CE-3` (Correct `notes.coverage_limits` Windows CI reassurance in `case.json`):**
   - **Original assertion (edition 2):** `"Local execution ran on macOS arm64 with Rust 1.100.1; Linux and Windows execution relies on reported hosted CI checks (10/10 green at 16c6deac)."`
   - **Correction:** Replace with an accurate statement grounded in `.github/workflows/rust-native.yml#L153-L168` and `pr-1130.json`: *"Local execution ran targeted checks (fmt, clippy, rust-file-limits, docs-check, xtask unit/integration, wesley-cli-canon, packaged-tests) on macOS arm64 with Rust 1.100.1. Full preflight, Linux (ubuntu-latest), and MSRV 1.88 execution rely on reported hosted CI checks (10/10 green at 16c6deac). Hosted Windows CI ('Windows artifact replacement') runs only wesley-bin and wesley-core suites and does not execute xtask packaged-tests or wesley-cli-canon, so Windows execution of the changed gate remains untested."*
   - **Affected decision:** None (removes an overstated material reassurance; `READY` remains scoped and valid).

4. **`CE-4` (Normalize canonical probe disposition enums on `W-P-1`..`W-P-4` and fix `F-20` `CHANGELOG.md` line citation):**
   - **Original assertions (edition 2):**
     - `W-P-1` uses `"ALREADY_COVERED"`; `W-P-2` uses `"ARCHIVE_FAULTY_PROBE"`; `W-P-3` and `W-P-4` use `"ARCHIVE_AS_EVIDENCE"` (and `W-P-4` refers to `"Mutants 3, 6"` instead of Mutant 3 and the clean rerun of Mutant 5).
     - `F-20` mechanism and `sources` cite `CHANGELOG.md#L28` (blank line) instead of `CHANGELOG.md#L29`.
   - **Correction:** Use canonical `references/records.md` enums (`"PROMOTE"` for `W-P-1`, `"ARCHIVE"` for `W-P-2`, `W-P-3`, `W-P-4`), optionally retaining operational labels in `notes`/`rationale`; update `W-P-4` probe text to `M-A-6 surviving wiring mutants (Mutant 3, clean rerun of Mutant 5)`; update `F-20` citation from `CHANGELOG.md#L28` to `CHANGELOG.md#L29`. *(Optionally add `docs/ci.md#L97`, `xtask/src/packaged_tests.rs#L126`, and `evidence/case/pr-1130-body.md#L46,L92` to `F-23.sources` for completeness.)*
   - **Affected decision:** None (schema and citation hygiene only; `READY` unchanged).

---

## 6. Final Verdict of Decision Check

- **Draft decision checked:** `READY`
- **Recommendation:** `revise and recheck`
- **Condition for immediate issuance after revision:** Apply `CE-1` through `CE-4` to `front/case.json`, render edition 3 via `scripts/build_case.py`, and recheck the revised `case.json`/`CASE_FILE.md` (no further investigator or repair round is needed; `READY` stands).

---

## 7. Edition 3 Recheck

- **Recheck date:** 2026-12-17 20:34 UTC-8
- **Reviewer basis:** `FRESH_AGENT` (same checker context continuing from edition 2 check above; original edition 2 check preserved verbatim in Sections 1–6)
- **Rechecked edition:** Edition 3 (`case-input-sha256: a22439683601b9606c35e8c7dc324a1d5e40d591eb2da896260b9278d710e6dc`)
- **Files inspected:**
  - `$TMPDIR/…`
  - `$TMPDIR/…`
  - `$TMPDIR/…`
  - `$TMPDIR/…`

### Per-Item Verification of `CE-1`..`CE-4`

| Item | Checked Location in Edition 3 | Result | Verification |
| --- | --- | --- | --- |
| `CE-1` (`W-P-9`) | `case.json#L306-L312`, `CASE_FILE.md#L323-L330`, `ERRATA.md#L9-L15` | `HOLDS` | Disposition changed to canonical `"ARCHIVE"`; rationale accurately describes `BP-A-9` (comment placement in `xtask/tests/packaged_tests.rs`) and `BP-A-11` (PR body and documentation fact-check against source); original edition 2 assertion preserved in `ERRATA.md`. |
| `CE-2` (`W-P-8`) | `case.json#L296-L304`, `CASE_FILE.md#L314-L321`, `ERRATA.md#L17-L23` | `HOLDS` | Disposition changed to canonical `"ARCHIVE"`; rationale accurately describes `BP-A-1..BP-A-6, BP-A-10` (examples/unit/runtime outside reads, zero/ignored tests, `CARGO_TERM_COLOR=always`, ambient Cargo build/target vars, 6-variant downstream `.crate` matrix) with zero fabricated symlink or error-preservation claims; original assertion preserved in `ERRATA.md`. |
| `CE-3` (`notes.coverage_limits[0]`) | `case.json#L327`, `CASE_FILE.md#L345`, `ERRATA.md#L25-L31` | `HOLDS` | Accurately distinguishes local targeted macOS checks, reported hosted Linux/MSRV CI checks (10/10 green at `16c6deac`), and hosted Windows CI (`.github/workflows/rust-native.yml#L153-L168`, `wesley-bin` and `wesley-core` only; Windows execution of `xtask packaged-tests` and `wesley-cli-canon` remains untested); original assertion preserved in `ERRATA.md`. |
| `CE-4` (`W-P-1`..`W-P-4`, `F-20`, `F-23`) | `case.json#L87,L95,L163-L166,L230-L266`, `CASE_FILE.md#L119,L133,L200-L204,L248-L286`, `ERRATA.md#L33-L39` | `HOLDS` | `W-P-1` normalized to canonical `"PROMOTE"`, `W-P-2`..`W-P-4` normalized to canonical `"ARCHIVE"`, `W-P-4` updated to `"Mutant 3, clean rerun of Mutant 5"`, `F-20` updated to `CHANGELOG.md#L29` in both `mechanism` and `sources`, and `F-23.sources` expanded to include `packaged_tests.rs#L51-L126`, `docs/ci.md#L97`, and `evidence/case/pr-1130-body.md#L46,L92`. |
| Manifest & edition chain | `front/rendered/manifest.json` | `HOLDS` | `current` digest `a22439683601b9606c35e8c7dc324a1d5e40d591eb2da896260b9278d710e6dc` matches both rendered headers; prior editions (`7e6744f2...`, `454a0780...`) remain intact in `versions`. No regressions in `header`, `findings`, `rulings`, `path_to_ready`, `followups`, or `decision`. |

### Updated Verdict (Edition 3)

- **Exact draft decision:** `READY`
- **Updated recommendation:** `issue as drafted`
- **Remaining gaps:** None. All checked IDs (`HEADER-BASIS`, `ROUND-BUDGET`, `F-9`/`R-5`, `F-12`/`R-1`, `F-13`/`R-2`, `F-18`/`R-4`, `F-15`/`R-3`, `F-19`..`F-23`, `RL-1`, `RL-2`, `REASSURE-*`, `W-P-1`..`W-P-9`, `DECISION`) now **HOLD**.

