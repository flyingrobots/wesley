<!-- case-input-sha256: bf8b5fdcab4caa412860505b7c243f419c99f52dd2f49acbbb00a9f457d1978e -->

# Case wesley-pr1104-r7

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue 1035 acceptance: normalizing a schema with an explicit custom query root and a mutation root added by an extension preserves both bindings when re-lowered or when operations are listed; a second normalization is byte-identical; an implicit-root schema is included as a control; the effect on normalized hash evidence is documented.",
    "Issue 1110 decision contract (see exhibits/issue-1110.md, first comment): every row of its invariant table is established and tested by a test that executes code. Non-negotiable principle: canonicalization must never erase a semantic distinction.",
    "The digest compatibility change is disclosed in CHANGELOG.md.",
    "Root resolution from pull request 1106 (issue 1040) and normalization hold together: joint regression coverage.",
    "Repository rules in AGENTS.md, docs/rust-standard.md and docs/testing-standard.md: tests execute code, never search documentation or source text; documentation claims match the code.",
    "Schema-level directive arguments: a repeated argument name or object field name is refused, not silently resolved; nesting of a literal is bounded and refused with an error past the bound; the order of directives and arguments in the output is pinned by a test."
  ],
  "actual_separation": "Holmes, Moriarty, Watson (first reading) and the blind pass ran concurrently in fresh agent contexts with separate worktrees and write directories; separation by instruction, not host-enforced. Watson's recall continued his own context. The checker runs in a fresh context.",
  "audience": [
    "the repository owner, who decides the public digest contract and merges",
    "maintainers of wesley-core",
    "consumers who store normalized-SDL digests or read normalized SDL"
  ],
  "author_overlap": "The front office of this round (Claude, Opus 5.5) wrote the two newest commits (7671f931, 05f574c0) and the latest edit to the description. Earlier workers wrote every other commit. Investigators and the checker wrote none of it.",
  "authorized_actions": "Review: inspect, run bounded probes, save case files, report. The front office alone posts the case to the pull request and pushes the evidence branch baker-street/pr-1104.",
  "authorized_tools": "File reading and search, shell with git (read-only operations plus git worktree add --detach for fault trees), cargo, the built wesley binary.",
  "budget": "One round, the seventh of this series. The default round budget is 2; it is raised to 7 because no CRITICAL or HIGH finding was open after round 6 and the coordinator explicitly ordered one full standard round at this exact head. Each investigator: about 40 minutes and at most 5 deliberate faults.",
  "capabilities": "Fresh agent contexts: available. Separate git worktrees per investigator: available. Bounded local execution with cargo: available. Remote: GitHub CLI authenticated for the front office only.",
  "case_id": "wesley-pr1104-r7",
  "evidence_locations": {
    "case": "~/.local/state/baker-street/cases/wesley-pr1104-r7",
    "exhibits": "~/.local/state/baker-street/cases/wesley-pr1104-r7/exhibits",
    "subject_worktrees": "tree-holmes, tree-moriarty, tree-blind (detached at the sealed head)",
    "testimony": "evidence/holmes/HOLMES.md, evidence/moriarty/MORIARTY.md, evidence/watson/WATSON_FIRST.md, evidence/watson/WATSON_REPAIRS.md, evidence/blind/BLIND_PASS.md"
  },
  "execution": "Per role headers in packets/header-{holmes,moriarty,watson,blind}.json: one subject worktree and one fault tree per building role, one build directory each, faults applied and reverted one at a time, the owner's shell command shape, no deletion except cargo clean.",
  "phase": "Round 7 draft case for the decision check.",
  "plain": true,
  "preferences": "No .bakerstreetrc at the subject root; ordinary defaults and explicit header fields apply.",
  "prior_case": {
    "case_id": "wesley-pr1104-r6",
    "reviewed_head": "9990ec6c9652274682640b3d2498df6e3b1ba11a"
  },
  "requested_decision": "Is this pull request ready to merge to main at the sealed head, as the resolution of flyingrobots/wesley#1035 under the decision recorded in flyingrobots/wesley#1110?",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/wesley/pull/1104",
  "round": 7,
  "round_budget": 7,
  "scope": "The diff of the range above (18 files; the two newest commits, 7671f931 and 05f574c0, change only crates/wesley-core/tests/normalized_schema_description.rs and CHANGELOG.md): crates/wesley-core/src/adapters/apollo.rs, adapters/apollo/schema_roots.rs, adapters/apollo/schema_directive_spelling.rs, domain/normalized_schema_definition.rs, domain/normalized_literal.rs, domain/normalized_sdl.rs, domain/mod.rs; tests crates/wesley-core/tests/normalized_schema_roots.rs, normalized_schema_description.rs, normalized_schema_directive_arguments.rs, generated_contracts.rs, crates/wesley-bin/tests/cli/schema.rs; fixtures test/fixtures/normalized-sdl/schema-definition*; CHANGELOG.md, docs/architecture.md, docs/testing-standard.md, crates/wesley-core/README.md; and the contracts, callers and tests they touch, including the root model merged in pull request 1106. Excluded, each tracked elsewhere: validation of invalid root bindings (issue 1115); recording roots in the IR and registry hash (issue 1121); the canonicalization conformance suite (issue 1119); descriptions and directive arguments below the schema level (issue 1133); lowering accepting grammar-invalid schema definitions (issue 1128); the order of differently named directives as identity (issue 1129); the spelling of an empty object at the schema level has no test (issue 1139); lowering has no depth bound on nested directive literals (issue 1140); enum literal against string in the IR and registry hash (issue 1134); a type with no fields (issue 1135); lowering keeping the last value of a repeated argument on an undeclared directive (issue 1138); an operation-only document normalizing to text that does not normalize again (issue 1141); release work. Excluded by the repository owner's standing rule: numeric literal semantics. How a number is parsed, compared or spelled belongs to the Bunny project (flyingrobots/bunny#520, #521); this pull request reuses the number path normalized SDL already had and must not define one. Number behavior in the new schema output is tracked in flyingrobots/wesley#1137. Report what you observe about numbers, but a finding whose only repair is to define a number's spelling or comparison is a follow-up for that issue, unless this pull request changed number behavior at a site that existed before it.",
  "sealed_basis": {
    "base": "713a6cd0eee2cf7679d3d77de7baad80008f1822",
    "dirty_inputs": "NONE",
    "head": "05f574c0e53d8d68bc42e6d016e943fa1cce66b7",
    "merge_base": "713a6cd0eee2cf7679d3d77de7baad80008f1822",
    "pr_body_sha256": "exhibits/pr-body.md is the description as edited by the front office on 2026-12-10 after the push, plus one trailing newline; its digest is in the case manifest",
    "range": "713a6cd0eee2cf7679d3d77de7baad80008f1822..05f574c0e53d8d68bc42e6d016e943fa1cce66b7",
    "repository": "github.com/flyingrobots/wesley",
    "retrieved": "2026-12-10 (head pushed and description edited by this round's front office)",
    "toolchain": "rustc 1.100.1, macOS Darwin 25.6.0"
  },
  "separation": "Each initial investigator runs in a fresh agent context with its own worktrees and write directory, started concurrently, and is not given the others' output or the front office's diagnosis. Separation is by instruction and directory, not enforced by the host. Do not read any directory under ~/.local/state/baker-street/cases other than the paths this header names for you; in particular never read another role's evidence directory or trees, and never read wesley-pr1104-r4 or r5.",
  "target": "Pull request flyingrobots/wesley#1104, 'fix(core): preserve GraphQL operation root bindings in normalized SDL', branch fix/1035-normalize-operation-roots",
  "tier": "standard",
  "tier_reason": "Behavior change to a public canonical output and its digests.",
  "timestamp": "2026-12-10T08:40Z",
  "write_directory": "~/.local/state/baker-street/cases/wesley-pr1104-r7"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 0
- LOW: 4
- INFORMATIONAL: 4
- UNKNOWN: 0

## Why READY is withheld

```json
[]
```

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

## Rulings

```json
[
  {
    "id": "Coordinator ruling (i)",
    "result": "Float literals that round alike share a normal form: out of scope; Bunny owns numeric semantics; flyingrobots/wesley#1137. No investigator raised a number finding; Holmes and the blind pass confirmed the documented spellings 1e2 -> 100.0 and -0 -> 0.",
    "source": "exhibits/prior-findings.md"
  },
  {
    "id": "Coordinator ruling (ii)",
    "result": "The digest change for schemas with schema-level directives or a description follows from the #1110 row 'no silent information loss'. Applied to F-2.",
    "source": "exhibits/prior-findings.md"
  },
  {
    "id": "Coordinator ruling (iii)",
    "result": "Round 6 found no product-code defect; the two repair commits are the only change since. Consistent with this round: no investigator found a product-code defect at the sealed head.",
    "source": "exhibits/prior-findings.md"
  },
  {
    "id": "Round 6 required repairs",
    "result": "r6 F-1 repaired (Holmes, SOURCE). r6 F-6 repaired (Holmes, EXECUTED: the byte-identical round 6 patch fails only the new test, at line 111).",
    "source": "evidence/holmes/HOLMES.md"
  }
]
```

## Path to READY

```json
[]
```

## Batched follow-ups

```json
[
  "F-1",
  "F-3",
  "F-4",
  "F-5",
  "F-6",
  "F-7"
]
```

## Probe triage

```json
[
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "Watson probe triage W-P-1 to W-P-10",
    "notes": "PROPOSED, not validated; all FOLLOW_UP scope. Probes behind surviving faults (F-4, F-5, F-6, F-7) minimize to maintained tests, each to be calibrated against its named fault; others ARCHIVE or go to flyingrobots/wesley#1119. Full list in evidence/watson/WATSON_REPAIRS.md. Repair Menu W-R-1 to W-R-6 (four TEST, two PR_BODY), all FOLLOW_UP."
  }
]
```

## Coverage matrix

```json
[
  {
    "area": "Stateful code review",
    "result": "N/A: no polling, retries, saved evidence, identity or readiness decisions, or recovery commands in the change.",
    "source": "front office reading of the diff"
  },
  {
    "area": "#1035 acceptance and every #1110 row",
    "result": "EXECUTED by Holmes and the blind pass; held",
    "source": "HOLMES.md, BLIND_PASS.md"
  },
  {
    "area": "Round 6 repairs at this head",
    "result": "EXECUTED (F-6) and SOURCE (F-1) by Holmes; held",
    "source": "HOLMES.md"
  },
  {
    "area": "Deliberate faults",
    "result": "Holmes 4 (3 caught, 1 survived: F-6); Moriarty 2 run (both survived: F-4, F-5), 1 written and not run; blind pass 5 (5 caught, one only by the #1040 test: F-7)",
    "source": "role reports"
  },
  {
    "area": "Base-commit digest differential",
    "result": "NOT_ATTEMPTED this round; the author's 46-file result is REPORTED",
    "source": "all role reports"
  },
  {
    "area": "cargo xtask preflight",
    "result": "Not run by investigators (Holmes ran workspace tests, fmt and clippy). The front office ran cargo xtask preflight and legacy-preflight at the sealed head before pushing, both exit 0; CI passed every job at the sealed head",
    "source": "front office; gh pr checks 1104"
  }
]
```

## Notes

```json
"Decision statement: READY at `05f574c0e53d8d68bc42e6d016e943fa1cce66b7`, as the resolution of flyingrobots/wesley#1035 under the decision in flyingrobots/wesley#1110, within the examined scope. No CRITICAL, HIGH or MODERATE finding; no required repair; no open investigation. Round 6's two required repairs (r6 F-1, r6 F-6) hold at this head. Follow-ups, none blocking: F-1, F-3 (PR description), F-4, F-5, F-6, F-7 (tests; F-6 first). Coverage limits: `cargo xtask preflight` as a whole and CI are REPORTED by the front office, not run by an investigator; the 46-file base-against-head digest differential was not re-run and is REPORTED; probes and faults cover finite inputs with apollo-parser 0.8.7; the scope exclusions in the header stand (#1115, #1121, #1119, #1133, #1128, #1129, #1139, #1140, #1134, #1135, #1138, #1141, and numbers under #1137). The owner's question on #1110 about the wider digest scope is answered by coordinator ruling (ii), but not yet on the issue. This decision does not replace the owner's merge authorization. Other notes: Round 5 issued nothing and is not a prior verdict. The front office wrote the two repair commits and the latest description edit (author overlap disclosed in the header)."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
