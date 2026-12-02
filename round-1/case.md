<!-- case-input-sha256: f86da0de33495668ec4db250e3106419b9ebb91b956cb8fa6b3c539e742085e5 -->

# Case wesley-pr905-80eeb104

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "Schema and operation inputs retain the correct source attribution",
    "Public Rust exports, bounded release notes and documented diagnostics agree with source and observations",
    "Independent command regressions and isolated Git setup"
  ],
  "audience": "Wesley contributors, maintainers, Rust and CLI consumers",
  "author_overlap": "Reviewer separate from implementer, using the maintainer account for filing.",
  "authorized_actions": "Read, test, record and file the review.",
  "authorized_tools": [
    "git",
    "gh",
    "cargo",
    "python",
    "Baker Street",
    "Footprint"
  ],
  "budget": "Source inspection, targeted public tests, independent CLI replay and final decision check.",
  "capabilities": "Independent reviewer from implementation. Agent slots occupied by simultaneous reviews.",
  "case_id": "wesley-pr905-80eeb104",
  "evidence_locations": "round-1/evidence/case",
  "execution": "Local macOS; native checked-out CLI, isolated fixture directories, forced signing on CLI tests.",
  "phase": "Final examination",
  "plain": false,
  "prior_case": "NONE",
  "requested_decision": "Whether the maintainer follow-up settles its stated diagnostic and fixture obligations.",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/wesley/pull/905",
  "reviewer_basis": "SEQUENTIAL_SELF_CHECK",
  "round": 1,
  "scope": "Resolver provenance, exports, consumer documentation, CLI fixtures and original review obligations.",
  "sealed_basis": {
    "base": "124c96e546e1ad1a85b237b521593f0a863ed077",
    "body_sha256": "27b2f2bf509a18129ccf6ff252ab6acb0c4aa2fb08a050c8cf39453e3220992c",
    "head": "80eeb1041f87b85998167844f883301cde5f3307",
    "merge_base": "124c96e546e1ad1a85b237b521593f0a863ed077",
    "title": "Complete the maintainer follow-up to the SDL diagnostic repair"
  },
  "separation": "Sequential Watson, Holmes, Moriarty and checker readings. Prior findings supplied. No fresh blind pass available.",
  "target": "https://github.com/flyingrobots/wesley/pull/905",
  "tier": "standard",
  "timestamp": "2026-12-02T20:28:42.469393+00:00",
  "write_directory": "External review store and the public evidence branch."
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
    "evidence": "15 CLI tests, 4 core tests, six independently replayed CLI outcomes.",
    "holding": "The repair meets the recorded diagnostic and fixture contracts."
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
    "probe": "Six CLI paths",
    "reason": "The public core and CLI suites carry the lasting regression; this replay records the independent receipt."
  }
]
```

## Coverage matrix

```json
[
  {
    "basis": "SOURCE",
    "result": "Both functions and both types retain their re-exports.",
    "scope": "Public export compatibility"
  },
  {
    "basis": "EXECUTED",
    "result": "Controls and malformed schema cases passed.",
    "scope": "Printed paths, temporary repository isolation and schema provenance"
  },
  {
    "basis": "NONE",
    "result": "Outside the reviewed scope.",
    "scope": "Windows, broad GraphQL validation"
  }
]
```

## Notes

```json
""
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
