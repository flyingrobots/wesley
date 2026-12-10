# Blind code pass: wesley-pr1104-r1

Combined Holmes and Moriarty briefs, one labeled pass, fresh context. Candidate `4ca023d30aff46613a1502fcdc534c741f9a4d8a`, base `713a6cd0eee2cf7679d3d77de7baad80008f1822`. Local IDs: B-C-n (claims), B-A-n (attempts), B-F-n (findings). This pass issues no case verdict.

## Summary

The root-binding work holds under every input I tried: bindings survive normalization, equivalent spellings share one normal form, an omitted root stays omitted, and the two mutants I ran were killed by the tests that should kill them.

One confirmed finding (B-F-1): the schema description, which this change starts writing into normalized SDL, is rendered by a block-string writer that does not round-trip. A description with an indented continuation line (a Markdown list, for example) changes on a second normalization, and a description that ends in a double quote produces normalized text that does not parse. Both contradict rows of the #1110 contract table on the surface this change adds. The same writer has the same defect for type descriptions on the base, so the mechanism is older than this change.

One informational note (B-F-2): two schemas that differ only in the order of differently named schema directives share a digest. The CHANGELOG discloses the ordering rule.

## Basis

### Read

- Both packets in full; `exhibits/issue-1035.md` and `exhibits/issue-1110.md`. I did not read `exhibits/pr-body.md`, any other `evidence/` directory, any other `tree-*` directory or any other packet.
- The full diff of the range for `CHANGELOG.md`, `crates/wesley-bin/tests/cli/schema.rs`, `crates/wesley-core/README.md`, `crates/wesley-core/src/**`, `docs/architecture.md`, `docs/testing-standard.md`, `test/fixtures/normalized-sdl/schema-definition*`, and `crates/wesley-core/tests/generated_contracts.rs`.
- In full at the head: `crates/wesley-core/src/adapters/apollo.rs`, `crates/wesley-core/src/adapters/apollo/schema_roots.rs`, `crates/wesley-core/tests/normalized_schema_roots.rs`.
- In part: `crates/wesley-core/src/domain/normalized_sdl.rs` (`render_normalized_sdl`, `render_directives`, `render_directive`, `push_description`), `crates/wesley-core/src/adapters/apollo/schema_types.rs` (`parse_and_lower`, the schema-directive part of `lower_document`), `crates/wesley-bin/tests/cli/schema.rs` lines 1-80, `test/fixtures/cli-canon/qw.graphql` lines 1-12.
- `AGENTS.md` (as supplied). `docs/testing-standard.md` and `docs/rust-standard.md` were read only where the diff touches them or a grep landed; I did not read either in full.

### Ran (all EXECUTED in the candidate worktree, repository root as working directory)

| Artifact | Command | Result |
| --- | --- | --- |
| `run-01-pr-tests.txt` | `cargo test --locked -p wesley-core --test normalized_schema_roots --test generated_contracts` | 7 + 13 passed, exit 0 |
| `run-02-blind-probe.txt` | `cargo test --locked -p wesley-core --test blind_probe -- --nocapture --test-threads=1` | observational probe, exit 0 |
| `run-03-realistic-descriptions.txt` | `cargo test --locked -p wesley-core --test blind_probe probe_realistic_block_descriptions -- --nocapture` | observational probe, exit 0 |
| `run-04-cli-normalize-sdl.txt` | `cargo test --locked -p wesley-bin --test cli normalize_sdl` | 5 passed, exit 0 |
| `run-05-mutant-description-guard-dropped.txt` | the commands of run-01 and run-04 with `mutant-description-guard-dropped.patch` applied | core exit 101, CLI exit 0 |
| `run-06-mutant-implicit-check-query-slot-only.txt` | the same with `mutant-implicit-check-query-slot-only.patch` applied | core exit 101, CLI exit 0 |

The probe source is `blind_probe.rs` (copied from `crates/wesley-core/tests/blind_probe.rs`, a new untracked file left in the worktree). The probe prints what the public functions return and asserts nothing, so its "ok" lines are not passes of any contract; the printed facts are the evidence. Machine paths in the saved outputs were replaced with `<worktree>`.

### Handling events

- **In-place mutation.** Both mutants were applied by editing `crates/wesley-core/src/adapters/apollo/schema_roots.rs` in the candidate worktree and reversing the edit by hand, as my original assignment allowed. A later instruction from the commissioning agent forbade in-place mutation. Both edits were already reversed when it arrived; `git status --short` then showed only `?? crates/wesley-core/tests/blind_probe.rs`, `git diff --stat` was empty, and `HEAD` was the sealed head. I ran no further mutants.
- The probe ran `normalize_schema_sdl` over every `.graphql` file in the worktree (read only). No CLI command was run outside `cargo test`.

### Isolation

No sandbox beyond the separate worktree. No network use was requested; cargo reported no downloads. No limits on CPU, memory or time were set.

### Not examined

- The base commit was never built, so every "before this change" statement is source inference from the diff, not execution.
- `compile_operation_artifact`, `resolve_operation_selections_with_schema_input` and the `wesley schema operations` / `emit` commands against normalized text. They share `resolve_root_types` with the path I did test.
- `cargo xtask preflight`, clippy, formatting, the Node package, the Wasm bridge, CI configuration.
- `docs/rust-standard.md` compliance of the new code beyond reading it.
- The oracle independence of the #1106 root resolver itself: the generated tests derive "meaning" from `list_schema_operations_sdl`, which uses the same `resolve_root_types` the normalizer uses. A wrong resolver would be wrong on both sides. That resolver's own tests were out of my reading.
- Descriptions on fields, arguments, enum values and directive definitions; I ran the control on type descriptions only.
- Whether any consumer outside this repository pins a digest.

## Claims

### B-C-1

- **Proposition:** For a schema with an explicit custom query root and a mutation root added by `extend schema`, the normalized text lists the same operations, lowers to the same IR, and is a fixed point of normalization.
- **Source:** issue 1035 acceptance.
- **Assessment:** SUPPORTED. **Basis:** SOURCE, EXECUTED.
- **Evidence:** `crates/wesley-core/tests/normalized_schema_roots.rs` lines 34-105 (passes, `run-01-pr-tests.txt`); `run-02-blind-probe.txt` case `readme-listing-3`.
- **Limits:** IR equality does not see roots (the IR does not record them); the operations comparison is what carries the claim.

### B-C-2

- **Proposition:** Implicit roots, and explicit bindings that equal them, normalize to the same bytes and digest (#1110 row 1).
- **Assessment:** SUPPORTED. **Basis:** SOURCE, EXECUTED.
- **Evidence:** `schema_definition_form`, `crates/wesley-core/src/adapters/apollo/schema_roots.rs` lines 144-178; tests at `normalized_schema_roots.rs` lines 116-143; the 343-document family in `generated_contracts.rs` (`rooted_schemas_share_a_normal_form_exactly_when_they_mean_the_same`); probe cases `query-only-extended` and `default-named-interface` against `default-named-interface-implicit` (equal hash `5907ae89...`).
- **Limits:** "Equal to the implicit defaults" is Wesley's rule (object types named `Query`, `Mutation`, `Subscription` that the document defines or extends). An `interface Mutation` does not count as a default root on either side.

### B-C-3

- **Proposition:** Different root bindings give different digests (#1110 row 2).
- **Assessment:** SUPPORTED for the tested family. **Basis:** EXECUTED.
- **Evidence:** `normalized_schema_roots.rs` lines 145-159; the injectivity assertion in `generated_contracts.rs` ("two meanings share a normal form"), which went RED under mutant `implicit-check-query-slot-only` with "118 meanings, 79 normal forms" (`run-06-...txt`); probe case `one-type-two-kinds`.

### B-C-4

- **Proposition:** A root left out of an explicit `schema` block beside a default-named type stays absent after normalizing, and the digest differs from the implicit form (#1110 row 3).
- **Assessment:** SUPPORTED. **Basis:** SOURCE, EXECUTED.
- **Evidence:** `normalized_schema_roots.rs` lines 161-178, which failed under mutant `implicit-check-query-slot-only`; probe cases `braceless-definition-plus-extension-binding` and `extension-replaces-implicit-query`.

### B-C-5

- **Proposition:** Reordered root declarations, and bindings split between `schema` and `extend schema`, have one normal form (#1110 row 4).
- **Assessment:** SUPPORTED. **Basis:** SOURCE, EXECUTED.
- **Evidence:** `render_schema_definition` writes `query`, `mutation`, `subscription` in fixed order, `crates/wesley-core/src/domain/normalized_schema_definition.rs` lines 46-71; test at `normalized_schema_roots.rs` lines 180-203.

### B-C-6

- **Proposition:** Normalizing already-normalized SDL gives identical bytes (#1110 row 5).
- **Assessment:** REFUTED as a universal statement; SUPPORTED for root bindings and schema directives. **Basis:** EXECUTED.
- **Evidence:** supported side: all 343 generated documents and every root case in `run-02-blind-probe.txt` report `n2 == n1: true`. Refuted side: B-F-1.

### B-C-7

- **Proposition:** Parse, normalize, parse again preserves semantics (#1110 row 6).
- **Assessment:** REFUTED for schema descriptions of the shapes in B-F-1; SUPPORTED for root bindings and schema directives. **Basis:** EXECUTED.
- **Evidence:** as B-C-6.

### B-C-8

- **Proposition:** Existing implicit-root fixtures keep their digests (#1110 row 7).
- **Assessment:** SUPPORTED. **Basis:** SOURCE, EXECUTED, INFERENCE.
- **Evidence:** the two older text goldens and the `directives-and-defaults.normalized.sha256` golden are not in the diff and still pass (`run-04-cli-normalize-sdl.txt`). By source, `render_normalized_sdl` now only prepends the optional schema item to the former output (`crates/wesley-core/src/domain/normalized_sdl.rs`, diff hunk at line 25), and `parse_and_lower` is `lower_document(&parse_document(sdl)?)` (`schema_types.rs` lines 107-109), so the IR fed to the renderer is the same.
- **Limits:** the base was not executed.

### B-C-9

- **Proposition:** Schema extensions, schema-level directives and descriptions suffer no silent information loss (#1110 row 8).
- **Assessment:** SUPPORTED for extensions and directives; SUPPORTED for descriptions on the first normalization only. **Basis:** EXECUTED.
- **Evidence:** tests at `normalized_schema_roots.rs` lines 205-282; CLI golden `schema-definition`; mutant `description-guard-dropped` killed by `schema_description_survives_normalizing` with the description missing from the output (`run-05-...txt`). The first normalization keeps distinct descriptions distinct (different `n1 hash` values across `run-02`), but see B-F-1 for what the text means when read back.
- **Limits:** directive order between differently named directives is not kept (B-F-2).

### B-C-10

- **Proposition:** The CHANGELOG names the repository fixtures whose digests change: `test/fixtures/cli-canon/qw.graphql` and `collision`, `core`, `core-dup`, `core-ext` under `test/fixtures/composition/`, all through schema-level directives or a description.
- **Assessment:** SUPPORTED. **Basis:** EXECUTED, INFERENCE.
- **Evidence:** `probe_repository_fixture_sweep` in `run-02-blind-probe.txt`: of 49 `.graphql` files, exactly those five plus the two new `schema-definition` fixtures normalize with a schema line; no file is refused in the `schema` area. `qw.graphql` binds `query: Query` beside `type Query`, so its change comes from its description and directive.
- **Limits:** "changed" is inferred from the presence of a schema line, since the rest of the rendering is unchanged by source. The 11 files that fail to normalize fail for other reasons I did not classify, and I did not confirm they also failed on the base.

### B-C-11

- **Proposition:** "nothing pinned their digests" (CHANGELOG).
- **Assessment:** SUPPORTED within the repository. **Basis:** SOURCE.
- **Evidence:** the only `.sha256` files are `directives-and-defaults.normalized.sha256` and `test/fixtures/cli-canon/qw.canon.sha256`; the latter is read by `crates/wesley-cli-canon/tests/canon_vectors.rs`, not by a normalized-SDL test. The only Rust references to `qw.graphql` are `lower_schema_path` calls in `crates/wesley-bin/tests/cli/cli_canon.rs`.
- **Limits:** grep-based; I did not run the `wesley-cli-canon` tests.

### B-C-12

- **Proposition:** The documentation in the diff describes what the code does: the normal form, the two refusals, README Listing 4, "343 documents", "three `.normalized.graphql` files".
- **Assessment:** SUPPORTED, with one exception. **Basis:** SOURCE, EXECUTED.
- **Evidence:** probe case `readme-listing-3` returns the text of Listing 4; `three-definitions` and the two refusal tests match the stated errors; 7 x 7 x 7 = 343; three `.normalized.graphql` files exist.
- **Exception:** `docs/architecture.md` (new paragraph at line 71) says of the normalized text that "it never erases a distinction in meaning", and names the description among the things kept. For the description shapes in B-F-1 the text written does not mean what the source meant. `docs/testing-standard.md` line 134 lists "`normalize_schema_sdl` is idempotent" as a promise (not in the diff).

### B-C-13

- **Proposition:** The new tests execute code and do not search documentation or source text.
- **Assessment:** SUPPORTED. **Basis:** SOURCE.
- **Evidence:** every new test calls `normalize_schema_sdl`, `list_schema_operations_sdl`, `lower_schema_sdl`, a hash function, or the built binary.

### B-C-14

- **Proposition:** Root resolution (#1106) and normalization have joint regression coverage.
- **Assessment:** SUPPORTED at the `list_schema_operations_sdl` entry point. **Basis:** SOURCE, EXECUTED.
- **Evidence:** `normalizing_a_rooted_schema_preserves_its_operations_ir_and_normal_form` over 343 documents; went RED under mutant `implicit-check-query-slot-only` with a minimal seed and input.
- **Limits:** no test compiles an operation against normalized text; see "Not examined".

## Attempts

### B-A-1: schema description round trip

- **Hypothesis:** the schema description is written with `push_description`, which wraps the value in `"""` and escapes only `"""`; a block string is re-read with indentation and blank-line stripping, so some values will not survive.
- **Attacked contract:** #1110 rows 5, 6 and 8.
- **Method:** `probe_schema_description_fidelity` (14 description shapes written as ordinary strings over `schema { query: Root }`) and `probe_realistic_block_descriptions` (3 block strings as an author would write them). For each: normalize, normalize again, list operations and lower the first result. **Oracle:** the contract rows themselves: second result equals the first, and the first parses. **Control:** `desc-plain`, `desc-flat-continuation`, `block-desc-two-paragraphs` are fixed points.
- **Outcome:** CONFIRMED_FINDING. **Finding:** B-F-1.
- **Artifacts:** `blind_probe.rs`, `run-02-blind-probe.txt`, `run-03-realistic-descriptions.txt`.
- **Limits:** the public API does not expose the schema description, so "meaning changed" is read from the second normalization's bytes.

### B-A-2: same shapes on a type description (control for origin)

- **Hypothesis:** the defect is in the shared writer and predates this change.
- **Method:** `probe_type_description_control`, three shapes on `type Query`.
- **Outcome:** CONFIRMED_FINDING (same mechanism). Here `ir(source)==ir(n1)` is also `false`, because the IR records type descriptions. **Finding:** B-F-1 (origin evidence).
- **Limits:** run at the head only; that the base behaves the same is inference from `push_description` being unchanged in the diff apart from its visibility.

### B-A-3: root-binding edge cases

- **Hypothesis:** some spelling of roots loses or invents a binding, or two meanings collapse.
- **Method:** `probe_root_edge_cases`, 18 documents: one type serving two kinds, brace-less `schema @d` plus a binding from `extend schema`, an extension replacing an implicit query root beside `type Mutation`, a duplicated kind, a root bound to an undefined type, a default name bound but not defined, a default-named interface, an extended-only `Query`, description plus directive on default roots, extension-only directive with no root types, an extension binding with no definition, three definitions, README Listing 3. **Oracle:** operations before and after are equal, the result is a fixed point.
- **Outcome:** NOT_REPRODUCED. Every case kept its operations and was a fixed point; `three-definitions` was refused with the documented error.
- **Observations, not findings:** an empty description (`"" schema { query: Query }`) is written as `""""""` over an explicit `schema` block and so differs from the implicit form; `schema { query: A query: B }` normalizes to `query: B`, matching the resolver's last-wins rule (issue 1115 is excluded from scope).
- **Limits:** finite list; negative only for these inputs.

### B-A-4: schema directive order

- **Hypothesis:** sorting directives by name merges two schemas that differ in directive order.
- **Method:** probe cases `directive-order-b-a` and `directive-order-a-b`.
- **Outcome:** CONFIRMED_FINDING, informational. Both give hash `58f80411...`. **Finding:** B-F-2.

### B-A-5: repository fixture sweep

- **Hypothesis:** the CHANGELOG's list of affected fixtures is incomplete, or a fixture is now refused.
- **Method:** `probe_repository_fixture_sweep`.
- **Outcome:** NOT_REPRODUCED. See B-C-10.

### B-A-6: mutant `description-guard-dropped`

- **Hypothesis:** no test notices if a description on default roots is dropped.
- **Method:** in `schema_definition_form`, remove `description.is_none() &&` from the implicit-form condition. Patch: `mutant-description-guard-dropped.patch`. Applied in place and reversed (see Handling events). **Expected RED:** a schema description on default roots disappears from the output.
- **Outcome:** NOT_REPRODUCED (the safeguard held). `schema_description_survives_normalizing` failed with the output lacking the description and `schema` block, which matches the expected RED. The CLI golden did not fail, because its fixture has custom roots.
- **Artifacts:** `run-05-mutant-description-guard-dropped.txt`.

### B-A-7: mutant `implicit-check-query-slot-only`

- **Hypothesis:** no test notices if the implicit-form check ignores the mutation and subscription slots.
- **Method:** compare only `roots.query` with the implicit query root. Patch: `mutant-implicit-check-query-slot-only.patch`. Applied in place and reversed. **Expected RED:** an omitted or custom non-query root is lost.
- **Outcome:** NOT_REPRODUCED (the safeguard held). Three tests failed for the expected reason: `root_omitted_beside_a_default_named_type_stays_omitted_after_normalizing`, `normalizing_a_rooted_schema_preserves_its_operations_ir_and_normal_form` (minimal input seed 277, a lost subscription root), and `rooted_schemas_share_a_normal_form_exactly_when_they_mean_the_same` (118 meanings, 79 normal forms).
- **Artifacts:** `run-06-mutant-implicit-check-query-slot-only.txt`.

### B-A-8: operations compiled against normalized text

- **Outcome:** NOT_ATTEMPTED (budget). Proposed: compile one operation of each kind against source and normalized text for a custom-root schema and compare artifacts.

### B-A-9: further mutants (remove the two-definition refusal, reorder rendered bindings)

- **Outcome:** NOT_ATTEMPTED, after the instruction against in-place mutation; a throwaway worktree was judged too costly for the remaining budget.

## Findings

### B-F-1: the schema description written into normalized SDL does not round-trip

- **Related:** B-C-6, B-C-7, B-C-9, B-C-12; #1110 contract rows "Normalizing already-normalized SDL: identical bytes" and "Parse, normalize, parse again: semantics preserved"; the acceptance criterion that every row is established and tested.
- **Status:** CONFIRMED. **Basis:** EXECUTED, SOURCE.
- **Evidence:**
  - `crates/wesley-core/src/domain/normalized_schema_definition.rs` line 56 calls `push_description`; `crates/wesley-core/src/domain/normalized_sdl.rs` lines 455-460 write `"""{value}"""` and escape only `"""`. `description_from` (`crates/wesley-core/src/adapters/apollo.rs` lines 202-206) supplies the parsed string value.
  - `run-03-realistic-descriptions.txt`, case `block-desc-markdown-list`: source description `Storefront API\n  - products\n  - checkout`; first normalization writes `"""Storefront API\n  - products\n  - checkout"""`; second normalization writes `"""Storefront API\n- products\n- checkout"""` (`n2 == n1: FALSE`). The list indentation is gone.
  - Same file, case `block-desc-ends-with-quoted-word`: source description `The API we call "storefront"`; the normalized text begins `"""The API we call "storefront""""` and fails to parse: `ParseError { message: "expected definition", line: Some(1), column: Some(1) }` from `list_schema_operations_sdl`, `lower_schema_sdl` and `normalize_schema_sdl`.
  - `run-02-blind-probe.txt`: also not fixed points: `desc-indented-continuation`, `desc-leading-newline`, `desc-trailing-newline`, `desc-carriage-return`, `desc-tab-indent`; also unparseable: `desc-ends-with-quote`, `desc-only-quote`.
  - Control (`probe_type_description_control`): the same shapes on a type description behave the same way.
- **Impact:** a schema whose description has an indented continuation line, a leading or trailing line break, a carriage return, or a final `"` → a consumer who stores the normalized text, or re-normalizes it, or feeds it to any GraphQL reader → either the description read back differs from the source (and a second digest differs from the first), or the normalized text is not valid GraphQL at all. The digest of the first normalization still separates the two descriptions, so no two source schemas collapse on first normalization.
- **Severity:** MODERATE. Bounded to schemas with a schema description of those shapes; for them the canonical text is not a canonical form, and in the trailing-quote case the output of `wesley normalize-sdl` is unusable as SDL. Not HIGH: root bindings and digests of the first pass are unaffected.
- **Prevalence:** UNKNOWN downstream. In this repository, the one fixture with a schema description (`test/fixtures/cli-canon/qw.graphql`) has a single-line description and is unaffected. Indented lists and quoted words in block descriptions are ordinary authoring.
- **Origin:** EXPOSED. The writer and its defect predate the change (type descriptions, B-A-2); the change routes a new kind of description through it. Before the change the schema description was dropped, so these inputs normalized to parseable, idempotent text that lacked the description.
- **Intentionality:** UNKNOWN. **Disclosure:** UNDISCLOSED to all three audiences; the CHANGELOG entry, the README and `docs/architecture.md` say the description is kept, without this limit.
- **Disposition:** REQUIRED_REPAIR is available under rule (a), since two recorded contract rows fail on a surface the change adds and no test covers a multi-line or quote-ending schema description (`schema_description_survives_normalizing` uses `Storefront API`). The front office may weigh that the type-description half is pre-existing and belongs to a follow-up.
- **Decision relevance:** bears on the acceptance criterion "every row of the invariant table is established and tested".
- **Next check:** a test that normalizes a schema whose description is `"a\n  b"` and one ending in `"`, asserting a fixed point and a successful re-parse; confirm on the base that type descriptions behave the same, to settle origin by execution.

### B-F-2: differently named schema directives lose their source order

- **Related:** B-C-9; the #1110 principle.
- **Status:** CONFIRMED. **Basis:** EXECUTED, SOURCE.
- **Evidence:** `run-02-blind-probe.txt`, `directive-order-b-a` and `directive-order-a-b` share hash `58f80411f3a522042a233f48aa672a9f88b16a2a358a0d8b1720876bc9d33538`; `render_directives` sorts by name (`crates/wesley-core/src/domain/normalized_sdl.rs` lines 276-310). The lowered IR also compares equal for the two.
- **Impact:** `schema @b @a` and `schema @a @b` → consumers comparing digests → the two are treated as one schema. Whether that is a semantic distinction depends on whether Wesley treats directive order as meaning; the GraphQL specification says order "may" be significant, and Wesley's IR and its type-level normal form already treat it as not.
- **Severity:** INFORMATIONAL. **Prevalence:** UNKNOWN.
- **Origin:** EXPOSED (the rule is the existing type-level rule, now applied to the schema). **Intentionality:** YES; the CHANGELOG states "Directives are ordered as on types: by name, repeats in source order". **Disclosure:** DISCLOSED to CHANGELOG readers.
- **Disposition:** ACCEPTED is the owner's to give; otherwise FOLLOW_UP. **Decision relevance:** none unless the owner reads the principle as covering directive order.

## Coverage limits and untried vectors

- No execution on the base commit.
- No operation compiled against normalized text (B-A-8).
- No mutant for the two refusals or the binding order (B-A-9).
- Descriptions below type level, non-ASCII and control characters in descriptions other than a carriage return, and very large inputs were not probed.
- The stateful code review reference was not in the packets; I judged it inapplicable (no polling, retries, saved identity or recovery commands in the changed code) and returned no coverage matrix.
