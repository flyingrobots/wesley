# Holmes testimony: bs-wesley-pr1106-r1

Case: bs-wesley-pr1106-r1, round 1, review basis FULL. Target: flyingrobots/wesley PR #1106, base `4a9b8a91c79142d504bec45305dccf5e326c4072`, head `e909533f881c777deea7a3e4e4f129080cdd75c8`. Phase: initial inquiry (Holmes, verification). Plain voice.

## Reading and execution basis

Read (SOURCE):

- `git diff base..head` of `crates/wesley-core/src/adapters/apollo/schema_roots.rs`, `crates/wesley-core/tests/explicit_schema_roots.rs`, `crates/wesley-core/README.md`, `CHANGELOG.md`.
- Callers and readers of the root model at head: `crates/wesley-core/src/adapters/apollo.rs` (`compile_operation_artifact`, L245-L330), `crates/wesley-core/src/adapters/apollo/selection_coordinates.rs` (L43-L83), every user of `list_schema_operations_sdl` in the workspace (wesley-bin `emit.rs`, `schema.rs`, `doctor.rs`, `operation.rs`; emit-codec `lib.rs` L106-L125 which derives "root types to skip" from listed operations).
- `xtask/src/preflight.rs` before running it.
- Front-office snapshots: `pr-body.md`, `issue-1040.json`, `issue-1110.json` (with the maintainer decision comment), `issue-1115.json`. I did not read `pr-comments.json` or `pr.diff`; I used git directly.
- GraphQL spec October 2021 via WebFetch (summarizing fetch tool; quotes it returned are short excerpts, not my own reading of the full page): 3.3.1 "The query root operation type must be provided and must be an Object type"; "The query, mutation, and subscription root types must all be different types if provided"; 3.3.2 validation "The Schema must already be defined". Only the first 100,000 characters of the page were processed.
- graphql-js v16.9.0 `src/utilities/buildASTSchema.ts` via WebFetch: when `config.astNode == null`, every type named `Query`/`Mutation`/`Subscription` is assigned as root (any kind; validated later), after extensions are applied.

Executed (EXECUTED), all in my scratch worktree `tree-holmes`, HEAD confirmed by `git rev-parse HEAD` before each run:

| Run | Rev | Artifact | Result |
| --- | --- | --- | --- |
| PR test file + probe at head | e909533f | `head-tests.txt` | 8/8 pass; probe printed |
| PR's head test file copied onto base | 4a9b8a91 | `base-tests.txt` | 5 failed, 3 passed (cargo exit 101) |
| Probe at base | 4a9b8a91 | `base-probe.txt` | printed |
| `cargo xtask preflight` at head | e909533f | `head-preflight.txt` | exit 0; fmt, file limits, clippy -D warnings, docs check, workspace tests (707 passed summed over result lines, 0 result lines with failures), no-default-features core, CLI help, docs replay |

Probe source: `holmes_probe.rs` (prints, asserts nothing; oracle is my reading of the spec and the issue). Base vs head probe difference: `probe-base-vs-head.diff`.

Controls: separate detached worktree only; network on; no credentials read; private `CARGO_TARGET_DIR=.../bs-wesley-1106/target-holmes`. Copied test/probe files were moved back out of the worktree after each run (into this directory as `*.used-*.rs`); worktree left clean at head.

Setup problem (recorded, not hidden): my first round of runs used the shared `bs-wesley-1106/target`. The front office reported that directory served a stale wesley-core build to another process. Those outputs are preserved unchanged in `run1-shared-target-suspect/` and are not relied on. All runs above were repeated with the private target dir. The normalized probe outputs of run 1 and the re-run are byte-identical at both revisions (`run1-probe-*.norm` vs `probe-*.norm`), and the base RED pattern (same 5 tests) recurred.

Already known: nothing about this repository before this case.

Evidence digests (SHA-256): `head-tests.txt` b49f035c…fab0; `base-tests.txt` 4a58f807…5042; `base-probe.txt` 076a5402…5ecdf; `head-preflight.txt` 4c0d6005…8a572; `probe-base-vs-head.diff` 49f34563…bd; `holmes_probe.rs` e64701ec…b123; `explicit_schema_roots.head.rs` 4be9a5ad…a5d6 (full digests: run `shasum -a 256` in this directory).

## Claims

H-C-1. With an explicit query-only `schema` and an ordinary `type Mutation`, `list_schema_operations_sdl` omits Mutation fields, and both `compile_operation_artifact` and `resolve_operation_selections_with_schema_input` return `LoweringError{area:"operation", message:"Schema does not define a mutation root operation type"}`.
Source: PR, issue #1040 acceptance. Assessment: SUPPORTED. Basis: EXECUTED, SOURCE. Evidence: test `explicit_query_only_schema_omits_ordinary_mutation_object` passes at head (`head-tests.txt`); probe P1 (the issue's literal shape, root named `Query`) shows the same at head, and at base shows listing of `Mutation.createThing`, compile Ok, selection Ok (`probe-base-vs-head.diff`). Limits: three entry points only.

H-C-2. The corresponding subscription omission control exists and holds. SUPPORTED. EXECUTED. Test `explicit_query_only_schema_omits_ordinary_subscription_object`.

H-C-3. Implicit-root schemas keep the standard roots (issue "safe intermediate state"). SUPPORTED. EXECUTED. Test `implicit_root_schema_control_lists_and_compiles_all_three_operation_kinds` passes at base and head; full workspace suite passes at head (`head-preflight.txt`). Limit: changed behavior exists for implicit schemas missing a default-named type (H-C-6), which is intended.

H-C-4. An `extend schema` binding fills an omitted slot without populating other omitted slots. SUPPORTED. EXECUTED. Test `schema_extension_fills_omitted_slot_without_populating_other_omitted_slots`; probe P2 shows the result is the same when the extension precedes the `schema` definition in document order.

H-C-5. On an implicit-root schema, `extend schema { mutation: X }` adds the root and keeps default Query/Subscription. SUPPORTED. EXECUTED. Test `schema_extension_adds_mutation_root_to_implicit_root_schema_and_keeps_default_roots` (passes at base and head; pins existing behavior, as the PR body says). Agrees with graphql-js `buildASTSchema` for the case where no `Mutation` type exists.

H-C-6. Without a `schema` definition, a default root exists only when an object type of that name is defined or extended. SUPPORTED. SOURCE (`schema_roots.rs` `implicit_root_types`, L167-L187@head) and EXECUTED (P3: `interface Mutation` gives no mutation root; P9: `extend type Mutation` alone counts; test `implicit_root_schema_without_mutation_type_has_no_mutation_root`). Divergence noted: graphql-js assigns a non-object `Mutation` as root and then fails schema validation; Wesley reports the operation-level "does not define" error instead. Both reject the operation.

H-C-7. All three entry points use one resolver. SUPPORTED. SOURCE. `list_schema_operations_sdl` calls `resolve_root_types` (schema_roots.rs L25); `compile_operation_artifact` (apollo.rs L260) and selection resolution (selection_coordinates.rs L60) call `extract_root_types`, which calls `resolve_root_types` (L118-L121). Listing and `root_for_operation` both read `root_type_name`.

H-C-8. Absent-root errors from selection resolution are reported as `SelectionInput::Operation`; a declared but undefined root is still `SelectionInput::Schema`. SUPPORTED. EXECUTED (tests; probe P7) and SOURCE (selection_coordinates.rs L66-L76). Consistent with that function's doc comment ("a missing declared root" is Schema).

H-C-9. The new tests were RED on the unfixed code. SUPPORTED for my replay; the PR body's own red runs remain REPORTED. EXECUTED: the head test file on base `4a9b8a91` gives 5 failures (the four listed at `2c36ccd3` plus `implicit_root_schema_without_mutation_type_has_no_mutation_root`) and 3 passes (the two controls and the extension-pins test). `git diff base 2c36ccd3 -- crates/wesley-core/src` does not touch `schema_roots.rs`, so base is a fair stand-in for the unfixed resolver. Limit: each failing test stops at its first (listing) assertion; the compile and selection assertions were shown RED separately only by probe P1/P2 at base (compile Ok, selection Ok there).

H-C-10. Tests execute behavior; none are string-search tests (AGENTS.md). SUPPORTED. SOURCE. Every test calls public API functions and asserts on returned values and error variants.

H-C-11. Nothing on the branch breaks: build, tests, lint. SUPPORTED at head in this environment. EXECUTED. `cargo xtask preflight` exit 0. Limit: legacy Node preflight not run (no Node files changed); CI not inspected.

H-C-12. No public Rust signature, IR, registry hash or wire format change. SUPPORTED for signatures. SOURCE. Changed items are `pub(super)` or private; `list_schema_operations_sdl` signature unchanged. Registry hash: `compute_registry_hash` input is the lowered IR, which this diff does not touch. Observable output changes do exist (H-F-4).

H-C-13. The excluded #1115 shape (implicit `type Mutation` plus `extend schema { mutation: Other }`) is not made worse. SUPPORTED. EXECUTED. Probe P10 output is identical at base and head (no P10 lines in `probe-base-vs-head.diff`).

H-C-14. Root resolution follows GraphQL October 2021 §3.3.1/§3.3.2. SUPPORTED for the question this PR addresses (which type serves which kind). Not supported as a full statement: Wesley does not reject schemas the spec makes invalid (H-F-1, H-F-3). Basis: EXECUTED (P4, P5, P6, P8), SOURCE, REPORTED (spec text via fetch tool).

H-C-15. The root model lets #1104 decide when explicit and implicit forms mean the same thing (maintainer decision on #1110). SUPPORTED with a limit. INFERENCE from SOURCE. `RootTypes` keeps `None` for an omitted kind, so `schema { query: Query }` beside `type Mutation` (mutation `None`) is distinguishable from the implicit form (mutation `Mutation`), as the #1110 contract table requires. Limit: the PR body's equivalence recipe needs "does an object type of the default name exist", which only the private `implicit_root_types` computes; `RootTypes` does not expose it (H-F-5). Also see H-F-3: last-wins rebinding erases a binding.

H-C-16. README `crates/wesley-core/README.md` matches behavior. SUPPORTED for behavior, with one inaccurate framing (H-F-2).

H-C-17. CHANGELOG entry matches behavior. SUPPORTED in substance; minor omissions (H-F-6).

## Findings

H-F-1. No validation that a query root exists; a new test pins a spec-invalid schema as working.
Related: H-C-14; acceptance "Root resolution follows the GraphQL specification". Status: CONFIRMED. Basis: EXECUTED (P4: `schema { mutation: RootMutation }` lists Ok; P5: implicit schema with only `type Mutation` lists Ok and compiles mutations), SOURCE (no check in `resolve_root_types`), REPORTED (spec 3.3.1 "The query root operation type must be provided"). Impact: a schema without a query root → library users and emitters → accepted and catalogued instead of rejected; after this PR the query slot is honestly `None`, so a query fails with the specific diagnostic, but the schema itself is never reported invalid. Test `explicit_mutation_only_schema_omits_ordinary_query_object` treats such a schema as a valid fixture. Severity: LOW (no wrong root is chosen; spec-invalid input is accepted). Prevalence: UNKNOWN. Origin: PRE_EXISTING (base also never validated; at base a `type Query` merely filled the slot). Intentionality: UNKNOWN. Disclosure: UNDISCLOSED to maintainer. Disposition: FOLLOW_UP. Decision relevance: does not prevent merge; the acceptance criteria concern root resolution, not schema validation. Next check: decide whether lowering should reject a missing query root, and whether the mutation-only fixture should change.

H-F-2. README states "Root operation types follow GraphQL's rules" and then documents `extend schema` bindings that "add to or replace" implicit defaults; "replace" is the #1115 behavior the spec and graphql-js do not allow.
Related: H-C-16, acceptance "Docs match the behavior". Status: CONFIRMED. Basis: SOURCE (README diff), EXECUTED (P10 shows replace), REPORTED (#1115 cites §3.3.2 and graphql-js `UniqueOperationTypesRule`; graphql-js `buildASTSchema` additionally reassigns the default-named type after extensions). Impact: a reader of the README → believes replacement is GraphQL-conformant and may write schemas relying on it → those schemas break when #1115 lands. Severity: LOW. Origin: INTRODUCED (new README paragraph). Intentionality: UNKNOWN (PR body discloses the case as "Not handled specially" and spec-invalid). Disclosure: DISCLOSED in PR body; UNDISCLOSED in README. Disposition: FOLLOW_UP (fold into #1115, which already lists the README root section), or a one-word edit in this change. Decision relevance: does not prevent merge. Repair idea: drop "or replace them", or note that replacing an existing default is invalid GraphQL and currently accepted (#1115).

H-F-3. Repeated bindings for one kind are resolved last-wins without error, which erases a binding.
Related: H-C-14, H-C-15, #1110 principle. Status: CONFIRMED. Basis: EXECUTED (P6: `schema { query: A } extend schema { query: B }` gives query root B, A silently dropped; P8: the same type bound to two kinds is listed under both), SOURCE (`update_root_types` overwrites). Impact: spec-invalid schema → #1104 normalization and its digests built on this model → one binding silently lost. Severity: LOW (input is invalid GraphQL; graphql-js rejects the P6 shape per #1115's report). Origin: PRE_EXISTING (identical at base; P6/P8 absent from the diff). Disclosure: UNDISCLOSED. Disposition: FOLLOW_UP; #1115 covers only the implicit-default variant, so its scope could be widened to explicit rebinding. Decision relevance: none for this merge.

H-F-4. Observable downstream output changes beyond the three named functions are not called out.
Status: CONFIRMED. Basis: SOURCE (emit-codec `lib.rs` L106-L125 skips types named by listed operations' `root_type_name`; wesley-bin `schema operations` and `emit` use `list_schema_operations_sdl`), INFERENCE. Impact: a schema with an explicit root and an ordinary `Mutation`/`Subscription` object → codec plans that object as a data struct and CLI `schema operations`/emitters drop its operations → generated output changes for those users. This is the intended correction. Severity: INFORMATIONAL. Origin: INTRODUCED. Disclosure: partly DISCLOSED (PR body "Observable change" mentions catalog listing). Disposition: ACCEPTED (correct behavior; optional CHANGELOG mention of CLI/emitter output). Decision relevance: none.

H-F-5. The #1104 equivalence recipe in the PR body needs data the root model keeps private.
Status: CONFIRMED. Basis: SOURCE. `implicit_root_types` is a private `fn`; `RootTypes` exposes `root_type_name` and `is_declared` only. To test "slot equals the default name if an object type of that name exists, else None", #1104 must recompute object-type existence or widen visibility. Impact: #1104 author → may duplicate the implicit-default rule → two definitions of the same rule can drift. Severity: INFORMATIONAL. Origin: INTRODUCED. Disposition: FOLLOW_UP (make `implicit_root_types` `pub(super)` or add an `is_implicit_equivalent` method when #1104 needs it). Decision relevance: does not prevent merge; the model carries the needed distinction (H-C-15).

H-F-6. CHANGELOG wording is narrower than behavior.
Status: CONFIRMED. Basis: SOURCE, EXECUTED (P4, P5, P9). The entry says "a mutation or subscription against a schema without that root now fails"; queries do too (P4/P5, new message for shorthand queries). It says defaults apply to types "the schema defines"; types only extended also count (P9). Severity: INFORMATIONAL. Origin: INTRODUCED. Disposition: ACCEPTED or trivial FOLLOW_UP. Decision relevance: none.

No finding of MODERATE or higher severity.

## Attempts

H-A-1. Hypothesis: the new tests are RED on unfixed code. Method: head test file on base rev, private target. Outcome: CONFIRMED (5 red, as expected; 3 controls green). Artifacts: `base-tests.txt`.
H-A-2. Hypothesis: extension-before-definition ordering, non-object default-named types, extend-only default types, explicit rebinding, duplicated root type, undefined declared root, or the #1115 shape behave inconsistently across the three entry points or regress. Method: `holmes_probe.rs` P1-P10 at base and head. Outcome: NOT_REPRODUCED for inconsistency or regression (head is consistent across entry points; base was inconsistent for P3, compile Err but selection Ok); CONFIRMED_FINDING for H-F-1 and H-F-3 (pre-existing). Artifacts: `base-probe.txt`, `head-tests.txt`, `probe-base-vs-head.diff`.
H-A-3. Hypothesis: the branch breaks build, lint or tests. Method: `cargo xtask preflight` at head. Outcome: NOT_REPRODUCED. Artifact: `head-preflight.txt`.
H-A-0 (setup problem). The first execution round used the shared target dir, reported stale by the front office. Preserved in `run1-shared-target-suspect/`; superseded by H-A-1..3. Not used as evidence.

## Coverage limits

- graphql-js `extendSchemaImpl` and `UniqueOperationTypesRule` not read; statements about them are REPORTED from #1115 or from memory-guided reading of `buildASTSchema.ts` only.
- Spec text was processed by a summarizing fetch, not read in full by me.
- Multiple `schema` definitions in one document (spec: at most one) not probed.
- CI on GitHub and `pr-comments.json` not inspected.
- #1104 itself excluded by scope.

## Next checks

- Maintainer: decide whether H-F-1 and H-F-3 belong in #1115 or a new validation issue.
- Optional one-line README edit for H-F-2 before merge.
