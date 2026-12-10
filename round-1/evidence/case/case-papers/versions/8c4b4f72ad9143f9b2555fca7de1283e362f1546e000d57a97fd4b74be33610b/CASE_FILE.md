<!-- case-input-sha256: 8c4b4f72ad9143f9b2555fca7de1283e362f1546e000d57a97fd4b74be33610b -->

# Case bs-wesley-1107-r1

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
  "budget": "One review round; focused cargo test runs only (no full workspace preflight unless needed); stop when the merge decision is supported.",
  "capabilities": "Fresh subagent contexts: available (Agent tool). Continuation of a same agent: available via SendMessage. Separate copies: git archive exports. Bounded execution: cargo with timeouts. GitHub CLI authenticated (front office only).",
  "case_id": "bs-wesley-1107-r1",
  "evidence_locations": {
    "CASE": "$TMPDIR/…",
    "base_export": "CASE/base-copy (git archive of base)",
    "diff": "CASE/evidence/front_office/pr.diff",
    "head_export": "CASE/copy (git archive of head)",
    "issue": "CASE/evidence/front_office/issue-1052.json",
    "pilot_tests": "CASE/evidence/front_office/pilot-head-tests.log (front office ran the two new tests at head to warm the build cache)",
    "pr_snapshot": "CASE/evidence/front_office/pr-1107-snapshot.json (title, body, base/head IDs)",
    "repository_checkout_readonly": "~/git/wesley (git objects for base and head are fetched; use git show/diff with the commit IDs)"
  },
  "execution": "Host macOS, no sandbox beyond scratch directories. Use a private copy for any mutation: copy the case export (cp -R CASE/copy CASE/evidence/<role>/tree-<name>) and run there. Shared cargo target CARGO_TARGET_DIR=CASE/target with CARGO_INCREMENTAL=0 (cargo serializes on its lock). cargo test --locked. Network: crates are expected to be in the local registry cache; no other network use is needed. Never rm -rf a path built from a shell variable.",
  "phase": "issue (after decision check revisions)",
  "plain": true,
  "prior_case": "NONE",
  "requested_decision": "Merge gate: is the change at the sealed head ready to merge against its acceptance criteria?",
  "review_series": "github:flyingrobots/wesley/pull/1107",
  "round": 1,
  "scope": "All changes in git diff base..head (CHANGELOG.md, crates/wesley-bin/tests/cli/target.rs, crates/wesley-bin/tests/fixtures/omitted_capabilities_target_descriptor.json, crates/wesley-core/tests/generated_json_artifacts.rs, schemas/wesley-target-descriptor-v1.schema.json, test/fixtures/external-targets/hello-wesley-target/README.md), plus the unchanged code and docs whose contracts they touch (e.g. crates/wesley-bin/src/target.rs, other descriptor docs, other schema consumers). Exclusions: unrelated features; CI configuration beyond what the change relies on.",
  "sealed_basis": {
    "base": "4a9b8a91c79142d504bec45305dccf5e326c4072",
    "head": "7d7e6ad36c3dda8dc49eabfae3a5340c3c59a2c3",
    "merge_base": "4a9b8a91c79142d504bec45305dccf5e326c4072",
    "repository": "github.com/flyingrobots/wesley",
    "working_tree": "Not reviewed. The shared checkout is on main at the base commit, clean; it is read-only for this case."
  },
  "separation": "Each investigator runs in a fresh subagent context and is told not to read the other roles' evidence directories or reports.",
  "target": "flyingrobots/wesley pull request #1107, 'fix(target): align target capability defaults between schema and CLI', commit range base..head (5 commits including one merge of main)",
  "tier": "standard",
  "tier_reason": "Changes a published JSON Schema's acceptance rules: a compatibility question.",
  "timestamp": "2026-12-10T02:43:05Z",
  "write_directory": "CASE/evidence/<role>/ (one per role; reports to CASE/<ROLE>.md)"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 0
- LOW: 4
- INFORMATIONAL: 1
- UNKNOWN: 0

## Why READY is withheld

```json
[
  "F-1"
]
```

## Findings

```json
[
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "corroborated_by": [
      "moriarty (M-F-1 observed the same surviving default mutant; its regression-protection reading is split into F-5)",
      "checker (CK-A-1: ambient const removal kills the current test, confirming the two-promise structure)"
    ],
    "decision_relevance": "Acceptance criterion 'tests demonstrate the contract' and AGENTS.md binding docs/testing-standard.md rule 3: a test is named as a sentence about the behavior it checks, and needing 'and' means two tests. The name claims the schema's default keyword is under test; the body checks two other promises (omission accepted; true refused). A maintainer reading the name would believe the published default is protected. Basis corrected by E-1 and RU-5.",
    "disclosure": "UNDISCLOSED (PR body lists only const and serde(default) mutations)",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-1",
    "impact": "A test name states a promise (the schema's default) that the body does not check, and the body joins two promises -> maintainers reading the suite or its failure output -> acceptance criterion 'binding docs/testing-standard.md' (rule 3; reviewer checklist item 8: a 'no' needs a revision or a written risk decision) is not met.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "H-F-1",
      "M-F-1",
      "H-C-9"
    ],
    "mechanism": "The new test target_descriptor_omitted_capability_flags_default_to_false_in_schema is named for the schema's `default: false` keyword but no assertion reads it, and its body joins two separately breakable promises: the omitted-flag fixture is schema-valid (new; killed by restoring `required`) and either flag set to true is schema-invalid (preserved; killed by removing `const`). Removing or flipping `default` leaves it green.",
    "next_check": "After R-1: each split test goes red under a mutation that changes only what it reads, in a tree whose Compiling line names that tree (restore each flag to required; remove const from each flag). Both default mutants (removal, and schema-network-default-true flip, patch 5825da20) are expected to stay green under R-1; the flip is R-4's red input.",
    "origin": "INTRODUCED",
    "prevalence": "N/A at head: the value is correct today.",
    "raised_by": "holmes",
    "severity": "LOW",
    "severity_rationale": "Validation outcomes are correct and both promises are calibrated; the defect is a naming and structure violation of a binding standard.",
    "sources": [
      "repo:crates/wesley-core/tests/generated_json_artifacts.rs#L759-L784@52616faec014ad8f621ea21883ba7ce84830884e",
      "repo:schemas/wesley-target-descriptor-v1.schema.json#L59-L68@68bc5d802c29216cc75e7498df18e5dbadf73520",
      "evidence/holmes/nodefault-core.stdout",
      "evidence/holmes/tree-nodefault.schema.diff",
      "evidence/moriarty/mutant-rerun-schema-network-default-true/result.json",
      "repo:docs/testing-standard.md rule 3 and rule 4@7d7e6ad36c3dda8dc49eabfae3a5340c3c59a2c3",
      "evidence/checker/ambient-noconst.stdout"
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
    "impact": "Trigger: HYPOTHESIS (no old-copy validator or presence-reading consumer identified). A schema consumer or target author reading only the CHANGELOG -> omits the flags, or reads the flags from validated descriptors assuming presence -> rejection by a validator holding the older copy, or a missing-key read. Both fail closed. No such consumer was found in the repository (Moriarty M-A-6; checker grep).",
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
    "impact": "A target author writes 30000.0 or repeats a key -> the descriptor passes the published schema but target verify exits 2 with a parse error -> wasted effort. Both sides refuse before execution. The PR makes the omitted-flag forms of these two cases newly schema-valid, a slight exposure (Moriarty M-A-3).",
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
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "corroborated_by": [
      "holmes (H-F-1 removal mutant)"
    ],
    "decision_relevance": "Regression protection only; no present adverse consequence, so it fails the REQUIRED_REPAIR rule.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-5",
    "impact": "Trigger: a future edit flips a default. -> consumers that apply defaults (e.g. Ajv useDefaults; INFERENCE, not executed) -> would insert a value the schema itself rejects. At head the value is correct.",
    "intentionality": "UNKNOWN",
    "local_ids": [
      "M-F-1",
      "H-C-9"
    ],
    "mechanism": "No test protects the value of the schema's published `default: false`. Flipping requiresNetwork's default to true (contradicting its const:false) passes every test after a forced rebuild; removal also passes but is an equivalent mutant for the repository's validator.",
    "next_check": "R-4.",
    "origin": "INTRODUCED",
    "prevalence": "N/A at head",
    "raised_by": "moriarty",
    "severity": "LOW",
    "sources": [
      "evidence/moriarty/mutant-rerun-schema-network-default-true/result.json",
      "evidence/holmes/nodefault-core.stdout"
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
    "ruling": "REQUIRED_REPAIR. Holmes proposed REQUIRED_REPAIR, Moriarty FOLLOW_UP. The repository makes docs/testing-standard.md binding and the acceptance criteria include it; rule 4 says an assertion that survives deletion of its subject is not a test and rule 3 requires the name to state the behavior. The PR introduces the default as a published contract value (schema, README, CHANGELOG) and the test named for it does not protect it. That is a recorded-contract violation (adverse-consequence clause a), not cosmetics. Removing the annotation is not an equivalent mutant: default-filling consumers observe it.",
    "subject": "F-1 disposition"
  },
  {
    "id": "RU-2",
    "ruling": "FOLLOW_UP. Watson's W-F-1 (HYPOTHESIS) and W-F-2 merge into one CHANGELOG-guidance finding. The text fact is confirmed; the wrong-action chain depends on consumers not found in the repository.",
    "subject": "F-2 disposition"
  },
  {
    "id": "RU-3",
    "ruling": "Both Holmes and Moriarty independently observed that the shared CARGO_TARGET_DIR reused a generated_json_artifacts binary compiled from another tree, so first mutation runs falsely passed. Both archived those runs and reran with a forced rebuild whose logs show Compiling from the mutant's own tree. The front-office pilot log was the first build and shows Compiling from CASE/copy. No retained conclusion rests on a stale binary. Process event, not a product finding.",
    "subject": "Handling event E-1 (stale shared cargo test binary)"
  },
  {
    "id": "RU-4",
    "ruling": "#1052 (1) and (2) met for behavior (H-C-1..6, H-C-12..14; M-A-1, M-A-2, M-A-7). Schema and CLI agree on omitted/false/true/non-boolean for both flags (H-C-4: 36 combinations; M-A-2: 18 cases). No base-valid descriptor becomes head-invalid (H-C-3, M-A-1, source argument). Tests: RED replay reproduced (H-C-7), const mutation killed (H-C-8, M-A-4), CLI serde(default) mutation on requiresAmbientFilesystem killed (M-A-4); default not tested (F-1). Docs/CHANGELOG accurate (H-C-12, H-C-13, M-A-7). No string-search tests (H-C-17). CI at head: all PR checks reported passing, including Rust product preflight (REPORTED by GitHub checks; Deploy hero site skipped). Checker CK-A-1 additionally killed the requiresAmbientFilesystem const-removal mutant.",
    "subject": "Acceptance criteria"
  },
  {
    "id": "RU-5",
    "ruling": "F-1 is REQUIRED_REPAIR under testing-standard rule 3 (recorded acceptance criterion, adverse-consequence clause a; clause b: maintainers would believe the default is protected). Required repair: R-1 (split and rename the test). Option A (assert the parsed literal default == false) is not required: it executes nothing beyond restating the source, which the repository's 'a test executes something' rule and rule 1's change-detector warning argue against. Option C (executed check that each schema default satisfies its own subschema) is follow-up R-4.",
    "subject": "F-1 basis and repair (supersedes the basis in RU-1; RU-1 retained)"
  },
  {
    "id": "RU-6",
    "ruling": "Accepted: the README exit-status claim is confirmed by two executions (Holmes H-C-5, Moriarty M-A-2); no repair. RU-4's tests row now reads: default annotation untested by design (equivalent mutant for the repository's validator); the test-name defect is F-1.",
    "subject": "Watson recall adjustments"
  },
  {
    "id": "RU-5a",
    "ruling": "Clause (a) only. Clause (b) is withdrawn from RU-5: the merging maintainer is not misled because the PR body's Tests added states what the test checks.",
    "subject": "F-1 adverse-consequence clause (amends RU-5)"
  },
  {
    "id": "RU-7",
    "ruling": "CHANGES_REQUIRED at 7d7e6ad36c3dda8dc49eabfae3a5340c3c59a2c3. Path to READY: R-1 (F-1), including its per-test PR-body evidence lines, with its acceptance check run; or a written risk decision by the user accepting F-1 (reviewers cannot supply it). Batched follow-ups F-2, F-3, F-4, F-5 (R-2 to R-6) do not affect the decision. Coverage limits: one JSON Schema implementation (jsonschema-rs 0.64, draft-07); no local full preflight (CI reported green); external schema consumers and any publication at the $id URL not examined; merge commit bd71cfc2 not separately examined.",
    "subject": "Decision statement"
  },
  {
    "id": "RU-8",
    "ruling": "Not a violation: rule 12 binds the bug-fix test, which the schema test satisfies; the CLI test is a disclosed positive control requested by #1052 Risks and is calibrated by mutation (author REPORTED; Moriarty cli-ambient-serde-default-removed KILLED). No action.",
    "subject": "Checker observation on red-first for the CLI positive control"
  }
]
```

## Path to READY

```json
[
  "F-1"
]
```

## Batched follow-ups

```json
[
  "F-2",
  "F-3",
  "F-4",
  "F-5"
]
```

## Probe triage

```json
[
  {
    "disposition": "ARCHIVE",
    "from": "W-P-1, W-P-8 (Holmes base/head matrix; Moriarty corpus differential)",
    "id": "P-1",
    "rationale": "Compares against a copied base schema with no maintained meaning after merge."
  },
  {
    "disposition": "ARCHIVE",
    "from": "W-P-2, W-P-9 (Holmes and Moriarty CLI differentials)",
    "id": "P-2",
    "rationale": "Minimal contract already promoted by the PR's paired tests and the existing CLI denial test; a cross-crate differential costs more than it yields here."
  },
  {
    "disposition": "ARCHIVE",
    "from": "W-P-3 (RED replay)",
    "id": "P-3",
    "rationale": "Rule-12 evidence; the maintained test is the promoted form."
  },
  {
    "disposition": "ARCHIVE",
    "from": "W-P-4, W-P-6, W-P-7 (killed const, required and serde(default) mutants)",
    "id": "P-4",
    "rationale": "Calibration evidence; keep patches and digests so names stay bound in later rounds."
  },
  {
    "disposition": "ARCHIVE",
    "from": "W-P-5 (surviving default mutants)",
    "id": "P-5",
    "rationale": "Removal is equivalent; default:true becomes R-4's acceptance input."
  },
  {
    "disposition": "ARCHIVE",
    "from": "W-P-10 (float timeoutMs, duplicate key, controls)",
    "id": "P-6",
    "rationale": "Reproduction inputs for R-6; MINIMIZE_THEN_PROMOTE when F-4 is fixed."
  },
  {
    "disposition": "ARCHIVE",
    "from": "W-P-11 (head test runs, pilot log)",
    "id": "P-7",
    "rationale": "Run evidence."
  },
  {
    "disposition": "ARCHIVE",
    "from": "W-P-12, W-P-13 (stale-binary runs; missing-docs setup failures)",
    "id": "P-8",
    "rationale": "Faulty probes and failed setup; establish nothing (RU-3)."
  },
  {
    "disposition": "ARCHIVE",
    "from": "Checker CK-A-1 (ambient const removal, killed)",
    "id": "P-9",
    "rationale": "Calibration evidence; input to R-1's acceptance check."
  }
]
```

## Coverage matrix

```json
[
  {
    "note": "Stateful code review does not apply: no polling, saved evidence, identity/readiness decisions or recovery commands in scope."
  }
]
```

## Notes

```json
{
  "ci_at_head": "All PR checks pass at 7d7e6ad3 (gh pr checks, front office), including Rust product preflight; Deploy hero site skipped.",
  "coverage_limits": [
    "One JSON Schema implementation (jsonschema-rs 0.64, draft-07); no Ajv or Python jsonschema.",
    "No local full workspace preflight; CI preflight green at head (reported by GitHub checks).",
    "Consumers of the schema $id outside the repository not examined.",
    "Merge commit bd71cfc2 not examined separately; merge-base equals base."
  ],
  "decision_statement": "CHANGES_REQUIRED at 7d7e6ad36c3dda8dc49eabfae3a5340c3c59a2c3. Path to READY: R-1 (F-1), including its per-test PR-body evidence lines, with its acceptance check run; or a written risk decision by the user accepting F-1 (reviewers cannot supply it). Batched follow-ups F-2, F-3, F-4, F-5 (R-2 to R-6) do not affect the decision. Coverage limits: one JSON Schema implementation (jsonschema-rs 0.64, draft-07); no local full preflight (CI reported green); external schema consumers and any publication at the $id URL not examined; merge commit bd71cfc2 not separately examined.",
  "handling_events": [
    "E-1 process (RU-3): shared CARGO_TARGET_DIR served a stale test binary; faulty runs archived, reruns forced rebuilds."
  ],
  "repair_menu": [
    {
      "acceptance": "Each split test red under a mutation that changes only what it reads, run in a tree whose Compiling line names that tree (prefer a private CARGO_TARGET_DIR): restore each flag to required (accepts test); remove const from each flag (refuses test). Expected green and not a failure of R-1: default removal and the schema-network-default-true flip (patch 5825da20).",
      "disposition": "REQUIRED_REPAIR",
      "edit": "Replace target_descriptor_omitted_capability_flags_default_to_false_in_schema with target_descriptor_schema_accepts_omitted_capability_flags (omitted fixture valid) and target_descriptor_schema_refuses_requested_capabilities (requiresNetwork:true and requiresAmbientFilesystem:true each invalid), same fixture and helpers. Update the PR body's Tests added per test: the accepts-omitted test is the red-first bug-fix test (red on the base schema); the refuses-requested test is a preservation control that passes on the unfixed schema and is shown able to fail by removing const from each flag.",
      "findings": [
        "F-1"
      ],
      "from": "W-R-1",
      "id": "R-1",
      "scope": "THIS_CHANGE",
      "type": "TEST",
      "validation": "PROPOSED"
    },
    {
      "disposition": "FOLLOW_UP",
      "edit": "Add to the #1052 entry: the $id is unchanged; a copy fetched before this release still rejects descriptors that omit either flag; writing both as false stays valid under both; validators do not insert default, so a reader of a validated descriptor treats a missing flag as false.",
      "findings": [
        "F-2"
      ],
      "from": "W-R-2",
      "id": "R-2",
      "scope": "FOLLOW_UP",
      "type": "CHANGELOG",
      "validation": "PROPOSED"
    },
    {
      "disposition": "FOLLOW_UP",
      "edit": "Hello target README: note that the example writes both flags as false, which is also valid under earlier copies of the schema.",
      "findings": [
        "F-2"
      ],
      "from": "W-R-3",
      "id": "R-3",
      "scope": "FOLLOW_UP",
      "type": "DOC",
      "validation": "PROPOSED"
    },
    {
      "disposition": "FOLLOW_UP",
      "edit": "Harvested test: every default in every schema validates against its own subschema, with a witness count; kills default:true beside const:false.",
      "findings": [
        "F-5"
      ],
      "from": "W-R-4",
      "id": "R-4",
      "scope": "FOLLOW_UP",
      "type": "TEST",
      "validation": "PROPOSED"
    },
    {
      "disposition": "FOLLOW_UP",
      "edit": "Scope the 'Invariant affected' sentence to the two flags; note default is an annotation and removing it is equivalent.",
      "findings": [
        "F-3"
      ],
      "from": "W-R-5",
      "id": "R-5",
      "note": "The THIS_CHANGE test-evidence lines formerly in R-5 are folded into R-1.",
      "scope": "FOLLOW_UP",
      "type": "PR_BODY",
      "validation": "PROPOSED"
    },
    {
      "disposition": "FOLLOW_UP",
      "edit": "File an issue for the schema/verifier divergence on whole-number float timeoutMs and duplicate keys, with the archived reproductions and base controls.",
      "findings": [
        "F-4"
      ],
      "from": "W-R-6",
      "id": "R-6",
      "scope": "FOLLOW_UP",
      "type": "CODE",
      "validation": "PROPOSED"
    }
  ]
}
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
