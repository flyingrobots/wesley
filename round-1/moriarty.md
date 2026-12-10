# Moriarty testimony: bs-wesley-pr1106-r1 (round 1, initial inquiry)

Written 2026-12-10T02:51Z. Plain voice.

## Basis and isolation

- Target: flyingrobots/wesley PR #1106, head `e909533f881c777deea7a3e4e4f129080cdd75c8`, base `4a9b8a91c79142d504bec45305dccf5e326c4072`.
- Worktree: `bs-wesley-1106/tree-moriarty`, detached at the head. The only change I made is the untracked probe file `crates/wesley-core/tests/moriarty_probes.rs` (copy: `moriarty_probes.rs` here).
- Read: the role packet; the diff base..head for all four files; `schema_roots.rs`, `selection_coordinates.rs`, `apollo.rs` (compile and normalize entry points), `wesley-ir/src/ir.rs` (the `WesleyIR` struct), the PR's test file; front-office snapshots `pr-body.md`, `issue-1110.json`, `issue-1115.json`. I did not read the Holmes or Watson evidence.
- Fetched: GraphQL specification October 2021 (spec.graphql.org/October2021), sections 3.3.1 and 3.3.2, through a summarizing fetch tool. Quotes below are as the tool returned them.
- Execution controls: no isolation beyond a separate worktree; network on; no credentials read; no sandbox. Probes are pure library calls with no I/O.
- Toolchain: cargo 1.100.1 per `rust-toolchain.toml`.

Object IDs at the head:

| Path | Blob |
| --- | --- |
| crates/wesley-core/src/adapters/apollo/schema_roots.rs | a30f184c1ec4a835afdddb3a969e5dea5af66f49 |
| crates/wesley-core/src/adapters/apollo/selection_coordinates.rs | 5b9baf0f12ae283dbda72568154339c77ad5c10e |
| crates/wesley-core/src/adapters/apollo.rs | 81cfe565b52e249d6bbf186f528c18150edaf4ce |
| crates/wesley-ir/src/ir.rs | 27d62793647b1f5e01fa6d4635f9c191b08b2440 |
| CHANGELOG.md | 606725699f4286f16b5c7c60fbcea5f47c347c2a |
| crates/wesley-core/README.md | e79d5b34865f62dc4932fdcff32d06aedcad69a2 |

## Setup failure: the shared target directory gives stale builds (read this first)

My first probe run used the assigned `CARGO_TARGET_DIR=bs-wesley-1106/target`. The binary behaved like the **base** code, not the head:

- `P8` returned the old message `Schema root operation 'doThing' not found for Mutation`.
- Re-running the PR's own `explicit_schema_roots` tests in that target gave `3 passed; 5 failed`, including `implicit_root_schema_without_mutation_type_has_no_mutation_root` failing with the old message.

My worktree source was the head (`git rev-parse HEAD` = e909533f, `grep` finds `Schema does not define a {kind} root operation type` at schema_roots.rs line 112). Cargo printed `Compiling wesley-core` but finished in 0.22 s, so it reused a `wesley-core` library unit built from another worktree in the same target directory (cargo's unit hash for a workspace member apparently does not separate the identically named packages in sibling worktrees, and the fingerprint mtimes made my sources look fresh). I infer that another investigator built a different revision (base, or a mutant) into the shared target. That is inference; I did not inspect sibling directories.

Consequence for the case: **any investigator result produced in the shared `target` directory may come from the wrong source revision.** The front office should check sibling runs for this. The faulty run is preserved as `faulty-shared-target-probes.{out,err,exit}`; it is ARCHIVE evidence and establishes nothing about the product.

I then used a private subdirectory, `CARGO_TARGET_DIR=bs-wesley-1106/target/moriarty`, for every later run. This deviates from the letter of the header to avoid the contamination. With it, the PR's tests pass and every probe output below matches the head source.

## Commands (working directory: tree-moriarty, CARGO_TARGET_DIR=…/bs-wesley-1106/target/moriarty)

| Command | Exit | Output |
| --- | --- | --- |
| `cargo test -p wesley-core --test explicit_schema_roots` | 0 | `own-tests.out` (8 passed) |
| `cargo test -p wesley-core --test moriarty_probes -- --nocapture --test-threads=1` | 0 | `probes.out` |
| `cargo test -p wesley-core` | 0 | `core-tests.out` (all test binaries 0 failed; summed 238 passed) |
| `cargo clippy -p wesley-core --all-targets -- -D warnings` | 0 | `clippy.out` |

SHA-256: moriarty_probes.rs 47bbbc9d…b15c, probes.out 20c3cc1d…b297b, own-tests.out 50e529f8…4fb, core-tests.out fdb77a44…d661, clippy.out 8a892516…2546, faulty-shared-target-probes.out 2b7d45ae…7760.

The probe tests print observations; most do not assert, so "ok" means only that the probe ran. The oracle for each is stated in its attempt below.

## Attempts

### M-A-1: absent-kind diagnostic on every entry point

- Hypothesis: some entry point still falls back to a default name, or reports the missing root late.
- Method: P10 (shorthand `{ ping }` against `schema { mutation: M }` beside `type Query`), P8 (implicit schema with `interface Mutation`), P3 (mutation against `schema { query: Query }` beside `type Mutation`), P5 (mutation with missing selection set, to check whether the early `return Ok(Vec::new())` in `resolve_operation_selections_with_schema_input` precedes the root check).
- Oracle: spec 3.3.1; with a schema definition only bound kinds are roots; acceptance criterion 1 requires a specific diagnostic.
- Outcome: NOT_REPRODUCED. Compile and selection both return `LoweringError { area: "operation", message: "Schema does not define a <kind> root operation type" }` (P10, P8, P3). P5: the parser rejects an operation with no or an empty selection set before root resolution (`ParseError "expected a Selection Set"`), so the early return cannot hide a missing root for parseable input.
- Limits: `selected_operation` with several operations was not probed.

### M-A-2: document-order dependence

- Hypothesis: `extend schema` placed before `schema { ... }` is lost or clobbered.
- Method: P2.
- Oracle: spec 3.3.2; an extension extends the schema regardless of position.
- Outcome: NOT_REPRODUCED. Listing is `[(Query, RootQuery, ping), (Mutation, RootMutation, doThing)]`; the ordinary `type Mutation` is not listed (asserted).
- Basis: EXECUTED; SOURCE agrees (`has_schema_definition` is computed over the whole document before bindings apply).

### M-A-3: implicit roots built from extensions only

- Hypothesis: `implicit_root_types` counts `extend type Query` without a base definition, diverging from lowering.
- Method: P1.
- Outcome: NOT_REPRODUCED as a defect. Lowering accepts the extension-only types and the resolver treats them as roots; listing, compile and selection agree with each other. graphql-js would reject extending an undefined type, but that is lowering's leniency, not root resolution, and it predates the PR.

### M-A-4: schema identity does not record roots (P3)

- Hypothesis: the PR makes two schemas with identical types but different root sets behave differently, while `compile_operation_artifact` gives them the same `schema_id`.
- Method: compile `query P { ping }` against (a) `schema { query: Query }` + `type Query` + `type Mutation` and (b) the same types with no schema definition; compile `mutation M { doThing }` against both.
- Oracle: spec 3.3.1 says (a) has no mutation root and (b) does, so they are different schemas; the #1110 decision's principle ("canonicalization must never erase a semantic distinction").
- Outcome: CONFIRMED_FINDING (M-F-1). Both have `schema_id = 5ae6e80f711f334fdb5ee7dcbf590699862e24030b3fd91944db511ed22e54ff`, and the query artifacts have the same `artifact_id`. The mutation compiles against (b) with that `schema_id`, and fails against (a) with the new diagnostic.
- Source: `schema_id` is `compute_registry_hash(&ir)` (apollo.rs `compile_operation_artifact`); `WesleyIR` has `version`, `metadata`, `types`, `directive_definitions` and no root fields (wesley-ir/src/ir.rs line 20 onward).

### M-A-5: normalization round trip after the PR (P4)

- Hypothesis: `normalize_schema_sdl` drops the `schema` block, so after this PR the normalized SDL has a different root set from its input.
- Method: P4 on schema (a) from M-A-4.
- Outcome: CONFIRMED_FINDING (M-F-2). Normalized output has no `schema` block. `list(original) = [(Query, Query, ping)]`; `list(normalized) = [(Mutation, Mutation, doThing), (Query, Query, ping)]`.

### M-A-6: spec validation rules on roots

- Hypothesis: root resolution silently accepts schemas that 3.3.1 forbids.
- Method: P6 (two `schema` definitions), P7 (`schema { query: Root, mutation: Root }`), P9 (implicit schema with `type Query` and `extend schema { query: Other }`).
- Oracle: spec October 2021, 3.3.1 as fetched: "a document must include at most one schema definition"; "The query, mutation, and subscription root types must all be different types if provided." 3.3.2: "The Schema must already be defined."
- Outcome: CONFIRMED_FINDING (M-F-3), pre-existing. P6 merges the two definitions into one root set; P7 lists `Root.ping` as both a query and a mutation; P9 drops `Query.ping` and lists only `(Query, Other, pong)`.

### M-A-7: is the root model usable by #1104

- Hypothesis: `RootTypes`/`resolve_root_types` are `pub(super)` and so invisible to normalization, or the PR body's rule for when a `schema` block may be omitted is wrong.
- Method: SOURCE. `normalize_schema_sdl` is in `adapters/apollo.rs`, the parent module of `schema_roots`, so `pub(super)` items are visible to it. Checked the PR body's rule ("no `schema` block exactly when, for every kind, the slot equals the default name if an object type of that name exists, and is `None` otherwise") against P4's schema: mutation slot is `None` while `type Mutation` exists, so the rule requires a block. That matches the #1110 contract rows.
- Outcome: NOT_REPRODUCED. One limit: the rule depends on the same "object type defined or extended" test as `implicit_root_types`; #1104 must use the same test, or the two can disagree (for example on extension-only types, P1).

### M-A-8: build and lint on the head

- Outcome: NOT_REPRODUCED. `cargo test -p wesley-core` and `cargo clippy -p wesley-core --all-targets -D warnings` both exit 0 (private target). Workspace-wide build, other crates' tests, and fmt were not run.

### M-A-9: mutation testing of the new tests

- Outcome: NOT_ATTEMPTED. No mutant was run because of budget. Suggested mutant for a later phase: `implicit-roots-ignore-extensions` (drop the `ObjectTypeExtension` arm in `implicit_root_types`); by source reading, no test in `explicit_schema_roots.rs` would detect it.

## Findings

### M-F-1: `schema_id` and `artifact_id` do not distinguish root sets that this PR now treats as different

- Status: CONFIRMED. Basis: EXECUTED (P3) and SOURCE (`WesleyIR` has no root fields).
- Impact: a consumer that admits an operation artifact by comparing its `schema_id` with the `schema_id` of its own schema → that consumer, holding schema (a) → accepts a mutation artifact compiled against schema (b), although under (a) that mutation is not an operation and Wesley itself refuses to compile it. The trigger, a consumer that trusts `schema_id` alone, is a hypothesis; I found no such consumer in wesley-core.
- Severity: MODERATE (identity conflation, bounded to schemas that differ only in root bindings). UNKNOWN downstream use could raise it.
- Origin: EXPOSED. The IR has never recorded roots, so custom-named explicit roots already collided with implicit forms before this PR; the PR adds the default-name-omission case (before it, (a) and (b) had the same roots).
- Intentionality: UNKNOWN. Disclosure: the PR body says "No public Rust signature, L1 IR, registry hash or wire format changes", which is accurate, but nothing tells the #1104 author or the maintainer that `schema_id` erases the distinction the #1110 decision protects for normalized SDL.
- Disposition: INVESTIGATE (whether the #1110 principle covers `schema_id`); FOLLOW_UP otherwise. Not decision-blocking for this PR's stated scope by itself.
- Next check: whether any consumer of `OperationArtifact.schema_id` exists (wesley-bin, wasm, registration descriptor), and whether #1104 changes `schema_id` or only the normalized-SDL hash.

### M-F-2: `normalize_schema_sdl` output has a different root set from its input

- Status: CONFIRMED. Basis: EXECUTED (P4).
- Impact: a user who normalizes a schema with `schema { query: Query }` beside `type Mutation`, then lists or compiles against the normalized SDL → gets `Mutation.doThing` as a mutation operation the original schema does not have.
- Severity: MODERATE.
- Origin: PRE_EXISTING (the dropped bindings are the #1035/#1104 bug), EXPOSED by this PR for the default-name case.
- Disclosure: DISCLOSED to the maintainer through #1110, which makes #1104 and #1106 joint prerequisites of `0.4.0-alpha.3`.
- Disposition: FOLLOW_UP, owned by #1104. Decision relevance: does not block merging #1106 alone, but supports holding the release until #1104 lands, as already decided.

### M-F-3: root resolution does not enforce 3.3.1 or 3.3.2 validation

- Status: CONFIRMED. Basis: EXECUTED (P6, P7, P9) and spec text as fetched.
- Impact: an author with a spec-invalid schema (two `schema` definitions, one type bound to two kinds, or an implicit `Query` rebound by `extend schema`) → gets operations listed and compiled from it with no error; in P9 the fields of `type Query` silently stop being operations.
- Severity: LOW.
- Origin: PRE_EXISTING. Same results before the PR by source reading (the old code also applied bindings in order and never validated them). P9 is the query-kind form of #1115, which is scoped to mutation; #1115's stated approach ("refuse an extension binding for a kind that already has a root") would cover all three kinds.
- Disclosure: the mutation case is DISCLOSED (#1115); P6, P7 and the query case are UNDISCLOSED.
- Disposition: FOLLOW_UP. A small documentation inaccuracy rides on this: the CHANGELOG entry says that on an implicit-root schema `extend schema` bindings "add to the default roots", but P9 shows they also replace them; the README says "add to or replace them", which matches the code.

## Unexamined or untried

- Workspace-wide `cargo test`, `cargo fmt --check`, and the wasm or CLI crates.
- A replay of the PR's reported RED runs on commits 2c36ccd3 and 8be8a707.
- Mutation testing (M-A-9).
- graphql-js behaviour, checked from memory only: `buildASTSchema` assigns the default-named types when there is no schema definition and lets them override extension bindings. That is relevant to #1115, not to this PR.
