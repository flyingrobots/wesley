<!-- case-input-sha256: 71d8b7228869657fc35af22ed5b6cbe1276af860c644aef4a30654ab86611dbf -->

# Errata

## Recorded corrections

```json
[
  {
    "affected": "none; the extension-bound subscription pin is not mutation-calibrated (coverage limit)",
    "correction": "The mutant was mis-aimed and establishes nothing about the tests.",
    "evidence": "moriarty/MORIARTY.md (errata section), moriarty/mutants",
    "id": "E-1",
    "original": "Moriarty mutant extension-subscription-binding-dropped, presented as a test of the extension subscription pin",
    "reason": "Moriarty found the patch did not touch the path he intended.",
    "timestamp": "2026-12-10T05:20:00Z"
  },
  {
    "affected": "none",
    "correction": "Labeled INFERENCE; CLI and emitter effect for this document not executed.",
    "evidence": "checker/DECISION_CHECK.md",
    "id": "E-2",
    "original": "Draft F-1: #1115 would turn this into an error",
    "reason": "Decision check",
    "timestamp": "2026-12-10T05:50:00Z"
  },
  {
    "affected": "F-2 basis; decision value unchanged",
    "correction": "Rule 4 covers assertions that exist. The contracts not met are the red-first rule (AGENTS.md Working; testing standard) and the recorded criterion that tests fail on the unfixed code.",
    "evidence": "checker/DECISION_CHECK.md",
    "id": "E-3",
    "original": "Draft F-2 and RU-2 cited testing standard rule 4",
    "reason": "Decision check",
    "timestamp": "2026-12-10T05:50:00Z"
  },
  {
    "affected": "none",
    "correction": "713a6cd0 does touch CHANGELOG.md: the #1040 entry is byte-identical and moved from L70 to L71; README, source and test file are untouched. W-F-5 is answered for emit rust only.",
    "evidence": "checker/DECISION_CHECK.md; git diff dc4928fd 713a6cd0",
    "id": "E-4",
    "original": "Draft notes: origin/main 713a6cd0 touches none of the four changed files; W-F-5 resolved",
    "reason": "Decision check",
    "timestamp": "2026-12-10T05:50:00Z"
  },
  {
    "affected": "finding counts; decision value unchanged",
    "correction": "Two MODERATE findings of round 1 (now F-8, F-9) are open at the merged head and were absent from the draft; adopted after front-office execution.",
    "evidence": "checker/DECISION_CHECK.md; front_office/emit-probe",
    "id": "E-5",
    "original": "Draft reckoning: MODERATE 0",
    "reason": "Checker consulted prior rounds after forming its own view",
    "timestamp": "2026-12-10T05:50:00Z"
  },
  {
    "affected": "none",
    "correction": "The names are per-investigator in this round; cite mutants as holmes/<name> and moriarty/<name>.",
    "evidence": "holmes and moriarty evidence directories",
    "id": "E-6",
    "original": "Holmes and Moriarty each used one mutant name for different patch bytes",
    "reason": "Records rule on mutant names",
    "timestamp": "2026-12-10T05:50:00Z"
  },
  {
    "affected": "F-2 wording and R-1; no severity, disposition or decision change",
    "correction": "The listing is empty at base, head and mutant for that document. The base fault shows in selection resolution; R-1 must test through resolve_operation_selections_with_schema_input.",
    "evidence": "checker/DECISION_CHECK.md (recheck); blind case A; Moriarty case 12",
    "id": "E-7",
    "original": "Edition c2df289f: F-2 said base lists a query operation for `interface Query`, and R-1 asked for a test through list_schema_operations_sdl",
    "reason": "Decision recheck",
    "timestamp": "2026-12-10T06:05:00Z"
  }
]
```
