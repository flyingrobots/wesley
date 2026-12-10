<!-- case-input-sha256: 779d0154c16d1e30a6e4daeea2315bef485c791468e87be2314646184fe7eb53 -->

# Case wesley-pr1104-r6

Decision: CHANGES_REQUIRED.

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
  "author_overlap": "The front office of this round (Claude, Opus 5.5) wrote none of the branch and did not edit the description. Earlier workers wrote every commit and the description. Investigators and the checker wrote none of it.",
  "authorized_actions": "Review: inspect, run bounded probes, save case files, report. The front office alone posts the case to the pull request and pushes the evidence branch baker-street/pr-1104.",
  "authorized_tools": "File reading and search, shell with git (read-only operations plus git worktree add --detach for fault trees), cargo, the built wesley binary.",
  "budget": "One round, the sixth of this series. The default round budget is 2; it is raised to 6 because no CRITICAL or HIGH finding was open after rounds 1 to 5, rounds 3, 4 and 5 ended without a decision (round 5 was stopped by a usage limit and issued nothing), and the user explicitly ordered one full standard round at this exact head. Each investigator: about 40 minutes and at most 5 deliberate faults.",
  "capabilities": "Fresh agent contexts: available. Separate git worktrees per investigator: available. Bounded local execution with cargo: available. Remote: GitHub CLI authenticated for the front office only.",
  "case_id": "wesley-pr1104-r6",
  "evidence_locations": {
    "case": "~/.local/state/baker-street/cases/wesley-pr1104-r6",
    "exhibits": "~/.local/state/baker-street/cases/wesley-pr1104-r6/exhibits",
    "subject_worktrees": "tree-holmes, tree-moriarty, tree-blind (clean, detached at the sealed head)",
    "testimony": "evidence/holmes/HOLMES.md, evidence/moriarty/MORIARTY.md, evidence/watson/WATSON_FIRST.md, evidence/watson/WATSON_REPAIRS.md, evidence/blind/BLIND_PASS.md"
  },
  "execution": "Per role headers in packets/header-{holmes,moriarty,watson,blind}.json: one subject worktree and one fault tree per building role, one build directory each, faults applied and reverted one at a time, the owner's shell command shape, no deletion except cargo clean.",
  "phase": "Round 6 draft case for the decision check.",
  "plain": true,
  "preferences": "No .bakerstreetrc at the subject root (git ls-files printed nothing); ordinary defaults and explicit header fields apply.",
  "prior_case": {
    "case_id": "wesley-pr1104-r4",
    "reviewed_head": "dc7610a0cbf7c7a71475cc33c865e15623bd9317"
  },
  "requested_decision": "Is this pull request ready to merge to main at the sealed head, as the resolution of flyingrobots/wesley#1035 under the decision recorded in flyingrobots/wesley#1110?",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/wesley/pull/1104",
  "round": 6,
  "round_budget": 6,
  "scope": "The diff of the range above (18 files): crates/wesley-core/src/adapters/apollo.rs, adapters/apollo/schema_roots.rs, adapters/apollo/schema_directive_spelling.rs, domain/normalized_schema_definition.rs, domain/normalized_literal.rs, domain/normalized_sdl.rs, domain/mod.rs; tests crates/wesley-core/tests/normalized_schema_roots.rs, normalized_schema_description.rs, normalized_schema_directive_arguments.rs, generated_contracts.rs, crates/wesley-bin/tests/cli/schema.rs; fixtures test/fixtures/normalized-sdl/schema-definition*; CHANGELOG.md, docs/architecture.md, docs/testing-standard.md, crates/wesley-core/README.md; and the contracts, callers and tests they touch, including the root model merged in pull request 1106. Excluded, each tracked elsewhere: validation of invalid root bindings (issue 1115); recording roots in the IR and registry hash (issue 1121); the canonicalization conformance suite (issue 1119); descriptions and directive arguments below the schema level (issue 1133); lowering accepting grammar-invalid schema definitions (issue 1128); the order of differently named directives as identity (issue 1129); the spelling of an empty object at the schema level has no test (issue 1139); lowering has no depth bound on nested directive literals (issue 1140); enum literal against string in the IR and registry hash (issue 1134); a type with no fields (issue 1135); lowering keeping the last value of a repeated argument on an undeclared directive (issue 1138); release work. Excluded by the repository owner's standing rule: numeric literal semantics. How a number is parsed, compared or spelled belongs to the Bunny project (flyingrobots/bunny#520, #521); this pull request reuses the number path normalized SDL already had and must not define one. Number behavior in the new schema output is tracked in flyingrobots/wesley#1137. Report what you observe about numbers, but a finding whose only repair is to define a number's spelling or comparison is a follow-up for that issue, unless this pull request changed number behavior at a site that existed before it.",
  "sealed_basis": {
    "base": "713a6cd0eee2cf7679d3d77de7baad80008f1822",
    "dirty_inputs": "NONE",
    "head": "9990ec6c9652274682640b3d2498df6e3b1ba11a",
    "merge_base": "713a6cd0eee2cf7679d3d77de7baad80008f1822",
    "pr_body_sha256": "5dde751066cf866d80ce710b714936ba346f0d9520d59158afc48f89dafb8550 for the description without its trailing newline; exhibits/pr-body.md is that text plus one trailing newline (15,578 bytes), sha256 b797a413ae004ca1f9e19884ea2d63a9946d4641a90f50dfabd493dd0f71e092",
    "range": "713a6cd0eee2cf7679d3d77de7baad80008f1822..9990ec6c9652274682640b3d2498df6e3b1ba11a",
    "repository": "github.com/flyingrobots/wesley",
    "retrieved": "2026-12-10T09:00Z (head, description hash and CI re-verified by the front office)",
    "toolchain": "rustc 1.100.1, macOS Darwin 25.6.0"
  },
  "separation": "Each initial investigator runs in a fresh agent context with its own worktrees and write directory, started concurrently, and is not given the others' output or the front office's diagnosis. Separation is by instruction and directory, not enforced by the host. Do not read any directory under ~/.local/state/baker-street/cases other than the paths this header names for you; in particular never read wesley-pr1104-r4, wesley-pr1104-r5, or another role's evidence directory or trees.",
  "target": "Pull request flyingrobots/wesley#1104, 'fix(core): preserve GraphQL operation root bindings in normalized SDL', branch fix/1035-normalize-operation-roots",
  "tier": "standard",
  "tier_reason": "Behavior change to a public canonical output and its digests.",
  "timestamp": "2026-12-10T10:00Z",
  "write_directory": "~/.local/state/baker-street/cases/wesley-pr1104-r6"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 0
- LOW: 7
- INFORMATIONAL: 3
- UNKNOWN: 1

## Why READY is withheld

```json
[
  "F-1",
  "F-6"
]
```

## Findings

```json
[
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "REQUIRED_REPAIR",
    "id": "F-1",
    "mechanism": "CHANGELOG.md line 79: the sentence 'They also fail, with a lowering error in the `directive` area, ...' follows a sentence whose subject is 'The other commands (`schema lower`, `schema hash`, `schema operations`, `emit`)', so it states that those commands refuse repeated directive argument names, repeated object field names and nesting past 64 levels. They do not: the same paragraph later says lowering keeps the last value and has no 64-level bound, and Holmes and Moriarty observed the normalizer, not lowering, refusing. Impact: a consumer reading the release notes for these commands (audience 3) would rely on `schema lower`/`schema hash`/`emit` to refuse repeats they accept; the paragraph contradicts itself. Violates acceptance criterion 5 (documentation claims match the code).",
    "notes": "Origin INTRODUCED (commit 9990ec6c rewrote the paragraph). Undisclosed. Front office read the line. Watson agrees in recall (W-R-3). Repair: replace 'They also fail,' with '`normalize_schema_sdl` and `wesley normalize-sdl` also fail,'. Inside the decided scope (wording).",
    "severity": "LOW",
    "sources": [
      "evidence/watson/WATSON_FIRST.md#W-F-1",
      "repo:CHANGELOG.md#L79@9990ec6c9652274682640b3d2498df6e3b1ba11a"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-2",
    "mechanism": "The description's #1110 table (Table 2) names no test for the #1104/#1106 joint regression coverage; the coverage exists in crates/wesley-core/tests/generated_contracts.rs (rooted schema family) and Holmes found acceptance criterion 4 met.",
    "notes": "No audience takes a wrong action: the coverage exists. PR_BODY follow-up.",
    "severity": "LOW",
    "sources": [
      "evidence/watson/WATSON_FIRST.md#W-F-2",
      "evidence/holmes/HOLMES.md"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-3",
    "mechanism": "Watson: the owner's acceptance of the wider digest scope (schema-level directives, descriptions, @wes_package composition files) is not shown in the exhibit, yet CHANGELOG.md line 72 credits it to the #1110 decision.",
    "notes": "Withdrawn (erratum E-1) on the basis of coordinator ruling (ii): the digest change for schemas with schema-level directives or descriptions follows from the #1110 contract row 'no silent information loss'. The CHANGELOG disclosure of which digests change was checked by Holmes and Watson and is accurate. Watson agrees in recall.",
    "severity": "UNKNOWN",
    "sources": [
      "evidence/watson/WATSON_FIRST.md#W-F-3",
      "exhibits/issue-1110.md",
      "exhibits/prior-findings.md#coordinator-rulings"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "mechanism": "No test covers the documented acceptance of a brace-less `schema @d` when `extend schema` binds a root (schema_roots.rs lines 163-169); Holmes's fault 1 broke it and every wesley-core test passed; his probe caught it. Code correct at head.",
    "notes": "Test gap; behavior correct. TEST follow-up.",
    "severity": "LOW",
    "sources": [
      "evidence/holmes/HOLMES.md#H-F-1",
      "repo:crates/wesley-core/src/adapters/apollo/schema_roots.rs#L163-L169@9990ec6c9652274682640b3d2498df6e3b1ba11a"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-5",
    "mechanism": "No test pins that a control character in the schema description forces the quoted form (normalized_schema_definition.rs lines 140-145); Holmes's fault 2 survived and wrote a raw U+0007, which GraphQL forbids in source text but apollo-parser reads back. Code correct at head.",
    "notes": "Test gap; behavior correct. TEST follow-up.",
    "severity": "LOW",
    "sources": [
      "evidence/holmes/HOLMES.md#H-F-2",
      "repo:crates/wesley-core/src/domain/normalized_schema_definition.rs#L140-L145@9990ec6c9652274682640b3d2498df6e3b1ba11a"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "disposition": "REQUIRED_REPAIR",
    "id": "F-6",
    "mechanism": "No distinctness test compares a schema with an empty description against the same schema with none. Holmes's fault 3 (empty-schema-description-dropped: treat \"\" as no description) survived the three maintained targets run (normalized_schema_description 6/6, generated_contracts 9/9, normalized_schema_roots); his probe p03 failed. Yet the tests claim to show read-back for every listed description, and \"\" is in their own list: normalized_schema_description.rs lines 81-85 ('this also shows the description reads back unchanged'), generated_contracts.rs lines 368-370, and the description's Table 2 row (exhibits/pr-body.md line 46). Those claims are REFUTED for \"\". Impact: (a) acceptance criterion 5 (test and documentation claims match the code) and criterion 2 as the pull request presents its evidence; (b) the owner, deciding on criterion 2, would take the description read-back row as tested for every listed value. Severity LOW: the code keeps the distinction at head (Moriarty).",
    "notes": "Disposition changed from the draft's FOLLOW_UP by erratum E-2, on the decision check (Watson proposed the same). Repair W-R-2 (TEST, THIS_CHANGE): add a test that an empty schema description and no description have distinct normal forms and each is a fixed point; show it red against evidence/holmes/faults/empty-schema-description-dropped.patch in a fault tree. Inside the decided scope (schema-level description, no silent loss).",
    "severity": "LOW",
    "sources": [
      "evidence/holmes/HOLMES.md#H-F-3",
      "evidence/holmes/faults/fault-3-result.md",
      "evidence/moriarty/MORIARTY.md",
      "evidence/checker/DECISION_CHECK.md#f-6",
      "repo:crates/wesley-core/tests/normalized_schema_description.rs#L79-L97@9990ec6c9652274682640b3d2498df6e3b1ba11a",
      "repo:crates/wesley-core/tests/generated_contracts.rs#L368-L370@9990ec6c9652274682640b3d2498df6e3b1ba11a"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-7",
    "mechanism": "docs/architecture.md line 71 says implicit defaults are the types the document 'declares'; the code also counts types that appear only through `extend type`.",
    "notes": "No identified adverse consequence. DOC follow-up.",
    "severity": "INFORMATIONAL",
    "sources": [
      "evidence/holmes/HOLMES.md#H-F-4",
      "repo:docs/architecture.md#L71@9990ec6c9652274682640b3d2498df6e3b1ba11a"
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
    "mechanism": "No test of this pull request's normalizer uses a root type that exists only through `extend type`; Moriarty's fault removing the extension clause (schema_roots.rs line 247) passed every suite the PR added and was caught only by the #1106 root-resolution test and his probe.",
    "notes": "Test gap in the PR's suites; the repository suite as a whole caught the fault. TEST follow-up. One related fault BLOCKED (cargo registry files vanished mid-run).",
    "severity": "LOW",
    "sources": [
      "evidence/moriarty/MORIARTY.md#M-F-1",
      "repo:crates/wesley-core/src/adapters/apollo/schema_roots.rs#L247@9990ec6c9652274682640b3d2498df6e3b1ba11a"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-9",
    "mechanism": "The hand-written root tests do not cover `extend schema` bindings in a document with no `schema` definition; only the generated 343-document family catches that fault.",
    "notes": "Accepted: the maintained generated family test detects the fault.",
    "severity": "INFORMATIONAL",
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
    "id": "F-10",
    "mechanism": "No committed test puts a Boolean or a string needing escapes into a schema-level directive argument (the 22-value table, normalized_schema_directive_arguments.rs lines 19-42). Two blind-pass faults in schema_directive_spelling.rs lines 121-144 (strings unescaped; every Boolean written as true) passed every wesley-core and wesley-bin test. Probes D and J show the code correct at head.",
    "notes": "Disputed disposition, as F-6: Watson's recall proposes REQUIRED_REPAIR (W-R-1); front office drafts FOLLOW_UP. Left for the decision check.",
    "severity": "LOW",
    "sources": [
      "evidence/blind/BLIND_PASS.md#H-F-1",
      "repo:crates/wesley-core/tests/normalized_schema_directive_arguments.rs#L19-L42@9990ec6c9652274682640b3d2498df6e3b1ba11a"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-11",
    "mechanism": "test/fixtures/operation-artifacts/rename_symbol.graphql, an operation-only document, normalizes to empty text that then fails to normalize; the description's 'operation documents' parenthetical among the 11 refused files is loose, though the count holds.",
    "notes": "For a document with no type-system definitions the #1110 fixed-point row does not hold (empty text does not normalize again). Origin PRE_EXISTING by inference only (base not built). The input is not a schema and no semantic distinction is erased, so it does not prevent this scoped decision. To be filed as an issue under AGENTS.md (erratum E-3).",
    "severity": "INFORMATIONAL",
    "sources": [
      "evidence/blind/BLIND_PASS.md#H-F-2"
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
    "result": "Float literals that round alike share a normal form: out of scope by the owner's rule that Bunny owns numeric semantics; tracked in flyingrobots/wesley#1137. No investigator raised a number finding this round.",
    "source": "exhibits/prior-findings.md"
  },
  {
    "id": "Coordinator ruling (ii)",
    "result": "The digest change for schemas with schema-level directives or descriptions follows from the #1110 contract row 'no silent information loss'. Applied to F-3.",
    "source": "exhibits/prior-findings.md"
  },
  {
    "id": "F-6 and F-10 dispositions (superseded draft ruling)",
    "result": "The draft made both FOLLOW_UP. Superseded for F-6 by the ruling below.",
    "source": "evidence/watson/WATSON_REPAIRS.md"
  },
  {
    "id": "F-6 and F-10 dispositions (current)",
    "result": "Adopting the decision check. F-10 stays FOLLOW_UP: its witness test states its scope exactly (22 values), and criterion 2 requires an executing test per row, not coverage of every literal kind; mutant survival alone does not meet the adverse-consequence rule. F-6 becomes REQUIRED_REPAIR: the tests and the description claim read-back for every listed description, \"\" is listed, and a fault merging \"\" with no description passes them, so a stated claim is refuted (criterion 5) and the owner would be misled on criterion 2. Watson argued REQUIRED_REPAIR for both; his reading for F-10 would widen criterion 2.",
    "source": "evidence/checker/DECISION_CHECK.md"
  },
  {
    "id": "Prior findings carried from rounds 1-3",
    "result": "Holmes checked each anew at the sealed head and reports every round-3 repair holding.",
    "source": "evidence/holmes/HOLMES.md"
  }
]
```

## Path to READY

```json
[
  "F-1",
  "F-6"
]
```

## Batched follow-ups

```json
[
  "F-2",
  "F-4",
  "F-5",
  "F-7",
  "F-8",
  "F-10",
  "F-11"
]
```

## Probe triage

```json
[
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "Watson probe triage (17 entries)",
    "notes": "PROPOSED, not validated. Probes catching surviving mutants (F-4, F-5, F-6, F-8, F-10) minimize to maintained tests; conformance sweeps to flyingrobots/wesley#1119 (RETAIN_IN_SPECIALIZED_SUITE); number, order, README and failed-setup probes ARCHIVE. Full list in evidence/watson/WATSON_REPAIRS.md."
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
    "area": "Round 1-3 repairs at this head",
    "result": "EXECUTED by Holmes; held",
    "source": "HOLMES.md"
  },
  {
    "area": "Deliberate faults",
    "result": "Holmes 5 (2 killed, 3 survived: F-4, F-5, F-6); Moriarty 3 killed, 1 blocked, 1 did not compile; blind pass 5 (3 killed, 2 survived: F-10)",
    "source": "role reports"
  },
  {
    "area": "Base-commit digest differential",
    "result": "NOT REPRODUCED this round; reported by the author",
    "source": "all role reports"
  },
  {
    "area": "cargo xtask preflight, clippy, release profile",
    "result": "NOT RUN by investigators; CI at the sealed head passed every job (Rust product preflight, MSRV, Windows, fuzz smoke, CodeQL, hygiene), observed by the front office",
    "source": "gh pr checks 1104"
  },
  {
    "area": "Environment",
    "result": "Shared cargo registry lost chacha20 0.10.2 and rand_core 0.10.1 sources mid-run (Moriarty); one Holmes cargo run downloaded 13 crates at locked versions",
    "source": "MORIARTY.md, HOLMES.md"
  }
]
```

## Notes

```json
"Round 5 (wesley-pr1104-r5) issued nothing and is not a prior verdict."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
