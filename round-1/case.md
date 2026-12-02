<!-- case-input-sha256: 5f59dde396fe849dddf938089fa5470c343d7def791fc4c3492d9d5be9a681dc -->

# Case wesley-pr900-rerun.xfIvvv9j

Decision: CHANGES_REQUIRED.

## Case header

```json
{
  "acceptance_criteria": [
    "Invalid SDL passed by schema path reports path, line and column when available",
    "Library display and CLI fallback remain coherent across affected routes",
    "Scope, tests, and consumer guidance are accurately represented"
  ],
  "audience": [
    "PR maintainers",
    "CLI users",
    "wesley-core consumers"
  ],
  "author_overlap": "None known across the review team.",
  "authorized_actions": "Read-only GitHub queries, local isolated probes and Markdown previews. No publication or code repair.",
  "authorized_tools": [
    "read-only git and local text inspection"
  ],
  "budget": "Seven CLI inputs, two focused test targets, one native preflight, base controls and one decision check.",
  "capabilities": "Fresh initial investigators and fresh checker; same-agent Watson recall; separate subject checkout and bounded local CLI execution.",
  "case_id": "wesley-pr900-rerun.xfIvvv9j",
  "evidence_locations": {
    "PR body": "PR_BODY.md",
    "runtime": "evidence/",
    "testimony": "testimony/"
  },
  "execution": "Native arm64 macOS, Cargo and rustc 1.100.1, rustfmt 1.11.0. Cargo offline and locked for focused tests. macOS sandbox denied network and confined writes to case pilot. Clean HOME plus build paths and Git config isolated. Guard 145 s, 1 GiB scratch, 8 MiB log and two Cargo jobs. Dedicated targets for HEAD and corrected base replay.",
  "phase": "front office adjudication",
  "plain": false,
  "prior_case": "NONE",
  "requested_decision": "Assess the SDL parse-location change within its declared interfaces and test evidence. Prepare local comment previews.",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/wesley/pull/900",
  "round": 1,
  "scope": "Full PR range, changed core and CLI contracts, affected readers/tests/docs; no merge or publication.",
  "sealed_basis": {
    "base": "34d1df25289aad74b7fe9ebd72324d5a4d35b8b4",
    "dirty_inputs": "none",
    "head": "938f89fdc1b965b97b831a9c01b728a1df5ebe53",
    "merge_base": "34d1df25289aad74b7fe9ebd72324d5a4d35b8b4"
  },
  "separation": "Shared host filesystem. Investigators saw neither sibling reports nor earlier GitHub reviews before freezing their first testimony.",
  "target": "https://github.com/flyingrobots/wesley/pull/900",
  "tier": "standard",
  "timestamp": "2026-12-02T09:58:40.477790+00:00",
  "write_directory": "local case store"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 3
- LOW: 4
- INFORMATIONAL: 1
- UNKNOWN: 0

## Why READY is withheld

```json
[
  "F-1",
  "F-2",
  "F-3",
  "F-4",
  "F-5",
  "F-6",
  "F-8"
]
```

## Findings

```json
[
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "The release note names the covered routes and identifies the directive-extraction boundary so the advertised scope matches the observed behavior.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-1",
    "impact": "The phrase SDL paths can mean schema files alone. The adjacent operation-selection promise can also lead readers to expect the same format for both operation routes. Directive-args prints bare coordinates.",
    "intentionality": "UNKNOWN",
    "mechanism": "Release notes leave directive-args path coverage ambiguous",
    "notes": "H-F-1, M-F-3. The implementation omission pre-dates the PR. The release wording and new text shape are introduced.",
    "prevalence": "Bounded to recorded trigger or reviewed text. Population unmeasured.",
    "severity": "LOW",
    "sources": [
      "repo:CHANGELOG.md#L35@938f89fdc1b965b97b831a9c01b728a1df5ebe53",
      "repo:crates/wesley-cli/src/main.rs#L495-L506@938f89fdc1b965b97b831a9c01b728a1df5ebe53",
      "evidence/cli-diagnostics.log A-1 and A-2"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Git can retrieve the blob using the historical label that Wesley emits, and its line and column describe that blob.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-2",
    "impact": "A CLI user debugging a malformed historical schema from a nested directory or via an absolute path receives a locator for a different spelling. Copying the nested locator into git show fails with 128.",
    "intentionality": "UNKNOWN",
    "mechanism": "Revision diff names a Git source that Git cannot resolve",
    "notes": "W-F-2, M-F-2. The displayed revision locator was introduced. Conditional prevalence; no usage data.",
    "prevalence": "Bounded to recorded trigger or reviewed text. Population unmeasured.",
    "severity": "MODERATE",
    "sources": [
      "repo:crates/wesley-cli/src/main.rs#L1370-L1420@938f89fdc1b965b97b831a9c01b728a1df5ebe53",
      "evidence/cli-diagnostics.log A-4 through A-6"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "A bad schema and good operation names the schema. A bad operation and good schema still names the operation. A good pair still resolves.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-3",
    "impact": "A CLI user with an undefined schema query root and a valid operation is led to edit the operation by a new diagnostic that puts the operation path first.",
    "intentionality": "UNKNOWN",
    "mechanism": "Selections blames a valid operation for an undefined schema root",
    "notes": "M-F-1. The schema problem existed independently. Exclusive blame on the operation path is introduced.",
    "prevalence": "Bounded to recorded trigger or reviewed text. Population unmeasured.",
    "severity": "MODERATE",
    "sources": [
      "repo:crates/wesley-cli/src/main.rs#L469-L483@938f89fdc1b965b97b831a9c01b728a1df5ebe53",
      "repo:crates/wesley-core/src/adapters/apollo.rs#L1158-L1178@938f89fdc1b965b97b831a9c01b728a1df5ebe53",
      "repo:crates/wesley-core/src/adapters/apollo.rs#L3202-L3245@938f89fdc1b965b97b831a9c01b728a1df5ebe53",
      "evidence/cli-diagnostics.log A-7"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "decision_relevance": "The formatter passes and native preflight completes all of its steps.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-4",
    "impact": "The required preflight exits 1 before lint and the workspace suites. The same formatter accepts the base source and flags two changed hunks at HEAD.",
    "intentionality": "UNKNOWN",
    "mechanism": "Native preflight halts at the formatter",
    "notes": "Front office. Introduced in the changed hunks on the observed toolchain.",
    "prevalence": "Bounded to recorded trigger or reviewed text. Population unmeasured.",
    "severity": "MODERATE",
    "sources": [
      "evidence/preflight.log",
      "evidence/fmt-head.log",
      "evidence/fmt-base.status",
      "repo:docs/rust-standard.md#L58-L65@938f89fdc1b965b97b831a9c01b728a1df5ebe53"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "REPORTED",
      "EXECUTED"
    ],
    "decision_relevance": "Each required assertion has a failing control with a named failure, and expected behavior passes at the repaired head.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-5",
    "impact": "A maintainer cannot tell which new assertions actually diagnose the original bug or whether coordinate-only assertions detect anything new. The repository requires demonstrated sensitivity and the PR to show the bug-fix RED.",
    "intentionality": "UNKNOWN",
    "mechanism": "The PR does not show the diagnostic test failures it relies on",
    "notes": "H-F-3, W-F-3. The evidence omission is present in the sealed body. The author reports an earlier run, whose exact assertions and output are unknown.",
    "prevalence": "Bounded to recorded trigger or reviewed text. Population unmeasured.",
    "severity": "LOW",
    "sources": [
      "PR_BODY.md lines 9, 15–20, 41–44 and 59–67",
      "repo:docs/testing-standard.md#L141-L166@938f89fdc1b965b97b831a9c01b728a1df5ebe53",
      "repo:docs/testing-standard.md#L276-L292@938f89fdc1b965b97b831a9c01b728a1df5ebe53",
      "evidence/cargo-test-base.log and cargo-test.log"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "A caller can tell from current CLI guidance what text may be emitted and how to interpret a historical source locator.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-6",
    "impact": "Maintainers can rely on the checked delivery item even though CLI users have no maintained guidance for the new stderr contract and historical source labels.",
    "intentionality": "UNKNOWN",
    "mechanism": "The CLI behavior page is unchanged despite the checked documentation item",
    "notes": "H-F-2, W-F-1. Public Rust API docs changed and a changelog entry exists. The CLI documentation obligation is distinct.",
    "prevalence": "Bounded to recorded trigger or reviewed text. Population unmeasured.",
    "severity": "LOW",
    "sources": [
      "PR_BODY.md lines 59–67",
      "repo:AGENTS.md#L26-L33@938f89fdc1b965b97b831a9c01b728a1df5ebe53",
      "repo:AGENTS.md#L45-L52@938f89fdc1b965b97b831a9c01b728a1df5ebe53",
      "repo:docs/cli.md#L117-L180@938f89fdc1b965b97b831a9c01b728a1df5ebe53",
      "sealed seven-file PR range"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "Behavior remains governed by attribution tests. Measure timing only if making a quantitative performance claim.",
    "disposition": "FOLLOW_UP",
    "id": "F-7",
    "impact": "A valid schema now incurs one additional full parse and lowering before the resolver runs. The wall-time and allocation consequences were not measured.",
    "intentionality": "UNKNOWN",
    "mechanism": "Schema-aware selections performs an extra full lowering",
    "notes": "H-F-4. Introduced. Applies when a schema is supplied and the initial lowering succeeds.",
    "prevalence": "Bounded to recorded trigger or reviewed text. Population unmeasured.",
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:crates/wesley-cli/src/main.rs#L472-L479@938f89fdc1b965b97b831a9c01b728a1df5ebe53",
      "repo:crates/wesley-core/src/adapters/apollo.rs#L1158-L1167@938f89fdc1b965b97b831a9c01b728a1df5ebe53",
      "repo:crates/wesley-core/src/adapters/apollo.rs#L3298-L3306@938f89fdc1b965b97b831a9c01b728a1df5ebe53"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "The tests create owned fixtures and clean them after both success and failure under the repository test standards.",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-8",
    "impact": "Direct clock reads and nonexclusive create_dir_all violate the deterministic, owned fixture requirement. The two failed baseline CLI assertions left their fixtures in scratch.",
    "intentionality": "UNKNOWN",
    "mechanism": "New CLI tests use the ambient clock and leave scratch files on assertion failure",
    "notes": "H-F-5, M-F-4. Introduced in the new CLI tests.",
    "prevalence": "Bounded to recorded trigger or reviewed text. Population unmeasured.",
    "severity": "LOW",
    "sources": [
      "repo:crates/wesley-cli/tests/schema_parse_location.rs#L55-L133@938f89fdc1b965b97b831a9c01b728a1df5ebe53",
      "repo:docs/testing-standard.md#L209-L238@938f89fdc1b965b97b831a9c01b728a1df5ebe53",
      "evidence/cargo-test-base.log and evidence/base-scratch.txt"
    ],
    "status": "CONFIRMED"
  }
]
```

## Rulings

```json
[
  {
    "acceptance": "The release note names the covered routes and identifies the directive-extraction boundary so the advertised scope matches the observed behavior.",
    "disposition": "REQUIRED_REPAIR",
    "edit": "State which schema and operation routes receive filename attribution. If the author elects to include directive-args, implement path attribution and calibrate a separate CLI test.",
    "findings": [
      "F-1"
    ],
    "id": "R-1",
    "scope": "THIS_CHANGE",
    "type": "CHANGELOG",
    "validation": "PROPOSED"
  },
  {
    "acceptance": "Git can retrieve the blob using the historical label that Wesley emits, and its line and column describe that blob.",
    "disposition": "REQUIRED_REPAIR",
    "edit": "Carry the same repo-relative revision expression that the Git reader opened into the formatted diagnostic. Add a failure-path test with a nested working directory and a separate absolute-path case.",
    "findings": [
      "F-2"
    ],
    "id": "R-2",
    "scope": "THIS_CHANGE",
    "type": "CODE",
    "validation": "PROPOSED"
  },
  {
    "acceptance": "A bad schema and good operation names the schema. A bad operation and good schema still names the operation. A good pair still resolves.",
    "disposition": "REQUIRED_REPAIR",
    "edit": "Preserve schema-versus-operation provenance through the resolver. Name the schema for an undefined declared root and use combined context for errors with genuinely ambiguous provenance.",
    "findings": [
      "F-3"
    ],
    "id": "R-3",
    "scope": "THIS_CHANGE",
    "type": "CODE",
    "validation": "PROPOSED"
  },
  {
    "acceptance": "The formatter passes and native preflight completes all of its steps.",
    "disposition": "REQUIRED_REPAIR",
    "edit": "Format the changed Rust source and rerun cargo xtask preflight.",
    "findings": [
      "F-4"
    ],
    "id": "R-4",
    "scope": "THIS_CHANGE",
    "type": "CODE",
    "validation": "PROPOSED"
  },
  {
    "acceptance": "Each required assertion has a failing control with a named failure, and expected behavior passes at the repaired head.",
    "disposition": "REQUIRED_REPAIR",
    "edit": "Give the complete test inventory and exact RED and GREEN evidence in the PR body. Separate contemporary authoring-time calibration from these retrospective runs, and coordinate controls from changed display and path assertions. If contemporary evidence is unavailable, record the gap and any written risk decision under the repository reviewer checklist.",
    "findings": [
      "F-5"
    ],
    "id": "R-5",
    "scope": "THIS_CHANGE",
    "type": "PR_BODY",
    "validation": "PROPOSED"
  },
  {
    "acceptance": "A caller can tell from current CLI guidance what text may be emitted and how to interpret a historical source locator.",
    "disposition": "REQUIRED_REPAIR",
    "edit": "Update the maintained CLI behavior guidance and correct the PR checklist. Cover the new source and location forms and the distinction between JSON command output and stderr.",
    "findings": [
      "F-6"
    ],
    "id": "R-6",
    "scope": "THIS_CHANGE",
    "type": "DOC",
    "validation": "PROPOSED"
  },
  {
    "acceptance": "Behavior remains governed by attribution tests. Measure timing only if making a quantitative performance claim.",
    "disposition": "FOLLOW_UP",
    "edit": "Reuse the same parsed/lowered schema while preserving error provenance, if it fits the R-3 repair.",
    "findings": [
      "F-7"
    ],
    "id": "R-7",
    "scope": "FOLLOW_UP",
    "type": "CODE",
    "validation": "PROPOSED"
  },
  {
    "acceptance": "The tests create owned fixtures and clean them after both success and failure under the repository test standards.",
    "disposition": "REQUIRED_REPAIR",
    "edit": "Use a harness-owned exclusive temporary directory that cleans up on failure, and remove the tests’ direct clock dependency.",
    "findings": [
      "F-8"
    ],
    "id": "R-8",
    "scope": "THIS_CHANGE",
    "type": "TEST",
    "validation": "PROPOSED"
  }
]
```

## Path to READY

```json
[
  "F-1",
  "F-2",
  "F-3",
  "F-4",
  "F-5",
  "F-6",
  "F-8"
]
```

## Batched follow-ups

```json
[
  "F-7"
]
```

## Probe triage

```json
[
  {
    "attempts": "A-5/A-6, A-7",
    "basis": "Observed counterexamples. Run the extracted regression on defective and repaired heads before promotion.",
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-1",
    "links": "R-2, R-3",
    "validation": "PROPOSED"
  },
  {
    "attempts": "A-1, A-2, A-3 and A-4",
    "basis": "Preserve the operation-command contrast and positive controls with the replay command. Extract A-1 as a maintained test only if R-1 expands the route. A-3 and A-4 can be added to the matching maintained regression if test review finds an independent reason.",
    "disposition": "ARCHIVE",
    "id": "P-2"
  },
  {
    "attempts": "Focused PR-head and fresh-target base tests; fmt head/base; preflight",
    "basis": "The logs establish local execution only. The PR tests already belong to the subject. No separate maintained test artifact was created.",
    "disposition": "ARCHIVE",
    "id": "P-3"
  }
]
```

## Coverage matrix

```json
[
  {
    "contract": "Polling/retries; saved positive evidence; runtime identity or readiness",
    "reason": "The diagnostic paths do not implement these mechanisms.",
    "state": "INAPPLICABLE"
  },
  {
    "attempts": "A-1–A-7 and two focused suites",
    "contract": "CLI wiring and source identity",
    "limits": "No Windows, editor integration or arbitrary Git-path matrix.",
    "state": "EXERCISED"
  },
  {
    "attempts": "diff --check, preflight, fmt and earlier review reconciliation",
    "contract": "Repository conventions",
    "limits": "Preflight stopped at fmt. Downstream gates did not run.",
    "state": "EXERCISED"
  }
]
```

## Notes

```json
[
  "Path to READY requires R-1/F-1 (release scope), R-2/F-2 (historical source), R-3/F-3 (selection attribution), R-4/F-4 (format and complete preflight), R-5/F-5 (test evidence), R-6/F-6 (CLI guidance), and R-8/F-8 (hermetic test scratch). R-7/F-7 is a batched follow-up. The toolchain was local and later preflight gates did not run.",
  "Standard tier for public diagnostic compatibility and multi-route source attribution. No separate fresh blind pass was needed because the current head received fresh initial investigators without access to earlier findings.",
  "Fresh reproduction and fresh source examination of the same pinned PR. This rehearsal uses first-comment numbering because no case from either examination was filed on GitHub.",
  "Scope is source attribution and evidence. No performance, complete CLI regression or release readiness claim.",
  "Local replay includes both the exposed operation-command omission and revision path mislabelling. None of the findings received implementation work.",
  "Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change."
]
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
