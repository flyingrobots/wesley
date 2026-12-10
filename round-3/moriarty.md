# MORIARTY: under what conditions does it fail?

Case `bs-wesley-pr1106-r3-retro`, round 3, initial inquiry, plain voice. Subject: `git diff 4a9b8a91c79142d504bec45305dccf5e326c4072..dc4928fdcc1148c68827347b52df6a5600d79f5f` in flyingrobots/wesley. This is testimony only: no verdict, no repair menu, no probe graduation.

## Basis and declarations

- **Read:** the role packet; the head and base bytes of `crates/wesley-core/src/adapters/apollo/schema_roots.rs`; the CHANGELOG and README hunks; `crates/wesley-core/tests/explicit_schema_roots.rs`; the callers in `apollo.rs`, `selection_coordinates.rs`, `operation_document.rs`; root-name users in the emitters, `wesley-bin` and `xtask` (by search and short excerpts); the snapshots of issues #1040, #1115 and #1110.
- **Not read:** the pull request page, its comments, any `baker-street/*` branch, sibling case directories, PR #1104.
- **Ran:** cargo tests in the assigned worktree only, `CARGO_TARGET_DIR` private, `CARGO_INCREMENTAL=0`, `-p wesley-core` only. No isolation beyond the detached worktree; network not used by the probes. The CLI binary was not built.
- **Base comparison method:** the base was not checked out. The one changed source file was overwritten with `git show 4a9b8a91:<path>`, the tests and probe were run, and the head bytes were restored with `git show dc4928fd:<path>`. This is a faithful base for `wesley-core` because the diff changes no other source file, but it is labeled an in-worktree substitution, not a base checkout.
- **Mutants:** in-worktree edits through `mutants/apply.py` (exact single-occurrence string replacement), restored the same way. `run_mutant.py` was not used.
- **Final worktree state:** `git status --porcelain` empty at `dc4928fdcc1148c68827347b52df6a5600d79f5f`; `git diff --quiet` on `schema_roots.rs` passed.

All artifact paths below are relative to this directory.

### Handling events

1. **Denied command.** One compound command (inspect kill messages, remove the probe, run the full suite, run two mutants) was denied by the permission system. I split it. Nothing in it had run.
2. **Mid-task safety instruction from another agent (`ad95dde632437bc3f`).** It arrived while the last test command was already running in the background. It required guarded scripts, no `rm`, probes moved instead of deleted, no mutant loops, and a final empty `git status`. What had already happened before it arrived:
   - The probe file had been deleted from the worktree with `rm` on its literal absolute path, as the original assignment instructed. Its bytes are preserved here as `moriarty_probe_roots.rs` (SHA-256 `8de40fc3…7032`), copied before deletion.
   - The background command, a two-mutant loop over the full `wesley-core` suite, was already running and completed with the source restored.
   After the instruction I ran no further mutants and no `rm`, and used guarded scripts for the two remaining read-only commands. I did not treat the message as user authorization for anything.

## Attempts

### M-A-1: do the shipped tests fail on the unfixed code?

- **Hypothesis:** some of the nine new tests pass on the base and so are not regression tests.
- **Method:** shipped test file run against head source, then against base source (substitution above).
- **Oracle:** exit status and per-test result.
- **Result:** head exit 0, 9 passed. Base-source exit 101: 5 failed, 4 passed.
  - Fail on base: `explicit_query_only_schema_omits_ordinary_mutation_object`, `…_subscription_object`, `explicit_mutation_only_schema_omits_ordinary_query_object`, `schema_extension_fills_omitted_slot_without_populating_other_omitted_slots`, `implicit_root_schema_without_mutation_type_has_no_mutation_root`. The failures are assertion failures on behavior (operation counts, error message), not setup failures.
  - Pass on base: the implicit control, the all-declared control, `schema_extension_adds_mutation_root_to_implicit_root_schema_and_keeps_default_roots`, `implicit_root_schema_counts_extension_only_mutation_type_as_root`.
- **Outcome:** NOT_REPRODUCED as a defect. Two of the four base-passing tests are the controls issue #1040 asks for. The other two pin behavior the rewrite could have broken; M-A-3 shows each detects a fault.
- **Artifacts:** `head-shipped-tests.out`/`.exit`, `base-source-shipped-tests.out`/`.exit`.

### M-A-2: behavior characterization, head against base, 30 schema shapes and all repository fixtures

- **Hypothesis:** the change alters behavior for inputs the CHANGELOG does not describe, or leaves the three entry points disagreeing.
- **Method:** probe test `moriarty_probe_roots.rs` through the public API (`lower_schema_sdl`, `list_schema_operations_sdl`, `compile_operation_artifact`, `resolve_operation_selections_with_schema_input`). It asserts nothing and prints results, so the same file ran on head source and base source; outputs were diffed. A second test lists operations for every `.graphql`/`.gql` file in the repository (47 files).
- **Oracle:** GraphQL October 2021 sections 3.3.1 and 3.3.2 for valid schemas; the README and CHANGELOG text for Wesley-specific rules; base output as the "previously accepted" control.
- **Result (exit 0 both runs):**
  - Repository fixtures: 0 of 47 listings differ between base and head.
  - Valid schemas (cases 01, 02, 04, 16, 17, 18, 24, 26, 28): head output matches the specification. Shorthand `{ a }` and `query { a }` behave identically in every case. An `extend schema` carrying only directives keeps implicit roots (16). Extension before definition works (18).
  - Differences from base are the disclosed ones (omitted kinds, new diagnostic), plus the items in M-F-2 and the improvements noted under M-F-3 and M-F-4.
- **Outcome:** CONFIRMED_FINDING for M-F-2, M-F-3, M-F-4, M-F-5 (all low or informational); NOT_REPRODUCED for any divergence on a valid schema.
- **Artifacts:** `moriarty_probe_roots.rs`, `probe-head.out`/`.exit` (SHA-256 `6515144e…1ee`), `probe-base.out`/`.exit` (`3d6c5826…b49e`), `probe-base-vs-head.diff`.
- **Limits:** finite cases; a characterization probe has no pass/fail oracle of its own; no fuzzing; CLI not executed.

### M-A-3: mutation calibration of the shipped tests

Seven named faults in `schema_roots.rs`, each run against `explicit_schema_roots.rs`; the two survivors were also run against the whole `wesley-core` suite (229 tests, head baseline exit 0).

| Mutant | Fault | Exit | Result | Killing test and message |
| --- | --- | --- | --- | --- |
| `implicit-roots-ignore-type-extensions` | implicit roots ignore `extend type` | 101 | killed, matches expected RED | `implicit_root_schema_counts_extension_only_mutation_type_as_root`: listing lacks `Mutation.createThing` |
| `implicit-roots-always-default-names` | default names always bound (base behavior for implicit form) | 101 | killed, matches | `implicit_root_schema_without_mutation_type_has_no_mutation_root`: old "not found for Mutation" message |
| `schema-extension-counts-as-schema-definition` | `extend schema` suppresses implicit defaults | 101 | killed, matches | `schema_extension_adds_mutation_root_…keeps_default_roots`: only the mutation listed |
| `shorthand-query-falls-back-to-type-query` | shorthand query uses `Query` when no query root is bound | 101 | killed, matches | `explicit_mutation_only_schema_omits_ordinary_query_object`: "not found for Query" |
| `implicit-roots-accept-any-type-kind` | interface, input, enum or union named `Query`/`Mutation`/`Subscription` counts as an implicit root | 0 (and 0 on full suite) | **survived** | none |
| `root-binding-first-wins` | first `mutation` binding wins instead of last | 0 (and 0 on full suite) | **survived** | none |
| `extension-subscription-binding-dropped` | see erratum | 101 | not diagnostic | see erratum |

- **Outcome:** CONFIRMED_FINDING (M-F-1) for the two survivors; the other four faults are detected.
- **Artifacts:** `mutants/apply.py`, `mutants/<name>.patch`, `.out`, `.exit`, and `.full-core.out`/`.full-core.exit` for the survivors; `head-full-core.out`/`.exit`. Patch SHA-256: `290d1862…3bec`, `1ab7ebbc…747d`, `0e18a34c…d7a3`, `f0f8083f…c482`, `4247e5ba…3bca`, `7f74c9c5…2e0c`, `884663b5…5363`.
- **Erratum (faulty mutant):** `extension-subscription-binding-dropped` was meant to drop subscription bindings made by an extension. As written it drops any subscription binding once a query root is bound, so the all-declared control killed it. It says nothing about extension-declared subscription coverage. Probe case 28 shows that path works at head; whether a shipped test pins it is not established.

### M-A-4: other readers of root names in the repository

- **Method:** source search for `"Query"`/`"Mutation"`/`"Subscription"` literals and for `RootTypes`, `extract_root_types`, `root_type_name`, `list_schema_operations_sdl` across `crates/` and `xtask/`.
- **Result (SOURCE):** inside `wesley-core`, all three entry points go through `resolve_root_types`. The emitters (`wesley-emit-rust`, `-typescript`, `-codec`) take root type names from the listed operations, so they follow the model. `domain/schema_delta` "root types" are all object types, a different concept. One reader still hard-codes default names: `xtask/src/bench_ir.rs` line 252 counts operations by type name (a benchmark statistic). See M-F-6.
- **Outcome:** NOT_REPRODUCED for a stale default-name assumption in `wesley-core`; INFORMATIONAL note for `xtask`.

### Not attempted

- **M-A-5, CLI execution** (`wesley schema operations`, `wesley emit`, `wesley operation selections`) on an explicit-root schema: NOT_ATTEMPTED. The CHANGELOG's CLI sentence is assessed from source only.
- **M-A-6, emitter output** for a schema where `type Mutation` becomes an ordinary type (generated-name collisions, compile of generated code): NOT_ATTEMPTED.
- **M-A-7, corrected extension-subscription mutant** and a mutant reclassifying the missing-root error as a schema failure: NOT_ATTEMPTED (no more mutants after the handling event).
- **M-A-8, the Node package and fuzz targets:** NOT_ATTEMPTED.

## Findings

Citations use `repo:path#Lstart-Lend@blob`. Blob IDs at head: `schema_roots.rs` `d0b2b0d0…ed8`, `explicit_schema_roots.rs` `ef8c87d7…ff1f`, `selection_coordinates.rs` `5b9baf0f…c10e`, `CHANGELOG.md` `f1f4f4ea…4132`, `README.md` `11ee6c6b…2917`, `wesley-bin/src/operation.rs` `2d204ec6…a5b3`, `xtask/src/bench_ir.rs` `23596ed5…ae19`.

### M-F-1: two documented rules of the new root model are pinned by no test

- **Status:** CONFIRMED. **Basis:** EXECUTED (mutation calibration, M-A-3).
- **Evidence:** `implicit-roots-accept-any-type-kind` and `root-binding-first-wins` both pass `explicit_schema_roots.rs` and the full `wesley-core` suite (229 passed, exit 0).
  - The first rule is stated in the CHANGELOG ("only to object types of those names") and the README, and is implemented at `repo:crates/wesley-core/src/adapters/apollo/schema_roots.rs#L181-L199@d0b2b0d07a042a09dc01e8814722300b5becbed8`. It is also a real behavior change: on base, selection resolution accepted `mutation { m }` against `input Mutation` and `{ a }` against `interface Query` (probe cases 13 and 12); head rejects both.
  - The second rule is the README sentence "among several bindings for one kind the last in document order wins", implemented at `#L307-L331` of the same blob.
- **Impact:** a later edit to `implicit_root_types` or `update_root_types` (PR #1104 changes this file; #1115 will change the second rule) → the maintainers → the object-only restriction or the binding order can regress with a green suite, and the README would then be wrong unnoticed.
- **Severity:** LOW (no wrong behavior at head; a detection gap). **Prevalence:** two of six well-aimed mutants. **Origin:** INTRODUCED (the rules and their tests arrive in this change). **Intentionality:** UNKNOWN; leaving last-wins unpinned may be deliberate because #1115 plans to reject it. **Disclosure:** UNDISCLOSED to maintainers.
- **Decision relevance:** bears on the criterion that tests would fail on unfixed code or plausible faults; it does not show any acceptance behavior of #1040 failing.
- **Next check:** a test with `input Mutation`/`interface Query` in an implicit schema; decide whether last-wins should be pinned or left to #1115.

### M-F-2: a `schema` definition with directives and no root block silently yields a schema with no operations

- **Status:** CONFIRMED. **Basis:** EXECUTED (probe case 23).
- **Evidence:** `directive @d on SCHEMA schema @d type Query { a: Int }` parses and lowers. Head: `list` returns `OK []`, and `{ a }` fails with "Schema does not define a query root operation type". Base: `list` returned `Query.a` and the query compiled. Cause: `has_schema_definition` is true for any `SchemaDefinition` node, `#L137-L150@d0b2b0d0…`.
- **Impact:** an SDL file with a brace-less `schema @directive` (not valid GraphQL grammar, but accepted by the parser here) → a user of `list_schema_operations_sdl`, `wesley schema operations` or `wesley emit` → an empty operation catalog with a success status, where the previous release listed the implicit roots.
- **Severity:** LOW. **Prevalence:** UNKNOWN; none of the 47 repository fixtures has this shape. **Origin:** INTRODUCED. **Intentionality:** UNKNOWN. **Disclosure:** the CHANGELOG states the general rule (defaults apply only when no `schema` definition is present) but not this case; UNDISCLOSED as a specific case.
- **Decision relevance:** outside "valid schemas"; overlaps the #1115 acceptance item that a schema with no query root be rejected.

### M-F-3: a root bound to an interface resolves selections but lists and compiles nothing

- **Status:** CONFIRMED. **Basis:** EXECUTED (probe case 10, same output on base).
- **Evidence:** `schema { query: Node } interface Node { a: Int } …`: `list` → `OK []`; compile → "Schema root operation 'a' not found for Query"; selection resolution → `OK ["Node.a"]`. The implicit path now requires an object type (case 12 changed from `OK ["Query.a"]` on base to an error on head), so the explicit and implicit paths differ at head.
- **Impact:** an invalid schema → callers of the three entry points → inconsistent answers about whether `a` is a query.
- **Severity:** LOW. **Origin:** PRE_EXISTING; the change neither introduced nor worsened it, and improved the implicit case. **Disclosure:** DISCLOSED as a known gap (issue #1115 lists non-object and undefined bindings).
- **Decision relevance:** in scope only as a check that the change did not worsen #1115; it did not.

### M-F-4: one type bound to two operation kinds lists every field under both kinds

- **Status:** CONFIRMED. **Basis:** EXECUTED (probe cases 08 and 09, same output on base).
- **Evidence:** `schema { query: Root mutation: Root } type Root { a: Int m: Int }` lists `Query:Root.a Mutation:Root.a Query:Root.m Mutation:Root.m`, and `mutation { m }` and `query { a }` both compile. Same for an implicit schema with `extend schema { mutation: Query }`. Section 3.3.1 requires the root types to be different types.
- **Note in the change's favor:** `schema { query: Mutation } type Mutation { … }` (case 25) listed every field twice on base and lists each once on head.
- **Impact:** an invalid schema → emitters and catalog consumers → duplicated operations under two kinds.
- **Severity:** LOW. **Origin:** PRE_EXISTING. **Disclosure:** UNDISCLOSED; the #1115 acceptance list names duplicate bindings of one kind, non-object types, undefined types and a missing query root, but not one type serving two kinds.
- **Decision relevance:** does not bear on #1040 acceptance. Bears on #1115's scope and on PR #1104 only in that a normalized `schema` block would faithfully reproduce such a binding.

### M-F-5: `list_schema_operations_sdl` returns operations for a schema that lowering rejects

- **Status:** CONFIRMED. **Basis:** EXECUTED (probe case 29, same on base).
- **Evidence:** `interface Query { a: Int } extend type Query { a: Int }`: `lower_schema_sdl` fails ("declared as both Interface and Object"); `list` returns `Query.a`. The listing never lowers the schema, and `implicit_root_types` counts the object extension.
- **Severity:** INFORMATIONAL. **Origin:** PRE_EXISTING. Whether the CLI lowers before listing was not executed (UNKNOWN).

### M-F-6: documentation and tooling notes

- **Status:** CONFIRMED. **Basis:** SOURCE.
- **Evidence:**
  - The CHANGELOG names the CLI commands `wesley schema operations` and `wesley emit`. `wesley operation selections` with a schema also calls the changed resolver (`repo:crates/wesley-bin/src/operation.rs#L32-L48@2d204ec6db12caa66a1c8884bd11abf37ae1a5b3`), so its errors change too. The core function it calls is named in the same entry.
  - `repo:xtask/src/bench_ir.rs#L252-L254@23596ed5faf461a0bbdb4a10617d135d8acdae19` counts operations by the literal names `Query`, `Mutation`, `Subscription`.
- **Severity:** INFORMATIONAL. **Origin:** the CHANGELOG omission is INTRODUCED; the `xtask` literal is PRE_EXISTING. No adverse consequence identified.

## Attacks that did not land

- No valid schema in the probe diverged from sections 3.3.1 and 3.3.2 at head.
- Shorthand queries follow the same root as `query` in all three entry points checked.
- `extend schema` with directives only, extension before definition, extension-only root types and fields split across a definition and an extension all behave as documented.
- No repository fixture changes its operation listing.
- The README description of rebinding (cases 19, 20, 21) and of two bindings (case 07) matches observed behavior.
- No caller in `wesley-core` reads roots other than through `resolve_root_types`.
- The full `wesley-core` suite passes at head (229 passed, exit 0).

## Limits and untried vectors

- Negative results apply to the 30 probe shapes and 47 fixtures only.
- Not run: `cargo xtask preflight`, clippy, the CLI, the emitters, the Node package, fuzz targets, other crates' tests.
- The base comparison is a one-file substitution, not a base checkout.
- Not examined: operation artifact identity stability for implicit-root schemas beyond the existing suite passing; descriptions on `schema`; very large or adversarial documents; `implicit_root_types` as PR #1104 will use it (only its doc claim was read; I found no counterexample to it for valid schemas, by inspection).
