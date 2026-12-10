<!-- case-input-sha256: 9ffd140d139982ddcfd8fb6587e768f71589d428865fef49ab26362953d398ef -->

# Errata

## Recorded corrections

```json
[
  {
    "affected_decisions": "F-1 stays CONFIRMED/LOW/REQUIRED_REPAIR on the rule-3 basis; decision unchanged (CHANGES_REQUIRED); required repair narrowed to R-1.",
    "correction": "The rule-4 basis does not hold: no assertion in the test reads `default`, every assertion's subject (validation outcome) was killed by its mutation, and for the repository's validator (jsonschema 0.64, draft-07) removing the annotation is equivalent. The violation is rule 3 (the name states a promise the body does not check, and the body joins two promises). Default-removal mutants are not required to go red; default:true is a real contradiction and is left to follow-up R-4.",
    "evidence": [
      "WATSON_REPAIRS.md",
      "repo:docs/testing-standard.md@7d7e6ad36c3dda8dc49eabfae3a5340c3c59a2c3 rules 3-4",
      "repo:crates/wesley-core/tests/generated_json_artifacts.rs#L759-L784@52616faec014ad8f621ea21883ba7ce84830884e"
    ],
    "id": "E-1",
    "original_assertion": "RU-1 and F-1 decision_relevance/next_check (provisional edition a918bcaf): F-1 violates testing-standard rule 4 because removing default is not an equivalent mutant; after repair both default mutants must go red.",
    "reason": "Watson recall (WATSON_REPAIRS.md, Position on RU-1) cited rule 4's equivalent-mutant trap and the test's actual assertions; the front office re-read docs/testing-standard.md rules 3 and 4 at head and agrees.",
    "timestamp": "2026-12-10T02:54:49Z"
  },
  {
    "affected_decisions": "None to the decision value. Adds F-5 (FOLLOW_UP).",
    "correction": "F-1 mechanism, impact, severity_rationale, corroborated_by and next_check restated on the rule-3 basis; the default-value regression-protection reading (Moriarty M-F-1) is split into its own LOW FOLLOW_UP finding F-5 with repair R-4. F-1's disposition rests on adverse-consequence clause (a) only; clause (b) is not established, since the PR body's Tests added describes what the test checks.",
    "evidence": [
      "DECISION_CHECK.md",
      "evidence/checker/ambient-noconst.stdout"
    ],
    "id": "E-2",
    "original_assertion": "F-1 fields in edition 42215c07: {\"mechanism\": \"The new test target_descriptor_omitted_capability_flags_default_to_false_in_schema does not check the schema's \\\"default\\\": false that its name, the README and the CHANGELOG describe. Removing both default keywords (Holmes tree-nodefault) or changing requiresNetwork's default to true (Moriarty mutant schema-network-default-true) leaves all 9 generated_json_artifacts tests green after a forced rebuild.\", \"impact\": \"A later edit removes or flips the published default -> consumers of the schema that read or apply `default` (default-filling validators, editors, doc generators) and maintainers relying on the test name -> the schema stops stating the default the README and CHANGELOG promise, with no test failing.\", \"severity_rationale\": \"Validation outcomes do not depend on the annotation; the gap is missing regression protection for a published contract value plus a test name that claims more than it checks.\", \"corroborated_by\": [\"moriarty (M-F-1, distinct mutant)\"], \"next_check\": \"After R-1: each split test goes red under a forced-rebuild mutation that changes only what it reads (restore each flag to required; remove const from each flag, including the not-yet-executed requiresAmbientFilesystem variant). Default-removal mutants are expected to stay green (equivalent for the repository's validator).\"}",
    "reason": "Decision check (DECISION_CHECK.md) found the F-1 record still stated the superseded regression-protection impact, which R-1 deliberately does not remove.",
    "timestamp": "2026-12-10T03:00:36Z"
  },
  {
    "affected_decisions": "None.",
    "correction": "The untested default value is F-5 (R-4), not F-1; RU-6 already supersedes RU-4's wording. CK-A-1 shows the ambient refusal assertion is independently breakable.",
    "evidence": [
      "DECISION_CHECK.md"
    ],
    "id": "E-3",
    "original_assertion": "RU-4: 'default not tested (F-1)'; F-1 corroborated_by: CK-A-1 'confirming the two-promise structure'.",
    "reason": "Decision-check recheck notes (DECISION_CHECK.md, Recheck section); stale cross-reference and overstatement, not material.",
    "timestamp": "2026-12-10T03:01:31Z"
  }
]
```
