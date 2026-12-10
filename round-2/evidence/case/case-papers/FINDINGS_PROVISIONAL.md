<!-- case-input-sha256: f3bb5729af12272659b519b550368e24e0dc19e65c4c82b728b85c01839fe55e -->

# Provisional findings

## Findings

```json
[
  {
    "acceptance_basis": "Repaired and verified; no remaining obligation.",
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "decision_relevance": "Closed.",
    "disposition": "ACCEPTED",
    "id": "F-1",
    "mechanism": "Round 1: the schema test was named for the `default` keyword it never read and joined two promises (testing-standard rule 3). Repaired at 76f339c1 by R-1: target_descriptor_schema_accepts_omitted_capability_flags and target_descriptor_schema_refuses_requested_capabilities.",
    "raised_by": "holmes",
    "repair_state": "REPAIRED at 76f339c1; R-1 acceptance check reproduced independently by Holmes, Moriarty and the blind pass (each mutation kills only its own test; default removal and flip stay green as predicted).",
    "round_first_raised": 1,
    "severity": "LOW",
    "sources": [
      "repo:crates/wesley-core/tests/generated_json_artifacts.rs@cc534ef055ec2943859daf76975267b370be873e",
      "evidence/holmes (R-1 acceptance matrix)",
      "evidence/moriarty/runs",
      "evidence/blind_pass/mutant-runs"
    ],
    "status": "CONFIRMED"
  },
  {
    "acceptance_basis": "Repaired.",
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "decision_relevance": "Closed; F-6 carries the residue.",
    "disposition": "ACCEPTED",
    "id": "F-2",
    "mechanism": "Round 1: CHANGELOG lacked the compatibility notes. cc534ef0 adds them; the $id, older-copy rejection and explicit-false portability claims hold (Holmes, Moriarty, blind pass executed). One new clause is wrong; see F-6.",
    "raised_by": "watson",
    "repair_state": "REPAIRED at cc534ef0 for the CHANGELOG notes, except the clause split out as F-6; the README part (round-1 R-3) is tracked in #1117 and listed as round-2 R-4.",
    "round_first_raised": 1,
    "severity": "LOW",
    "sources": [
      "repo:CHANGELOG.md#L70@cc534ef055ec2943859daf76975267b370be873e",
      "evidence/moriarty/changelog-probe.log"
    ],
    "status": "CONFIRMED"
  },
  {
    "acceptance_basis": "Repaired.",
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "decision_relevance": "Closed.",
    "disposition": "ACCEPTED",
    "id": "F-3",
    "mechanism": "Round 1: PR body invariant overbroad. The PR body now scopes it to the two flags and names timeoutMs as a known divergence.",
    "raised_by": "watson",
    "repair_state": "REPAIRED in the PR body (description-only).",
    "round_first_raised": 1,
    "severity": "INFORMATIONAL",
    "sources": [
      "evidence/front_office/pr-body.r1-to-r2.diff"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "decision_relevance": "Out of #1052 scope; tracked.",
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "mechanism": "Pre-existing schema/verifier divergence on whole-number float timeoutMs and duplicate keys. Code byte-identical to round 1.",
    "raised_by": "holmes",
    "round_first_raised": 1,
    "severity": "LOW",
    "sources": [
      "evidence/front_office/issue-1116.json"
    ],
    "status": "CONFIRMED",
    "tracking": "flyingrobots/wesley#1116 (covers both cases)"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "decision_relevance": "Value is correct at head; regression protection only; tracked.",
    "disposition": "FOLLOW_UP",
    "id": "F-5",
    "mechanism": "No test protects the value of the published `default`. Now disclosed in the PR body. Round 2 executes the consequence: Ajv 8.20.0 (pinned in the repository) with useDefaults inserts the flipped value true and then rejects the descriptor.",
    "raised_by": "moriarty",
    "round_first_raised": 1,
    "severity": "LOW",
    "sources": [
      "evidence/holmes/runs/ajv_defaults_default-true.out",
      "evidence/moriarty/runs",
      "evidence/front_office/issue-1117.json"
    ],
    "status": "CONFIRMED",
    "tracking": "flyingrobots/wesley#1117 (round-1 R-4; the issue lacks round-1 R-4's witness-count guard and has no acceptance item for the round-1 R-3 README sentence; see round-2 R-3)"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "corroborated_by": [
      "moriarty (M-F-1, separate Ajv execution)",
      "watson (W-F-2, source reading)"
    ],
    "decision_relevance": "Adverse-consequence clause (a): the shipped CHANGELOG states a claim refuted by real output, failing the acceptance criterion 'Docs and CHANGELOG match the behavior' (supported by AGENTS.md's rule that doc claims come from code or real command output). Clauses (b) and (c) are not met: the inserted value is false and stays valid.",
    "disclosure": "UNDISCLOSED",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-6",
    "impact": "A schema consumer reads the CHANGELOG -> takes it as a universal fact about validators -> the shipped CHANGELOG states something real output refutes, against AGENTS.md ('taking every claim from the code or from real command output') and the acceptance criterion 'Docs and CHANGELOG match the behavior'. No wrong verdict at head: the inserted value is false, which the verifier accepts.",
    "intentionality": "NO",
    "local_ids": [
      "H-F-1",
      "M-F-1",
      "W-F-2"
    ],
    "mechanism": "The new CHANGELOG sentence 'JSON Schema validators do not insert it into the descriptor' is contradicted by real command output: Ajv 8.20.0, the version pinned in the repository's package.json, inserts requiresNetwork: false and requiresAmbientFilesystem: false when run with useDefaults: true. The sentence is true for jsonschema-rs and for Ajv with default options.",
    "next_check": "After repair, the sentence must match both lines of ajv_defaults.out.",
    "origin": "INTRODUCED (cc534ef0). The wording follows the round-1 Agency's own proposed R-2 text, which the round-1 decision check judged accurate; that was an Agency error (E-1).",
    "prevalence": "Applies to every reader of the entry.",
    "raised_by": "holmes",
    "severity": "LOW",
    "sources": [
      "repo:CHANGELOG.md#L70@cc534ef055ec2943859daf76975267b370be873e",
      "evidence/holmes/runs/ajv_defaults.out",
      "evidence/holmes/ajv_defaults.cjs",
      "evidence/moriarty/ajv-probe/ajv.out",
      "evidence/checker/ajv/checker_ajv.out"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "corroborated_by": [
      "holmes (H-F-2)"
    ],
    "decision_relevance": "None for the merge gate.",
    "disclosure": "N/A",
    "disposition": "FOLLOW_UP",
    "id": "F-7",
    "impact": "No identified adverse consequence: the issues link back to the PR, the PR body does not ship, and AGENTS.md's requirement that follow-on work be filed as issues is met.",
    "intentionality": "NO",
    "local_ids": [
      "W-F-1",
      "H-F-2"
    ],
    "mechanism": "The PR body checklist still says 'Follow-on work is filed as issues (none identified)', and neither the body nor any PR comment links #1116 or #1117. #1117 lists R-3 under Scope without an acceptance item.",
    "origin": "INTRODUCED",
    "raised_by": "watson",
    "severity": "INFORMATIONAL",
    "sources": [
      "evidence/front_office/pr-1107-snapshot.json",
      "evidence/front_office/issue-1117.json"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED"
    ],
    "decision_relevance": "None.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-8",
    "impact": "No identified adverse consequence: every single mutation is attributed to the right test, and the suite fails on the compound mutant.",
    "intentionality": "NO",
    "local_ids": [
      "M-F-2"
    ],
    "mechanism": "target_descriptor_schema_refuses_requested_capabilities uses assert_schema_invalid, which passes on any validation error, and each true-copy omits the other flag. A two-edit mutant (const removed from requiresNetwork plus requiresAmbientFilesystem made required) leaves the refuses test green, though the accepts test goes red so the suite still fails.",
    "origin": "INTRODUCED",
    "raised_by": "moriarty",
    "severity": "INFORMATIONAL",
    "sources": [
      "evidence/moriarty/runs"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "None.",
    "disposition": "ACCEPTED",
    "id": "F-9",
    "local_ids": [
      "B-F-1"
    ],
    "mechanism": "Blind pass hypothesis: the new tests do not state their oracle (testing-standard rule 6).",
    "raised_by": "blind_pass",
    "severity": "LOW",
    "sources": [
      "repo:docs/testing-standard.md rule 6@cc534ef055ec2943859daf76975267b370be873e",
      "evidence/front_office/pr-1107-snapshot.json"
    ],
    "status": "WITHDRAWN",
    "withdrawal_basis": "Rule 6 asks that the source of the expected value be stated in one sentence, not that it appear in code. The PR body does not name an oracle class, but it states where the expected values come from (Problem, Approach, Invariant affected, and issue #1052's contract), which is what rule 6 requires. No test in generated_json_artifacts.rs carries an in-code oracle sentence. The blind pass could not read the PR body."
  },
  {
    "basis": [
      "SOURCE"
    ],
    "decision_relevance": "None.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-10",
    "impact": "No identified adverse consequence; a misattributed red at worst.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "B-F-2"
    ],
    "mechanism": "The omitted-capabilities fixture is not a minimal pair with valid_target_descriptor.json: besides omitting the two flags it drops command.args and the wesley.schema-operations/v1 input, so a broken args default would fail tests named for the capability flags.",
    "origin": "INTRODUCED",
    "raised_by": "blind_pass",
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:crates/wesley-bin/tests/fixtures/omitted_capabilities_target_descriptor.json@cc534ef055ec2943859daf76975267b370be873e"
    ],
    "status": "CONFIRMED"
  }
]
```
