<!-- case-input-sha256: 21a8bdb2658c77abe123c1d45d00371eb43e7fc1360710517b07f694cf015aaf -->

# Errata

## Recorded corrections

```json
[
  {
    "affected": "F-4 description only; decision unchanged",
    "correction": "It also covers directive-definition arguments, which base lowered as a string",
    "evidence": "evidence/holmes/red-base.stdout",
    "id": "E-1",
    "original": "F-4 described the new non-finite refusal as covering field arguments and input fields only",
    "reason": "Checker E-C-1",
    "timestamp": "2026-12-10T03:30:00Z"
  },
  {
    "affected": "W-R-1b wording; P-2 promotion",
    "correction": "#1031 records no such decision, and its 'Ordinary behavior elsewhere is preserved' points the other way. Drop the clause, or cite the maintainer's recorded option (b) decision.",
    "evidence": "gh issue view 1031; evidence/watson/WATSON_REPAIRS.md W-R-1b",
    "id": "E-2",
    "original": "Watson's W-R-1b test comment cites 'the decision recorded in #1031'",
    "reason": "Checker E-C-2",
    "timestamp": "2026-12-10T03:30:00Z"
  },
  {
    "affected": "Path to READY statement; decision unchanged",
    "correction": "The path to READY is stated in notes, with R-1 and R-2 defined in the findings' repair fields: R-1 = option (a) or option (b) with maintainer acceptance; R-2 = W-R-4; then a recheck of the new head, including CI and cargo xtask preflight",
    "evidence": "evidence/checker/DECISION_CHECK.md",
    "id": "E-3",
    "original": "path_to_ready named F-1 and F-2 without repair IDs, and F-1 referred to an undefined 'R-1'",
    "reason": "Checker E-C-3",
    "timestamp": "2026-12-10T03:30:00Z"
  },
  {
    "affected": "W-R-2b citation only",
    "correction": "The lines are 189 and 190",
    "evidence": "repo:CHANGELOG.md@3e3f045c3696381b9cc5737bdbb8ece9386dbcbd",
    "id": "E-4",
    "original": "Watson W-R-2b cites CHANGELOG lines 128 and 190 for the bold-and-regenerate convention",
    "reason": "Checker E-C-4",
    "timestamp": "2026-12-10T03:30:00Z"
  },
  {
    "affected": "P-3",
    "correction": "The option (a) normalize assertion (Float = 1 stays Float = 1) is also PROPOSED and not run",
    "evidence": "evidence/watson/WATSON_REPAIRS.md W-P-3",
    "id": "E-5",
    "original": "P-3 recorded only the 2^64 normalize case as proposed",
    "reason": "Checker E-C-5",
    "timestamp": "2026-12-10T03:30:00Z"
  }
]
```
