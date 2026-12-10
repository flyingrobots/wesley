<!-- case-input-sha256: 42215c07967573d192247d3942b172138f311a8ec73ce3de370b4f482f1e888a -->

# Provisional findings

## Findings

```json
[
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "corroborated_by": [
      "moriarty (M-F-1, distinct mutant)"
    ],
    "decision_relevance": "Acceptance criterion 'tests demonstrate the contract' and AGENTS.md binding docs/testing-standard.md rule 3: a test is named as a sentence about the behavior it checks, and needing 'and' means two tests. The name claims the schema's default keyword is under test; the body checks two other promises (omission accepted; true refused). A maintainer reading the name would believe the published default is protected. Basis corrected by E-1 and RU-5.",
    "disclosure": "UNDISCLOSED (PR body lists only const and serde(default) mutations)",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-1",
    "impact": "A later edit removes or flips the published default -> consumers of the schema that read or apply `default` (default-filling validators, editors, doc generators) and maintainers relying on the test name -> the schema stops stating the default the README and CHANGELOG promise, with no test failing.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "H-F-1",
      "M-F-1",
      "H-C-9"
    ],
    "mechanism": "The new test target_descriptor_omitted_capability_flags_default_to_false_in_schema does not check the schema's \"default\": false that its name, the README and the CHANGELOG describe. Removing both default keywords (Holmes tree-nodefault) or changing requiresNetwork's default to true (Moriarty mutant schema-network-default-true) leaves all 9 generated_json_artifacts tests green after a forced rebuild.",
    "next_check": "After R-1: each split test goes red under a forced-rebuild mutation that changes only what it reads (restore each flag to required; remove const from each flag, including the not-yet-executed requiresAmbientFilesystem variant). Default-removal mutants are expected to stay green (equivalent for the repository's validator).",
    "origin": "INTRODUCED",
    "prevalence": "N/A at head: the value is correct today.",
    "raised_by": "holmes",
    "severity": "LOW",
    "severity_rationale": "Validation outcomes do not depend on the annotation; the gap is missing regression protection for a published contract value plus a test name that claims more than it checks.",
    "sources": [
      "repo:crates/wesley-core/tests/generated_json_artifacts.rs#L759-L784@52616faec014ad8f621ea21883ba7ce84830884e",
      "repo:schemas/wesley-target-descriptor-v1.schema.json#L59-L68@68bc5d802c29216cc75e7498df18e5dbadf73520",
      "evidence/holmes/nodefault-core.stdout",
      "evidence/holmes/tree-nodefault.schema.diff",
      "evidence/moriarty/mutant-rerun-schema-network-default-true/result.json",
      "repo:docs/testing-standard.md rule 3 and rule 4@7d7e6ad36c3dda8dc49eabfae3a5340c3c59a2c3"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "INFERENCE"
    ],
    "decision_relevance": "The CHANGELOG matches the behavior, so the docs criterion holds; the missing guidance is an improvement whose wrong-action chain rests on unidentified consumers, so it fails the adverse-consequence rule for REQUIRED_REPAIR.",
    "disclosure": "DISCLOSED to maintainers in the PR body; UNDISCLOSED in the CHANGELOG",
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "impact": "A schema consumer or target author reading only the CHANGELOG -> omits the flags, or reads the flags from validated descriptors assuming presence -> rejection by a validator holding the older copy, or a missing-key read. No such consumer was found in the repository (Moriarty M-A-6); external consumers are unknown.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "W-F-1",
      "W-F-2",
      "H-C-19"
    ],
    "mechanism": "The CHANGELOG entry is accurate about the new acceptance rules but omits the compatibility notes the PR body gives: the schema's meaning changed under an unchanged $id, older copies still reject descriptors that omit the flags, and draft-07 `default` is an annotation, so a schema-valid descriptor may now lack the keys and readers must treat absence as false.",
    "next_check": "None required for merge.",
    "origin": "INTRODUCED",
    "prevalence": "UNKNOWN",
    "raised_by": "watson",
    "severity": "LOW",
    "sources": [
      "repo:CHANGELOG.md#L68-L70@db8735bf5761bcbdd51b4ee56c974d3d0c0e685a",
      "evidence/front_office/pr-1107-snapshot.json (Failure modes, Format and API compatibility)"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "corroborated_by": [
      "holmes (H-F-3, H-C-16, executed counterexamples)",
      "moriarty (M-A-3 limits)"
    ],
    "decision_relevance": "None for the merge gate.",
    "disclosure": "N/A",
    "disposition": "FOLLOW_UP",
    "id": "F-3",
    "impact": "No identified adverse consequence: the PR body does not ship (merge commit carries only the title) and the README sentence is correctly scoped.",
    "intentionality": "NO",
    "local_ids": [
      "W-F-3",
      "H-F-3",
      "H-C-16"
    ],
    "mechanism": "The PR body's 'Invariant affected' sentence ('accepted by the published schema if and only if target verify reports no capability diagnostics') is broader than what holds: timeoutMs 0 or a null flag is schema-invalid with no capability diagnostic. It holds when restricted to the accept/reject outcome for the two flags.",
    "next_check": "None.",
    "origin": "INTRODUCED",
    "raised_by": "watson",
    "severity": "INFORMATIONAL",
    "sources": [
      "evidence/front_office/pr-1107-snapshot.json (Invariant affected)",
      "evidence/holmes/cli-matrix.txt",
      "evidence/holmes/matrix.stdout"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "corroborated_by": [
      "moriarty (M-F-2, with base controls)"
    ],
    "decision_relevance": "Out of #1052 scope ('unrelated API and implementation changes' excluded); base controls show the divergence predates this PR.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "impact": "A target author writes 30000.0 or repeats a key -> the descriptor passes the published schema but target verify exits 2 with a parse error -> wasted effort. Both sides refuse before execution.",
    "intentionality": "NO",
    "local_ids": [
      "H-F-2",
      "M-F-2"
    ],
    "mechanism": "Outside the two flags the schema still accepts descriptors that target verify refuses: \"timeoutMs\": 30000.0 (draft-07 integer admits it; verifier reads u64) and a repeated requiresNetwork key (serde_json Value keeps the last; the verifier refuses duplicates; a first-wins reader would see the first value).",
    "next_check": "File an issue deciding which side owns integer and duplicate-key handling.",
    "origin": "PRE_EXISTING",
    "prevalence": "UNKNOWN",
    "raised_by": "holmes",
    "severity": "LOW",
    "sources": [
      "repo:crates/wesley-bin/src/target.rs#L357-L359@6d04cfa0f79c00fd40dc05b3b577e89e5e8a5bc3",
      "evidence/holmes/extra.stdout",
      "evidence/moriarty/schema-controls.tsv",
      "evidence/moriarty/cli-differential.summary.tsv"
    ],
    "status": "CONFIRMED"
  }
]
```
