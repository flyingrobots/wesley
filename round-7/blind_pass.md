# Blind pass: wesley-pr1104-r7

Combined Holmes (verification) and Moriarty (falsification) pass, by one fresh agent. Plain voice.

## Basis

- Case: wesley-pr1104-r7, round 7, blind code pass. Reviewer: a fresh agent context (Claude, Opus 5.5). I wrote none of the code under review.
- Candidate: `05f574c0e53d8d68bc42e6d016e943fa1cce66b7` (confirmed with `git rev-parse HEAD` in tree-blind). Range `713a6cd0..05f574c0`, 18 files, +1782/-132.
- Read: both role packets (blind-holmes.md in full, the Moriarty role section of blind-moriarty.md), the three exhibits (pr-body.md, issue-1035.md, issue-1110.md), AGENTS.md (in my context), the full diff of the production files, normalized_schema_definition.rs, schema_directive_spelling.rs and schema_roots.rs in full, normalized_schema_roots.rs in full, the generated_contracts.rs diff, the CHANGELOG, README, architecture.md and testing-standard.md diffs, the CLI golden fixture pair, and apollo-parser 0.8.7's string and block-string decoding (`node_ext.rs`).
- Not read: docs/rust-standard.md and docs/testing-standard.md in full (only the diff of the latter); normalized_schema_description.rs and normalized_schema_directive_arguments.rs beyond test names and oracle comments. No prior findings, earlier rounds, other roles' evidence, PR comments or the evidence branch.
- Execution: local cargo in the subject tree (build/test/clippy only) and in the fault tree (one probe test file plus five faults, one at a time). Shared target dir `target-blind`. No network beyond cargo's cache. No sandbox beyond separate directories. Disk before the first build: 226 GiB free; after the final `cargo clean` (1.8 GiB removed): 219 GiB free.
- Stateful code review reference: not applicable. The change has no polling, retries, saved evidence or readiness state.

## Executed checks (subject tree, unmodified)

| Command | Result |
| --- | --- |
| `cargo test --locked -p wesley-core --test normalized_schema_roots --test normalized_schema_description --test normalized_schema_directive_arguments --test generated_contracts` | 15 + 7 + 12 + 9 passed, 0 failed |
| `cargo test --locked -p wesley-bin --test cli normalize_sdl` | 5 passed, including `normalize_sdl_keeps_the_schema_description_directives_and_root_bindings` |
| `cargo clippy --locked -p wesley-core --all-targets -- -D warnings` | clean |
| `wesley --human normalize-sdl --schema test/fixtures/composition/game.graphql` (run from the write directory) | refused: `duplicate non-repeatable directive '@wes_import' at SCHEMA 'schema'`, as the CHANGELOG says |
| same for `core-ext.graphql` | `extend schema @wes_import(from: "core.graphql") @wes_package(name: "test.core")` followed by the type |

`cargo xtask preflight` was not run. Neither was the 46-file differential against `main`: it would need a second build at the base commit, and I may not check that out.

## Claims (Holmes)

| ID | Claim | Assessment | Basis | Evidence |
| --- | --- | --- | --- | --- |
| H-C-1 | #1035 acceptance: a custom query root plus an extension-added mutation root survive normalizing; operations listed before and after are equal; a second normalization is byte-identical; an implicit-root control exists | SUPPORTED | SOURCE, EXECUTED | `normalizing_custom_query_and_extended_mutation_roots_preserves_operations_and_is_idempotent`, `implicit_root_schema_normalizes_without_a_schema_definition` (normalized_schema_roots.rs L34-114) pass |
| H-C-2 | Explicit bindings equal to the implicit defaults normalize to the implicit bytes | SUPPORTED | SOURCE, EXECUTED | schema_roots.rs L171-174 compares all three slots with `implicit_root_types`; two core tests and the 343-document family pass |
| H-C-3 | Different bindings give different digests, and an omitted root beside a default-named type stays omitted | SUPPORTED | SOURCE, EXECUTED | The `Definition` form lists every effective root (normalized_schema_definition.rs L70-88); `resolve_root_types` reads a kind missing from a written definition as absent; family test: 118 meanings, 118 normal forms; fault 1 killed |
| H-C-4 | Reordered root declarations share one form | SUPPORTED | SOURCE, EXECUTED | Fixed write order query, mutation, subscription; `reordered_root_declarations_have_one_normal_form` |
| H-C-5 | Normalizing normalized SDL gives identical bytes | SUPPORTED within the tested families and my 21 probes | EXECUTED | Family tests (343 rooted, 4096 described); probe fixed point held for every accepted input |
| H-C-6 | Parse, normalize, parse again preserves semantics (operations and IR) | SUPPORTED within tested inputs | EXECUTED | Family test compares operations and IR; my probes P1-P17 compare operations and IR (all equal) |
| H-C-7 | Schema extensions, schema-level directives and descriptions are not silently lost | SUPPORTED | SOURCE, EXECUTED | Fault 5 (drop `extend schema` directives) killed by 15 tests; description family; CLI golden |
| H-C-8 | Documents without a `schema` definition or extension normalize to the same bytes as before | SUPPORTED by source; differential NOT re-executed | SOURCE | With no definition or extension, the form is `ImplicitRoots` with no directives, so `render_schema_definition` returns `None` (L68). The moved `render_graphql_value` and `list_item_type_reference` are equivalent to the old code: `get(1..)` on a non-empty vector, and `first()` in place of `[0]` after the emptiness test |
| H-C-9 | `normalize_schema_sdl` still lowers exactly as `lower_schema_sdl` did | SUPPORTED | SOURCE | `parse_and_lower` is `lower_document(&parse_document(sdl)?)` (schema_types.rs L107-109), which is what the new code calls |
| H-C-10 | Schema-level directive arguments: a repeated argument or object field is refused; nesting is bounded at 64 and refused past it; the order is pinned by a test | SUPPORTED | SOURCE, EXECUTED | schema_directive_spelling.rs L95-102, L170-173, L33-44; fault 4 (off-by-one) killed by the at-the-limit test, which calibrates it; the PR body says that test had no fault of its own |
| H-C-11 | CHANGELOG number spellings: `1e2` becomes `100.0`, `-0` becomes `0`; wide integers keep their digits | SUPPORTED | EXECUTED | Probe P1 output: `@wes_n(a: 100.0, b: 0, c: 18446744073709551616, d: -9223372036854775809)` |
| H-C-12 | Digest change disclosed in CHANGELOG.md | SUPPORTED | SOURCE | CHANGELOG diff: changed and unchanged digests, refusals, open questions |
| H-C-13 | PR body test counts: 15 / 7 / 12 / 4 new family / 1 CLI golden | SUPPORTED | EXECUTED | Test run counts; the generated_contracts diff adds 4 tests |
| H-C-14 | testing-standard.md: "4,096 seeds that give 2,801 distinct schema descriptions" | SUPPORTED | INFERENCE | 7 non-empty pieces at lengths 0 to 4: 1+7+49+343+2401 = 2801 |
| H-C-15 | New tests execute code and never search documentation or source text | SUPPORTED | SOURCE | No `include_str!`, `read_to_string` or `.contains(` in the three new test files; every test calls the public API |
| H-C-16 | Joint regression coverage of root resolution (#1040 / PR 1106) and normalization | SUPPORTED at suite level, with a gap (M-F-1) | EXECUTED | Fault 3 killed only by the #1040 test in explicit_schema_roots.rs |

## Attempts (Moriarty)

| ID | Hypothesis | Method | Outcome |
| --- | --- | --- | --- |
| M-A-1 | Lone or braced surrogate escapes in a schema description crash the decoder (`char::from_u32(..).unwrap()` in apollo-parser) | Probes P7, P7b, P7c | NOT_REPRODUCED: the lexer refuses both with a ParseError before decoding |
| M-A-2 | The quoted-description path (serde_json escaping) mis-spells DEL, C1 controls, BOM, U+2028, astral characters, NUL or an escaped `"""` | Probes P6, P6b, P9, P10 | NOT_REPRODUCED: fixed point and IR equality hold; quoted or block form as documented |
| M-A-3 | The block-string test misjudges indentation and blank lines | Source review against apollo-parser `unescape_block_string`; probes P11, P11b, P17-P17c | NOT_REPRODUCED. A tab-only first line is handled correctly; fault 2 shows the generated fixed point detects mishandling |
| M-A-4 | A brace-less `schema @a` rescued by an `extend schema` binding loses or gains roots | Probe P2 | NOT_REPRODUCED: written as `schema @a { mutation: M }`, operations equal (Query is correctly not a root) |
| M-A-5 | A description before `extend schema` is silently dropped | Probe P3 | NOT_REPRODUCED: ParseError |
| M-A-6 | An extension-only default-named type (`extend type Mutation`) breaks the implicit comparison | Probes P4, P4b | NOT_REPRODUCED at the head: operations and IR equal before and after |
| M-A-7 | A non-repeatable directive on both `schema` and `extend schema` normalizes to a duplicate | Probes P5, P12 | NOT_REPRODUCED: lowering refuses first |
| M-A-8 | One type serving two kinds, empty containers, a document with only `extend schema @x`, a subscription-only implicit schema | Probes P13-P16 | NOT_REPRODUCED |
| M-A-9 | Fault `implicit-roots-compare-ignores-subscription` | Fault tree, family and core tests | CONFIRMED kill (family: 118 meanings, 107 forms; seed 326 lost the subscription) |
| M-A-10 | Fault `block-string-blank-line-ignores-tab` | Fault tree | Killed by the generated fixed-point test only (seed 3072, `"\t"`). The injectivity test and all 7 tests in normalized_schema_description.rs passed under the fault |
| M-A-11 | Fault `implicit-roots-ignore-type-extensions` (root model shared with #1040) | Fault tree, whole wesley-core suite | Killed only by `implicit_root_schema_counts_extension_only_mutation_type_as_root` (pre-existing, explicit_schema_roots.rs). No test this PR adds failed. Under the fault, probe P4b showed the normalizer changing meaning: operations before `[Query]`, after `[Mutation, Query]` |
| M-A-12 | Fault `literal-depth-bound-off-by-one` | Fault tree | Killed by `schema_directive_argument_nested_to_the_limit_normalizes` |
| M-A-13 | Fault `extension-schema-directives-dropped` | Fault tree | Killed by 15 tests in two files |

Every patch, command and output is saved under `faults/` (`<name>.patch`, `<name>.result.md`). After each fault, `git status --short` in the fault tree showed only the untracked probe file. The probe source is `blind_probe.rs`. It stays in the fault tree as an untracked file, with a copy in this directory. The probe output is summarized above and was not saved verbatim; rerun it with `cargo test --locked -p wesley-core --test blind_probe -- --nocapture` in the fault tree.

## Findings

### M-F-1: no normalization test feeds an extension-only default-named root type

- Related: H-C-16; acceptance "joint regression coverage" of #1040 and normalization.
- Status: CONFIRMED (the coverage gap). Basis: EXECUTED (fault `implicit-roots-ignore-type-extensions`, probe P4b under the fault), SOURCE.
- Mechanism: `schema_definition_form` and the test oracle `list_schema_operations_sdl` both use `implicit_root_types`/`resolve_root_types`. The generated family builds no `extend type` documents, so a change to how the shared root model treats type extensions moves normalization meaning without failing any test this PR adds. The pre-existing #1040 listing test does catch the fault, so the suite as a whole detects it.
- Impact: trigger: a future change to `implicit_root_types` that also changes a listing test's expectation. Affected: wesley-core maintainers. Consequence: the normalization contract has no witness of its own for this input class. No current defect.
- Severity: INFORMATIONAL. The suite kills the fault today, and the behavior at the head is correct (P4, P4b).
- Prevalence: one input class (default-named roots defined only through `extend type`). Origin: INTRODUCED (coverage of new code). Intentionality: UNKNOWN. Disclosure: UNDISCLOSED to maintainers.
- Disposition: FOLLOW_UP. Decision relevance: does not prevent the decision. The acceptance asks for joint coverage, and the suite provides it.
- Next check: add P4/P4b-style documents (an `extend type Mutation`, with and without a `schema` definition) to the rooted family or as a core test, and confirm that fault 3 then fails a normalization test.

### M-F-2: the 30-value description fixed-point test does not detect a tab-only blank line

- Related: the PR body's statement that the fixed point and injectivity together show "the value reads back unchanged".
- Status: CONFIRMED (observation). Basis: EXECUTED (fault `block-string-blank-line-ignores-tab`).
- Mechanism: under the fault, `"\t"` is written as `"""\t"""`, which reads back as `""`. The generated family's fixed-point test catches it. `normalized_sdl_with_any_schema_description_is_a_fixed_point` (30 named values) and the injectivity test do not. Injectivity alone does not establish read-back. The body's inference is sound only together with the fixed point, and only over inputs whose read-back stays inside the tested family.
- Impact: no adverse consequence today. The generated test is the effective guard. Severity: INFORMATIONAL. Disposition: ACCEPTED (basis: a maintained test detects the fault). Decision relevance: none.

No other findings. I found no defect at the head within the examined scope.

## Untried vectors and limits

- I did not re-execute the 46-file digest differential against `main` (H-C-8 rests on source reasoning).
- `cargo xtask preflight` and `legacy-preflight` were not run. Only wesley-core clippy and the targeted tests were.
- Root bindings to missing or non-object types, duplicate bindings, the order of differently named directives, numbers, and lowering's own recursion depth are excluded by the header and were not pursued. P8 (an interface named `Query` bound as the query root) normalizes stably but lists no operations, which belongs to #1115.
- Probes are finite examples. They certify nothing beyond their inputs.
- Description and directive-argument tests were judged by name, oracle comment and the faults above, not read line by line.
