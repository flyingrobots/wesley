# Watson — Recall, Repair Menu, and Probe Triage (`wesley-pr1114-r3`)

- **Case ID:** `wesley-pr1114-r3`
- **Role / Phase:** Watson — Recall (`plain: true`)
- **Context continuity:** Continuation of the same Watson context that produced the frozen First Deposition (`watson/WATSON_FIRST.md`, preserved unchanged).
- **Target:** GitHub PR `flyingrobots/wesley#1114` at sealed head `719c2893c00169b5b4dc242bb093c55391ed456f` (base / merge-base `182d671518c43c57ae33b53f9e1dbdbe3c8e921e`, `DELTA_ANCESTOR` from Round 2 head `eb3bc1bea1608368db1290c13c35f97c26ad247f`).
- **Prior exposure:** Frozen First Deposition (`watson/WATSON_FIRST.md`), Holmes testimony (`holmes/HOLMES.md`), Moriarty testimony (`moriarty/MORIARTY.md`), Fresh Blind Code Pass testimony (`blind_pass/BLIND_PASS.md`), and provisional findings (`front/rendered/FINDINGS_PROVISIONAL.md`), plus the sealed case artifacts read in First Deposition. No edits were made to `subject-wt` or `watson/WATSON_FIRST.md`.
- **Role boundary:** This document assesses audience impact against the `records.md` adverse-consequence rule, proposes an ordered Repair Menu, and triages all material probes. Final adjudication and decision issuance belong to the front office.

---

## 1. Audience Check Against the `records.md` Adverse-Consequence Rule

Per `records.md`, a finding may be assigned `REQUIRED_REPAIR` only if its status is `CONFIRMED` and its impact chain establishes at least one of:
- **(a)** a violation of a recorded contract or acceptance criterion,
- **(b)** a named audience that would take a wrong action because of it, or
- **(c)** a loss of integrity, security, compatibility, or essential intended use.

`INFORMATIONAL` findings have no identified adverse consequence and cannot be `REQUIRED_REPAIR`. Confirmed findings that do not satisfy the rule default to `FOLLOW_UP` (with `FOLLOW_UP` repair scope) or `ACCEPTED` with an explicit basis.

All four target audiences were checked for every provisional finding (`F-11`, `F-12`, `F-13`, `F-6`, `F-9`, `F-14`):

| Finding | Severity / Status | Maintainer | Release Operator | Contributor | Library User | Meets `REQUIRED_REPAIR`? | Disposition |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `F-11` | `LOW` / `CONFIRMED` | No wrong merge action; production code verified correct on all 6 paths (`H-C-10`, `M-A-6`, `BP-C-5`) and 5 direct calibration mutants killed (`M-A-2`, `BP-A-3`). | No wrong release action; CI `release-gauntlet` runs `release-artifacts` before `publish-crates --execute --skip-checks`, and default `--execute` uses `PreUploadChecks::Run`. | Latent regression-oracle gap only if `publish.rs` or `package_archives.rs` is edited later; zero active defect at head. | Unaffected. | **No** (fails a, b, c at head `719c2893`). | `FOLLOW_UP` (batch into `#1122`) |
| `F-12` | `LOW` / `CONFIRMED` | PR body makes no false claim; omits Rule 4 calibration note for tests 4–5, while `M-A-2` (5 killed mutants) and `BP-A-3` (3 killed controls) independently prove both tests non-vacuous. No wrong merge action. | Unaffected (does not consult PR body calibration notes). | Unaffected (tests in `tests.rs` are clear and accurate). | Unaffected. | **No** (process omission only; independent calibration succeeded, no audience takes a wrong action, no integrity/use loss; see note below). | `FOLLOW_UP` (optional PR-body addendum) |
| `F-13` | `LOW` / `CONFIRMED` | Zero new boolean parameters introduced; `2cd7375d` converted `execute_publish_sequence` to `PreUploadChecks::{Run, Skip}`. Ratchet rule 3 and §8.4 do not fail PR #1114 for pre-existing crate-private helpers. | Unaffected. | Minor pre-existing readability debt at crate-private call sites in `publish.rs`; no wrong action. | Unaffected. | **No** (fails a, b, c; pre-existing out-of-scope internal signatures). | `FOLLOW_UP` (separate `xtask` cleanup) |
| `F-6` | `LOW` / `CONFIRMED` | Already filed in `#1122` (linked in `pr-1114-body.md#L5`); `cargo metadata` (`H-C-8`, `M-A-5`, `BP-A-1`) confirms 0 of 7 current manifests use `[target.*]` or renamed workspace deps. | Unaffected (current dependency order and pins verified correct). | Latent test-helper blind spot (and slightly overstated line 13 doc comment) only if a future PR adds target-scoped/renamed sibling deps; already disclosed via `#1122`. | Unaffected. | **No** (fails a, b, c at head `719c2893`). | `FOLLOW_UP` (tracked in `#1122`) |
| `F-9` | `LOW` / `CONFIRMED` | Already filed in `#1122` (linked in `pr-1114-body.md#L5`); current `VERIFIED_PACKAGE_ARGS` includes `wesley-ir`, `wesley-cli-canon`, `wesley-core` without `--no-verify` (`H-C-9`, `M-A-1`, `BP-C-4`). | Unaffected (`release-check` and `release-artifacts` verify all three crates). | Latent regression-oracle gap only if `VERIFIED_PACKAGE_ARGS` is weakened later; already disclosed via `#1122`. | Unaffected. | **No** (fails a, b, c at head `719c2893`). | `FOLLOW_UP` (tracked in `#1122`) |
| `F-14` | `INFORMATIONAL` / `CONFIRMED` | Matches disclosed PR body scope (`pr-1114-body.md#L31`); no wrong merge action. | Unaffected. | Unaffected. | `docs/architecture.md#L37` lists `wesley-cli-canon` in Table 1 and `docs/README.md#L18` links directly to `crates/wesley-cli-canon/README.md`; no wrong action. | **No** (`INFORMATIONAL` cannot be `REQUIRED_REPAIR`). | `ACCEPTED` (explicit basis: disclosed scope, direct README link, zero adverse consequence) |

### Explicit confirmation on `REQUIRED_REPAIR`

- **`REQUIRED_REPAIR` is empty (0 items).**
- Round 2's required repairs (`F-7` on `RELEASE.md` line 39 and `F-8` on the PR description) and Round 2's resolved follow-ups (`F-3` via `#1130`, `F-4` via `16c26867`) are all verified in place at `719c2893c00169b5b4dc242bb093c55391ed456f`.
- **Note on `F-12`:** `docs/testing-standard.md` Rule 4 asks that a PR say how every new or materially changed load-bearing assertion was demonstrated red, and acceptance criterion 3 references `docs/testing-standard.md`. Because all claims written in `pr-1114-body.md` are true, both publish-sequence tests were independently shown to kill all five targeted calibration faults (`M-A-2`, `BP-A-3`), and no named audience would take a wrong action from the omission, `F-12` does not meet the `roles/watson.md` bar for a required `PR_BODY` repair and stays `FOLLOW_UP`. If the front office prefers strict documentary closure of Rule 4 before merge, `W-R-1` is a 2-minute non-code PR-body edit.
- **Note on CI gate (`H-C-13`):** Confirming that GitHub Actions `Rust product preflight` and `Analyze (rust)` on `719c2893c00169b5b4dc242bb093c55391ed456f` finish `SUCCESS` is a standard merge-time operational check, not a code or documentation repair.

---

## 2. Repair Menu (Optional Follow-Ups Only)

`REQUIRED_REPAIR`: **None.**

All entries below have disposition `FOLLOW_UP`, scope `FOLLOW_UP`, and validation status `PROPOSED`. They are ordered by yield per effort. No repair is proposed for `F-14` (`ACCEPTED`, `INFORMATIONAL`).

### `W-R-1` — Record mutation calibration for the two publish-sequence tests in the PR description
- **Finding IDs:** `F-12`
- **Type:** `PR_BODY`
- **Concrete edit:** Under `## Tests added` in the PR #1114 description, add a short note stating that `every_crate_without_dependencies_is_verified_before_any_upload` and `pre_upload_verification_failure_prevents_any_publication` were checked by mutation calibration (e.g., removing `wesley-cli-canon` from `VERIFIED_PACKAGE_ARGS`, running `verify()` after publishing, swallowing `verify()?`, inverting `PreUploadChecks::Run`, and swallowing the `cargo package` error in `run_release_artifact_check_with`), explicitly labeling the calibration source (author-reproduced or Round 3 review `M-A-2`/`BP-A-3`) rather than claiming historical RED on an unfixed commit.
- **Audience:** Repository maintainer auditing `docs/testing-standard.md` Rule 4 provenance.
- **Rationale:** Closes the Rule 4 documentary omission with zero code or CI churn while keeping provenance accurate.
- **Effort range and assumptions:** 2–5 minutes; assumes PR description editing permissions on GitHub.
- **Disposition:** `FOLLOW_UP`
- **Scope:** `FOLLOW_UP`
- **Dependencies:** None (if attributed to the author, the author should run or verify the mutants; otherwise attribute explicitly to Round 3 review calibration `M-A-2`).
- **Acceptance check:** `pr-1114-body.md` documents how all five tests in `xtask/src/release_crates/tests.rs` were calibrated, keeping historical RED distinct from mutation calibration.
- **Validation:** `PROPOSED` (wording only; not applied to the live PR description).

### `W-R-2` — Harden publish-sequence and `VERIFIED_PACKAGE_ARGS` regression tests in `xtask`
- **Finding IDs:** `F-11`, `F-9`
- **Type:** `TEST`
- **Concrete edit:** In a follow-up PR addressing `#1122`:
  1. In `xtask/src/release_crates/tests.rs`:
     - In `every_crate_without_dependencies_is_verified_before_any_upload`, assert that `package_step.1` does not contain `--no-verify` or `--list`, includes `-p wesley-core`, asserts an explicit nonzero count of checked zero-dependency crates (`docs/testing-standard.md` Rule 2), and asserts that the recorded publish events match all 7 crate names in `PUBLISH_CRATES` order.
     - Add unit tests exercising `execute_publish_sequence(PreUploadChecks::Skip, ...)` (verifying `verify` is not called and all 7 crates publish), fail-fast error propagation when `publish` fails on an intermediate crate (later crates do not publish), and early failure in `run_release_artifact_check_with` on the `cargo build --release --bin wesley` step (stopping before `--help` and `cargo package`).
  2. In `xtask/src/publish.rs`:
     - Extract a small `PublishOptions::pre_upload_checks(&self) -> PreUploadChecks` helper (and optionally a `verify_release_for_publish` helper) and unit-test `PublishOptions::parse` mapping `--skip-checks` vs default to `PreUploadChecks::{Skip, Run}`.
- **Audience:** Contributors modifying `xtask/src/publish.rs`, `xtask/src/package_archives.rs`, or `xtask/src/release_crates.rs`; indirectly release operators.
- **Rationale:** Closes all six surviving mutants from `M-A-3` (`F-11`) and both surviving mutants from `M-A-4` (`F-9`) in one cohesive test PR already scoped by `#1122`.
- **Effort range and assumptions:** 30–60 minutes; assumes `#1122` batches all `xtask/src/release_crates/tests.rs` hardening together.
- **Disposition:** `FOLLOW_UP`
- **Scope:** `FOLLOW_UP`
- **Dependencies:** Merge of PR #1114; tracked under `flyingrobots/wesley#1122`.
- **Acceptance check:** `cargo test --locked -p xtask --bin xtask` passes, `cargo clippy --locked -p xtask --all-targets -- -D warnings` passes, and re-running the `M-A-3` and `M-A-4` mutants produces diagnostic RED on every targeted mutant.
- **Validation:** `PROPOSED` (not implemented or executed in this case).

### `W-R-3` — Reuse full manifest dependency-table and alias parsing in `release_crates` tests (with `#1122` workspace-inventory guard)
- **Finding IDs:** `F-6` (companion to Round 2 `F-10`, both already tracked in `#1122`)
- **Type:** `TEST` / `CODE`
- **Concrete edit:** In `#1122`, share `dependency_tables` and `package = "..."` resolution from `repo:xtask/src/release_manifests.rs#L127-L163@719c2893c00169b5b4dc242bb093c55391ed456f` (making the helper `pub(crate)` or moving it to a small shared module) so `manifest_workspace_dependencies` in `xtask/src/release_crates/tests.rs#L13-L33` inspects both top-level and `[target.<spec>.*]` dependency tables and resolves renamed packages by real crate name rather than TOML table key. Add unit tests with in-memory TOML fixtures covering a `[target.<spec>.dependencies]` sibling edge, a `package = "..."` renamed sibling edge, and an external crate aliased to a sibling crate name. Alongside this in `#1122`, add the `F-10` workspace publishable-member completeness test tying `PUBLISH_CRATES` to workspace members without `publish = false`.
- **Audience:** Contributors updating workspace crate manifests or adding publishable crates.
- **Rationale:** Eliminates the 2 false negatives and 1 false positive demonstrated in `BP-A-2` (`F-6`), aligns the helper with its line 13 doc comment ("in all dependency tables"), and prevents drift between `release_manifests.rs` and `release_crates/tests.rs`.
- **Effort range and assumptions:** 30–60 minutes; assumes `release_manifests.rs` stays the single TOML dependency-table walker in `xtask`.
- **Disposition:** `FOLLOW_UP`
- **Scope:** `FOLLOW_UP`
- **Dependencies:** Merge of PR #1114; already tracked in `flyingrobots/wesley#1122`.
- **Acceptance check:** `cargo test --locked -p xtask` passes; extracted TOML fixture tests fail on the unpatched `manifest_workspace_dependencies` and pass after sharing `dependency_tables` + `package` resolution; `BP-A-2`'s `mut_target_dep` and `mut_renamed_dep` fail `release_crates::tests` and `mut_aliased_external` passes.
- **Validation:** `PROPOSED` (not implemented or executed in this case).

### `W-R-4` — Replace pre-existing crate-private boolean parameters in `xtask/src/publish.rs` with typed enums
- **Finding IDs:** `F-13`
- **Type:** `CODE`
- **Concrete edit:** In a separate `xtask` cleanup PR, replace the four pre-existing crate-private boolean parameters in `repo:xtask/src/publish.rs@719c2893c00169b5b4dc242bb093c55391ed456f` (`run_publish_crates`'s `allow_dependency_skips: bool`, `run_publish_crates_dry_run`'s `allow_dependency_skips: bool`, `publish_decision`'s `crate_version_is_indexed: bool`, and `run_publish_dry_run_for_crate`'s `allow_dirty: bool`) with small, self-documenting enums (e.g., `DependencySkipPolicy::{Allow, RequireIndexed}`, `IndexVisibility::{Indexed, Missing}`, `WorktreeRequirement::{CleanOnly, AllowDirty}`).
- **Audience:** `xtask` contributors.
- **Rationale:** Completes `docs/rust-standard.md` §6.2 cleanup across `xtask/src/publish.rs` without widening PR #1114.
- **Effort range and assumptions:** 20–45 minutes; purely internal `xtask` refactor with no CLI behavior change.
- **Disposition:** `FOLLOW_UP`
- **Scope:** `FOLLOW_UP`
- **Dependencies:** None (independent of PR #1114 and `#1122`).
- **Acceptance check:** `cargo fmt --all -- --check`, `cargo clippy --locked -p xtask --all-targets -- -D warnings`, and `cargo test --locked -p xtask` pass; zero boolean-parameter functions remain in `xtask/src/publish.rs`.
- **Validation:** `PROPOSED` (not implemented or executed in this case).

---

## 3. Probe Triage (`W-P-n`)

All dispositions use canonical `records.md` values (`PROMOTE`, `MINIMIZE_THEN_PROMOTE`, `RETAIN_IN_SPECIALIZED_SUITE`, `ARCHIVE`). No probe is promoted without verifying that its oracle follows from the contract rather than implementation internals and respects `Agents.md` (which forbids maintained tests that search documentation, workflow files, or source code for strings).

| ID | Originating Attempt(s) / Artifacts | Intended Contract | Disposition | Validation Status | Linked Repairs |
| --- | --- | --- | --- | --- | --- |
| `W-P-1` | `M-A-1` (`moriarty/probes/baseline-{xtask,packaging}.log`), `BP-A-4a` (`blind_pass/scratch/probes/bp_a4_*`, `blind_pass/scratch/checks/*`) | Baseline `fmt`, `clippy`, `xtask` tests, `rust-file-limits`, `docs-check`, `package-crates`, `packaged-tests`, `VERIFIED_PACKAGE_ARGS` packaging, and offline `release-artifacts` | `ARCHIVE` | `ARCHIVED` | None |
| `W-P-2` | `M-A-2` (`moriarty/probes/run-mutants.py`, `moriarty/probes/mutants-summary.{log,json}`, 5 mutants under `moriarty/mutants/*`), `BP-A-3` controls (`ctrl_drop_cli_canon_from_vpa`, `ctrl_publish_before_verify`, `ctrl_swallow_verify_err`) | Non-vacuity calibration of `every_crate_without_dependencies_is_verified_before_any_upload` and `pre_upload_verification_failure_prevents_any_publication` | `ARCHIVE` | `ARCHIVED` | `W-R-1` (`F-12`) |
| `W-P-3` | Faulty initial `M-A-3` runs (4 unfiltered runs in `moriarty/mutants/*` / `mutants-summary.json` failing on `.git`-dependent `node_retirement::tests::git_revision_exists_requires_commit_objects`); discarded setup failures in `BP-A-1` (`tomllib`) and `BP-A-2` (`--lib` / cyclic dep) | Setup artifacts only — faulty probes do not test any product contract | `ARCHIVE` | `ARCHIVED` | None |
| `W-P-4` | Clean `M-A-3` (`moriarty/probes/run-oracle-probes-clean.py`, `oracle-probes-clean.{log,json}`, 6 surviving mutants under `moriarty/mutants-v2/*`), `BP-A-3` (`mut_invert_skip_checks`, `mut_drop_artifact_check_in_run_publish_crates`) | `PreUploadChecks::Skip`, `options.skip_checks` mapping, full 7-crate ordered loop emission, fail-fast publish error propagation, and early build-step failure in `run_release_artifact_check_with` | `MINIMIZE_THEN_PROMOTE` | `PROPOSED` | `W-R-2` (`F-11`) |
| `W-P-5` | `M-A-4` (`moriarty/probes/mutants-summary.{log,json}`, `moriarty/mutants/{add-no-verify-to-verified-package-args,drop-wesley-core-from-verified-package-args}/`), `BP-A-3` (`mut_vpa_add_no_verify`) | `VERIFIED_PACKAGE_ARGS` forbids `--no-verify`/`--list` and includes `wesley-core` | `MINIMIZE_THEN_PROMOTE` | `PROPOSED` | `W-R-2` (`F-9`) |
| `W-P-6` | `BP-A-2` (`blind_pass/scratch/probe-a2-v2/out/*.{stdout,stderr,exit}`: `mut_target_dep`, `mut_renamed_dep`, `mut_aliased_external`) | `manifest_workspace_dependencies` covers `[target.<spec>.*]` tables, resolves `package = "..."` renames, and ignores external crates aliased to sibling names | `MINIMIZE_THEN_PROMOTE` | `PROPOSED` | `W-R-3` (`F-6`) |
| `W-P-7` | `M-A-5` (`moriarty/probes/check-mirrors-and-contracts.py` `cargo metadata` publishable-member portion), `BP-A-1` (`blind_pass/scratch/probes/bp_a1_mirrors.py` `cargo metadata` workspace-inventory portion) | `PUBLISH_CRATES` equals the exact set of publishable workspace members (Round 2 `F-10`, `#1122`) | `MINIMIZE_THEN_PROMOTE` | `PROPOSED` | `W-R-3` (companion `#1122` / `F-10`) |
| `W-P-8` | `M-A-5` & `BP-A-1` doc/YAML scraping, `YAML.safe_load`, and `actionlint` portions (`moriarty/probes/{mirrors-and-contracts,yaml-check,publish-dryrun-and-yaml}.log`, `blind_pass/scratch/probes/bp_a1_mirrors.out.json`) | Cross-mirror agreement across Markdown/YAML files and workflow validity | `ARCHIVE` | `ARCHIVED` | None |
| `W-P-9` | `M-A-6` (`moriarty/probes/execute-guards.log`), `BP-A-4b` (`blind_pass/scratch/probes/bp_a4_*`) | `publish-crates --execute` (with or without `--skip-checks`) refuses outside GitHub Actions, off a tag ref, or without `--tag` | `ARCHIVE` | `ARCHIVED` | None |
| `W-P-10` | `M-A-7` (`moriarty/probes/mirrors-and-contracts.log` boolean-parameter scan; source audit of `delta-since-r2.patch` and `pr-1114-body.md`) | `docs/rust-standard.md` §6.2/§8.4 and `docs/testing-standard.md` Rule 4 review audit | `ARCHIVE` | `ARCHIVED` | `W-R-1` (`F-12`), `W-R-4` (`F-13`) |
| `W-P-11` | `M-A-8` (`moriarty/probes/publish-dryrun-and-yaml.log`; matching observation in `blind_pass/BLIND_PASS.md#L72`) | Offline `cargo publish --dry-run` on `wesley-cli-canon` | `ARCHIVE` | `ARCHIVED` | None |

### Detailed Probe Dispositions

- **`W-P-1` (`M-A-1`, `BP-A-4a`) — `ARCHIVE` (`ARCHIVED`):** Every command executed is already a maintained `xtask` or Cargo gate (`fmt`, `clippy`, `test`, `rust-file-limits`, `docs-check`, `package-crates`, `packaged-tests`, `cargo package`, `release-artifacts`). Retain logs as case evidence; no new test extraction is needed.
- **`W-P-2` (`M-A-2`, `BP-A-3` controls) — `ARCHIVE` (`ARCHIVED`):** One-time mutation calibration runs on `git archive` fair copies proving that the two new publish-sequence tests kill all 5 targeted faults (`verify-after-publish`, `swallow-verify-error`, `drop-cli-canon-from-verified-package-args`, `flip-pre-upload-checks-condition`, `swallow-package-step-error-in-artifact-check`). Mutation harnesses are not promoted into unit suites; retain as case calibration evidence (distinct from historical RED).
- **`W-P-3` (Faulty initial `M-A-3` runs; discarded setup failures in `BP-A-1`/`BP-A-2`) — `ARCHIVE` (`ARCHIVED`):** Preserved unaltered alongside the recorded corrections (`M-A-3` failed setup because `node_retirement::tests::git_revision_exists_requires_commit_objects` requires `.git`, which `git archive` omits; `BP-A-1` lacked `tomllib` on Python 3.9; `BP-A-2` initially passed `--lib` on a bin crate and created a cyclic dep). Faulty probes cannot establish a product regression or mutant kill and are archived without promotion.
- **`W-P-4` (Clean `M-A-3`, `BP-A-3` surviving mutants) — `MINIMIZE_THEN_PROMOTE` (`PROPOSED`):** Extract into minimal, deterministic, in-memory Rust unit tests inside `xtask/src/release_crates/tests.rs` and `xtask/src/publish.rs` (budget: <50 ms, zero filesystem/git/network state, linked to `W-R-2` / `#1122`). Remaining work: implement the extracted tests and validate each one by observing diagnostic RED against the corresponding `M-A-3` mutant before marking validated.
- **`W-P-5` (`M-A-4`, `BP-A-3` `mut_vpa_add_no_verify`) — `MINIMIZE_THEN_PROMOTE` (`PROPOSED`):** Extract into concise assertions in `xtask/src/release_crates/tests.rs` rejecting `--no-verify`/`--list` and checking `wesley-core` membership in `VERIFIED_PACKAGE_ARGS` (budget: <10 ms, linked to `W-R-2` / `F-9` / `#1122`). Remaining work: implement and validate against both `M-A-4` mutants.
- **`W-P-6` (`BP-A-2`) — `MINIMIZE_THEN_PROMOTE` (`PROPOSED`):** Extract into pure in-memory TOML fixture unit tests in `xtask/src/release_crates/tests.rs` covering `[target.<spec>.*]`, `package = "..."` renames, and aliased external crates (budget: <10 ms, zero disk or subprocess I/O, linked to `W-R-3` / `F-6` / `#1122`). Remaining work: implement alongside shared `release_manifests::dependency_tables` extraction, confirm RED against the current helper and GREEN after the fix.
- **`W-P-7` (`M-A-5` & `BP-A-1` `cargo metadata` publishable-inventory portion) — `MINIMIZE_THEN_PROMOTE` (`PROPOSED`):** Extract only the structured workspace-metadata check (comparing workspace members without `publish = false` against `PUBLISH_CRATES`) into a maintained `xtask/src/release_crates/tests.rs` test under `#1122` (`F-10`; budget: <200 ms using TOML manifest parsing of `[workspace].members`, offline and deterministic). Explicitly excludes the doc/YAML regex portions (triaged to `W-P-8`). Remaining work: implement under `#1122` and calibrate with a synthetic publishable member or temporary removal from `PUBLISH_CRATES`.
- **`W-P-8` (`M-A-5` & `BP-A-1` doc/YAML scraping, `YAML.safe_load`, `actionlint`) — `ARCHIVE` (`ARCHIVED`):** Investigative evidence only. Per `Agents.md` ("Never add a test that searches documentation, a workflow file, or source code for a string"), regex-scraping `RELEASE.md`, `docs/architecture.md`, and workflow YAML must not be promoted into maintained tests.
- **`W-P-9` (`M-A-6`, `BP-A-4b`) — `ARCHIVE` (`ARCHIVED`):** Live CLI confirmation that pre-existing `--execute` release-authority guards refuse execution outside GitHub Actions / non-tag ref / missing `--tag`, both with and without `--skip-checks`. Archiving avoids brittle process-env mutation tests in the parallel Rust test runner; retain log as case evidence.
- **`W-P-10` (`M-A-7`) — `ARCHIVE` (`ARCHIVED`):** Static regex scan of boolean parameters in `xtask/src/publish.rs` and manual audit of `delta-since-r2.patch` / `pr-1114-body.md`. Per `Agents.md`, source-text regex scans are not promoted into maintained tests.
- **`W-P-11` (`M-A-8`) — `ARCHIVE` (`ARCHIVED`):** `BLOCKED` probe (`cargo publish --dry-run --offline` exits 101 because Cargo requires HTTP registry access). Cannot be promoted into an offline test suite; retain log as scope/limitation evidence.

---

## 4. Limits

- Watson Recall did not execute new probes or modify any file in `subject-wt`; all runtime observations cited above come from the frozen Holmes, Moriarty, and Fresh Blind Code Pass testimonies.
- Every `MINIMIZE_THEN_PROMOTE` destination and every `W-R-n` repair entry remains `PROPOSED` pending implementation and post-extraction validation under `#1122` (or optional PR-body update for `W-R-1`).
- Live crates.io publication, external Continuum CLI execution, and completion of in-progress GitHub Actions checks (`Rust product preflight`, `Analyze (rust)` at the time of Holmes's query) remain outside this report.
