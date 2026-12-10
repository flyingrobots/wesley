# Decision check: bs-wesley-pr1106-r1

- Case: `bs-wesley-pr1106-r1`, round 1, review basis FULL. Phase: decision check.
- Target: flyingrobots/wesley PR #1106, `4a9b8a91c79142d504bec45305dccf5e326c4072..e909533f881c777deea7a3e4e4f129080cdd75c8`.
- Written: 2026-12-10 (UTC). Plain voice.
- Reviewer basis: FRESH_AGENT. A new subagent context with no prior exposure to this case. I did not write the PR, any testimony, the case record or any repair.
- Draft decision checked: `case.json` (decision `CHANGES_REQUIRED`, `path_to_ready` F-1, F-2, F-3, F-4) and `case/CASE_FILE.md` at case input `9b72a1e4…1ab1`.

## What I read, ran and could not inspect

Read: the checker packet; `case.json`; `case/CASE_FILE.md`; `HOLMES.md`, `WATSON_FIRST.md`, `WATSON_REPAIRS.md` and `MORIARTY.md`; front-office `pr-body.md`, `pr-checks-0248.txt`, `issue-1040.json`, `issue-1110.json` (with the decision comment), `issue-1115.json`, `prettier/COMMANDS.md`, `prettier/prettier.diff`, the hygiene log (Prettier lines), and the mutant record, patch, `result.json`, `stdout.txt` and `stderr.txt`. I also read the Holmes artifacts `base-tests.txt`, `head-preflight.txt`, `probe-head.norm` and `probe-base.norm`, and Moriarty's `core-tests.out`.

Source at head (`git show e909533f:…`):

- `schema_roots.rs` in full, and the base..head diff of the four changed files;
- `operation_artifact.rs` L1-L200;
- `wesley-ir/src/ir.rs` (the `WesleyIR` struct);
- the `wesley-bin/src/emit.rs` subcommands;
- `git grep` for `schema_id`/`schemaId` and for `list_schema_operations_sdl` over the whole tree;
- the module declaration and `normalize_schema_sdl` location in `adapters/apollo.rs`.

Fetched, with copies in `evidence/checker/spec/`:

- the GraphQL October 2021 specification page (`october2021.html`, SHA-256 `4f556e7b…0ad1`; text extract `october2021.txt`), from which I read §3.3, §3.3.1 and §3.3.2 in full;
- graphql-js v16.9.0 `UniqueOperationTypesRule.ts` (`9c7a66c9…3148`), `buildASTSchema.ts` (`39dcf575…4aff`) and `specifiedRules.ts` (`d9f2057f…f39f`).

Ran (EXECUTED, in this case):

| Run | Where | Artifact | Result |
| --- | --- | --- | --- |
| `gh pr checks 1106`; `gh run list --commit 4a9b8a91…` (read-only) | `~/git/wesley` | `ci-state-checker.txt` (`db16aed7…de27c`) | At head `e909533f` (unchanged, PR still draft): "Repository hygiene preflight" fail; every other check passes, including "Rust product preflight" and "Analyze (rust)", which were pending in the front-office snapshot. On main at `4a9b8a91`: "Repository Hygiene - Preflight" success. |
| `cargo test --locked -p wesley-core --test checker_probe -- --nocapture --test-threads=1` | new detached worktree `tree-checker` at `e909533f` (confirmed by `git rev-parse`, `probe-rev.txt`); `CARGO_TARGET_DIR=<case>/target-checker`, created fresh | `checker_probe.rs` (`fa26422e…2fa5`), `probe.out` (`92488731…84c3`), `probe.err` (136 `Compiling` lines, including `wesley-core` from `tree-checker`), `probe.exit` (0) | C1 to C4 below. The probe prints and asserts nothing. I moved it back out of the worktree afterwards (`checker_probe.used.rs`), so the worktree is clean. |

Probe observations (head):

- C1: implicit schema; `extend schema { mutation: Other }` placed before `type Mutation`. Listing gives `[(Query, Query, ping), (Mutation, Other, otherThing)]`. Compiling `doThing` fails with the old late error `Schema root operation 'doThing' not found for Mutation`. The binding replaces the default even though `type Mutation` comes later in the document.
- C2: implicit schema; `type Query` plus `extend type Mutation { createThing }` only. Listing includes `(Mutation, Mutation, createThing)`, and the mutation compiles.
- C3: `schema { mutation: M }` beside `type Query`. The shorthand `{ ping }` fails with `Schema does not define a query root operation type`.
- C4: `extend schema { query: B }` placed before `schema { query: A }`. Listing gives `(Query, A, a)`, so of several bindings the last in document order wins.

Execution controls: separate worktree only; network on; no credentials read; no sandbox. The probes are pure library calls.

Could not inspect or did not do:

- graphql-js `extendSchemaImpl.ts`. The claim that its operation types from extensions are assigned before `buildASTSchema` overrides them is from memory. The override loop itself is SOURCE.
- Graphql-js behavior was not executed.
- I did not re-run the mutant or Holmes's preflight.
- I did not validate any proposed test against a mutant.
- No sampling of SUPPORTED claims: cross-examination was not assigned.

Already known: nothing about this repository before this case.

## Per-ID results

### Required repairs (adverse-consequence rule checked from evidence)

| ID | Result | Evidence and reasoning |
| --- | --- | --- |
| F-1 (MODERATE, REQUIRED) | HOLDS | The hygiene log (L510-L519) shows Prettier rejecting `crates/wesley-core/README.md`, and `prettier.diff` shows Table 1's second column narrowed by two characters. My `gh` query confirms that the check still fails at the unchanged head and passes on main at `4a9b8a91`. Clause (a): acceptance criterion "Nothing on the default branch breaks (lint)". |
| F-2 (LOW, REQUIRED) | HOLDS, with an erratum to its mechanism (E-C-1) | README L52 opens with "Root operation types follow GraphQL's rules" and then states "add to or replace them". Wesley's resolution here does not match GraphQL. Graphql-js `buildASTSchema` (SOURCE) has no `schema` definition, so it assigns the type named `Mutation` after extensions, and the default wins. Wesley lets the binding win (C1, Holmes P10). Clause (a), "Docs match the behavior": the conformance sentence is a behavior claim, and it is false. The mechanism's citation is overstated: §3.3.2's validation list has only two rules ("The Schema must already be defined"; non-repeatable directives), and `UniqueOperationTypesRule` does not fire on this single-document implicit shape, because `context.getSchema()` is undefined in `assertValidSDL` and there is only one binding node. The finding survives the correction. |
| F-3 (LOW, REQUIRED) | HOLDS | CHANGELOG L70 names only mutation and subscription. C3 and the test at L106-L140 show that a shorthand query fails at head. At base, `RootTypes::default()` set `query: "Query"` regardless of the schema definition (base..head diff), so that query worked before. "Add to" omits replace (C1), and "defines" omits extension-only types (C2). Clause (a) CHANGELOG criterion; clause (b) upgrading user. |
| F-4 (LOW, REQUIRED) | HOLDS (narrowly) | The PR body ("For #1104") says "needs no `schema` block … exactly when" and gives a root-only test. The #1110 decision row "Schema extensions, schema-level directives and descriptions: No silent information loss" contradicts it, and the IR does carry `schema_directives` (`ir.rs`). The PR body names itself as the #1104 handoff, so clause (b) applies. The #1110 contract obliges #1104 to test the directives row, so a careful author would catch it. LOW is right, and REQUIRED is supportable because the fix is PR-body text only. FOLLOW_UP would also have been defensible (Watson says so too). This does not change the decision, because F-1 alone requires CHANGES_REQUIRED. |

### Material reassurances

| Reassurance | Result | Evidence |
| --- | --- | --- |
| The fix satisfies #1040's acceptance criteria and risks | HOLDS | Eight tests at head (Holmes `head-tests.txt` 8/8); Holmes P1 covers the issue's literal shape (`schema { query: Query }` + `type Mutation`) on all three entry points and shows the base listing `Mutation.createThing` and compiling it. The issue also asks to "retain the existing custom-root tests": the range edits no existing test (diff stat: one new test file). |
| Root resolution follows spec §3.3.1/§3.3.2 for which type serves which kind | HOLDS within that scope. It does not hold as general conformance, and the case already says so (F-6, F-7). | With a `schema` definition, only bound kinds have roots (§3.3.1, read in full). The implicit form uses the default-named types (§3.3.1 "Default Root Operation Type Names"). The divergences are pre-existing or excluded: the C1 rebinding (#1115; Holmes H-C-13, identical at base), and C4 last-wins ordering (the F-7 family, which C4 widens to order: an extension placed before the definition loses). |
| The root model keeps the distinction #1104 needs (#1110) | HOLDS | `RootTypes` slots are `Option<String>` (L59-L65). `schema_roots` is `mod schema_roots;` inside `adapters/apollo.rs` (L36), which also holds `normalize_schema_sdl` (L114), so `pub(super)` items are visible to it. Limit: F-5. |
| Tests execute behavior, with RED/GREEN | HOLDS | Every test calls public APIs and asserts on returned values and error variants (source). Holmes's base replay (`base-tests.txt`, private target) shows 5 diagnostic assertion failures (count mismatches and the old error message), not setup failures; the 3 controls pass. Limit (H-C-9): base stands in for `2c36ccd3`; Holmes showed that `schema_roots.rs` is unchanged between them. |
| Build, tests and lint pass apart from F-1 | HOLDS | Holmes's `cargo xtask preflight` exited 0 (707 passed, 0 result lines with failures, recounted from `head-preflight.txt`). The current CI at head passes every check except hygiene (`ci-state-checker.txt`), which resolves the snapshot's pending items. |
| The mutant run is valid evidence for F-10 | HOLDS | `result.json` has `base_head` equal to the head and the patch SHA-256 matching the record. `stderr.txt` has 136 `Compiling` lines, including `wesley-core` from the fair copy. The 228 passed tests equal Moriarty's 238 at head minus his 10 probe tests, so the suites match. Source: no test in `explicit_schema_roots.rs` uses an extension-only default type. |

### Follow-up and accepted dispositions

| ID | Result | Evidence |
| --- | --- | --- |
| F-5 (INFORMATIONAL, FOLLOW_UP) | HOLDS | `implicit_root_types` is a private `fn` (L169). An INFORMATIONAL finding cannot be REQUIRED. |
| F-6 (LOW, FOLLOW_UP) | HOLDS | §3.3.1: "The query root operation type must be provided". Not validated at base or head. The acceptance criteria concern which type serves which kind. |
| F-7 (LOW, FOLLOW_UP) | HOLDS; add C4 | `update_root_types` overwrites (L309-L315). C4 shows that document order, not definition-then-extension, decides which binding wins. That belongs in R-7's list. |
| F-8 (MODERATE, FOLLOW_UP; RU-2) | HOLDS, with strengthened evidence (E-C-5) | The adverse-consequence rule is not met. (a): no recorded contract makes `schema_id` a root-aware identity. `OperationArtifact.schema_id` is documented as "Stable schema identity derived from the lowered Wesley IR" (`operation_artifact.rs` L24-L25). The #1110 principle is stated for "the normalized SDL, and so the digest". (b): `git grep` over the whole tree at head finds one reader of `schema_id`, `verify_registration_matches_artifact` (L166-L182), which compares a descriptor with the artifact it was built from, so root conflation cannot mislead it. No consumer that admits artifacts by `schema_id` against its own schema exists in the repository. External consumers are UNKNOWN. (c): no established integrity loss. That leaves the default, FOLLOW_UP. The severity of MODERATE is kept, and that is correct (impact if triggered). The origin EXPOSED is supported, because `WesleyIR` has no root fields (version, metadata, types, directive_definitions, enum_value_directives, schema_directives). R-8's maintainer question is the right vehicle. |
| F-9 (MODERATE, FOLLOW_UP) | HOLDS | The #1110 decision: "D2: Wait. Release 0.4.0-alpha.3 only after #1104 merges. #1104 and #1106 … are joint release prerequisites". The Taskalisk edge `#1040 -> #1035` shows that #1106 is meant to merge first. The interim exposure on unreleased main is therefore the maintainer's recorded plan, and R-9 places the regression test in #1104. |
| F-10 (LOW, FOLLOW_UP) | HOLDS | See the mutant row above. No acceptance criterion names this rule. R-5 is a correct optional companion. C2 confirms that its GREEN oracle holds at head. Its RED under the mutant is still unvalidated. |
| F-11, F-12 (INFORMATIONAL, ACCEPTED) | HOLD | Each has an explicit basis. All four `wesley emit` subcommands go through `prepare_emit`, which calls `list_schema_operations_sdl` (`emit.rs` L65, L76, L101, L126, L156). |

### New factual claims in the proposed repairs

| Repair | Result | Detail |
| --- | --- | --- |
| R-1 | HOLDS | Whitespace-only, and the acceptance check is the CI job. Ordering after R-2 is noted. |
| R-2 | FAILS as drafted; fix by E-C-2 | (1) "GraphQL forbids binding a kind that already has a root" is not supported for the implicit case this paragraph describes. §3.3.2 states no such rule. Graphql-js rejects a second binding node in one document (`There can be only one … type`) and a binding against an already-built schema (`extendSchema`), but for `type Mutation` plus `extend schema { mutation: Other }` in one document it lets `Mutation` win without error. (2) "flyingrobots/wesley#1115 tracks rejecting it": #1115's scope is the implicit case only. The paragraph's "such a binding" also covers explicit rebinding, so the drafted text is true only if R-7 widens #1115 before merge. Watson's fallback must be used otherwise. (3) "uses the last one in document order" is true of bindings (C4). For the implicit case, a binding replaces the default wherever `type Mutation` appears (C1); say so directly. The remaining sentences check out against source and C2/C3. |
| R-3 | FAILS on one clause; fix by E-C-3 | "which GraphQL forbids" has the same defect as R-2(1). The other clauses hold: query failure (C3, test L106-L140), "defines or extends" (C2, L171-L177), replacement (C1), and the #1115 scope, since the clause is limited to implicit-root schemas. The CLI sentence is supported for all four emit subcommands, so Watson's narrowing caveat can be dropped. |
| R-4 | HOLDS with one wording fix (E-C-4) | `resolve_root_types(&cst::Document)` and `root_type_name` are `pub(super)` and visible from `apollo.rs`. `implicit_root_types` is private. The root-equivalence rule matches the resolver, including extension-only types and an undefined declared root. The fix: "a `schema` definition or `extend schema` carries directives or a description". A GraphQL schema extension cannot carry a description (§3.3.2 grammar: `extend schema Directives? { … }`). |

### Probe dispositions

| ID | Result | Note |
| --- | --- | --- |
| P-1, P-2, P-3, P-7, P-8 (MINIMIZE_THEN_PROMOTE) | HOLD as PROPOSED, FOLLOW_UP | Each names an oracle from the spec or Wesley's documented rule, not from current output. Each names a calibration mutant, and none is validated. None is decision-critical. P-1 matters most to #1104, because it is the #1110 contract's third row. |
| P-10 (MINIMIZE_THEN_PROMOTE in #1104) | HOLDS | It is RED on #1106 alone by design, so its destination is correctly outside this PR. |
| P-4, P-5, P-6, P-9, P-11 (ARCHIVE) | HOLD | P-4 duplicates a maintained test. P-5 and P-6 would pin defective or spec-invalid behavior. P-9 would pin the F-8 conflation. P-11 has no contract. |
| P-12, P-13, P-14, P-15 (ARCHIVE) | HOLD | P-13 is the faulty shared-target setup and establishes nothing. P-14 is maintained by CI. P-15's record is reused as R-5's RED check. |

My own probe (C1-C4) should be ARCHIVED. C1 and C4 are seeds for R-7. C2 is R-5's oracle.

### Decision

| Item | Result |
| --- | --- |
| Precedence | No CRITICAL or HIGH finding, so not BLOCKED, and no severity-precedence bar. |
| Decision-critical uncertainty | None open. The F-8 consumer question is answered for the repository; external consumers are a follow-up question for the maintainer. Not INVESTIGATION_REQUIRED. |
| CHANGES_REQUIRED | HOLDS. F-1 alone requires it. F-2, F-3 and F-4 are established REQUIRED repairs. |
| Path to READY | HOLDS as F-1..F-4 / R-1..R-4, provided R-2 and R-3 carry the corrected wording below. Batched follow-ups F-5..F-10 are all below HIGH and do not change the decision. |
| Coverage matrix empty | Acceptable. The case notes give a reason: root resolution is a pure function with no state. |

## Proposed errata (for the front office; testimony unchanged)

E-C-1. F-2 mechanism and RU-1:

- Original: "Replacing an existing implicit root is the case GraphQL forbids (October 2021 section 3.3.2; graphql-js UniqueOperationTypesRule)", and RU-1's "replacement of an existing implicit root is spec-invalid".
- Correction: §3.3.2's validation rules do not mention rebinding. It describes extensions as adding operation types. Graphql-js rejects a second binding for a kind in one document, and rejects a binding against an already-built schema. For an implicit `type Mutation` plus `extend schema { mutation: Other }` in one document, `buildASTSchema` keeps `Mutation` as the root and reports no error. Wesley binds `Other`, so the README's "follow GraphQL's rules" is still false for this case.
- Effect: none on F-2's status, severity or disposition.
- Also note: the same overstated citation appears in the PR body ("Section 3.3.2 makes this invalid"; "The rules, from the GraphQL specification … add to or replace") and in the doc comment on `resolve_root_types` (`schema_roots.rs` L127-L131). The front office may widen R-2 or R-4 optionally to cover them. Widening is not needed for READY.

E-C-2. R-2 replacement paragraph. Replace its last three sentences with:

> … and `extend schema` bindings can add the kinds those types leave out. A binding for a kind that already has a root replaces it: it replaces an implicit default wherever that type appears, and among several bindings for one kind the last in document order wins. Graphql-js does not accept this: it rejects a second binding of a kind, and without a `schema` definition it keeps the type of the default name. flyingrobots/wesley#1115 tracks rejecting the implicit case.

Use "tracks rejecting it" without the qualifier only if #1115 is widened first (R-7).

E-C-3. R-3: replace "which GraphQL forbids and flyingrobots/wesley#1115 will reject" with "flyingrobots/wesley#1115 will make this an error". Keep the CLI sentence as `wesley schema operations` and `wesley emit`. All four emit subcommands are covered (`emit.rs` L76, L101, L126, L156).

E-C-4. R-4: replace "a schema whose `schema` definition or `extend schema` carries directives or a description" with "a schema whose `schema` definition carries a description, or whose `schema` definition or `extend schema` carries directives".

E-C-5. F-8 notes and RU-2: replace "none found in wesley-core" with "none found in the repository at head. The only reader of `schema_id` is `verify_registration_matches_artifact`, which compares a descriptor with its own artifact. `schema_id` is documented as derived from the lowered IR." Add C4 to F-7's and R-7's shapes.

## Recommendation

Revise and recheck. The decision (CHANGES_REQUIRED, path F-1..F-4) and every disposition hold, but R-2 and R-3 as drafted would put a new unsupported claim ("GraphQL forbids") into the README and CHANGELOG, which is the kind of claim F-2 exists to remove. Apply E-C-2 and E-C-3, which are textual, and E-C-1, E-C-4 and E-C-5, then recheck only those edits. No new investigation is needed.

## Retained resources

- Worktree `bs-wesley-1106/tree-checker` (detached at `e909533f`, clean) and build directory `bs-wesley-1106/target-checker` are left in place. Remove the worktree with `git -C ~/git/wesley worktree remove <case>/tree-checker` when the case closes.
- No GitHub writes, no commits, and the main checkout was not modified.

## Recheck (same checker context, 2026-12-10)

- Reviewer basis: SEQUENTIAL_SELF_CHECK. This is the same context that wrote the record above, so it is not independent of my own proposals.
- Scope: only the changed material, as the front office asked.
- Inputs:
  - `case.json` and the rebuilt papers (case input `a0b27272…75ff`, `case/manifest.json` current);
  - `case/ERRATA.md` (E-1..E-6);
  - `current-findings.md`.
- No new execution. I re-read the head test L106-L140 and Holmes `probe-base.norm` P4 for the F-3 claim.

### 1. Errata faithfulness

| Erratum | Result | Note |
| --- | --- | --- |
| E-1 (F-2 mechanism) | HOLDS | The original is preserved verbatim. The correction removes the §3.3.2 claim and states the graphql-js divergence, which `UniqueOperationTypesRule.ts` and `buildASTSchema.ts` support. The disposition is unchanged. |
| E-2 (RU-1) | HOLDS | The original is preserved, and the correction matches E-C-1. |
| E-3 (R-2) | HOLDS | Verbatim from E-C-2. |
| E-4 (R-3) | HOLDS | Matches E-C-3, including the CLI note. |
| E-5 (R-4) | HOLDS | Matches E-C-4. |
| E-6 (F-8 notes) | HOLDS | Matches E-C-5. |
| RU-2 | HOLDS (note) | A sentence is appended in place without its own erratum entry. It is additive and the prior edition keeps the original, so nothing is erased. Citing E-6 beside it would make the change traceable. |
| C4 in F-7 | Minor gap, not a failure | E-C-5 also asked to add C4 to F-7. `current-findings.md` has it, but the `case.json` F-7 record (mechanism, notes, sources) does not. The record and the public text disagree slightly. |

### 2. `current-findings.md` against evidence

These claims HOLD:

- **Intro:** accurate.
- **F-1:** CI run, Prettier diff and main-branch pass.
- **F-2 text and R-2 paragraph:** they match E-1 and E-3, and the source and probes C1/C2/C4.
- **F-3:** the shorthand `{ ping }` against `schema { mutation: RootMutation }` beside `type Query` compiled at base (Holmes `probe-base.norm` P4: `Ok(kind=Query)`) and fails at head (test L129-L139). Its R-3 note matches E-4.
- **F-4 / R-4:** matches E-5. "Also need the block" is a fair reading of #1110's "no silent information loss", since GraphQL SDL can express schema directives and descriptions only on a schema definition or extension.
- **F-7:** includes C4 correctly.
- **F-8:** `5ae6e80f…54ff` matches Moriarty, and the reader statement matches my search.
- **F-9, F-10 (228 passed), accepted items:** accurate.
- **"Checks / Passed":** accurate, including "all other CI checks at the head" (`ci-state-checker.txt`).

This claim FAILS:

- **"Checks / Not examined":** the line "graphql-js `extendSchemaImpl` and `UniqueOperationTypesRule` beyond #1115's report" is no longer true. The decision check read `UniqueOperationTypesRule.ts` and `buildASTSchema.ts` (v16.9.0, saved in `evidence/checker/spec/`), and F-2 now rests on them.
  - Replacement: "Not examined: graphql-js `extendSchemaImpl` (the decision check read `UniqueOperationTypesRule` and `buildASTSchema`), graphql-js behavior was not executed, and #1104 itself."

### 3. Decision

CHANGES_REQUIRED with path to READY F-1..F-4 (R-1..R-4) still HOLDS. No change in this round alters a status, severity or disposition. No CRITICAL or HIGH finding exists, and no decision-critical question is open.

### Recheck result

HOLDS, except one item: fix the "Not examined" sentence in `current-findings.md` as shown above. Optionally, add C4 to the `case.json` F-7 record and cite E-6 beside RU-2 so the record matches the public text. Neither optional item affects the decision.
