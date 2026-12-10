<!-- case-input-sha256: f3bb5729af12272659b519b550368e24e0dc19e65c4c82b728b85c01839fe55e -->

# Errata

## Recorded corrections

```json
[
  {
    "affected_decisions": "Round-1 repair R-2's validation status was wrong; this round raises F-6. Round-1 decision unaffected.",
    "correction": "The sentence as shipped is refuted by Ajv 8.20.0 (pinned in the repository) with useDefaults: true, which inserts missing flags. The round-1 Agency proposed and passed wording it had not checked against real output.",
    "evidence": [
      "evidence/holmes/runs/ajv_defaults.out",
      "evidence/moriarty/ajv-probe/ajv.out",
      "evidence/checker/ajv/checker_ajv.out"
    ],
    "id": "E-1",
    "original_assertion": "Round-1 case bs-wesley-1107-r1: Watson's R-2 proposed 'JSON Schema validators do not insert `default`', and the round-1 decision check (DECISION_CHECK.md, R-2 source check) judged it accurate for draft-07 and jsonschema-rs, advising 'do not', not 'cannot'.",
    "reason": "Round-2 executions by Holmes, Moriarty and the checker.",
    "timestamp": "2026-12-10T03:26:57Z"
  },
  {
    "affected_decisions": "None.",
    "correction": "Moriarty's and the checker's Ajv runs compiled the schema with $schema kept. Holmes's deletion was unnecessary; his results agree with theirs.",
    "evidence": [
      "evidence/moriarty/ajv-probe/ajv.out",
      "evidence/checker/ajv/checker_ajv.out"
    ],
    "id": "E-2",
    "original_assertion": "HOLMES.md (round 2): ajv_defaults.cjs deletes $schema because Ajv 8's default class does not register the draft-07 meta-schema.",
    "reason": "Decision check.",
    "timestamp": "2026-12-10T03:26:57Z"
  }
]
```
