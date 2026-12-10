<!-- case-input-sha256: 5596c4989aaa35ba959ea2fc6c5e3cd2900096432c45efcd8f5570d9be9153db -->

# Case bs-wesley-pr1109-r1

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "Every factual claim the change adds (crate names, versions, release status, what each crate contains, which language targets exist) is true at the head or framed as planned.",
    "Linked targets exist.",
    "Nothing on the default branch breaks: builds, tests, lint and docs checks."
  ],
  "audience": "The maintainer deciding whether to merge; readers of the crates.io pages and READMEs.",
  "authorized_actions": [
    "read files and git history",
    "read-only gh and crates.io API queries",
    "write case files in write_directory"
  ],
  "authorized_tools": [
    "git (read-only)",
    "gh (read-only)",
    "curl to crates.io API (read-only)",
    "file reads"
  ],
  "budget": "About 20 minutes of source inspection; stop when the decision is supported.",
  "capabilities": "Fresh subagent context, read access to the checkout and network; no isolation beyond that.",
  "case_id": "bs-wesley-pr1109-r1",
  "evidence_locations": [
    "~/git/wesley",
    "https://github.com/flyingrobots/wesley/pull/1109"
  ],
  "execution": "Triage: source inspection only; no builds or tests.",
  "phase": "initial inquiry (Holmes, triage)",
  "plain": true,
  "prior_case": "NONE",
  "requested_decision": "Is this pull request ready to merge: are its documentation claims accurate against the repositories and crates.io, and does it leave the default branch working?",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/wesley/pull/1109",
  "round": 1,
  "scope": "README.md, crates/wesley-bin/README.md, CHANGELOG.md changes in base..head, checked against crates.io state and flyingrobots/wesley-cli",
  "sealed_basis": {
    "base": "82a8d41847e12935d747fa20490ec706b2382a9c",
    "checkout": "~/git/wesley",
    "head": "eb478b84dbc7e49c8a66d417233f43d22e53f3ee",
    "note": "Review the commit range base..head; do not modify the checkout.",
    "repository": "flyingrobots/wesley"
  },
  "separation": "Fresh context with no access to front-office reasoning or prior review comments; the front office authored the change under review.",
  "target": "flyingrobots/wesley PR #1109: docs note naming wesley-bin vs wesley-cli",
  "tier": "triage",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 0
- LOW: 2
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
      "INFERENCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "mechanism": "The [!IMPORTANT] GitHub alert in crates/wesley-bin/README.md may render on crates.io as a plain blockquote with the literal marker.",
    "notes": "Holmes H-F-1. Even unrendered, the note text stays readable; no reader takes a wrong action. Check the rendering when wesley-bin is first published.",
    "severity": "LOW",
    "sources": [
      "repo:crates/wesley-bin/README.md#L3-L4@eb478b84dbc7e49c8a66d417233f43d22e53f3ee"
    ],
    "status": "HYPOTHESIS"
  },
  {
    "basis": [
      "SOURCE",
      "REPORTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-2",
    "mechanism": "The planned move of the wesley-cli crates.io name had no decision record visible to Holmes, and the other repository's package was still named wesley-cli-family.",
    "notes": "Holmes H-F-2. Withdrawn: the maintainer (crate owner) decided in the session that commissioned this change that flyingrobots/wesley-cli's package takes the wesley-cli name, and flyingrobots/wesley-cli#19 renames wesley-cli-family to wesley-cli. The note is future tense.",
    "severity": "LOW",
    "sources": [
      "https://github.com/flyingrobots/wesley-cli/pull/19"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "INFERENCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-3",
    "mechanism": "After the extension publishes, an unpinned cargo install wesley-cli installs a different tool.",
    "notes": "Holmes H-F-3. Accepted: this note is the mitigation; the maintainer reports no existing users.",
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:README.md#L54-L55@eb478b84dbc7e49c8a66d417233f43d22e53f3ee"
    ],
    "status": "CONFIRMED"
  }
]
```

## Rulings

```json
[
  {
    "finding": "F-2",
    "id": "RU-1",
    "ruling": "WITHDRAWN on maintainer decision and companion PR evidence not visible to the triage investigator."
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
  "F-1"
]
```

## Probe triage

```json
[]
```

## Coverage matrix

```json
[]
```

## Notes

```json
"Triage tier. Holmes only, fresh context, source inspection. Front office performed the decision check as SEQUENTIAL_SELF_CHECK and authored the change under review."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
