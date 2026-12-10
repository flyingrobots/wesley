<!-- case-input-sha256: 21a8bdb2658c77abe123c1d45d00371eb43e7fc1360710517b07f694cf015aaf -->

# Provisional findings

## Findings

```json
[
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "decision_relevance": "Violates the acceptance criterion that CHANGELOG and PR compatibility claims are accurate, and #1031's 'Ordinary behavior elsewhere is preserved'; HIGH severity prevents READY.",
    "disclosure": "UNDISCLOSED to CHANGELOG readers and PR reviewers",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-1",
    "impact": "Upgrade to this head -> consumers who pin or compare registry hashes or canonical IR for schemas with integer-form Float defaults -> unexpected hash mismatches with no CHANGELOG notice to explain them",
    "intentionality": "UNKNOWN (PR text states the opposite)",
    "mechanism": "Every integer-form Float or [Float] default, not only those outside i64, now lowers through f64. `Float = 1` lowers as 1.0 instead of 1; -0 as -0.0; 9007199254740993 rounds to 9007199254740992.0. Canonical JSON, registry hash and normalized SDL change for ordinary schemas (Holmes probe hash 87c8dd99... at base -> e480e03c... at head; Moriarty probe 5c01ba1f... -> a6ea8538...). The PR body says 'Output for every other input is unchanged'; the CHANGELOG describes only the outside-i64 case; issue #1031 says 'Ordinary behavior elsewhere is preserved'. No test pins the in-range behavior: mutant float-in-range-keeps-i64 (patch sha256 c4e60cea...) passes the PR test file and the full wesley-core suite.",
    "origin": "INTRODUCED",
    "prevalence": "UNKNOWN in the field; no fixture in the repository uses an integer-form Float default inside i64",
    "repair": "R-1, the maintainer chooses one of two options. (a) W-R-1a + W-R-2a + W-R-3a: keep integer JSON for integer-form Float defaults that fit i64, and pin that behaviour. (b) W-R-1b (with E-2 applied) + W-R-2b + W-R-3b, plus the maintainer's recorded acceptance of the hash change (on #1031 or the PR): keep the f64 output, pin it with a test that kills the mutant, and disclose the hash change.",
    "severity": "HIGH",
    "severity_rationale": "Undisclosed compatibility change: registry hashes, canonical IR bytes and normalized SDL change for any schema with an integer-form Float default (a common spelling such as `= 0`), while the PR and CHANGELOG tell consumers nothing changes for them.",
    "sources": [
      "evidence/holmes/HOLMES.md H-F-1, H-C-6",
      "evidence/holmes/probe-base.stdout",
      "evidence/holmes/probe-head.stdout",
      "evidence/moriarty/MORIARTY.md M-A-1, M-A-6, M-A-8, M-F-1",
      "evidence/moriarty/mutant-run-1/result.json",
      "evidence/watson/WATSON_FIRST.md W-F-1",
      "repo:crates/wesley-core/src/adapters/apollo/schema_directives.rs@3e3f045c3696381b9cc5737bdbb8ece9386dbcbd (float_or_list_value_to_json)"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "decision_relevance": "Violates the acceptance criterion that the CHANGELOG matches behavior. Wording repair only (W-R-4); the missing range check is out of scope for this PR.",
    "disclosure": "UNDISCLOSED",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-2",
    "impact": "Reading the CHANGELOG -> schema authors and maintainers -> believe out-of-range Int defaults on fields and input fields are refused when they are not",
    "intentionality": "NO",
    "mechanism": "The CHANGELOG ('while Int retains its 32-bit range check') and PR body ('An Int default outside 32 bits is still refused, as before') are written across directive arguments, field arguments and input fields, but only directive-definition defaults are range-checked. Field-argument and input-field Int defaults outside 32 bits lower without error at base and head.",
    "origin": "PRE_EXISTING (missing check); INTRODUCED (inaccurate wording)",
    "prevalence": "All field-argument and input-field Int defaults",
    "repair": "R-2 = W-R-4: limit the Int clause in the CHANGELOG and PR body to directive-definition defaults; file a follow-up issue (W-R-4f) for the missing check.",
    "severity": "LOW",
    "sources": [
      "evidence/moriarty/MORIARTY.md M-A-4, M-F-2",
      "evidence/holmes/HOLMES.md H-C-9, H-F-3",
      "evidence/holmes/probe-head.stdout (int_field_arg_big, int_input_field_big)"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "decision_relevance": "#1031 acceptance does not require these paths; overstated PR body text is corrected cheaply by W-R-5 alongside R-1.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-3",
    "intentionality": "NO",
    "mechanism": "The PR body's invariant ('Equivalent spellings of the same finite Float value lower to the same IR, canonical JSON and registry hash') is stated without scope. Float values inside input-object literal defaults and directive-application arguments still diverge between integer and decimal form (string vs number), as on base.",
    "origin": "PRE_EXISTING",
    "repair": "W-R-5 (PR body scope sentence) and W-R-5f (follow-up issue for typed lowering of nested and applied Float values).",
    "severity": "LOW",
    "sources": [
      "evidence/holmes/HOLMES.md H-F-2, H-C-8",
      "evidence/holmes/probe-head.stdout (nested_obj_*, usage_*)",
      "evidence/moriarty/MORIARTY.md M-A-2, M-A-3, M-F-3",
      "evidence/watson/WATSON_FIRST.md W-F-2"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "decision_relevance": "Refusal of a non-finite Float is correct behavior; the CHANGELOG mention is folded into R-1 wording; message area is a follow-up (W-R-6f).",
    "disclosure": "DISCLOSED in PR body; UNDISCLOSED in CHANGELOG",
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "intentionality": "YES for the refusal, NO for the message",
    "mechanism": "A non-finite integer-form Float default on a field argument or input field, which base lowered (as a string), is now refused with area 'directive' and message 'Invalid finite float directive argument'. The new refusal is disclosed in the PR body but not in the CHANGELOG, and the message misnames the location. Erratum E-1: base also lowered a non-finite integer-form Float default on a directive-definition argument as a string (Holmes red-base.stdout), so the new refusal covers all three positions, not only field arguments and input fields.",
    "notes": "Scope corrected by E-1.",
    "origin": "INTRODUCED (new refusal path for integer form); PRE_EXISTING (message for decimal form)",
    "repair": "W-R-6f: follow-up issue to report the default's actual location in the error.",
    "severity": "LOW",
    "sources": [
      "evidence/moriarty/MORIARTY.md M-A-5, M-F-4",
      "evidence/holmes/HOLMES.md H-F-4",
      "evidence/watson/WATSON_FIRST.md W-F-3"
    ],
    "status": "CONFIRMED"
  }
]
```
