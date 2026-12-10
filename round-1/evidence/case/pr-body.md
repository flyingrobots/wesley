<!-- markdownlint-disable MD041 -->

## Linked issue

Closes flyingrobots/wesley#1040

Root resolution here is the base that #1104 (normalized SDL root bindings, #1035) builds on, per the decision on #1110. #1104 should reuse `resolve_root_types` rather than re-reading schema bindings; see "Approach".

## Kind of change

- [ ] Refactoring: no test and no golden file changes
- [ ] New feature: adds tests, edits none
- [x] Bug fix: adds a test that was observed red on the unfixed code
- [ ] Behavior change: the only kind that edits an existing expectation

No existing test expectation is edited. All the test changes are in the new file `crates/wesley-core/tests/explicit_schema_roots.rs`.

## Problem

`RootTypes` in `crates/wesley-core/src/adapters/apollo/schema_roots.rs` set the query, mutation and subscription roots to `Query`, `Mutation` and `Subscription` before it read any `schema { ... }` definition. In a schema with an explicit query-only root, an ordinary `type Mutation` object was still listed as a mutation root, and a mutation against it compiled to an artifact.

The same defaults applied whether or not those types existed. A mutation against an implicit-root schema with no `Mutation` type failed late, with `Schema root operation 'createThing' not found for Mutation`, instead of reporting that the schema has no mutation root.

## Invariant affected

Only bound operation roots contribute fields to `list_schema_operations_sdl`, `compile_operation_artifact` and `resolve_operation_selections_with_schema_input`. The rules, from the GraphQL specification (October 2021, sections 3.3.1 and 3.3.2):

- With a `schema` definition, only the kinds it binds, plus any bound by `extend schema`, have a root. An omitted kind stays absent even if a type of the default name exists.
- Without a `schema` definition, each kind defaults to the object type named `Query`, `Mutation` or `Subscription`, only when the document defines or extends that type. `extend schema` bindings add to or replace those defaults. They do not remove the others, because an extension extends the original schema.

## Approach

- Each `RootTypes` slot is an `Option<String>`.
- `resolve_root_types(&cst::Document) -> Result<RootTypes, WesleyError>` (`pub(super)` in `adapters::apollo::schema_roots`) builds the effective root map. It starts from no roots when a `SchemaDefinition` is present. Otherwise it starts from the default names of the object types the document defines or extends. It then applies the `schema` and `extend schema` bindings in document order.
- `RootTypes::root_type_name(OperationType) -> Option<&str>` reads one slot. `root_for_operation` and the operation listing both go through it.
- An operation of an absent kind fails with `WesleyError::LoweringError { area: "operation", message: "Schema does not define a <kind> root operation type" }`.

For #1104: parse once, then call `schema_roots::resolve_root_types(&document)` and read `root_type_name(OperationType::Query | Mutation | Subscription)`. A schema needs no `schema` block in normalized SDL exactly when, for every kind, that slot equals the default name if an object type of that name exists, and is `None` otherwise.

## Alternatives rejected

- Checking `RootTypes::declared` in each caller. It would duplicate root-presence logic and leave the operation listing inconsistent with compilation.
- Treating any `extend schema` root binding as making the schema explicit. On an implicit-root schema this would drop the default `Query` root. Section 3.3.2 describes an extension as extending an original schema, for example by adding operation types, not as replacing its roots.

## Failure modes

- A query, mutation or subscription whose kind has no root in the schema returns `WesleyError::LoweringError` (`area = "operation"`, `Schema does not define a <kind> root operation type`). `resolve_operation_selections_with_schema_input` reports it as `SelectionInput::Operation`.
- A root bound by `schema` or `extend schema` to a type that does not exist is still reported as a schema failure (`Schema root operation type '<name>' is not defined`), unchanged.
- Not handled specially: an implicit-root schema that defines `type Mutation` and also has `extend schema { mutation: Other }`. Section 3.3.2 makes this invalid. Wesley binds `Other` and treats `Mutation` as an ordinary object.

## Tests added

All in `crates/wesley-core/tests/explicit_schema_roots.rs`. The oracle is the GraphQL specification, sections 3.3.1 and 3.3.2.

| Test | Red observed at | Green at |
| --- | --- | --- |
| `explicit_query_only_schema_omits_ordinary_mutation_object` | `2c36ccd3` (author's report: 4 failed, 2 passed) | `8a610a9c` |
| `explicit_query_only_schema_omits_ordinary_subscription_object` | `2c36ccd3` | `8a610a9c` |
| `explicit_mutation_only_schema_omits_ordinary_query_object` | `2c36ccd3` | `8a610a9c` |
| `schema_extension_fills_omitted_slot_without_populating_other_omitted_slots` | `2c36ccd3` | `8a610a9c` |
| `implicit_root_schema_control_lists_and_compiles_all_three_operation_kinds` | control, passes on both | `2c36ccd3` |
| `explicit_schema_with_all_declared_roots_lists_and_compiles_custom_names` | control, passes on both | `2c36ccd3` |
| `implicit_root_schema_without_mutation_type_has_no_mutation_root` | `8be8a707`: failed with `Schema root operation 'createThing' not found for Mutation` | `d6397e57` |
| `schema_extension_adds_mutation_root_to_implicit_root_schema_and_keeps_default_roots` | not red on unfixed code; it pins existing behavior | `8be8a707` |

For the last test, a mutation was run at authoring time. When `extend schema` was made to switch the resolver into explicit mode, the listing assertion failed with `left: [(Mutation, "RootMutation", "doThing")]`. The file was then restored.

The red runs for the first four tests are the original author's observations, as reported in the PR comment. They were not replayed in this update.

## Format and API compatibility

- No public Rust signature, L1 IR, registry hash or wire format changes. `RootTypes`, `resolve_root_types` and `root_type_name` are `pub(super)`.
- Observable change: catalog listing and artifact compilation no longer treat an unbound `Mutation` or `Subscription` object in an explicitly rooted schema as a root. A mutation or subscription against a schema without that root now returns the specific missing-root diagnostic instead of a later field-lookup error.

## Determinism implications

None. Root resolution is a pure function over the CST definitions, in document order.

## Security implications

None.

## Checklist

- [x] One purpose, and small enough to review rigorously
- [x] `cargo xtask preflight` passes
- [ ] `cargo xtask legacy-preflight` passes, if Node tooling or the lockfile changed (not applicable: neither changed)
- [x] No file over a limit in `docs/rust-standard.md` grew, and no ledger count rose
- [x] The page that describes changed behavior is updated, and `CHANGELOG.md` has an entry
- [ ] No widened permissions or secrets in workflows (not applicable: no workflow changed)
- [ ] Follow-on work is filed as issues (none identified)

Merged with a merge commit. No rebase, no squash.

