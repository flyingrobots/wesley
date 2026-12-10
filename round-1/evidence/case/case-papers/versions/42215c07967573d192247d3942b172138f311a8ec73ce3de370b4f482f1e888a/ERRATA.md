<!-- case-input-sha256: 42215c07967573d192247d3942b172138f311a8ec73ce3de370b4f482f1e888a -->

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
  }
]
```
