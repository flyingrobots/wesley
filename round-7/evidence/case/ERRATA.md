<!-- case-input-sha256: bf8b5fdcab4caa412860505b7c243f419c99f52dd2f49acbbb00a9f457d1978e -->

# Errata

## Recorded corrections

```json
[
  {
    "affected_decisions": "None",
    "correction": "The three patches differ (sha256 6826ced4... r7 Moriarty, d5e69fd1... r7 blind, 8c075159... r6 Moriarty). In this case they are cited as implicit-roots-ignore-type-extensions-r7-moriarty and implicit-roots-ignore-type-extensions-r7-blind; the round 6 patch keeps the original name. Files are left in place, unrenamed, as frozen evidence.",
    "evidence": "shasum -a 256 over evidence/moriarty/implicit-roots-ignore-type-extensions.patch, evidence/blind/faults/implicit-roots-ignore-type-extensions.patch and the round 6 copy",
    "id": "E-1",
    "original": "Fault name implicit-roots-ignore-type-extensions used by round 7 Moriarty (written, not run), round 7 blind pass (run, caught by the #1040 test) and round 6 Moriarty",
    "reason": "Records rule: within one review series one fault name identifies one patch digest (raised by Watson's recall)",
    "timestamp": "2026-12-10T08:45Z"
  },
  {
    "affected_decisions": "None; wording only",
    "correction": "Coverage row reads NOT_ATTEMPTED with the author's result REPORTED; the decision carries the checker's exact scoped decision statement (in notes)",
    "evidence": "evidence/checker/DECISION_CHECK.md sections 3.6 and 6",
    "id": "E-2",
    "original": "Coverage row 'Base-commit digest differential: NOT REPRODUCED this round'; decision recorded as the bare value READY",
    "reason": "Decision check FAILS 1 and 2 (section 3.6): the old wording implied a run that failed, and a decision must name missing coverage",
    "timestamp": "2026-12-10T09:00Z"
  }
]
```
