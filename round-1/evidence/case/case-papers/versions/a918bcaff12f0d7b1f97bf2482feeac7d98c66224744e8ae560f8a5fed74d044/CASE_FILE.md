<!-- case-input-sha256: a918bcaff12f0d7b1f97bf2482feeac7d98c66224744e8ae560f8a5fed74d044 -->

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
  "phase": "reconciliation (provisional, before Watson recall and decision check)",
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
- LOW: 3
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
      "moriarty (M-F-1, distinct mutant)"
    ],
    "decision_relevance": "Acceptance criterion 'tests demonstrate the contract' and AGENTS.md binding docs/testing-standard.md: rule 4 (an assertion that survives deletion of its subject is not a test; the PR must show each load-bearing assertion red) and rule 3 (name states the behavior). The PR adds the default as a documented contract value in schema, README and CHANGELOG.",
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
    "next_check": "After repair, rerun both default mutants with a forced rebuild; each must go red naming the default.",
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
    "ruling": "#1052 (1) and (2) met for behavior (H-C-1..6, H-C-12..14; M-A-1, M-A-2, M-A-7). Schema and CLI agree on omitted/false/true/non-boolean for both flags (H-C-4: 36 combinations; M-A-2: 18 cases). No base-valid descriptor becomes head-invalid (H-C-3, M-A-1, source argument). Tests: RED replay reproduced (H-C-7), const mutation killed (H-C-8, M-A-4), CLI serde(default) mutation on requiresAmbientFilesystem killed (M-A-4); default not tested (F-1). Docs/CHANGELOG accurate (H-C-12, H-C-13, M-A-7). No string-search tests (H-C-17). CI at head: all required checks pass including Rust product preflight (front office, gh pr checks).",
    "subject": "Acceptance criteria"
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
  "F-4"
]
```

## Probe triage

```json
[]
```

## Coverage matrix

```json
[]
```

## Notes

```json
"Provisional edition before Watson recall and decision check."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
