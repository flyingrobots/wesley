<!-- case-input-sha256: 411d6706bb4585d73f2a5b06e23ba5ac0546cadb40dcf84f008b2fd79dda8a16 -->

# Case wesley-pr907-7f972a17

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "Changed traversal functions obey line and argument bounds",
    "Public resolver behavior and error origin are preserved"
  ],
  "audience": "Wesley maintainers",
  "author_overlap": "Front office authored the repair. Final independent checker did not.",
  "authorized_actions": "Review, exercise and file the proposed repair.",
  "authorized_tools": [
    "git",
    "gh",
    "cargo",
    "python",
    "Baker Street",
    "Footprint"
  ],
  "budget": "One source file, paired native regression tests, seven CLI comparisons and independent review.",
  "capabilities": "Sequential investigator perspectives and separate independent checker.",
  "case_id": "wesley-pr907-7f972a17",
  "evidence_locations": "round-1/evidence/case",
  "execution": "Native macOS; same fixtures on previous and renewed binaries.",
  "phase": "Final examination",
  "plain": false,
  "prior_case": "NONE",
  "requested_decision": "Whether the late #905 traversal finding has been repaired within the behavior-preserving refactor contract.",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/wesley/pull/907",
  "reviewer_basis": "FRESH_AGENT",
  "round": 1,
  "scope": "Source shape, parameter counts, dispatch, path attribution, coordinate order, uniqueness and fragment ancestry.",
  "sealed_basis": {
    "base": "3bfc48a0c8f95578403301f2c460d4f97fbf513f",
    "body_sha256": "7b20a76107d5d528e925b2c1c87db88cf21044e01a4e208e0e58b77cdf22f702",
    "head": "7f972a170a0fb391188f2b0d5757601f1a0ee6e0",
    "merge_base": "3bfc48a0c8f95578403301f2c460d4f97fbf513f",
    "title": "refactor(core): separate selection traversal by kind"
  },
  "separation": "Author-aware initial readings. Independent final checker saw both commits and underlying test evidence.",
  "target": "https://github.com/flyingrobots/wesley/pull/907",
  "tier": "focused",
  "timestamp": "2026-12-02T20:39:35.274541+00:00",
  "write_directory": "External review store and public case archive."
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 0
- LOW: 0
- INFORMATIONAL: 0
- UNKNOWN: 0

## Why READY is withheld

```json
[]
```

## Findings

```json
[]
```

## Rulings

```json
[
  {
    "claim": "The extracted functions meet the recorded limits and preserve the tested behavior.",
    "evidence": "limits.log, compare.log, before.log, after.log and independent checker."
  }
]
```

## Path to READY

```json
[]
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
    "probe": "Seven paired CLI cases",
    "reason": "Independent equivalence replay complements the existing public regression suite."
  }
]
```

## Coverage matrix

```json
[
  {
    "basis": "SOURCE",
    "result": "Checked",
    "scope": "Source shape and traversal semantics"
  },
  {
    "basis": "EXECUTED",
    "result": "35 existing tests passed on each side; all seven CLI comparisons matched.",
    "scope": "Selected parser and CLI paths"
  }
]
```

## Notes

```json
""
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
