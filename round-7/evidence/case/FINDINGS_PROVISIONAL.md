<!-- case-input-sha256: bf8b5fdcab4caa412860505b7c243f419c99f52dd2f49acbbb00a9f457d1978e -->

# Provisional findings

## Findings

```json
[
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "mechanism": "The description's Size section says 1,118 lines in test and fixture files; git diff --numstat over the range gives 1,146. The difference is the 28-line test added in 7671f931. Production and documentation counts match.",
    "notes": "No audience acts differently. PR_BODY follow-up.",
    "severity": "INFORMATIONAL",
    "sources": [
      "evidence/watson/WATSON_FIRST.md#W-F-1",
      "exhibits/pr-body.md"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-2",
    "mechanism": "Watson: a comment on #1110 asks the owner to object to the wider digest scope before merge, and the exhibit shows no reply.",
    "notes": "Withdrawn on coordinator ruling (ii): the digest change for schemas with schema-level directives or a description is the accepted consequence of the #1110 'no silent information loss' row. Watson himself read row 8 as covering it.",
    "severity": "INFORMATIONAL",
    "sources": [
      "evidence/watson/WATSON_FIRST.md#W-F-2",
      "exhibits/prior-findings.md#coordinator-rulings"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "INFERENCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-3",
    "mechanism": "The description does not map the #1110 obligation 'joint regression coverage with #1106 root resolution' to named tests; the rooted family test in generated_contracts.rs provides it, so the owner has to infer the mapping. Same mechanism as round 6 F-2.",
    "notes": "Coverage exists (Holmes, blind pass); no wrong merge follows. PR_BODY follow-up.",
    "severity": "LOW",
    "sources": [
      "evidence/watson/WATSON_FIRST.md#W-F-3"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "mechanism": "Fault implicit-roots-count-any-type-kind (implicit defaults count a default-named type of any kind) survived every wesley-core test; under it `schema { query: Query }` beside `input Mutation` normalizes to different bytes from the implicit form, breaking #1110 row 1 for that input. The head is correct; no test pins a non-object type with a default root name.",
    "notes": "Test gap; behavior correct at head. No maintained test or document claims coverage of non-object default-named types. TEST follow-up.",
    "severity": "LOW",
    "sources": [
      "evidence/moriarty/MORIARTY.md#M-F-1"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-5",
    "mechanism": "Fault block-string-admits-control-characters survived: no test pins that a control character other than tab or line feed forces the quoted description form. Same mechanism as round 6 F-5.",
    "notes": "Test gap; behavior correct at head. TEST follow-up.",
    "severity": "LOW",
    "sources": [
      "evidence/moriarty/MORIARTY.md#M-F-2"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-6",
    "mechanism": "Exact description bytes are pinned for only four shapes. Fault description-quoted-when-a-line-is-blank (meaning kept, spelling and digest changed) passed every wesley-core and CLI test; a later edit like it would change digests and make the CHANGELOG's form rule false with CI green.",
    "notes": "Test gap; behavior correct at head. One change-detection test pinning a description with a blank line repairs it. TEST follow-up.",
    "severity": "LOW",
    "sources": [
      "evidence/holmes/HOLMES.md#H-F-1"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-7",
    "mechanism": "No test added by this pull request uses a default-named root type that exists only through `extend type`; fault implicit-roots-ignore-type-extensions was caught only by the #1040 test in explicit_schema_roots.rs. Same mechanism as round 6 F-8.",
    "notes": "The suite as a whole catches it. TEST follow-up.",
    "severity": "INFORMATIONAL",
    "sources": [
      "evidence/blind/BLIND_PASS.md#M-F-1"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-8",
    "mechanism": "A fault writing a tab-only description as a block string (reads back as \"\") was caught only by the generated round-trip test; the distinctness test and the 30-value test passed.",
    "notes": "Accepted: the description states read-back rests on the fixed-point test together with distinctness, and the fixed-point test caught it.",
    "severity": "INFORMATIONAL",
    "sources": [
      "evidence/blind/BLIND_PASS.md#M-F-2"
    ],
    "status": "CONFIRMED"
  }
]
```
