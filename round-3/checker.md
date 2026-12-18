# Decision Check — `wesley-pr1114-r3`

- **Case ID:** `wesley-pr1114-r3`
- **Review series / round:** `github:flyingrobots/wesley/pull/1114`, round 3 (`DELTA_ANCESTOR` from `eb3bc1bea1608368db1290c13c35f97c26ad247f` to `719c2893c00169b5b4dc242bb093c55391ed456f`)
- **Draft case inspected:** Edition 2 (`front/case.json`, `front/rendered/CASE_FILE.md`, canonical input SHA-256 `c456f2a4fd4a949fe15e17d67ecf5bab5ec55f511d970d452e72cd4ae409340e`)
- **Timestamp:** `2026-12-17T21:18:00-08:00`
- **Actual reviewer basis:** `FRESH_AGENT`
- **Prior exposure:** `none` (fresh subagent context with no involvement in Round 1, Round 2, or Round 3 drafting)
- **Author overlap:** `none`
- **Plain voice:** `true`
- **Exact draft decision:** `READY`
- **Recommendation:** `issue as drafted` (with two optional non-blocking errata proposed below for citation/count hygiene)

---

## 1. Sources and Independent Verification Basis

All frozen testimonies and draft case files were read without modification:
- `packets/checker.md`
- `front/rendered/CASE_FILE.md`, `front/case.json`, `front/rendered/manifest.json`, `front/rendered/ERRATA.md`
- `holmes/HOLMES.md`, `watson/WATSON_FIRST.md`, `watson/WATSON_REPAIRS.md`, `moriarty/MORIARTY.md`, `blind_pass/BLIND_PASS.md`
- `evidence/case/pr-1114-body.md`, `evidence/case/pr-1114.json`, `evidence/case/prior-round-2-case.md`, `evidence/case/full-pr-diff.patch`, `evidence/case/delta-since-r2.patch`

Underlying source files and saved probe artifacts were inspected directly (not relied on through testimony alone):
- Subject worktree at `719c2893c00169b5b4dc242bb093c55391ed456f`: `RELEASE.md`, `.continuum/release.yml`, `.github/workflows/release-crates.yml`, `.github/workflows/rust-native.yml`, `xtask/src/release_crates.rs`, `xtask/src/release_crates/tests.rs`, `xtask/src/package_archives.rs`, `xtask/src/publish.rs`, `xtask/src/release_manifests.rs`, `docs/README.md`, `docs/architecture.md`, `crates/wesley-cli-canon/Cargo.toml`, `crates/wesley-ir/Cargo.toml`, `Cargo.toml`, `CHANGELOG.md`, `docs/rust-standard.md`, `docs/testing-standard.md`
- Saved execution logs and mutant JSONs: `holmes/evidence/{05-xtask-packaged-tests,06-cargo-package-verified-args,09-cargo-metadata-audit,11-crates-io-check}.log`, `moriarty/probes/{mutants-summary.json,oracle-probes-clean.json,mirrors-and-contracts.log,execute-guards.log}`, `blind_pass/scratch/probes/bp_a1_mirrors.out.json`
- Read-only `git` verification in `subject-wt`: confirmed clean `git status --short`, `HEAD = 719c2893c00169b5b4dc242bb093c55391ed456f`, `merge-base = 182d671518c43c57ae33b53f9e1dbdbe3c8e921e`, `eb3bc1bea1608368db1290c13c35f97c26ad247f` is an ancestor of `HEAD`, first-parent delta commits (`16c26867`, `5171404c`, `75e6fb45`, `73c19d2b`, `2cd7375d`, `719c2893`), and full diff stat (11 files, +255/-37).
- Read-only live GitHub verification (`gh pr view` / `gh issue view`): verified live PR #1114 `headRefOid = 719c2893c00169b5b4dc242bb093c55391ed456f`, `baseRefOid = 182d671518c43c57ae33b53f9e1dbdbe3c8e921e`, `state = OPEN`, `mergeable = MERGEABLE`; verified all 10 status checks completed `SUCCESS` by `2026-12-18T05:05:53Z`; diffed live PR body against `evidence/case/pr-1114-body.md` (author lines 1–85 byte-for-byte identical; only the auto-generated CodeRabbit footer refreshed); verified `#1122` (`OPEN`, three acceptance checkboxes citing `F-6`, `F-9`, `F-10`), `#1120` (`CLOSED`), and `#1130` (`MERGED`, merge commit `cb575caaefb2059d49cd65176478aec4c5228de6`).

---

## 2. Checked IDs

- **Governance & obligations:** `ROUND_BUDGET`, `AC-1`, `AC-2`, `AC-3`, `AC-4`, `AC-5`
- **Round 2 repairs & tracking:** `R2:F-7`, `R2:F-8`, `R2:F-3`, `R2:F-4`, `R2:F-6/F-9/F-10 (#1122)`
- **Rulings & reassurances:** `RL-1`, `RL-2`, `REASSURANCE:CI`, `REASSURANCE:MSRV`, `REASSURANCE:WINDOWS_CI`, `REASSURANCE:CRATES_IO_SPLIT`, `REASSURANCE:ZERO_DEFECTS`
- **Round 3 findings:** `F-11`, `F-12`, `F-13`, `F-6`, `F-9`, `F-14`
- **Repairs:** `REQUIRED_REPAIR (empty)`, `W-R-1`, `W-R-2`, `W-R-3`, `W-R-4`
- **Probe dispositions:** `W-P-1`, `W-P-2`, `W-P-3`, `W-P-4`, `W-P-5`, `W-P-6`, `W-P-7`, `W-P-8`, `W-P-9`, `W-P-10`, `W-P-11`
- **Coverage & decision:** `COVERAGE:LIMITS`, `COVERAGE:STATEFUL_SETUP`, `DECISION:READY`

---

## 3. Per-ID Results

### 3.1 Governance and Decision Obligations

| ID | Result | Evidence and Verification |
| --- | --- | --- |
| `ROUND_BUDGET` | **HOLDS** | `round = 3 > round_budget = 2`. Per `references/records.md`, continuing past `round_budget` without a Referral is permitted when the prior case had zero open `CRITICAL` or `HIGH` findings and the case records that it exceeded the budget and why. Verified in `evidence/case/prior-round-2-case.md`: Round 2 (`eb3bc1be`) had 0 `CRITICAL` and 0 `HIGH` findings (two `LOW` required repairs `F-7`/`F-8`, plus `LOW`/conditional-`MODERATE` follow-ups). `header.round_budget_note` records the override and reason. |
| `AC-1` | **HOLDS** | Direct inspection of all 8 mirrors at `719c2893c00169b5b4dc242bb093c55391ed456f`: `xtask/src/release_crates.rs#L21-L57`, `.github/workflows/release-crates.yml#L226`, `.continuum/release.yml#L17-L65,L106-L115`, `RELEASE.md#L9,L39,L66,L68,L85,L94`, `docs/README.md#L18`, `docs/architecture.md#L3,L34-L42`, `crates/wesley-cli-canon/Cargo.toml#L13`, `CHANGELOG.md#L17`. All ordered lists match `wesley-ir`, `wesley-cli-canon`, `wesley-core`, `wesley-emit-codec`, `wesley-emit-rust`, `wesley-emit-typescript`, `wesley-bin`. |
| `AC-2` | **HOLDS** | `holmes/evidence/09-cargo-metadata-audit.log`, `moriarty/probes/mirrors-and-contracts.log`, and `blind_pass/scratch/probes/bp_a1_mirrors.out.json` independently verify via `cargo metadata` that all 7 publishable crates appear strictly after their real manifest workspace dependencies and pin `=0.4.0-alpha.2`. `VERIFIED_PACKAGE_ARGS` (`xtask/src/release_crates.rs#L4-L13`) packages both zero-dep crates (`wesley-ir`, `wesley-cli-canon`) plus `wesley-core`, verified live in `holmes/evidence/06-cargo-package-verified-args.log` (exit 0, unpacking `wesley-ir` from `tmp-registry`). `xtask/src/publish.rs#L33-L93` and `xtask/src/package_archives.rs#L7-L21` run `verify()?` before entering the `PUBLISH_CRATES` loop when `checks == PreUploadChecks::Run`, and `.github/workflows/release-crates.yml#L99,L220` runs `release-artifacts` in `release-gauntlet` before `publish-crates --execute --skip-checks`. Five calibration mutants (`M-A-2`) and three blind-pass controls (`BP-A-3`) confirm both publish-sequence tests catch order/abort violations. |
| `AC-3` | **HOLDS** | Direct inspection of touched Rust files (`xtask/src/package_archives.rs`, `xtask/src/publish.rs`, `xtask/src/release_crates.rs`, `xtask/src/release_crates/tests.rs`) and `docs/rust-standard.md#L125,L159,L407`: commit `2cd7375d` replaced `execute_publish_sequence`'s `skip_checks: bool` with `PreUploadChecks::{Run, Skip}`, leaving zero new boolean parameters, zero `unwrap`/`expect`/`panic!`/`as`/unchecked indexing in new/changed production code, and all files well below limits (`cargo xtask rust-file-limits` exit 0). All 5 tests in `xtask/src/release_crates/tests.rs` test real code/manifests without doc/YAML/source string scraping. The Rule 4 PR-body omission (`F-12`) and pre-existing internal `bool` parameters (`F-13`) are assessed below and do not fail AC-3. |
| `AC-4` | **HOLDS** | Round 2 required repairs `F-7` and `F-8` are verified fixed at `719c2893c00169b5b4dc242bb093c55391ed456f` (see `R2:F-7` and `R2:F-8` below). |
| `AC-5` | **HOLDS** | Direct inspection of `pr-1114-body.md` (identical in author lines 1–85 to live GitHub), `RELEASE.md`, `CHANGELOG.md`, `docs/README.md`, and `docs/architecture.md` against `subject-wt`, `holmes/evidence/11-crates-io-check.log`, and live GitHub CI status confirms every stated claim is true of head `719c2893c00169b5b4dc242bb093c55391ed456f`. |

### 3.2 Round 2 Repairs and Follow-Up Tracking

| ID | Result | Evidence and Verification |
| --- | --- | --- |
| `R2:F-7` | **HOLDS** | `repo:RELEASE.md#L39@719c2893c00169b5b4dc242bb093c55391ed456f` reads: `packages and builds wesley-ir, wesley-cli-canon and wesley-core in one cargo package command. Cargo verifies the core package against the packaged IR from a temporary registry before the new wesley-ir version is on crates.io.` Matches `VERIFIED_PACKAGE_ARGS` and `holmes/evidence/06-cargo-package-verified-args.log#L30-L31`. |
| `R2:F-8` | **HOLDS** | `evidence/case/pr-1114-body.md` matches `full-pr-diff.patch` (all 11 files), `git log --first-parent` (`5171404c`, `73c19d2b`, `719c2893`), all 5 test names and behaviors in `xtask/src/release_crates/tests.rs`, `.continuum/release.yml` `--registry crates-io`, `#1120`/`#1130`, `#1122`, and live CI (`Rust product preflight` `SUCCESS` confirms `- [x] cargo xtask preflight passes`). Live GitHub PR body matches author lines 1–85 verbatim. |
| `R2:F-3` | **HOLDS** | Live `gh issue view 1120` = `CLOSED`; live `gh pr view 1130` = `MERGED` (`cb575caaefb2059d49cd65176478aec4c5228de6`, brought in via `73c19d2b`); `crates/wesley-cli-canon/Cargo.toml#L10` excludes `tests/repository_schema.rs`; `holmes/evidence/05-xtask-packaged-tests.log` confirms 17 tests (12 validation + 4 vectors + 1 doctest) passed from the unpacked `.crate` archive outside the workspace. |
| `R2:F-4` | **HOLDS** | `repo:.continuum/release.yml#L115@719c2893c00169b5b4dc242bb093c55391ed456f` (from `16c26867`) sets `verify: cargo info {package}@{version} --registry crates-io`, matching `RELEASE.md#L86` and `.github/workflows/release-crates.yml#L231`. |
| `R2:F-6/F-9/F-10 (#1122)` | **HOLDS** | Live `gh issue view 1122` = `OPEN` (`Harden the release-set tests against manifest drift`), containing three explicit acceptance checkboxes naming `(F-6)`, `(F-9)`, and `(F-10)`. |

### 3.3 Rulings and Material Reassurances

| ID | Result | Evidence and Verification |
| --- | --- | --- |
| `RL-1` | **HOLDS** | Every component of `RL-1` (`F-7`, `F-8`, `F-3` via `#1130` with 17 passing packaged tests, `F-4` in `16c26867`, `F-6`/`F-9`/`F-10` in `#1122`) is verified directly against source, logs, and live GitHub. |
| `RL-2` | **HOLDS** | Matches `WATSON_REPAIRS.md` four-audience review and `records.md` adverse-consequence rules; all 5 `LOW` findings are `FOLLOW_UP` and `F-14` (`INFORMATIONAL`) is `ACCEPTED`. |
| `REASSURANCE:CI` | **HOLDS** | `CASE_FILE.md#L390` states hosted CI checks are `all green on 719c2893c00169b5b4dc242bb093c55391ed456f`. While the earlier sealed snapshot `evidence/case/pr-1114.json` and `HOLMES.md#L218` saw `Rust product preflight` and `Analyze (rust)` still `IN_PROGRESS`, live `gh pr view 1114 --json headRefOid,statusCheckRollup` confirms all 10 checks on `719c2893c00169b5b4dc242bb093c55391ed456f` (`Rust product preflight`, `Analyze (rust)`, `Repository hygiene preflight`, `Minimum supported Rust`, `Windows artifact replacement`, `Parser fuzz smoke`, `Analyze (javascript-typescript)`, `dependency-review`, `CodeQL`, `CodeRabbit`) completed `SUCCESS` by `2026-12-18T05:05:53Z`. (See optional Erratum `E-2`.) |
| `REASSURANCE:MSRV` | **HOLDS** | `subject-wt/Cargo.toml#L17` declares `rust-version = "1.88"`, `subject-wt/crates/wesley-ir/Cargo.toml#L5` declares `rust-version = "1.85"`, and `.github/workflows/rust-native.yml#L146-L151` checks both in `Minimum supported Rust` (`SUCCESS` on `719c2893`). |
| `REASSURANCE:WINDOWS_CI` | **HOLDS** | Direct inspection of `.github/workflows/rust-native.yml#L153-L168` confirms `Windows artifact replacement` runs only `wesley-bin` (`artifact_windows`, `cli emit_destination`) and `wesley-core` (`directive_definitions`, `enum_directives`, `ir_json_contract`, `parser_corpus`) tests, and does not run `xtask` release checks. |
| `REASSURANCE:CRATES_IO_SPLIT` | **HOLDS** | `holmes/evidence/11-crates-io-check.log` confirms `wesley-cli-canon` and `wesley-bin` returned `NOT_FOUND (exit=101)` while the other 5 returned `EXISTS (0.4.0-alpha.2)` from `/tmp` with `--registry crates-io`, matching `RELEASE.md#L68`. |
| `REASSURANCE:ZERO_DEFECTS` | **HOLDS** | Source inspection of all 11 changed files, passing baseline checks, `cargo metadata` audit, live CI completion, and killed calibration controls (`M-A-2`, `BP-A-3`) confirm zero production defects at `719c2893c00169b5b4dc242bb093c55391ed456f`. |

### 3.4 Round 3 Findings and Adverse-Consequence Check

No `REQUIRED_REPAIR` findings exist in edition 2. Each finding's severity, status, citations, and `FOLLOW_UP`/`ACCEPTED` disposition was checked against actual source/evidence and `references/records.md`:

| ID | Severity / Status / Disposition | Result | Evidence and Adverse-Consequence Verification |
| --- | --- | --- | --- |
| `F-11` | `LOW` / `CONFIRMED` / `FOLLOW_UP` | **HOLDS** | Verified directly in `moriarty/probes/oracle-probes-clean.json` (6 surviving mutants, 82/82 non-git unit tests passed) and `xtask/src/publish.rs#L33-L93`, `xtask/src/package_archives.rs#L11-L21`, `xtask/src/release_crates/tests.rs#L69-L151`. Production code implements all 6 paths correctly at `719c2893`; all 5 direct calibration faults are killed (`moriarty/probes/mutants-summary.json`). Latent test-oracle gap only: fails prongs (a), (b), and (c) of `REQUIRED_REPAIR` at head. `FOLLOW_UP` (batchable into `#1122`) holds. |
| `F-12` | `LOW` / `CONFIRMED` / `FOLLOW_UP` | **HOLDS** | Verified in `evidence/case/pr-1114-body.md#L51-L60` and `docs/testing-standard.md#L118`: PR body records calibration mutants for tests 2–3 and historical red for test 1, omitting calibration notes for tests 4–5 added/rewritten in `75e6fb45`. Checked against AC-3 and Rule 4: the code assertions themselves are proven non-vacuous by 5 killed calibration mutants in `M-A-2` (`mutants-summary.json`) and 3 killed controls in `BP-A-3`; the PR body makes no false claim (AC-5 holds); no named audience takes a wrong action (prong b); no integrity/compatibility/intended-use loss exists (prong c). Under `records.md`, optional below-HIGH follow-ups do not prevent scoped `READY`, and `FOLLOW_UP` with optional `W-R-1` is sound. |
| `F-13` | `LOW` / `CONFIRMED` / `FOLLOW_UP` | **HOLDS** | Verified directly in `xtask/src/publish.rs` (`run_publish_crates` `pub(super)` at `#L21-L26`; private helpers `run_publish_crates_dry_run` `#L109`, `publish_decision` `#L144`, `run_publish_dry_run_for_crate` `#L184`) and `docs/rust-standard.md#L125,L159,L407`. None are `pub` (§8.4 targets public functions), ratchet rule 3 specifies `expect`/`unwrap`/`as`/unchecked indexing, and `2cd7375d` converted the only newly introduced `bool` parameter (`execute_publish_sequence`) to `PreUploadChecks`. Pre-existing out-of-scope internal signatures fail (a), (b), (c). `FOLLOW_UP` holds. |
| `F-6` | `LOW` / `CONFIRMED` / `FOLLOW_UP` | **HOLDS** (minor citation nit: see `E-1`) | Verified directly in `xtask/src/release_crates/tests.rs#L13-L33` vs `xtask/src/release_manifests.rs#L127-L163`, `BP-A-2`, `holmes/evidence/09-cargo-metadata-audit.log` (`H-C-8`), and open issue `#1122`. Zero of 7 current manifests use `[target.*]` or renamed workspace deps. Fails (a), (b), (c) at head; `FOLLOW_UP` (tracked in `#1122`) holds. Note: `case.json` line 137 / `CASE_FILE.md` line 169 cites `H-C-9` instead of `H-C-8` for Holmes's `cargo metadata` verification (non-blocking citation typo; see Erratum `E-1`). |
| `F-9` | `LOW` / `CONFIRMED` / `FOLLOW_UP` | **HOLDS** | Verified directly in `moriarty/probes/mutants-summary.json` (`add-no-verify-to-verified-package-args` and `drop-wesley-core-from-verified-package-args` both exited 0), `xtask/src/release_crates.rs#L4-L13`, `xtask/src/release_crates/tests.rs#L69-L120`, and open issue `#1122`. Current `VERIFIED_PACKAGE_ARGS` is valid and verified in `06-cargo-package-verified-args.log`. Fails (a), (b), (c) at head; `FOLLOW_UP` (tracked in `#1122`) holds. |
| `F-14` | `INFORMATIONAL` / `CONFIRMED` / `ACCEPTED` | **HOLDS** | Verified directly in `docs/architecture.md#L34-L101`, `docs/README.md#L18`, and `evidence/case/pr-1114-body.md#L31`. Matches disclosed PR scope; `docs/README.md` links directly to `crates/wesley-cli-canon/README.md`. Per `records.md`, `INFORMATIONAL` has no adverse consequence and cannot be `REQUIRED_REPAIR`. `ACCEPTED` with explicit basis holds. |

### 3.5 Repairs and New Factual Claims Check

- `REQUIRED_REPAIR`: **Empty (0 items) — HOLDS.**
- Optional `FOLLOW_UP` repairs (`W-R-1`..`W-R-4` in `watson/WATSON_REPAIRS.md`): All 4 have disposition `FOLLOW_UP`, scope `FOLLOW_UP`, and validation `PROPOSED`. None invent new guarantees, widen scope improperly, or hide uncertainty.
  - `W-R-1` (`F-12`, `PR_BODY`): Explicitly requires distinguishing author-reproduced vs Round 3 review (`M-A-2`/`BP-A-3`) mutation calibration from historical RED. **HOLDS.**
  - `W-R-2` (`F-11`, `F-9`, `TEST`): Accurate symbols and acceptance checks; batched into `#1122`. **HOLDS.**
  - `W-R-3` (`F-6`, `TEST`/`CODE`): Accurate `release_manifests.rs#L127-L163` citation; note `#1122`'s current Approach mentions using `cargo metadata --offline` while `W-R-3` suggests sharing `release_manifests::dependency_tables` — both are valid optional implementation approaches for `#1122`. **HOLDS.**
  - `W-R-4` (`F-13`, `CODE`): Accurately names all 4 pre-existing boolean parameters in `xtask/src/publish.rs`. **HOLDS.**

### 3.6 Probe Dispositions (`W-P-1`..`W-P-11`)

All 11 dispositions use canonical `records.md` values (`ARCHIVE`, `MINIMIZE_THEN_PROMOTE`) and properly separate `ARCHIVED` from `PROPOSED` (unvalidated) graduations:

| ID | Disposition / Status | Result | Verification |
| --- | --- | --- | --- |
| `W-P-1` | `ARCHIVE` / `ARCHIVED` | **HOLDS** | Baseline `xtask`, packaging, `packaged-tests`, and offline `release-artifacts` checks are already maintained commands and CI gates. |
| `W-P-2` | `ARCHIVE` / `ARCHIVED` | **HOLDS** | Calibration mutants (`M-A-2`, `BP-A-3` controls) are one-time non-vacuity checks against already-maintained tests; correctly distinguished from historical RED. |
| `W-P-3` | `ARCHIVE` / `ARCHIVED` | **HOLDS** | Verified in `moriarty/probes/mutants-summary.json`: the 4 initial unfiltered `M-A-3` runs failed solely on `.git`-dependent `node_retirement::tests::git_revision_exists_requires_commit_objects` and were preserved unaltered as setup artifacts; discarded `BP-A-1`/`BP-A-2` setup runs are likewise archived and excluded from verdicts. |
| `W-P-4` | `MINIMIZE_THEN_PROMOTE` / `PROPOSED` | **HOLDS** | Optional follow-up linked to `W-R-2` / `F-11` (`#1122`); properly remains `PROPOSED` pending extraction and post-extraction diagnostic RED validation; does not block `READY`. |
| `W-P-5` | `MINIMIZE_THEN_PROMOTE` / `PROPOSED` | **HOLDS** | Optional follow-up linked to `W-R-2` / `F-9` (`#1122`); properly `PROPOSED`; does not block `READY`. |
| `W-P-6` | `MINIMIZE_THEN_PROMOTE` / `PROPOSED` | **HOLDS** | Optional follow-up linked to `W-R-3` / `F-6` (`#1122`); in-memory TOML fixtures; properly `PROPOSED`; does not block `READY`. |
| `W-P-7` | `MINIMIZE_THEN_PROMOTE` / `PROPOSED` | **HOLDS** | Correctly isolates structured workspace-inventory check (Round 2 `F-10`, `#1122`) from doc/YAML string scraping (`W-P-8`); properly `PROPOSED`; does not block `READY`. |
| `W-P-8` | `ARCHIVE` / `ARCHIVED` | **HOLDS** | Correctly rejects promoting doc/YAML string-scraping probes per `Agents.md` ("Never add a test that searches documentation, a workflow file, or source code for a string"); `actionlint` already runs in Repository hygiene preflight. |
| `W-P-9` | `ARCHIVE` / `ARCHIVED` | **HOLDS** | Live CLI confirmation (`moriarty/probes/execute-guards.log`) of pre-existing `--execute` release-authority refusal; archiving avoids brittle process-env mutation in parallel tests. |
| `W-P-10` | `ARCHIVE` / `ARCHIVED` | **HOLDS** | Static boolean-parameter regex scan (`M-A-7`); not a runtime test candidate under `Agents.md`. |
| `W-P-11` | `ARCHIVE` / `ARCHIVED` | **HOLDS** | `BLOCKED` offline `cargo publish --dry-run` probe (`M-A-8`); expected Cargo HTTP requirement, properly archived as a coverage limit. |

### 3.7 Coverage Limits and Decision

| ID | Result | Evidence and Verification |
| --- | --- | --- |
| `COVERAGE:LIMITS` | **HOLDS** (minor count nit: see `E-2`) | Local vs hosted CI scope, MSRV `1.88`/`1.85`, Windows CI exclusion of `xtask` release checks (`.github/workflows/rust-native.yml#L153-L168`), and excluded live crates.io / tagging / external Continuum CLI actions are accurately and visibly disclosed in `CASE_FILE.md#L389-L393`. Note: `"18 mutant/probe runs"` understates the actual fair-copy trials (`13` clean Moriarty mutants + `11` clean Blind Pass trials = `24` clean fair-copy trials, `19` distinct mutant/control cases, plus `4` archived faulty initial `M-A-3` runs; see Erratum `E-2`). |
| `COVERAGE:STATEFUL_SETUP` | **HOLDS** | Direct inspection of `full-pr-diff.patch` confirms `wait_for_crate_version_async` in `xtask/src/publish.rs` was untouched by PR #1114, and the only edit in `.github/workflows/release-crates.yml#L226-L240` is adding `wesley-cli-canon` to the `for crate in ...` list while leaving the 30-attempt polling mechanics unchanged. The missing `references/stateful-code-review.md` packet attachment (`coverage_matrix: []`) is therefore not decision-critical for this PR and is properly disclosed as a setup limitation in `CASE_FILE.md#L392`. |
| `DECISION:READY` | **HOLDS** | All 5 acceptance criteria hold at `719c2893c00169b5b4dc242bb093c55391ed456f`; 0 `CRITICAL`, 0 `HIGH`, 0 `MODERATE`, 0 `UNKNOWN`, 0 `REQUIRED_REPAIR`, 0 `INVESTIGATE` findings; `path_to_ready` is accurately `[]`; `Batched follow-ups` (`["F-11", "F-12", "F-13", "F-6", "F-9"]`) matches all active `FOLLOW_UP` findings; all 10 hosted CI checks on `719c2893` completed `SUCCESS`; coverage limits remain visible. Precedence rules in `references/records.md` yield `READY`. |

---

## 4. Incomplete Checks and Decision Relevance

- **Not executed locally during this check:** No new Cargo builds, mutant runs, live crates.io publications, or external Continuum CLI invocations were run by the checker; verification relied on direct source inspection, saved execution artifacts/JSONs from Holmes/Moriarty/Blind Pass, read-only `git` commands in `subject-wt`, and read-only live GitHub queries (`gh pr view` / `gh issue view`).
- **Decision relevance:** None of the unexecuted items (`live crates.io publication`, `version bumping/tagging`, `external Continuum CLI`, `Windows xtask execution`, or the `stateful-code-review` matrix on untouched polling mechanics) are decision-critical omissions for merging PR #1114 as a preparation advance of `#1112`.

---

## 5. Proposed Non-Blocking Errata

Original testimonies and edition 2 remain unedited. If the front office appends errata before or after publishing the case record, two minor citation/count corrections are proposed (neither changes any finding severity, disposition, or the `READY` decision):

1. **Proposed `E-1` (`F-6` Holmes claim citation):** In `front/case.json#L137` / `front/rendered/CASE_FILE.md#L169`, `F-6`'s mechanism cites `verified via cargo metadata in H-C-9, M-A-5, BP-A-1`. Replace `H-C-9` with `H-C-8` (`H-C-8` in `holmes/HOLMES.md` is the `cargo metadata` audit; `H-C-9` is the `VERIFIED_PACKAGE_ARGS` `cargo package` verification).
2. **Proposed `E-2` (Trial count and live CI receipt in `notes.coverage_limits[0]`):** In `front/case.json#L342` / `front/rendered/CASE_FILE.md#L390`:
   - `"18 mutant/probe runs"` understates the recorded fair-copy runs: Moriarty ran 13 clean mutants (`M-A-2`: 5, `M-A-3`: 6, `M-A-4`: 2; plus 4 archived faulty initial `M-A-3` runs) and Blind Pass ran 11 clean fair-copy trials (`BP-A-2`: 5 including baseline/control, `BP-A-3`: 6 including controls) = 24 clean fair-copy runs (19 mutant/control trials).
   - Note that the sealed snapshot `evidence/case/pr-1114.json` was captured while hosted CI was `IN_PROGRESS`; all 10 checks on `719c2893c00169b5b4dc242bb093c55391ed456f` were subsequently verified `COMPLETED` / `SUCCESS` on live GitHub by `2026-12-18T05:05:53Z`.

---

## 6. Recommendation

- **Exact draft decision:** `READY`
- **Recommendation:** `issue as drafted`
