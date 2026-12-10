<!-- case-input-sha256: 122265043ac2b353bc3a4723e2f6f62193d8f509198b8a50236bf45a2203f57a -->

# Errata

## Recorded corrections

```json
[
  {
    "affected": "F-11 weight only; disposition unchanged.",
    "correction": "Cargo's error names a crate-relative path that also points at the right source line in the repository.",
    "evidence": "evidence/holmes e3-mutant-schema-include.stderr lines 95-96",
    "id": "W-E-1",
    "original": "WATSON_FIRST.md W-F-4: the reported path is inside a deleted scratch directory.",
    "source": "Watson recall"
  },
  {
    "affected": "F-1, F-4, RUL-2; decision unchanged.",
    "correction": "Repaired except the cost clause of round 1's R-1 acceptance, carried as F-4.",
    "id": "CE-1",
    "original": "F-1 and RUL-2: repaired and verified at the head.",
    "source": "Decision check (checker/DECISION_CHECK.md)"
  },
  {
    "affected": "R-2 form; path to READY unchanged.",
    "correction": "R-2 offers Form A (maintained test, recommended) or Form B (recorded run in the PR body); the cited criterion asks the edge be exercised and shown.",
    "id": "CE-2",
    "original": "R-2 offered only a maintained test.",
    "source": "Decision check"
  },
  {
    "affected": "Header, coverage matrix.",
    "correction": "Partly applicable: identity of the archive read back by a fixed path; coverage matrix row added (F-10).",
    "id": "CE-3",
    "original": "Stateful code review N/A.",
    "source": "Decision check"
  },
  {
    "affected": "RUL-4 wording; disposition unchanged.",
    "correction": "That can be a false pass when the other tree is clean.",
    "id": "CE-4",
    "original": "RUL-4: at worst a verdict about another tree.",
    "source": "Decision check"
  },
  {
    "affected": "R-1 wording.",
    "correction": "Record a passing run at the head that carries the repairs.",
    "id": "CE-5",
    "original": "R-1: record a passing run at 9d739797.",
    "source": "Decision check"
  },
  {
    "affected": "F-9 wording.",
    "correction": "The preceding sentence qualifies it.",
    "id": "CE-6",
    "original": "F-9: the next sentence qualifies it.",
    "source": "Decision check"
  },
  {
    "affected": "F-2 wording.",
    "correction": "86 packages in total; round 1 counted 48 present only because of jsonschema.",
    "id": "CE-7",
    "original": "F-2: 86 crates compiled.",
    "source": "Decision check"
  },
  {
    "affected": "RUL-1.",
    "correction": "Sentence added distinguishing an edge to exercise (false pass if lost) from a failure mode the code avoids (fails closed if lost).",
    "id": "CE-8",
    "original": "RUL-1 did not say why one #1131 Test plan item is handled and the other must be shown.",
    "source": "Decision check"
  }
]
```
