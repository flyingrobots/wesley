<!-- case-input-sha256: c456f2a4fd4a949fe15e17d67ecf5bab5ec55f511d970d452e72cd4ae409340e -->

# Case wesley-pr1114-r3

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue #1112 release-set inclusion: wesley-cli-canon is consistently mirrored across xtask/src/release_crates.rs, .github/workflows/release-crates.yml, .continuum/release.yml, RELEASE.md, docs/README.md, docs/architecture.md, crates/wesley-cli-canon/Cargo.toml, and CHANGELOG.md.",
    "Dependency order and pre-upload verification: every crate publishes after its manifest workspace dependencies, every dependency-free crate is packaged before any upload, and pre-upload verification failure aborts publication before any crate is published.",
    "AGENTS.md, docs/rust-standard.md (including section 6.2 no boolean parameters), and docs/testing-standard.md compliance on all new/changed code.",
    "Round 2 required repairs F-7 (RELEASE.md line 39) and F-8 (PR description matching head) are verified at 719c2893c00169b5b4dc242bb093c55391ed456f.",
    "All claims in the PR body, RELEASE.md, CHANGELOG.md, docs/README.md, and docs/architecture.md are true of head 719c2893c00169b5b4dc242bb093c55391ed456f."
  ],
  "audience": [
    "repository maintainer deciding the merge",
    "release operator running cargo xtask release-prep-guard, release-check, and publish-crates",
    "contributor updating workspace publishable crates or xtask release tests",
    "library user reading docs/README.md, docs/architecture.md, or crates.io docs links"
  ],
  "authorized_actions": "Read-only inspection of subject worktree, running targeted cargo checks/tests/mutants in scratch space, writing role report to assigned write_directory. NO edits to subject worktree or main repo, NO git push, NO GitHub writes.",
  "authorized_tools": "Read, Grep, Glob, Shell (read-only git, cargo test/clippy/package/xtask in worktree or scratch, python3).",
  "budget": "Focused delta review plus fresh blind code pass; one bounded round.",
  "capabilities": "Fresh subagent contexts via Task; same-agent resume for Watson recall; detached subject worktree; unsandboxed local macOS execution; gh read-only.",
  "case_id": "wesley-pr1114-r3",
  "evidence_locations": {
    "delta_patch": "$TMPDIR/…",
    "full_pr_diff": "$TMPDIR/…",
    "pr_body_snapshot": "$TMPDIR/…",
    "pr_metadata_json": "$TMPDIR/…",
    "prior_round_2_case": "$TMPDIR/…",
    "subject_worktree": "$TMPDIR/…"
  },
  "execution": "Local macOS host, rustc/cargo 1.100.1, unsandboxed local execution in detached worktree $TMPDIR/… and scratch space.",
  "phase": "Decision check",
  "plain": true,
  "prior_case": {
    "case_id": "wesley-pr1114-r2",
    "reviewed_head": "eb3bc1bea1608368db1290c13c35f97c26ad247f"
  },
  "requested_decision": "Is PR #1114 at head 719c2893c00169b5b4dc242bb093c55391ed456f ready to merge into main as a clean advance of #1112?",
  "review_basis": {
    "from_head": "eb3bc1bea1608368db1290c13c35f97c26ad247f",
    "method": "DELTA_ANCESTOR",
    "to_head": "719c2893c00169b5b4dc242bb093c55391ed456f"
  },
  "review_series": "github:flyingrobots/wesley/pull/1114",
  "round": 3,
  "round_budget": 2,
  "round_budget_note": "Round 3 exceeds the default round budget of 2. Permitted under records.md because Round 2 (eb3bc1bea1608368db1290c13c35f97c26ad247f) had zero open CRITICAL or HIGH findings (only two LOW required repairs: F-7 RELEASE.md line 39 and F-8 PR description).",
  "scope": "Delta from eb3bc1bea1608368db1290c13c35f97c26ad247f to 719c2893c00169b5b4dc242bb093c55391ed456f (16c26867 RELEASE.md & .continuum/release.yml, 75e6fb45 publish-sequence & artifact-check seam + tests, 2cd7375d PreUploadChecks enum, origin/main merges bringing in #1130 & #1157, and updated PR description), plus re-check of Round 2 findings F-7, F-8, F-3, F-4, F-6, F-9, F-10 and touched contracts. Exclusions: live crates.io publication, version bump/tagging, external Continuum CLI.",
  "sealed_basis": {
    "base": "182d671518c43c57ae33b53f9e1dbdbe3c8e921e",
    "dirty_inputs": "NONE (clean detached worktree at 719c2893c00169b5b4dc242bb093c55391ed456f)",
    "head": "719c2893c00169b5b4dc242bb093c55391ed456f",
    "merge_base": "182d671518c43c57ae33b53f9e1dbdbe3c8e921e",
    "repository": "flyingrobots/wesley"
  },
  "separation": "Separate fresh Task subagents per role with separate write directories; blind_pass receives zero prior findings; fresh checker context.",
  "target": "GitHub PR flyingrobots/wesley#1114 (release: add wesley-cli-canon to the published crate set) at head 719c2893c00169b5b4dc242bb093c55391ed456f",
  "tier": "focused",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 0
- LOW: 5
- INFORMATIONAL: 1
- UNKNOWN: 0

## Why READY is withheld

```json
[]
```

## Findings

```json
[
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-11",
    "mechanism": "Test coverage boundary gaps on the newly extracted publish-sequence seam: PreUploadChecks::Skip, run_publish_crates options.skip_checks mapping and run_release_artifact_check() wiring, full 7-crate loop emission, publish-error propagation, early build-step failure in run_release_artifact_check_with, and explicit nonzero witness count in the zero-dependency loop are unguarded by unit tests (6 surviving mutants in M-A-3; 2 overlapping mutants in BP-A-3), while production code at 719c2893c00169b5b4dc242bb093c55391ed456f implements every path correctly.",
    "notes": {
      "adverse_consequence": "Latent regression-oracle gap only; production code at head is verified correct and all 5 direct calibration faults on the stated claims are killed (M-A-2, BP-A-3). Batchable into #1122.",
      "local_ids": [
        "H-F-1",
        "M-F-1",
        "BP-F-2"
      ],
      "origin": "INTRODUCED",
      "repair_proposal": "W-R-2 (PROPOSED, FOLLOW_UP, batched into #1122)"
    },
    "severity": "LOW",
    "sources": [
      "repo:xtask/src/publish.rs#L33-L93@719c2893c00169b5b4dc242bb093c55391ed456f",
      "repo:xtask/src/package_archives.rs#L11-L21@719c2893c00169b5b4dc242bb093c55391ed456f",
      "repo:xtask/src/release_crates/tests.rs#L69-L151@719c2893c00169b5b4dc242bb093c55391ed456f"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-12",
    "mechanism": "PR body omits Rule 4 red/mutant calibration records for the two publish-sequence tests added/rewritten in 75e6fb45 (records mutants only for the manifest-ordering tests). Both publish-sequence tests were independently proven non-vacuous by 5 killed mutants in M-A-2 and 3 killed controls in BP-A-3.",
    "notes": {
      "adverse_consequence": "Documentation omission in PR body; all stated PR body claims are accurate and M-A-2/BP-A-3 provide independent calibration evidence.",
      "local_ids": [
        "H-F-1",
        "M-F-3"
      ],
      "origin": "INTRODUCED",
      "repair_proposal": "W-R-1 (PROPOSED, optional PR_BODY follow-up)"
    },
    "severity": "LOW",
    "sources": [
      "evidence/case/pr-1114-body.md#L51-L60",
      "repo:docs/testing-standard.md#L118@719c2893c00169b5b4dc242bb093c55391ed456f"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-13",
    "mechanism": "Pre-existing crate-private boolean parameters remain in xtask/src/publish.rs (run_publish_crates, run_publish_crates_dry_run, publish_decision, run_publish_dry_run_for_crate); zero new boolean parameters were introduced because commit 2cd7375d replaced execute_publish_sequence's skip_checks: bool with PreUploadChecks::{Run, Skip}.",
    "notes": {
      "adverse_consequence": "Pre-existing internal helper signatures outside PR #1114's functional scope; no ledger count rose and no public API uses bool.",
      "local_ids": [
        "H-F-2",
        "M-F-4"
      ],
      "origin": "PRE_EXISTING",
      "repair_proposal": "W-R-4 (PROPOSED, separate xtask cleanup follow-up)"
    },
    "severity": "LOW",
    "sources": [
      "repo:xtask/src/publish.rs#L21-L26@719c2893c00169b5b4dc242bb093c55391ed456f",
      "repo:docs/rust-standard.md#L125,L159@719c2893c00169b5b4dc242bb093c55391ed456f"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-6",
    "mechanism": "Carried forward from Round 2 (tracked in #1122): manifest_workspace_dependencies in xtask/src/release_crates/tests.rs#L13-L33 scans only top-level dependency table keys and misses [target.<spec>.*] and package = '...' renamed dependencies (re-confirmed by BP-A-2). All 7 current manifests have zero target-specific or renamed workspace dependencies (verified via cargo metadata in H-C-9, M-A-5, BP-A-1).",
    "notes": {
      "adverse_consequence": "Already filed and tracked in #1122; zero active defect on current manifests.",
      "local_ids": [
        "BP-F-1"
      ],
      "origin": "INTRODUCED",
      "repair_proposal": "W-R-3 (PROPOSED, already tracked in #1122)"
    },
    "severity": "LOW",
    "sources": [
      "repo:xtask/src/release_crates/tests.rs#L13-L33@719c2893c00169b5b4dc242bb093c55391ed456f",
      "repo:xtask/src/release_manifests.rs#L127-L163@719c2893c00169b5b4dc242bb093c55391ed456f"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-9",
    "mechanism": "Carried forward from Round 2 (tracked in #1122): every_crate_without_dependencies_is_verified_before_any_upload does not reject --no-verify or removal of wesley-core from VERIFIED_PACKAGE_ARGS (re-confirmed by M-A-4 and BP-A-3). Current VERIFIED_PACKAGE_ARGS is valid and verified live.",
    "notes": {
      "adverse_consequence": "Already filed and tracked in #1122; zero active defect on current VERIFIED_PACKAGE_ARGS.",
      "local_ids": [
        "M-F-2",
        "BP-F-2"
      ],
      "origin": "INTRODUCED",
      "repair_proposal": "W-R-2 (PROPOSED, already tracked in #1122)"
    },
    "severity": "LOW",
    "sources": [
      "repo:xtask/src/release_crates/tests.rs#L69-L120@719c2893c00169b5b4dc242bb093c55391ed456f",
      "repo:xtask/src/release_crates.rs#L4-L13@719c2893c00169b5b4dc242bb093c55391ed456f"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-14",
    "mechanism": "docs/architecture.md adds wesley-cli-canon to Table 1 and updates the crate count to seven without adding a ### wesley-cli-canon prose subsection below Table 1 (matches the PR body's disclosed scope).",
    "notes": {
      "adverse_consequence": "None.",
      "local_ids": [
        "BP-F-3"
      ],
      "origin": "EXPOSED"
    },
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:docs/architecture.md#L34-L101@719c2893c00169b5b4dc242bb093c55391ed456f",
      "evidence/case/pr-1114-body.md#L31"
    ],
    "status": "CONFIRMED"
  }
]
```

## Rulings

```json
[
  {
    "id": "RL-1",
    "ruling": "Round 2 required repairs F-7 (RELEASE.md line 39) and F-8 (PR body accuracy) are verified REPAIRED at 719c2893c00169b5b4dc242bb093c55391ed456f by Holmes, Watson, Moriarty, and the fresh blind code pass. Round 2 follow-up F-3 (#1120) is resolved on main via merged #1130 and verified by cargo xtask packaged-tests (17 passed); Round 2 follow-up F-4 (.continuum/release.yml --registry crates-io) is also repaired in 16c26867; F-6, F-9, and F-10 remain tracked in open issue #1122.",
    "topic": "Round 2 required repairs and follow-ups verified at 719c2893"
  },
  {
    "id": "RL-2",
    "ruling": "Watson recall confirmed across all four audiences that F-11, F-12, F-13, F-6, and F-9 are LOW findings with zero production defects or acceptance failures at 719c2893c00169b5b4dc242bb093c55391ed456f and do not meet the adverse-consequence rule for REQUIRED_REPAIR; they are FOLLOW_UP (W-R-1..W-R-4; F-6/F-9 already tracked in #1122 and F-11 batchable into #1122). F-14 is INFORMATIONAL and ACCEPTED.",
    "topic": "Round 3 non-blocking findings and Watson recall"
  }
]
```

## Path to READY

```json
[]
```

## Batched follow-ups

```json
[
  "F-11",
  "F-12",
  "F-13",
  "F-6",
  "F-9"
]
```

## Probe triage

```json
[
  {
    "disposition": "ARCHIVE",
    "id": "W-P-1",
    "probes": [
      "M-A-1 (baseline xtask, rust-file-limits, docs-check, package-crates, packaged-tests, cargo package verified args)",
      "BP-A-4a (offline cargo xtask release-artifacts)"
    ],
    "rationale": "Baseline and offline release-artifacts checks all passed at 719c2893; already covered by maintained xtask commands and CI.",
    "status": "ARCHIVED"
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-2",
    "probes": [
      "M-A-2 (5 calibration mutants: verify-after-publish, swallow-verify-error, drop-cli-canon-from-verified-package-args, flip-pre-upload-checks-condition, swallow-package-step-error-in-artifact-check)",
      "BP-A-3 controls (ctrl_drop_cli_canon_from_vpa, ctrl_publish_before_verify, ctrl_swallow_verify_err)"
    ],
    "rationale": "Calibration mutants proving expected_red of the two publish-sequence tests; already killed by maintained tests in xtask/src/release_crates/tests.rs.",
    "status": "ARCHIVED"
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-3",
    "probes": [
      "Initial unfiltered M-A-3 runs (git-archive missing .git failure in node_retirement::tests)",
      "Discarded BP-A-1 (Python 3.9 tomllib) and BP-A-2 (initial --lib / cyclic dep) setup runs"
    ],
    "rationale": "Faulty initial probe setups archived with their corrections and excluded from verdicts.",
    "status": "ARCHIVED"
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "W-P-4",
    "probes": [
      "Clean M-A-3 (6 surviving seam mutants: PreUploadChecks::Skip, skip_checks mapping, run_release_artifact_check call, single-crate loop truncation, swallowed publish error, swallowed build error)",
      "Overlapping BP-A-3 mutants (mut_invert_skip_checks, mut_drop_artifact_check_in_run_publish_crates)"
    ],
    "rationale": "Optional follow-up unit tests paired with W-R-2 / F-11, batchable into #1122.",
    "status": "PROPOSED"
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "W-P-5",
    "probes": [
      "M-A-4 (add-no-verify-to-verified-package-args, drop-wesley-core-from-verified-package-args)",
      "BP-A-3 (mut_vpa_add_no_verify)"
    ],
    "rationale": "Optional follow-up assertions paired with W-R-2 / F-9, already tracked in #1122.",
    "status": "PROPOSED"
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "W-P-6",
    "probes": [
      "BP-A-2 (mut_target_dep, mut_renamed_dep, mut_aliased_external)"
    ],
    "rationale": "Optional synthetic-manifest unit tests paired with W-R-3 / F-6, already tracked in #1122.",
    "status": "PROPOSED"
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "W-P-7",
    "probes": [
      "M-A-5 / BP-A-1 cargo metadata workspace publishable-member inventory check"
    ],
    "rationale": "Optional follow-up guard tying PUBLISH_CRATES to publishable workspace members (Round 2 F-10, already tracked in #1122).",
    "status": "PROPOSED"
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-8",
    "probes": [
      "M-A-5 / BP-A-1 documentation, YAML mirror scraping, and actionlint checks"
    ],
    "rationale": "Verification evidence at 719c2893; Agents.md and docs/testing-standard.md forbid tests that search documentation or workflow text for strings, and actionlint already runs in Repository hygiene preflight.",
    "status": "ARCHIVED"
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-9",
    "probes": [
      "M-A-6 / BP-A-4b (live xtask publish-crates --execute and --skip-checks release-authority refusal probes)"
    ],
    "rationale": "Live CLI guard-rail verification evidence at 719c2893; release-authority gating is pre-existing and held.",
    "status": "ARCHIVED"
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-10",
    "probes": [
      "M-A-7 (static scan of boolean-parameter functions in xtask/src/publish.rs)"
    ],
    "rationale": "Source audit evidence for F-13 (W-R-4); not a runtime test candidate.",
    "status": "ARCHIVED"
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-11",
    "probes": [
      "M-A-8 (offline cargo publish --dry-run -p wesley-cli-canon, BLOCKED by Cargo HTTP lookup)"
    ],
    "rationale": "Expected offline Cargo limitation; archived as a recorded coverage limit.",
    "status": "ARCHIVED"
  }
]
```

## Coverage matrix

```json
[]
```

## Notes

```json
{
  "coverage_limits": [
    "Local execution ran targeted checks (fmt, clippy, xtask 93 tests, wesley-cli-canon tests/clippy/doc, rust-file-limits, docs-check, packaged-tests 17 tests, package-crates, cargo package verified args, offline release-artifacts, actionlint, YAML parse, cargo metadata DAG audit, live crates.io cargo info existence check, and 18 mutant/probe runs) on macOS arm64 with Rust 1.100.1. Full workspace preflight, Repository hygiene preflight, Linux (ubuntu-latest), and MSRV (1.88/1.85) rely on reported hosted CI checks (all green on 719c2893c00169b5b4dc242bb093c55391ed456f). Hosted Windows CI ('Windows artifact replacement', .github/workflows/rust-native.yml#L153-L168) runs only wesley-bin and wesley-core suites and does not execute xtask release checks.",
    "Live crates.io publication, version bumping/tagging, and external Continuum CLI execution are excluded by case scope (offline cargo publish --dry-run is blocked by Cargo HTTP lookup).",
    "Setup limitation: references/stateful-code-review.md was not attached to the initial packets; pre-existing polling logic in xtask/src/publish.rs (wait_for_crate_version_async) and the 30-attempt crates.io visibility loop in .github/workflows/release-crates.yml#L226-L240 were verified structurally and via actionlint rather than against the stateful coverage matrix."
  ],
  "fresh_blind_pass": "Performed at 719c2893c00169b5b4dc242bb093c55391ed456f in a separate context with zero prior findings; returned zero blocking findings.",
  "round_2_repairs_verified": [
    "F-7",
    "F-8",
    "F-3 (resolved via merged #1130)",
    "F-4 (repaired in 16c26867)"
  ],
  "watson_recall": "Completed in same agent context (WATSON_REPAIRS.md); confirmed zero REQUIRED_REPAIR findings across all four audiences and triaged all probes (W-P-1..W-P-11) with canonical records.md dispositions."
}
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
