<!-- case-input-sha256: 442953a7e2da21574c380f9e32fe9aa83f6bfa0c738662087a40bc201f4a43ee -->

# Case bs-wesley-pr1106-r1

Decision: CHANGES_REQUIRED.

## Case header

```json
{
  "acceptance_criteria": [
    "flyingrobots/wesley#1040 Acceptance: a schema with an explicit query root and an ordinary object named Mutation does not list that object's fields as mutation operations, and compiling such a mutation returns a specific diagnostic; a corresponding subscription omission control, a normal implicit-root control, and explicit and extension-declared roots are covered.",
    "flyingrobots/wesley#1040 Risks: filling an omitted slot through an extension works without implicitly populating other slots; implicit-root schemas keep standard implicit roots.",
    "Root resolution follows the GraphQL specification (October 2021) sections 3.3.1 and 3.3.2, cross-checked against graphql-js behavior where the specification is silent.",
    "Maintainer decision on flyingrobots/wesley#1110: canonicalization must never erase a semantic distinction; the root model must let #1104 decide when explicit and implicit forms mean the same thing.",
    "Tests execute behavior (no string-search tests, per AGENTS.md) and have RED/GREEN evidence.",
    "Docs (crates/wesley-core/README.md) and CHANGELOG.md match the behavior.",
    "Nothing on the default branch breaks (build, tests, lint)."
  ],
  "audience": "The maintainer deciding whether to merge; the author of PR #1104, which will build normalized SDL and content hashes on this root model; users of wesley-core operation listing and compilation.",
  "authorized_actions": [
    "read files and git history in the checkout",
    "read-only gh queries",
    "build and run tests in your assigned scratch worktree only",
    "write case files and evidence in your assigned evidence directory"
  ],
  "authorized_tools": [
    "git (read-only on the checkout)",
    "gh (read-only)",
    "cargo in the assigned scratch worktree",
    "file reads",
    "web fetch of the GraphQL specification and graphql-js sources"
  ],
  "budget": "About 45 minutes per investigator; stop when the claims material to the decision are assessed.",
  "capabilities": "Fresh subagent contexts via the Agent tool; separate detached git worktrees per executing investigator; network; cargo 1.100.1. Continuation of the same agent via SendMessage is available.",
  "case_id": "bs-wesley-pr1106-r1",
  "evidence_locations": [
    "~/git/wesley (git range 4a9b8a91c79142d504bec45305dccf5e326c4072..e909533f881c777deea7a3e4e4f129080cdd75c8)",
    "$TMPDIR/…",
    "https://github.com/flyingrobots/wesley/pull/1106",
    "GraphQL specification October 2021: https://spec.graphql.org/October2021/ sections 3.3.1 and 3.3.2",
    "graphql-js sources (for behavior where the specification is silent)"
  ],
  "execution": "Bounded local execution of the repository's own Rust tests and small probe tests in a detached scratch worktree at the head. No isolation beyond a separate worktree; network available; no credentials may be read. Use CARGO_TARGET_DIR=<case directory>/target. Never run rm -rf on a path built from a shell variable.",
  "phase": "issue",
  "plain": true,
  "prior_case": "NONE",
  "requested_decision": "Is this pull request ready to merge: does root operation type resolution (operation listing, operation artifact compilation, schema-aware selection resolution) follow the GraphQL specification and the acceptance criteria, with behavior-executing tests, accurate docs and CHANGELOG, and a root model that PR #1104 can build on?",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/wesley/pull/1106",
  "round": 1,
  "scope": "All changes in base..head: crates/wesley-core/src/adapters/apollo/schema_roots.rs, crates/wesley-core/tests/explicit_schema_roots.rs, crates/wesley-core/README.md, CHANGELOG.md; plus the callers and readers of the changed root model elsewhere in wesley-core (operation listing, operation compilation, selection resolution, and any other user of RootTypes). Excluded: PR #1104 itself, and flyingrobots/wesley#1115 (implicit-root schema with type Mutation plus extend schema { mutation: Other } is accepted) which is a known, filed follow-up unless this PR makes it worse.",
  "sealed_basis": {
    "base": "4a9b8a91c79142d504bec45305dccf5e326c4072",
    "checkout": "~/git/wesley (read-only; do not modify)",
    "commits": [
      "6a2540eb",
      "2c36ccd3",
      "8a610a9c",
      "8be8a707",
      "d6397e57",
      "e909533f (merge of origin/main)"
    ],
    "head": "e909533f881c777deea7a3e4e4f129080cdd75c8",
    "merge_base": "4a9b8a91c79142d504bec45305dccf5e326c4072",
    "note": "Review the commit range base..head with git. Snapshots of the PR body, PR comments, issues #1040, #1110, #1115 and the diff are under evidence/front_office (retrieved 2026-12-10T02:47Z).",
    "repository": "flyingrobots/wesley",
    "toolchain": "rust 1.100.1 (rust-toolchain.toml); cargo 1.100.1"
  },
  "separation": "Each investigator runs in a fresh context with only its packet; siblings' outputs are in separate directories and must not be read. The commissioning session coordinated the worker who authored this PR; the front office (this agent) did not author it.",
  "target": "flyingrobots/wesley PR #1106: fix(core): honor omitted operation kinds in explicit schema roots (closes flyingrobots/wesley#1040)",
  "tier": "standard",
  "write_directory": "$TMPDIR/…"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 3
- LOW: 6
- INFORMATIONAL: 3
- UNKNOWN: 0

## Why READY is withheld

```json
[
  "F-1",
  "F-2",
  "F-3",
  "F-4"
]
```

## Findings

```json
[
  {
    "basis": [
      "EXECUTED",
      "REPORTED"
    ],
    "disposition": "REQUIRED_REPAIR",
    "id": "F-1",
    "mechanism": "The 'Repository Hygiene - Preflight' CI job fails at the head: Prettier rejects crates/wesley-core/README.md because the PR replaced the widest cell of Table 1 without re-padding the column. The same job passes on main at 4a9b8a91. Merging as is turns that check red on main.",
    "notes": "Raised by the front office; Watson W-F-1 repeats it from the front-office evidence, so it is not an independent corroboration. Origin INTRODUCED. Violates acceptance criterion 'nothing on the default branch breaks (lint)'. The PR body's checked item names only cargo xtask preflight, which Holmes ran and which passes (H-C-11).",
    "severity": "MODERATE",
    "sources": [
      "evidence/front_office/prettier/prettier.diff",
      "evidence/front_office/hygiene-48458881142-failed.log",
      "https://github.com/flyingrobots/wesley/actions/runs/48458881142",
      "repo:crates/wesley-core/README.md#L41-L48@e909533f881c777deea7a3e4e4f129080cdd75c8"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED",
      "REPORTED"
    ],
    "disposition": "REQUIRED_REPAIR",
    "id": "F-2",
    "mechanism": "The new README paragraph opens 'Root operation types follow GraphQL's rules' and then says extend schema bindings 'add to or replace' the implicit defaults. GraphQL's reference implementation does not behave that way: graphql-js rejects a second binding of a kind (UniqueOperationTypesRule) and, without a schema definition, keeps the type of the default name as the root (buildASTSchema), while Wesley binds the extension's type. flyingrobots/wesley#1115 will reject the implicit case.",
    "notes": "Raised by Holmes; Watson and Moriarty corroborate by reading the same source plus separate probes (H P10, M P9). Moriarty judged the README accurate about current behavior; ruling RU-1. Reader impact: a schema author takes 'replace' as conforming GraphQL and writes schemas that #1115 will break. The paragraph is new in this PR (INTRODUCED).",
    "severity": "LOW",
    "sources": [
      "repo:crates/wesley-core/README.md#L52-L52@e909533f881c777deea7a3e4e4f129080cdd75c8",
      "evidence/holmes/HOLMES.md (H-F-2, probe P10)",
      "evidence/watson/WATSON_FIRST.md (W-F-3)",
      "evidence/moriarty/MORIARTY.md (M-F-3, probe P9)"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "REQUIRED_REPAIR",
    "id": "F-3",
    "mechanism": "The CHANGELOG entry is narrower than the behavior: it says a mutation or subscription without a root now fails, but queries fail too (an explicit schema without a query binding, including a shorthand '{ ... }' query beside an ordinary type Query, which worked before); it says extend schema bindings 'add to the default roots' but they also replace them; and it says defaults apply to types the schema 'defines', while types that are only extended count too.",
    "notes": "Raised by Watson and Holmes independently; Moriarty adds the 'replace' omission. Reader impact: a user of an explicitly rooted schema without a query binding upgrades without learning that its shorthand queries now fail. Acceptance criterion: CHANGELOG matches behavior.",
    "severity": "LOW",
    "sources": [
      "repo:CHANGELOG.md#L70-L70@e909533f881c777deea7a3e4e4f129080cdd75c8",
      "evidence/holmes/HOLMES.md (H-F-6, probes P4, P5, P9)",
      "evidence/watson/WATSON_FIRST.md (W-F-2)",
      "evidence/moriarty/MORIARTY.md (M-F-3)"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "INFERENCE"
    ],
    "disposition": "REQUIRED_REPAIR",
    "id": "F-4",
    "mechanism": "The PR body tells the #1104 author that a schema needs no schema block in normalized SDL 'exactly when' every root slot matches the default-name rule. That rule ignores schema-level directives and descriptions, which also need a schema block under the #1110 contract, and it says 'exists' where the resolver means 'defined or extended as an object type'.",
    "notes": "Raised by Watson (MODERATE if acted on); Moriarty M-A-7 found the root-only rule correct on its example and noted the defined-or-extended dependency. Ruled LOW: the #1110 decision comment already lists schema directives and descriptions, so a careful #1104 author has the contract elsewhere; but the PR body is the stated handoff and becomes the merge record. Fix is PR body text only.",
    "severity": "LOW",
    "sources": [
      "evidence/front_office/pr-body.md (Approach, 'For #1104')",
      "evidence/front_office/issue-1110.json (decision comment, last contract row)",
      "evidence/watson/WATSON_FIRST.md (W-F-4)",
      "repo:crates/wesley-core/src/adapters/apollo/schema_roots.rs#L167-L187@e909533f881c777deea7a3e4e4f129080cdd75c8"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-5",
    "mechanism": "The equivalence test the PR body recommends for #1104 needs to know which default-named object types are defined or extended, which only the private implicit_root_types computes; RootTypes exposes root_type_name and is_declared only.",
    "notes": "Holmes H-F-5; Moriarty M-A-7 limit. #1104 should widen visibility or add a helper rather than duplicate the rule. The model itself keeps the needed distinction (H-C-15).",
    "severity": "INFORMATIONAL",
    "sources": [
      "repo:crates/wesley-core/src/adapters/apollo/schema_roots.rs#L55-L80@e909533f881c777deea7a3e4e4f129080cdd75c8",
      "repo:crates/wesley-core/src/adapters/apollo/schema_roots.rs#L167-L187@e909533f881c777deea7a3e4e4f129080cdd75c8",
      "evidence/holmes/HOLMES.md (H-F-5)"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE",
      "REPORTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-6",
    "mechanism": "Root resolution never checks that a query root exists (October 2021 section 3.3.1: 'The query root operation type must be provided'), and the new test explicit_mutation_only_schema_omits_ordinary_query_object uses such a spec-invalid schema as a valid fixture.",
    "notes": "PRE_EXISTING. graphql-js builds such a schema and rejects it only at validation (assertValidSchema). The acceptance criteria concern which type serves which kind; schema validation is outside this PR. A later fix would edit this test's expectation.",
    "severity": "LOW",
    "sources": [
      "repo:crates/wesley-core/tests/explicit_schema_roots.rs#L106-L140@e909533f881c777deea7a3e4e4f129080cdd75c8",
      "evidence/holmes/HOLMES.md (H-F-1, probes P4, P5)",
      "evidence/watson/WATSON_FIRST.md (W-F-5)"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE",
      "REPORTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-7",
    "mechanism": "Root bindings are applied last-wins without validation: two schema definitions merge, one type bound to two kinds is listed under both, schema { query: A } plus extend schema { query: B } silently drops A, and extend schema { query: Other } on an implicit schema silently drops Query's fields. flyingrobots/wesley#1115 covers only the implicit mutation case.",
    "notes": "PRE_EXISTING; identical at base (Holmes base-vs-head probe diff). Holmes and Moriarty probed separately. Not made worse by this PR (H-C-13). Relevant to #1104, whose normalized SDL is built on this model: widen #1115 or file a validation issue. Decision check probe C4 adds an ordering case: extend schema { query: B } placed before schema { query: A } loses to A (last binding in document order wins).",
    "severity": "LOW",
    "sources": [
      "repo:crates/wesley-core/src/adapters/apollo/schema_roots.rs#L295-L319@e909533f881c777deea7a3e4e4f129080cdd75c8",
      "evidence/holmes/HOLMES.md (H-F-3, probes P6, P8)",
      "evidence/moriarty/MORIARTY.md (M-F-3, probes P6, P7, P9)"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-8",
    "mechanism": "compile_operation_artifact's schema_id (and so artifact_id) is a hash of the IR, which records no root bindings: schema { query: Query } beside type Mutation and the same types with implicit roots get the same schema_id, yet after this PR a mutation compiles against one and is refused by the other.",
    "notes": "Moriarty M-F-1 proposed INVESTIGATE. Ruling RU-2: FOLLOW_UP. Origin EXPOSED: the IR never recorded roots, so custom-named explicit roots already collided before this PR. The harmful trigger (a consumer that admits artifacts by schema_id alone) is a hypothesis; the only reader of schema_id in the repository is verify_registration_matches_artifact, which compares a descriptor with the artifact it came from (checker, repository-wide search). No acceptance criterion names schema_id. The maintainer should decide whether the #1110 principle extends to schema_id/registry hashes.",
    "severity": "MODERATE",
    "sources": [
      "evidence/moriarty/MORIARTY.md (M-A-4, M-F-1, probe P3)",
      "repo:crates/wesley-ir/src/ir.rs@e909533f881c777deea7a3e4e4f129080cdd75c8"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-9",
    "mechanism": "normalize_schema_sdl still drops the schema block, so after this PR the normalized SDL of schema { query: Query } beside type Mutation lists Mutation.doThing as an operation that the original does not have.",
    "notes": "PRE_EXISTING bug owned by #1035/#1104, EXPOSED for the default-name case by this PR. DISCLOSED: the #1110 decision makes #1104 and #1106 joint prerequisites of 0.4.0-alpha.3, so the release is held until both merge.",
    "severity": "MODERATE",
    "sources": [
      "evidence/moriarty/MORIARTY.md (M-A-5, M-F-2, probe P4)",
      "evidence/front_office/issue-1110.json"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-10",
    "mechanism": "No test covers the documented rule that an implicit default root may come from an object type extension alone: the mutant implicit-roots-ignore-extensions (drop the ObjectTypeExtension arm in implicit_root_types) survives cargo test -p wesley-core (228 passed, 0 failed).",
    "notes": "Suggested by Moriarty, run by the front office with scripts/run_mutant.py (outcome PASSED, i.e. the mutant survived). The rule is stated in the PR body and code comment. No acceptance criterion requires this specific test.",
    "severity": "LOW",
    "sources": [
      "evidence/front_office/mutants/implicit-roots-ignore-extensions.patch",
      "evidence/front_office/mutants/run-implicit-roots-ignore-extensions/result.json",
      "evidence/moriarty/MORIARTY.md (M-A-9)"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "INFERENCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-11",
    "mechanism": "Output changes outside the three named functions are not called out: the CLI schema operations command and the emitters (emit-codec derives the root types to skip from listed operations) stop treating an unbound Mutation or Subscription object in an explicitly rooted schema as a root.",
    "notes": "Accepted: this is the intended correction and the PR body's 'Observable change' covers catalog listing. An optional CHANGELOG mention is offered under R-3.",
    "severity": "INFORMATIONAL",
    "sources": [
      "evidence/holmes/HOLMES.md (H-F-4)",
      "evidence/watson/WATSON_FIRST.md (W-F-7)"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-12",
    "mechanism": "Housekeeping: the PR body ticks no follow-ups although #1115 was filed from this PR and is not linked; the first progress comment names extract_root_types_from_doc, now resolve_root_types; the draft body ends with 'Merged with a merge commit'.",
    "notes": "Accepted as housekeeping; the #1115 link is offered as optional under R-4.",
    "severity": "INFORMATIONAL",
    "sources": [
      "evidence/watson/WATSON_FIRST.md (W-F-6, W-F-8, W-F-9)",
      "evidence/front_office/pr-body.md",
      "evidence/front_office/pr-comments.json"
    ],
    "status": "CONFIRMED"
  }
]
```

## Rulings

```json
[
  {
    "finding": "F-2",
    "id": "RU-1",
    "ruling": "Moriarty read the README's 'add to or replace' as accurate; Holmes and Watson read it as wrong. Both are right about different things: it describes current behavior correctly, but the paragraph presents it under 'follow GraphQL's rules', and replacement of an existing implicit root is not how GraphQL's reference implementation builds the schema (graphql-js keeps the default-named type; the October 2021 section 3.3.2 validation list itself does not name rebinding). The finding is the conformance claim, not the behavior description."
  },
  {
    "finding": "F-8",
    "id": "RU-2",
    "ruling": "FOLLOW_UP rather than INVESTIGATE: the consequence chain relies on a hypothetical consumer, no acceptance criterion names schema_id, and the identity collision class predates this PR. Raised for the maintainer as a question about the reach of the #1110 principle. Checker: the only schema_id reader is verify_registration_matches_artifact. (sentence added with erratum E-6/E-7.)"
  },
  {
    "finding": "F-1",
    "id": "RU-3",
    "ruling": "Watson's W-F-1 drew on the front office's Prettier probe placed in evidence/front_office, so it is recorded as the same source, not corroboration."
  }
]
```

## Path to READY

```json
[
  "F-1",
  "F-2",
  "F-3",
  "F-4"
]
```

## Batched follow-ups

```json
[
  "F-5",
  "F-6",
  "F-7",
  "F-8",
  "F-9",
  "F-10"
]
```

## Probe triage

```json
[
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-1",
    "notes": "See evidence/watson/WATSON_REPAIRS.md Probe Triage for rationale. All MINIMIZE_THEN_PROMOTE destinations are PROPOSED and FOLLOW_UP scope; none is decision-critical. P-10 belongs in #1104.",
    "probes": "H1"
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-2",
    "notes": "See evidence/watson/WATSON_REPAIRS.md Probe Triage for rationale. All MINIMIZE_THEN_PROMOTE destinations are PROPOSED and FOLLOW_UP scope; none is decision-critical. P-10 belongs in #1104.",
    "probes": "H2, M2"
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-3",
    "notes": "See evidence/watson/WATSON_REPAIRS.md Probe Triage for rationale. All MINIMIZE_THEN_PROMOTE destinations are PROPOSED and FOLLOW_UP scope; none is decision-critical. P-10 belongs in #1104.",
    "probes": "H3, M8"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-4",
    "notes": "See evidence/watson/WATSON_REPAIRS.md Probe Triage for rationale. All MINIMIZE_THEN_PROMOTE destinations are PROPOSED and FOLLOW_UP scope; none is decision-critical. P-10 belongs in #1104.",
    "probes": "H4, M10"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-5",
    "notes": "See evidence/watson/WATSON_REPAIRS.md Probe Triage for rationale. All MINIMIZE_THEN_PROMOTE destinations are PROPOSED and FOLLOW_UP scope; none is decision-critical. P-10 belongs in #1104.",
    "probes": "H5"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-6",
    "notes": "See evidence/watson/WATSON_REPAIRS.md Probe Triage for rationale. All MINIMIZE_THEN_PROMOTE destinations are PROPOSED and FOLLOW_UP scope; none is decision-critical. P-10 belongs in #1104.",
    "probes": "H6, M6, H8, M7, M9, H10"
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-7",
    "notes": "See evidence/watson/WATSON_REPAIRS.md Probe Triage for rationale. All MINIMIZE_THEN_PROMOTE destinations are PROPOSED and FOLLOW_UP scope; none is decision-critical. P-10 belongs in #1104.",
    "probes": "H7"
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-8",
    "notes": "See evidence/watson/WATSON_REPAIRS.md Probe Triage for rationale. All MINIMIZE_THEN_PROMOTE destinations are PROPOSED and FOLLOW_UP scope; none is decision-critical. P-10 belongs in #1104.",
    "probes": "H9, M1"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-9",
    "notes": "See evidence/watson/WATSON_REPAIRS.md Probe Triage for rationale. All MINIMIZE_THEN_PROMOTE destinations are PROPOSED and FOLLOW_UP scope; none is decision-critical. P-10 belongs in #1104.",
    "probes": "M3"
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-10",
    "notes": "See evidence/watson/WATSON_REPAIRS.md Probe Triage for rationale. All MINIMIZE_THEN_PROMOTE destinations are PROPOSED and FOLLOW_UP scope; none is decision-critical. P-10 belongs in #1104.",
    "probes": "M4"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-11",
    "notes": "See evidence/watson/WATSON_REPAIRS.md Probe Triage for rationale. All MINIMIZE_THEN_PROMOTE destinations are PROPOSED and FOLLOW_UP scope; none is decision-critical. P-10 belongs in #1104.",
    "probes": "M5"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-12",
    "notes": "See evidence/watson/WATSON_REPAIRS.md Probe Triage for rationale. All MINIMIZE_THEN_PROMOTE destinations are PROPOSED and FOLLOW_UP scope; none is decision-critical. P-10 belongs in #1104.",
    "probes": "Holmes base-RED replay"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-13",
    "notes": "See evidence/watson/WATSON_REPAIRS.md Probe Triage for rationale. All MINIMIZE_THEN_PROMOTE destinations are PROPOSED and FOLLOW_UP scope; none is decision-critical. P-10 belongs in #1104.",
    "probes": "shared-target runs (faulty setup)"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-14",
    "notes": "See evidence/watson/WATSON_REPAIRS.md Probe Triage for rationale. All MINIMIZE_THEN_PROMOTE destinations are PROPOSED and FOLLOW_UP scope; none is decision-critical. P-10 belongs in #1104.",
    "probes": "front-office Prettier probe"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-15",
    "notes": "See evidence/watson/WATSON_REPAIRS.md Probe Triage for rationale. All MINIMIZE_THEN_PROMOTE destinations are PROPOSED and FOLLOW_UP scope; none is decision-critical. P-10 belongs in #1104.",
    "probes": "mutant implicit-roots-ignore-extensions"
  }
]
```

## Coverage matrix

```json
[]
```

## Notes

```json
"Standard tier. Holmes, Watson and Moriarty ran in fresh, concurrent subagent contexts. Stateful code review does not apply: root resolution is a pure function with no polling, saved evidence, readiness decisions or recovery commands. Setup problem: the shared CARGO_TARGET_DIR served a stale wesley-core build; Holmes and Moriarty repeated every relied-on run with private target directories and preserved the suspect runs. Repair Menu R-1..R-10 by Watson recall (same context continued) in evidence/watson/WATSON_REPAIRS.md; R-1..R-4 are THIS_CHANGE REQUIRED repairs for F-1..F-4; R-5..R-10 are batched follow-ups. Watson observation: the 'Schema root operation type <name> is not defined' path (selection_coordinates.rs:74) has no test; pre-existing coverage gap, recorded as P-7, not a finding against this PR. The mutant run used a target directory created fresh for that run (target-mutant); stderr shows 136 Compiling lines, including wesley-core from the patched fair copy. Decision check: fresh checker (FRESH_AGENT), evidence/checker/DECISION_CHECK.md; recommendation revise and recheck on wording only; errata E-1..E-6 apply its proposals. Checker probe C4 adds an ordering case to F-7/R-7: extend schema { query: B } placed before schema { query: A } loses to A. Checker recheck (same checker context, sequential self-check of its own proposals): HOLDS after the 'Not examined' line in the public findings was corrected. Formal review: GitHub refused the REQUEST_CHANGES review with HTTP 422 (the filing account is the PR author); the case comment was posted. The CI hygiene log was withheld from the evidence branch because it contains CI runner home paths; it is linked by its run URL instead."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
