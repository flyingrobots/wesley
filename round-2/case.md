<!-- case-input-sha256: 83a57d732bd799c35fecf0e4269292d9bf32bd7ed2799bb16142f5fe15936b42 -->

# Case wesley-pr900-b36a94a-round-2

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
  "authorized_actions": "Read source and GitHub metadata, run local checks, file round two and update the existing PR comment.",
  "authorized_tools": [
    "git",
    "gh",
    "cargo",
    "python3",
    "installed Baker Street filer"
  ],
  "budget": "Two native builds, CLI replay, focused integration suite, native preflight, signing control and decision check.",
  "capabilities": "Fresh initial investigators and fresh checker; same-agent Watson recall; separate subject checkout and bounded local CLI execution.",
  "case_id": "wesley-pr900-b36a94a-round-2",
  "evidence_locations": {
    "checks": "CHECKS.md",
    "replay": "replay.log"
  },
  "execution": "Native arm64 macOS, Rust/Cargo 1.100.1, isolated targets and separate environment, Cargo offline.",
  "phase": "front-office adjudication",
  "plain": false,
  "prior_case": {
    "case_id": "wesley-pr900-rerun.xfIvvv9j",
    "reviewed_head": "938f89fdc1b965b97b831a9c01b728a1df5ebe53"
  },
  "requested_decision": "Whether the repaired diagnostic PR is ready within the reviewed scope.",
  "review_basis": {
    "from_head": "938f89fdc1b965b97b831a9c01b728a1df5ebe53",
    "method": "DELTA_ANCESTOR",
    "to_head": "b36a94a10563f2877f9f6d78717ddb788d19b7fa"
  },
  "review_series": "github:flyingrobots/wesley/pull/900",
  "reviewer_basis": "FRESH_AGENT",
  "round": 2,
  "scope": "Renewed delta, F-2/F-3/F-4, affected library and test contracts, and reported owner follow-ups.",
  "sealed_basis": {
    "base": "34d1df25289aad74b7fe9ebd72324d5a4d35b8b4",
    "body_sha256": "0de85be1216a5763905963bd8f411ebfd8bd14e065ba8fbb4d223c283d1122e7",
    "head": "b36a94a10563f2877f9f6d78717ddb788d19b7fa",
    "merge_base": "34d1df25289aad74b7fe9ebd72324d5a4d35b8b4",
    "title": "fix(core): keep SDL parse line/column in Display"
  },
  "separation": "Separate initial reviewer contexts; Watson recall with frozen testimony; fresh decision checker.",
  "target": "https://github.com/flyingrobots/wesley/pull/900",
  "tier": "focused",
  "timestamp": "2026-12-02T19:26:39.287891+00:00",
  "write_directory": "External case store and authorised evidence branch."
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 2
- LOW: 1
- INFORMATIONAL: 0
- UNKNOWN: 0

## Why READY is withheld

```json
[
  "F-9",
  "F-10",
  "F-11"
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
    "disposition": "REQUIRED_REPAIR",
    "id": "F-9",
    "mechanism": "The Apollo adapter grows by 42 counted lines despite the oversized-file ratchet.",
    "severity": "MODERATE",
    "sources": [
      "crates/wesley-core/src/adapters/apollo.rs:1189",
      "docs/rust-standard.md:549"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "REQUIRED_REPAIR",
    "id": "F-10",
    "mechanism": "Ambient Git signing can prevent the historical-label fixture from reaching its assertions.",
    "severity": "MODERATE",
    "sources": [
      "crates/wesley-cli/tests/schema_parse_location.rs:210",
      "CHECKS.md"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "REQUIRED_REPAIR",
    "id": "F-11",
    "mechanism": "The public fallible helper lacks its required errors contract, and the PR’s compatibility account omits the changed area and message.",
    "severity": "LOW",
    "sources": [
      "crates/wesley-core/src/adapters/apollo.rs:1158",
      "crates/wesley-core/src/adapters/apollo.rs:1189",
      "replay.log"
    ],
    "status": "CONFIRMED"
  }
]
```

## Rulings

```json
[
  {
    "id": "F-2",
    "result": "REPAIRED",
    "source": "replay.log"
  },
  {
    "id": "F-3",
    "result": "REPAIRED",
    "source": "replay.log"
  },
  {
    "id": "F-4",
    "result": "REPAIRED",
    "source": "CHECKS.md"
  },
  {
    "id": "F-7",
    "result": "REPAIRED",
    "source": "Changed code"
  },
  {
    "id": "owner work",
    "result": "Maintainer-owned earlier docs, summary, and fixture cleanup preserved."
  }
]
```

## Path to READY

```json
[
  "F-9",
  "F-10",
  "F-11"
]
```

## Batched follow-ups

```json
[]
```

## Probe triage

```json
[
  {
    "disposition": "ARCHIVE",
    "id": "paired replay"
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "signing control"
  }
]
```

## Coverage matrix

```json
[
  {
    "area": "CLI diagnostics",
    "result": "EXERCISED",
    "source": "replay.log"
  },
  {
    "area": "Native preflight",
    "result": "EXERCISED",
    "source": "CHECKS.md"
  },
  {
    "area": "Git configuration variation",
    "result": "EXERCISED",
    "source": "CHECKS.md"
  },
  {
    "area": "Windows and arbitrary Git path forms",
    "result": "NOT_EXERCISED"
  }
]
```

## Notes

```json
{
  "compatibility_basis": "The old crate-root resolver’s error change is traced in source. The paired replay independently establishes CLI behavior.",
  "required_repairs": {
    "R-10": [
      "F-10"
    ],
    "R-11": [
      "F-11"
    ],
    "R-9": [
      "F-9"
    ]
  },
  "scope": "Focused renewed case. Prior evidence remains under round 1."
}
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
