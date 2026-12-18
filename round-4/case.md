<!-- Public copy: machine-local home path redacted; frozen original retained privately in local case store. -->

<!-- case-input-sha256: a22439683601b9606c35e8c7dc324a1d5e40d591eb2da896260b9278d710e6dc -->

# Case wesley-pr1130-r7

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue #1120 Outcome, Acceptance, Test plan, Definition of Done.",
    "Issue #1131 Outcome, Scope, Acceptance, Test plan (edges and known failure modes), Docs and changelog, Definition of Done.",
    "AGENTS.md, docs/rust-standard.md and docs/testing-standard.md, binding on new code from its first commit.",
    "Claims in the PR body, CHANGELOG.md, docs/ci.md and the crate README are true of the head.",
    "Round 3 required repairs F-9/R-5, F-12/R-1, F-13/R-2, F-18/R-4, and F-15/R-3 are verified at head 16c6deac4f39969464947ffdf28caa962749689a."
  ],
  "audience": [
    "repository maintainer deciding the merge",
    "contributor running cargo xtask preflight",
    "release operator packaging wesley-cli-canon",
    "downstream consumer testing the .crate archive",
    "contributor adding tests or include_str! reads to the crate"
  ],
  "authorized_actions": "Read-only inspection of subject worktree, running targeted cargo tests and bounded probes/mutants in scratch space, writing role report to assigned write_directory. NO edits to <subject-repo>, NO git push, NO GitHub writes.",
  "authorized_tools": "Read, Grep, Glob, Shell (git read, cargo test/clippy/xtask in worktree or scratch, python3).",
  "budget": "Focused delta review plus fresh blind code pass; one bounded round.",
  "capabilities": "Fresh subagent contexts via Task; same-agent resume for Watson recall; detached subject worktree; unsandboxed local macOS execution; gh read-only.",
  "case_id": "wesley-pr1130-r7",
  "evidence_locations": {
    "delta_patch": "$TMPDIR/…",
    "pr_body_snapshot": "$TMPDIR/…",
    "pr_metadata_json": "$TMPDIR/…",
    "prior_round_3_case": "$TMPDIR/…",
    "subject_worktree": "$TMPDIR/…"
  },
  "execution": "Local macOS host, rustc/cargo 1.100.1, unsandboxed local execution in detached worktree $TMPDIR/… and scratch space.",
  "phase": "Decision check",
  "plain": true,
  "prior_case": {
    "case_id": "wesley-pr1130-r6",
    "reviewed_head": "fe7807f09dfb15ae34a480688380563884142876"
  },
  "requested_decision": "Is PR #1130 at head 16c6deac4f39969464947ffdf28caa962749689a ready to merge into main as the resolution of #1120 and #1131?",
  "review_basis": {
    "from_head": "fe7807f09dfb15ae34a480688380563884142876",
    "method": "DELTA_ANCESTOR",
    "to_head": "16c6deac4f39969464947ffdf28caa962749689a"
  },
  "review_series": "github:flyingrobots/wesley/pull/1130",
  "round": 4,
  "round_budget": 3,
  "round_budget_note": "Round 4 exceeds the recorded budget of 3. Permitted under records.md because no CRITICAL or HIGH finding was open from round 3 (all four required repairs F-9, F-12, F-13, F-18 and body update F-15 were LOW).",
  "scope": "Delta from fe7807f09dfb15ae34a480688380563884142876 to 16c6deac4f39969464947ffdf28caa962749689a (excluding unrelated origin/main commits except where interacting), plus full re-check of Round 3 findings F-9, F-12, F-13, F-18, F-15 and touched contracts/tests/docs. Exclusions: other crates fixture reads; publication.",
  "sealed_basis": {
    "base": "abed40fd3d59ca08682624cb00b3747c11187e1d",
    "dirty_inputs": "NONE (detached clean worktree at 16c6deac4f39969464947ffdf28caa962749689a)",
    "head": "16c6deac4f39969464947ffdf28caa962749689a",
    "merge_base": "39d785a8f687e1a4708ec64187b2f83ce5592294",
    "repository": "flyingrobots/wesley"
  },
  "separation": "Separate fresh Task subagents per role with separate write directories; blind_pass receives zero prior findings; fresh checker context.",
  "target": "GitHub PR flyingrobots/wesley#1130 (fix(cli-canon): build the crate tests from the packaged crate) at head 16c6deac4f39969464947ffdf28caa962749689a",
  "tier": "focused",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 0
- LOW: 4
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
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-19",
    "mechanism": "Detached 4-line explanatory comment in xtask/tests/packaged_tests.rs#L134-L137 left above require_tool_in_path (L138) instead of above a_cargo_configuration_above_the_scratch_directory_does_not_carry_a_build_into_the_next_run at L177.",
    "notes": {
      "adverse_consequence": "Minor readability blemish; does not violate any acceptance criterion, runtime contract, or test oracle.",
      "local_ids": [
        "H-F-1",
        "W-F-1",
        "M-F-1",
        "BP-F-1"
      ],
      "origin": "INTRODUCED",
      "repair_proposal": "W-R-1 (PROPOSED, OPTIONAL_FOLLOW_UP)"
    },
    "severity": "LOW",
    "sources": [
      "repo:xtask/tests/packaged_tests.rs#L134-L138@16c6deac4f39969464947ffdf28caa962749689a",
      "repo:xtask/tests/packaged_tests.rs#L176-L178@16c6deac4f39969464947ffdf28caa962749689a"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-20",
    "mechanism": "docs/ci.md#L97 omits mention of explicit scratch-directory cleanup failure behavior; CHANGELOG.md#L29 and the PR body document it, and runtime stderr prints the path and OS error.",
    "notes": {
      "adverse_consequence": "No claim in docs/ci.md is false; Round 3 R-1 acceptance check did not require a docs/ci.md line.",
      "local_ids": [
        "H-F-2",
        "W-F-2",
        "M-F-2"
      ],
      "origin": "INTRODUCED",
      "repair_proposal": "W-R-3 (PROPOSED, OPTIONAL_FOLLOW_UP; batchable into #1142)"
    },
    "severity": "LOW",
    "sources": [
      "repo:docs/ci.md#L97@16c6deac4f39969464947ffdf28caa962749689a",
      "repo:CHANGELOG.md#L29@16c6deac4f39969464947ffdf28caa962749689a"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-21",
    "mechanism": "read_workspace() in xtask/src/packaged_tests.rs#L161-L168 discards cargo metadata stderr when cargo metadata exits non-zero, printing only the failing command label.",
    "notes": {
      "adverse_consequence": "Diagnosis-only ergonomic gap in the same family as follow-up issue #1142; does not affect gate soundness.",
      "local_ids": [
        "BP-F-2"
      ],
      "origin": "INTRODUCED",
      "repair_proposal": "W-R-2 (PROPOSED, OPTIONAL_FOLLOW_UP; batchable into #1142)"
    },
    "severity": "LOW",
    "sources": [
      "repo:xtask/src/packaged_tests.rs#L161-L168@16c6deac4f39969464947ffdf28caa962749689a"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-22",
    "mechanism": "Pre-existing crate::run_command in xtask/src/main.rs#L150-L161 (called by run_packaged_tests#L35 for cargo package) maps spawn errors to Error::Usage (exit 2, no preserved source).",
    "notes": {
      "adverse_consequence": "Pre-existing helper outside Round 3 R-4 scope; reachable only if cargo vanishes after cargo metadata already succeeded.",
      "local_ids": [
        "M-F-3"
      ],
      "origin": "PRE_EXISTING",
      "repair_proposal": "W-R-4 (PROPOSED, OPTIONAL_FOLLOW_UP; separate xtask error-cleanup issue)"
    },
    "severity": "LOW",
    "sources": [
      "repo:xtask/src/main.rs#L150-L161@16c6deac4f39969464947ffdf28caa962749689a",
      "repo:xtask/src/packaged_tests.rs#L35@16c6deac4f39969464947ffdf28caa962749689a"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-23",
    "mechanism": "Informational wording and coverage notes: two mutant probes (dropping TempDir inside close_scratch; stringifying tempdir() error) are not caught by unit tests though production code is verified live; minor PR-body phrasing (5 refactored sites + 1 new site = 6 total Error::with_source sites; 3 cargo invocations of which 2 pass --offline).",
    "notes": {
      "adverse_consequence": "None.",
      "local_ids": [
        "M-F-4",
        "W-F-3",
        "BP-F-3"
      ],
      "origin": "INTRODUCED"
    },
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:xtask/src/packaged_tests.rs#L51-L126@16c6deac4f39969464947ffdf28caa962749689a",
      "repo:docs/ci.md#L97@16c6deac4f39969464947ffdf28caa962749689a",
      "evidence/case/pr-1130-body.md#L46,L92"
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
    "ruling": "F-9/R-5 (docs/ci.md), F-12/R-1 (explicit TempDir::close via close_scratch/finish_with_cleanup), F-13/R-2 (cargo/tar --version check in xtask/tests/packaged_tests.rs), F-18/R-4 (Error::WithSource at all 5 I/O and JSON sites), and F-15/R-3 (PR body accuracy) are all verified REPAIRED at 16c6deac4f39969464947ffdf28caa962749689a by Holmes, Watson, Moriarty, and the fresh blind code pass.",
    "topic": "Round 3 required repairs verified at 16c6deac"
  },
  {
    "id": "RL-2",
    "ruling": "Watson recall confirmed across all five audiences that F-19, F-20, F-21, and F-22 are LOW findings with no contract violation or acceptance failure and do not meet the adverse-consequence rule for REQUIRED_REPAIR; they are FOLLOW_UP (optional proposals W-R-1..W-R-4). F-23 is INFORMATIONAL and ACCEPTED.",
    "topic": "Round 4 non-blocking findings and Watson recall"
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
  "F-19",
  "F-20",
  "F-21",
  "F-22"
]
```

## Probe triage

```json
[
  {
    "disposition": "PROMOTE",
    "id": "W-P-1",
    "probes": [
      "M-A-5 (Mutants 1, 2, 4)"
    ],
    "rationale": "ALREADY_COVERED: All 3 calibration mutants (cleanup-error drop, Error::with_source source drop, require_tool_in_path missing-tool acceptance) are already killed by maintained tests in xtask/src/packaged_tests.rs and xtask/tests/packaged_tests.rs.",
    "status": "VALIDATED"
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-2",
    "probes": [
      "Moriarty initial P1d",
      "Moriarty Mutant 5"
    ],
    "rationale": "ARCHIVE_FAULTY_PROBE: Faulty initial probe setups recorded with corrections and excluded from verdicts.",
    "status": "ARCHIVED"
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-3",
    "probes": [
      "Moriarty live P1a, P1b, P1c, P1e, P3a, P3b"
    ],
    "rationale": "ARCHIVE_AS_EVIDENCE: Live fault-injection and PATH/TMPDIR/JSON probes verified production behavior at 16c6deac; already covered by fast unit/integration tests or redundant with slower process-level tests.",
    "status": "ARCHIVED"
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-4",
    "probes": [
      "Moriarty live P2a, P2b",
      "M-A-6 surviving wiring mutants (Mutant 3, clean rerun of Mutant 5)"
    ],
    "rationale": "ARCHIVE_AS_EVIDENCE: Live chmod 0555 cleanup failure and bad-TMPDIR probes verified production wiring; adding OS-permission-dependent cleanup tests to preflight would introduce platform fragility (root/Windows).",
    "status": "ARCHIVED"
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "W-P-5",
    "probes": [
      "Moriarty P1d-corrected (run_command_with_label spawn error)"
    ],
    "rationale": "Optional graduation candidate paired with W-R-4/F-22 in a separate xtask error-cleanup follow-up.",
    "status": "PROPOSED"
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "W-P-6",
    "probes": [
      "Blind Pass BP-A-8 (cargo metadata stderr discarded)"
    ],
    "rationale": "Optional graduation candidate paired with W-R-2/F-21, batchable into #1142.",
    "status": "PROPOSED"
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "W-P-7",
    "probes": [
      "Blind Pass BP-A-7 (TMPDIR inside workspace refusal + zero residual dir)"
    ],
    "rationale": "Optional graduation candidate consolidating with Round 3 P-3/F-8 under #1142.",
    "status": "PROPOSED"
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-8",
    "probes": [
      "Blind Pass BP-A-1..BP-A-6, BP-A-10"
    ],
    "rationale": "ARCHIVE_AS_EVIDENCE: Adversarial packaged-target, environment-isolation, and downstream-matrix probes (examples/demo.rs, src/lib.rs unit-test, and runtime std::fs::read_to_string outside reads; zero/ignored-only tests; CARGO_TERM_COLOR=always; ambient CARGO_BUILD_BUILD_DIR/CARGO_TARGET_DIR/CARGO_BUILD_TARGET_DIR; and 6-variant downstream .crate cargo test matrix) that all passed at 16c6deac; redundant with maintained unit/integration coverage or unsuitable for default preflight runtime.",
    "status": "ARCHIVED"
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-9",
    "probes": [
      "Blind Pass BP-A-9, BP-A-11"
    ],
    "rationale": "ARCHIVE_AS_EVIDENCE: Source-only inspection checks (BP-A-9 comment placement in xtask/tests/packaged_tests.rs; BP-A-11 PR body and documentation fact-check against source) archived as Round 4 verification evidence; AGENTS.md and docs/testing-standard.md forbid prose/source string-search tests.",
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
    "Local execution ran targeted checks (fmt, clippy, rust-file-limits, docs-check, xtask unit/integration, wesley-cli-canon, packaged-tests) on macOS arm64 with Rust 1.100.1. Full preflight, Linux (ubuntu-latest), and MSRV 1.88 execution rely on reported hosted CI checks (10/10 green at 16c6deac). Hosted Windows CI ('Windows artifact replacement', .github/workflows/rust-native.yml#L153-L168) runs only wesley-bin and wesley-core suites and does not execute xtask packaged-tests or wesley-cli-canon, so Windows execution of the changed gate remains untested.",
    "Author-time RED runs remain REPORTED provenance.",
    "Paths climbing above the workspace root or absolute paths remain disclosed out-of-scope limits of the unpack-depth layout."
  ],
  "fresh_blind_pass": "Performed at 16c6deac4f39969464947ffdf28caa962749689a in a separate context with zero prior findings; returned zero blocking findings.",
  "round_3_repairs_verified": [
    "F-9",
    "F-12",
    "F-13",
    "F-15",
    "F-18"
  ],
  "watson_recall": "Completed in same agent context (WATSON_REPAIRS.md); confirmed zero REQUIRED_REPAIR findings across all five audiences and triaged all probes (W-P-1..W-P-9)."
}
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
