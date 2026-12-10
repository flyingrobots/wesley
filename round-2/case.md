<!-- case-input-sha256: f3bb5729af12272659b519b550368e24e0dc19e65c4c82b728b85c01839fe55e -->

# Case bs-wesley-1107-r2

Decision: CHANGES_REQUIRED.

## Case header

```json
{
  "acceptance_criteria": [
    "flyingrobots/wesley#1052 Acceptance: (1) match descriptor schema, target verifier and documented defaults; (2) preserve explicit refusal of unsupported capabilities and add a consistent omitted-field fixture",
    "Schema and CLI agree on defaults for capabilities.requiresNetwork and capabilities.requiresAmbientFilesystem",
    "No previously valid descriptor becomes invalid under the published schema",
    "Tests demonstrate the contract (author's RED/GREEN evidence is in the PR comments and body; treat as REPORTED)",
    "Docs and CHANGELOG match the behavior",
    "Repository rules in AGENTS.md hold, notably: a test executes something and checks what happened; no tests that search documentation, workflows or source for strings; docs claims taken from code or real command output; binding standards docs/rust-standard.md and docs/testing-standard.md"
  ],
  "audience": [
    "maintainer deciding merge",
    "consumers of schemas/wesley-target-descriptor-v1.schema.json",
    "external target authors"
  ],
  "author_overlap": "The front office did not author the target. The PR author account is the filing account.",
  "authorized_actions": "Investigators: inspect, run bounded probes in a scratch copy, write reports to their write directory. No edits to the repository checkout, no commits, no pushes, no GitHub writes.",
  "authorized_tools": "Read, Bash (git read-only commands against the repository checkout; cargo/python in scratch copies), no network writes.",
  "budget": "One round; focused cargo test runs; each role uses its own CARGO_TARGET_DIR.",
  "capabilities": "Fresh subagent contexts: available (Agent tool). Continuation of a same agent: available via SendMessage. Separate copies: git archive exports. Bounded execution: cargo with timeouts. GitHub CLI authenticated (front office only).",
  "case_id": "bs-wesley-1107-r2",
  "evidence_locations": {
    "CASE": "$TMPDIR/…",
    "author_response": "CASE/evidence/front_office/author-r1-response.json (REPORTED RED/mutation table)",
    "delta_diff": "CASE/evidence/front_office/delta.diff",
    "full_diff": "CASE/evidence/front_office/full.diff (base..head)",
    "head_export": "CASE/copy (cc534ef0)",
    "issues": "CASE/evidence/front_office/issue-1052.json, issue-1116.json, issue-1117.json",
    "pr_body_change": "CASE/evidence/front_office/pr-body.r1-to-r2.diff",
    "pr_snapshot": "CASE/evidence/front_office/pr-1107-snapshot.json",
    "prior_case": "CASE/prior-case (round-1 case papers and testimony)",
    "prior_head_export": "CASE/prior-copy (7d7e6ad3)",
    "repository_checkout_readonly": "~/git/wesley (fetched; use git show/diff with commit IDs)"
  },
  "execution": "Host macOS, no sandbox beyond scratch directories. For any run, copy CASE/copy to CASE/evidence/<role>/tree-<name> and use a PRIVATE CARGO_TARGET_DIR=CASE/evidence/<role>/target (round 1 recorded a stale shared-binary hazard: never share a target directory; touch the test file and confirm the Compiling line names your tree). CARGO_INCREMENTAL=0, cargo test --locked. Never rm -rf a path built from a shell variable.",
  "phase": "issued",
  "plain": true,
  "prior_case": {
    "case_id": "bs-wesley-1107-r1",
    "reviewed_head": "7d7e6ad36c3dda8dc49eabfae3a5340c3c59a2c3"
  },
  "requested_decision": "Merge gate: is the change at the sealed head ready to merge against its acceptance criteria?",
  "review_basis": {
    "from_head": "7d7e6ad36c3dda8dc49eabfae3a5340c3c59a2c3",
    "method": "DELTA_ANCESTOR",
    "to_head": "cc534ef055ec2943859daf76975267b370be873e"
  },
  "review_series": "github:flyingrobots/wesley/pull/1107",
  "round": 2,
  "scope": "Changed hunks in git diff 7d7e6ad3..cc534ef0 (CHANGELOG.md, crates/wesley-core/tests/generated_json_artifacts.rs), the PR body change, the contracts, callers and tests they touch, and every prior finding re-checked at the candidate. The round-1 case at CASE/prior-case is the prior record. Round-1 follow-ups round-1 R-3, round-1 R-4 (F-5) and round-1 R-6 (F-4) are tracked in issues flyingrobots/wesley#1117 and #1116. Not re-examined: unchanged files whose round-1 conclusions are not touched by the delta (schema, target.rs, CLI tests, fixture, README), beyond confirming they are byte-identical.",
  "sealed_basis": {
    "base": "4a9b8a91c79142d504bec45305dccf5e326c4072",
    "head": "cc534ef055ec2943859daf76975267b370be873e",
    "merge_base": "4a9b8a91c79142d504bec45305dccf5e326c4072",
    "prior_reviewed_head": "7d7e6ad36c3dda8dc49eabfae3a5340c3c59a2c3",
    "repository": "github.com/flyingrobots/wesley",
    "working_tree": "Not reviewed; the shared checkout is read-only."
  },
  "separation": "Each investigator runs in a fresh subagent context and is told not to read the other roles' evidence directories or reports.",
  "target": "flyingrobots/wesley pull request #1107, round 2: delta 7d7e6ad3..cc534ef0 (2 commits: 76f339c1 splits the schema capability test; cc534ef0 adds CHANGELOG compatibility notes) plus a PR body edit",
  "tier": "standard",
  "tier_reason": "Round 2 of a published-schema compatibility change; standard per the skill's delta rule.",
  "timestamp": "2026-12-10T03:07:18Z",
  "write_directory": "CASE/evidence/<role>/ (one per role; reports to CASE/<ROLE>.md)"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 0
- LOW: 6
- INFORMATIONAL: 4
- UNKNOWN: 0

## Why READY is withheld

```json
[
  "F-6"
]
```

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

## Rulings

```json
[
  {
    "id": "RU-1",
    "ruling": "DELTA_ANCESTOR 7d7e6ad3..cc534ef0 verified (merge-base --is-ancestor). Delta touches CHANGELOG.md and generated_json_artifacts.rs only; schema, target.rs, CLI tests, fixture and README are byte-identical (Holmes blob comparison). Standard tier per the delta rule for compatibility questions.",
    "subject": "Review basis"
  },
  {
    "id": "RU-2",
    "ruling": "REQUIRED_REPAIR. Three roles reached it independently (Holmes and Moriarty by separate Ajv executions, Watson by reading). The sentence is a factual claim in a shipped page that real output from the repository's own pinned validator refutes; AGENTS.md requires claims from code or real command output, and the acceptance criteria require docs to match behavior. LOW because no wrong verdict follows at head. The Agency's round-1 R-2 text is the source of the wording; that does not lower the obligation.",
    "subject": "F-6 disposition"
  },
  {
    "id": "RU-3",
    "ruling": "Withdrawn; see the finding's withdrawal_basis.",
    "subject": "F-9 withdrawal"
  },
  {
    "id": "RU-4",
    "ruling": "Performed in a fresh context with only the candidate, intended behavior and repository instructions. It reproduced the core contract and six mutation kills independently, and raised B-F-1 (withdrawn as F-9) and B-F-2 (F-10). Limit: commit messages name round-1 finding IDs, so the pass was not wholly blind to round 1's existence.",
    "subject": "Fresh blind code pass"
  },
  {
    "id": "RU-5",
    "ruling": "All PR checks reported passing at cc534ef0, including Rust product preflight (REPORTED by GitHub checks; Deploy hero site skipped).",
    "subject": "CI"
  },
  {
    "id": "RU-6",
    "ruling": "Watson's W-R-1 text is adopted with one change. Its opening clause 'The default keyword is an annotation, so a descriptor can omit either flag and still be valid' states a false cause: omission is valid because the flags left `required`, not because `default` is an annotation. Front-office wording for R-1: \"The `default` keyword is an annotation; read a missing flag as `false`, as `target verify` does. Ajv 8.20.0 leaves a missing flag out by default and, with `useDefaults: true`, adds both flags as `false`; the descriptor is valid either way.\" Each clause maps to Holmes runs/ajv_defaults.out lines 1-2 (options {} : valid, no keys added; {useDefaults:true}: valid, both flags false added), Moriarty ajv-probe/ajv.out, and target.rs #[serde(default)] with the passing CLI omitted-flags test. No general statement about validators.",
    "subject": "F-6 replacement wording"
  },
  {
    "id": "RU-7",
    "ruling": "B-C-10(d) (validators do not insert default) was SUPPORTED by INFERENCE only and is refuted by execution; it is not counted as corroboration of anything. F-10 is ACCEPTED-worthy per Watson but kept FOLLOW_UP since no user acceptance is needed for an INFORMATIONAL item; batched.",
    "subject": "Blind-pass corroboration"
  },
  {
    "id": "RU-8",
    "ruling": "Applied: R-1 'adds each missing flag' (checker single-omission run); F-6 rests on the Docs/CHANGELOG criterion; F-9 withdrawal basis restated; E-1 and E-2 recorded; round-1 repair references disambiguated; R-3 typed DOC; R-4 labeled as F-2 residue; decision statement corrected. RU-6's quoted R-1 text ('adds both flags as `false`', mapped only to both-omitted outputs) is superseded by notes.repair_menu R-1 ('adds each missing flag as `false`', also citing evidence/checker/ajv/checker_ajv.out); RU-6 is retained unchanged as history. RU-2's lead citation of AGENTS.md is likewise superseded by F-6's decision_relevance (Docs/CHANGELOG criterion).",
    "subject": "Decision-check revisions"
  }
]
```

## Path to READY

```json
[
  "F-6"
]
```

## Batched follow-ups

```json
[
  "F-4",
  "F-5",
  "F-7",
  "F-8",
  "F-10"
]
```

## Probe triage

```json
[
  {
    "disposition": "ARCHIVE",
    "from": "W-P-1..W-P-2 (Holmes matrix, Moriarty single mutants)",
    "id": "P-1",
    "rationale": "Calibration replicating the author's table."
  },
  {
    "disposition": "ARCHIVE",
    "from": "W-P-3 (default flip mutants)",
    "id": "P-2",
    "rationale": "Acceptance input for #1117."
  },
  {
    "disposition": "ARCHIVE",
    "from": "W-P-4 (compound mutant)",
    "id": "P-3",
    "rationale": "Acceptance input for R-5."
  },
  {
    "disposition": "ARCHIVE",
    "from": "W-P-5 (Ajv probes)",
    "id": "P-4",
    "rationale": "Oracle for R-1 wording; tests a third-party option, not a Wesley contract."
  },
  {
    "disposition": "ARCHIVE",
    "from": "W-P-6..W-P-12 (blind-pass mutants and probes, CHANGELOG probes, controls, faulty rustfmt setup)",
    "id": "P-5",
    "rationale": "Run evidence or failed setup; W-P-9 notes single-flag CLI refusal has no maintained test, not proposed."
  }
]
```

## Coverage matrix

```json
[
  {
    "note": "Stateful code review does not apply."
  }
]
```

## Notes

```json
{
  "coverage_limits": [
    "Delta basis 7d7e6ad3..cc534ef0; unchanged files byte-identical and not re-examined beyond prior findings.",
    "jsonschema-rs 0.64 and Ajv 8.20.0 only.",
    "No local full preflight; CI green at head (REPORTED).",
    "External schema consumers not examined."
  ],
  "decision_statement": "CHANGES_REQUIRED at cc534ef055ec2943859daf76975267b370be873e. Path to READY: R-1 (F-6), replacing the CHANGELOG sentence with wording that matches executed output; or a written risk decision by the maintainer accepting F-6. Round-1 F-1 and F-3 are repaired and verified; F-2 is repaired apart from the F-6 clause and its README residue (R-4, tracked in #1117); F-4 and F-5 are tracked in #1116 and #1117. Batched follow-ups F-4, F-5, F-7, F-8, F-10 and the F-2 residue (R-2 to R-6) do not affect the decision. Coverage limits: delta basis (unchanged files confirmed byte-identical, not re-examined); validators run were jsonschema-rs 0.64 and Ajv 8.20.0 only; no local full preflight (CI reported green at cc534ef0); external consumers of the schema $id not examined.",
  "repair_menu": [
    {
      "acceptance": "Each clause matches evidence/holmes/runs/ajv_defaults.out lines 1-2, evidence/checker/ajv/checker_ajv.out (single-flag omission adds only that flag), and target.rs #[serde(default)]. Check the merged sentence against these outputs, not against this proposal.",
      "disposition": "REQUIRED_REPAIR",
      "edit": "In CHANGELOG.md line 70 replace \"The `default` keyword is an annotation: JSON Schema validators do not insert it into the descriptor.\" with \"The `default` keyword is an annotation; read a missing flag as `false`, as `target verify` does. Ajv 8.20.0 leaves a missing flag out by default and, with `useDefaults: true`, adds each missing flag as `false`; the descriptor is valid either way.\" Equivalent wording is acceptable if every claim maps to executed output and no general statement about validators is made.",
      "findings": [
        "F-6"
      ],
      "from": "W-R-1 (amended by RU-6)",
      "id": "R-1",
      "scope": "THIS_CHANGE",
      "type": "CHANGELOG",
      "validation": "PROPOSED (wording checked against recorded outputs; not applied)"
    },
    {
      "disposition": "FOLLOW_UP",
      "edit": "Checklist line names #1116 (F-4) and #1117 (F-5, README sentence).",
      "findings": [
        "F-7"
      ],
      "from": "W-R-2",
      "id": "R-2",
      "scope": "FOLLOW_UP",
      "type": "PR_BODY"
    },
    {
      "disposition": "FOLLOW_UP",
      "edit": "Issue #1117: add acceptance items for the witness count (three defaults in the descriptor schema) and the README sentence (round-1 R-3).",
      "findings": [
        "F-5",
        "F-7"
      ],
      "from": "W-R-3",
      "id": "R-3",
      "scope": "FOLLOW_UP",
      "type": "DOC"
    },
    {
      "disposition": "FOLLOW_UP",
      "edit": "Hello target README: explicit false is valid under earlier schema copies (round-1 R-3; tracked in #1117). Residue of F-2, which is otherwise repaired.",
      "findings": [
        "F-2"
      ],
      "from": "W-R-4",
      "id": "R-4",
      "scope": "FOLLOW_UP",
      "type": "DOC"
    },
    {
      "disposition": "FOLLOW_UP",
      "edit": "In each true-copy of the refuses test set the other flag to explicit false; compound mutant is the acceptance input.",
      "findings": [
        "F-8"
      ],
      "from": "W-R-5",
      "id": "R-5",
      "scope": "FOLLOW_UP",
      "type": "TEST"
    },
    {
      "disposition": "FOLLOW_UP",
      "edit": "Optional: make the omitted fixture a minimal pair with valid_target_descriptor.json; Watson recommends leaving it.",
      "findings": [
        "F-10"
      ],
      "from": "W-R-6",
      "id": "R-6",
      "scope": "FOLLOW_UP",
      "type": "TEST"
    }
  ]
}
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
