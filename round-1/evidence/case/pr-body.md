Closes flyingrobots/wesley#1035

Implements the decision in flyingrobots/wesley#1110 (option A): normalized SDL keeps the schema's own definition, and schemas that use it get new normalized-SDL digests.

## Problem

`normalize_schema_sdl` and `wesley normalize-sdl` dropped everything a schema says about itself: its operation root bindings (`query`, `mutation`, `subscription`) from `schema` and `extend schema`, its schema-level directives, and its description. Two schemas that differed only there normalized to the same text and the same digest. A schema with custom roots listed two operations before normalizing and none after.

## Invariant affected

Canonicalization must never erase a semantic distinction, and equivalent meanings share one canonical form (flyingrobots/wesley#1110). Normalizing stays idempotent.

## Approach

The normalizer compares roots by meaning, using the root model that flyingrobots/wesley#1040 (PR #1106) introduced: `resolve_root_types` for the effective roots and `implicit_root_types` for the defaults.

| The schema has | Normalized SDL writes |
| --- | --- |
| Roots equal to the implicit defaults, no description, no schema-level directive | Nothing. Same bytes as before. |
| Roots equal to the implicit defaults, no description, schema-level directives | One line: `extend schema @a @b` |
| Any other roots, or a description | One `schema` definition with the description, the directives, and every effective root in the order `query`, `mutation`, `subscription` |
| Two `schema` definitions, or a `schema` definition and no root binding | Refused: lowering error in the `schema` area |

_Table 1. The normal form of a schema's own definition. A kind missing from a written `schema` definition has no root when the text is read back, which is how an omitted root survives._

The form is chosen in `schema_definition_form` (`crates/wesley-core/src/adapters/apollo/schema_roots.rs`) and rendered in the new `crates/wesley-core/src/domain/normalized_schema_definition.rs`.

## The #1110 contract, row by row

Every row is shown by a test that runs the normalizer. `core` is `crates/wesley-core/tests/normalized_schema_roots.rs`; `family` is `crates/wesley-core/tests/generated_contracts.rs`, which generates 343 documents that combine bindings from `schema`, `extend schema` and the default type names.

| Invariant from #1110 | Test |
| --- | --- |
| Implicit roots and explicit bindings that mean the same: same bytes and digest | `explicit_query_binding_without_other_default_types_normalizes_to_the_implicit_bytes`, `explicit_bindings_equal_to_the_defaults_normalize_to_the_implicit_bytes` (core); `rooted_schemas_share_a_normal_form_exactly_when_they_mean_the_same` (family) |
| Different root bindings: different digests | `different_root_bindings_have_different_digests` (core); the same family test (118 meanings, 118 normal forms) |
| A root left out beside a type of the default name: absence preserved, digest differs from the implicit form | `root_omitted_beside_a_default_named_type_stays_omitted_after_normalizing` (core) |
| Reordered root declarations: same digest | `reordered_root_declarations_have_one_normal_form` (core) |
| Normalizing normalized SDL: identical bytes | `normalizing_a_rooted_schema_preserves_its_operations_ir_and_normal_form` (family), and each core test that pins text |
| Parse, normalize, parse again: semantics preserved | The same family test compares the listed root operations and the lowered IR before and after; `normalizing_custom_query_and_extended_mutation_roots_preserves_operations_and_is_idempotent` (core) is the case from #1035 |
| Existing implicit-root fixtures: digests unchanged | `implicit_root_schema_normalizes_without_a_schema_definition` (core); the two existing CLI goldens and the pinned digest in `crates/wesley-bin/tests/cli/schema.rs` pass unchanged; differential run below |
| Schema extensions, schema-level directives and descriptions: no silent loss | `schema_directives_on_an_implicit_root_schema_survive_as_a_schema_extension`, `schema_directives_and_custom_roots_share_one_schema_definition`, `schema_directives_separate_a_schema_from_its_undirected_twin`, `schema_description_survives_normalizing`, the two refusal tests (core); `normalize_sdl_keeps_the_schema_description_directives_and_root_bindings` (CLI golden `test/fixtures/normalized-sdl/schema-definition`) |

_Table 2. Where each invariant of the decision is tested. The #1035 acceptance case and its implicit-root control are the first and seventh rows._

## Digest compatibility

`wesley normalize-sdl --hash`, and `compute_content_hash` over normalized text, change for a schema whose effective roots differ from the implicit defaults, or that has a schema-level directive or a description. They do not change for any other schema. `wesley schema hash` and `compute_registry_hash` do not change for any schema: the L1 IR does not record roots, which flyingrobots/wesley#1121 tracks.

I ran `wesley --human normalize-sdl --hash` from `origin/main` (`713a6cd0`) and from this branch over all 46 tracked GraphQL files other than the `.normalized.graphql` goldens. 29 gave the same digest, 11 are refused by both (operation documents and invalid fixtures), and 6 differ. The 6 are the new fixture from this PR, `test/fixtures/cli-canon/qw.graphql` (description and `@cliTool` on its `schema` definition) and four files under `test/fixtures/composition/` (`extend schema @wes_package`/`@wes_import`). None of the 36 files without a `schema` definition or extension changed. No old digest of the five is stored anywhere in the repository. Two of them, `collision.graphql` and `core-dup.graphql`, shared one digest on `main` although their `@wes_package` names differ; they are now distinct.

The `CHANGELOG.md` entry states all of this, including the two new refusals.

## Alternatives rejected

- Write a `schema` definition whenever the source has one (what this branch did first). Rejected by #1110: `schema { query: Query }` and the implicit form mean the same and must share bytes. It also broke under #1040's root model: an implicit-root schema with `extend schema { subscription: S }` normalized to a definition that bound only the subscription, so the Query and Mutation roots were lost on reading back. The family test found that.
- Options B, C and D of #1110, rejected there.
- Keep emitting the brace-less `schema @directive` form that the parser admits. It is not GraphQL, binds no root, and normalized to text that gained an implicit Query root.

## Failure modes

- Invalid root bindings (duplicates, a binding to a missing or non-object type) are still accepted by lowering and are written as resolved; flyingrobots/wesley#1115 owns rejecting them.
- Schema-level directives are ordered as on types: by name, repeats in source order. Two schemas that differ only in the order of differently named schema directives share a normal form, as they share an IR.

## Tests added

13 tests in `normalized_schema_roots.rs` (12 new, one kept), 2 generated-family tests, 1 CLI golden. Red first: commit `92339db6` holds the tests alone, with 11 failing; its message has the commands and counts. Calibration of the tests that passed on red: forcing a `schema` definition for every schema fails the implicit control; writing a fixed type name fails the distinct-bindings, omitted-root and #1035 tests; swapping the `query` and `mutation` lines fails the reorder test.

## Kind of change

Bug fix, with a deliberate behavior change to this branch's earlier test: the assertion that `schema { query: Query }` and the implicit form have different digests contradicted #1110 and is replaced.

## Format/API compatibility

No public Rust API changes. Normalized SDL text and its digests change as described above. Two inputs that normalized before are now refused.

## Determinism implications

The form depends only on the parsed document. Roots are written in a fixed order; directives are sorted by name.

## Security implications

None identified. The change adds no I/O and no new parser.

