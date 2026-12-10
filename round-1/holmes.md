# HOLMES: verification report, case wesley-pr1104-r1

Role: Holmes (verification), initial inquiry, fresh context. Target: pull request flyingrobots/wesley#1104 at sealed head `4ca023d30aff46613a1502fcdc534c741f9a4d8a`, base `713a6cd0eee2cf7679d3d77de7baad80008f1822`.

The root-binding work holds on every check I ran. One row of the #1110 contract does not hold for the schema description, which this change starts writing: one finding, H-F-1.

## Reading and execution basis

Read in full: the role packet; the exhibits `pr-body.md`, `issue-1035.md` and `issue-1110.md`; the range diff for all 14 files; `crates/wesley-core/src/adapters/apollo/schema_roots.rs`; `crates/wesley-core/tests/normalized_schema_roots.rs`. Read in part: `AGENTS.md` (as supplied), `crates/wesley-core/src/adapters/apollo.rs` (`normalize_schema_sdl`, `description_from`), `crates/wesley-core/src/domain/normalized_sdl.rs` (`push_description`), `crates/wesley-bin/tests/cli/schema.rs`. Not read: `docs/rust-standard.md`, and `docs/testing-standard.md` beyond the changed hunks.

Executed in this case (all artifacts are in this directory, paths relative to it):

| ID | What ran | Artifacts |
| --- | --- | --- |
| X1 | `cargo build --locked -p wesley-bin` at head; exit 0 | `build-head.log` |
| X2 | Base tree exported with `git archive` into `target/holmes-base/` inside the worktree; `cargo build --locked --offline -p wesley-bin` there; exit 0 | `build-base.log` |
| X3 | Scratch probe `crates/wesley-core/tests/holmes_probe.rs` (prints, asserts nothing), `cargo test --locked --offline -p wesley-core --test holmes_probe -- --nocapture`; exit 0 | `holmes_probe.rs`, `probe-1.out` |
| X4 | Base binary against head binary, `wesley --human normalize-sdl --hash --schema FILE`, over the 46 tracked `*.graphql` files other than `*.normalized.graphql` | `differential.sh`, `differential.out` |
| X5 | Three description inputs through both binaries: normalize, then normalize the output | `inputs/`, `description-cli.out` |
| X6 | The change's tests at head: `cargo test --locked --offline -p wesley-core --test normalized_schema_roots --test generated_contracts -- --nocapture` and `cargo test --locked --offline -p wesley-bin --test cli normalize_sdl`; both exit 0 | `pr-tests-head.out` |
| X7 | Deliberate faults against those tests | `mutants/` |

_Table 1. Executions performed in this case._

Controls: no network (cargo ran from its cache, `--offline` after the first build); no process isolation beyond the worktree; CLI runs used `target/holmes-run/` in the worktree as the working directory. Saved outputs have the worktree, evidence and home paths replaced with `<worktree>`, `<evidence>` and `<home>`; nothing else was redacted. Nothing was deleted.

### Handling events

1. **Tracked source was edited temporarily.** For X7 I edited `crates/wesley-core/src/adapters/apollo/schema_roots.rs` and `crates/wesley-core/src/domain/normalized_schema_definition.rs` in the worktree, restoring each from a saved copy after every trial. A mid-task instruction from the launching agent then forbade any edit to tracked files. I stopped the run, restored both files from the saved copies, and confirmed `git status --short` lists only the untracked probe `crates/wesley-core/tests/holmes_probe.rs`. The change's tests pass again on the restored tree (`pr-tests-head-after-restore.out`: 7, 13 and 5 passed). X3, X4 and X5 ran before any such edit. The fifth planned fault was not run, and the fourth was interrupted.
2. Two faults first failed to compile. Those are setup failures, not diagnostic RED; they are kept as `mutants/*.setup-failed.*`.
3. The first run of `omitted-root-treated-as-implicit` stopped at the first failing test binary; it is kept as `*.fail-fast.out` and was rerun with `--no-fail-fast`.

Prior knowledge: none of this change. I knew the GraphQL block-string rules (October 2021, section 2.9.4) before the case.

## Claims

Citations are `repo:path#lines@blob`.

### H-C-1

- **Proposition:** Normalizing the #1035 case (custom query root in `schema`, mutation root added by `extend schema`) keeps both bindings on re-lowering and on listing operations, and a second normalization is byte-identical.
- **Source:** issue 1035 acceptance; PR body, Table 2 rows 5 and 6.
- **Assessment:** SUPPORTED. **Basis:** SOURCE, EXECUTED.
- **Evidence:** `repo:crates/wesley-core/tests/normalized_schema_roots.rs#L34-L105@215db49defc162426a8da829d2b024662f087a9d` compares listed operations, lowered IR and second-pass bytes; passed in X6. X3 case `readme-listing-3` shows the same independently.
- **Limits:** one document.

### H-C-2

- **Proposition:** An implicit-root schema is included as a control and normalizes to its former bytes.
- **Source:** issue 1035 acceptance; #1110 row 7.
- **Assessment:** SUPPORTED. **Basis:** SOURCE, EXECUTED.
- **Evidence:** test `implicit_root_schema_normalizes_without_a_schema_definition` (same file, L107-L114); X4: all 36 tracked files with no `schema` definition or extension gave the same result from base and head binaries (27 same digest, 9 refused by both).
- **Limits:** the tracked corpus only.

### H-C-3

- **Proposition:** Explicit bindings that equal the implicit defaults normalize to the implicit bytes and digest (#1110 row 1).
- **Assessment:** SUPPORTED. **Basis:** SOURCE, EXECUTED.
- **Evidence:** tests at L116-L143; `schema_definition_form` at `repo:crates/wesley-core/src/adapters/apollo/schema_roots.rs#L171-L177@24c3f47c20ec1e6e5ed58596da897ae2fe263618`; X4: the two tracked files that carry a `schema` definition equal to the defaults (`test/fixtures/extension-generation/schema.graphql`, `test/fixtures/operation-artifacts/workspace_schema.graphql`) keep their base digests; X3 case `interface named Mutation` gives the same digest with and without `schema { query: Query }`.
- **Limits:** the interrupted fault `write-definition-whenever-source-has-one` did fail the family test before it was stopped, but the trial is incomplete and I do not rely on it.

### H-C-4

- **Proposition:** Different root bindings give different digests (#1110 row 2).
- **Assessment:** SUPPORTED. **Basis:** SOURCE, EXECUTED.
- **Evidence:** test at L145-L159; family test `rooted_schemas_share_a_normal_form_exactly_when_they_mean_the_same` at `repo:crates/wesley-core/tests/generated_contracts.rs#L275-L320@f032e19b9877f60a3eb76e223eb9479cca94ff88`; X6 printed `checked 343 rooted schemas: 118 meanings, 118 normal forms`. X3 cases `default name swapped`, `one type for two kinds` and `subscription only` each keep their operations and IR.
- **Limits:** the family's meaning is the listed root operations among documents with the same types; it has no description or directive dimension.

### H-C-5

- **Proposition:** A root left out of `schema` beside a type of the default name stays absent after normalizing, and its digest differs from the implicit form (#1110 row 3).
- **Assessment:** SUPPORTED. **Basis:** SOURCE, EXECUTED.
- **Evidence:** test at L161-L178. Fault `omitted-root-treated-as-implicit` (`mutants/omitted-root-treated-as-implicit.patch`) failed that test and both family tests (`mutants/omitted-root-treated-as-implicit.out`); the tests detect the defect they name.
- **Limits:** the fault is calibration by me, not a reproduction of the author's reported calibration.

### H-C-6

- **Proposition:** Reordered root declarations, including a binding moved to `extend schema`, have one normal form (#1110 row 4).
- **Assessment:** SUPPORTED. **Basis:** SOURCE, EXECUTED.
- **Evidence:** test at L180-L203, with pinned text; fixed order in `repo:crates/wesley-core/src/domain/normalized_schema_definition.rs#L57-L66@3e1776095e279b152bfc7dbcfb6dcea35dd8bedb`.
- **Limits:** not fault-tested by me.

### H-C-7

- **Proposition:** Normalizing already-normalized SDL gives identical bytes (#1110 row 5; PR body: "Normalizing stays idempotent").
- **Assessment:** REFUTED for the schema description; SUPPORTED for root bindings and schema-level directives. **Basis:** EXECUTED, SOURCE.
- **Evidence:** refutation in H-F-1 (X3, X5). Support: 343 family seeds (X6), and every non-description case in X3 reported `idempotent: true`.
- **Reasoning:** the row is stated without exception, and the description is one of the three things this change starts writing.

### H-C-8

- **Proposition:** Parse, normalize, parse again preserves semantics (#1110 row 6).
- **Assessment:** SUPPORTED for root operations and lowered IR; REFUTED for the schema description in the cases of H-F-1. **Basis:** EXECUTED.
- **Evidence:** family test `normalizing_a_rooted_schema_preserves_its_operations_ir_and_normal_form` (X6); H-F-1.
- **Limits:** the IR does not record the schema description or the roots, so IR equality cannot witness either; operations witness the roots, and nothing in the suite reads the description back as a value.

### H-C-9

- **Proposition:** Existing implicit-root fixtures keep their digests (#1110 row 7), and the PR body's differential count is right: 46 files, 29 same, 11 refused by both, 6 differ; the 6 are the new fixture, `test/fixtures/cli-canon/qw.graphql` and four files under `test/fixtures/composition/`.
- **Assessment:** SUPPORTED. **Basis:** EXECUTED.
- **Evidence:** X4, `differential.out`, last line `TOTAL 46 SAME 29 BOTH_REFUSE 11 DIFFER 6`; the six `DIFFER` lines name exactly those files. `collision.graphql` and `core-dup.graphql` share digest `ae9561c8...` on base and differ on head, as the PR body says.
- **Limits:** my base binary is built from a `git archive` export of the base commit, not from the author's checkout. I did not search the repository for stored copies of the five old digests.

### H-C-10

- **Proposition:** Schema extensions and schema-level directives suffer no silent loss (#1110 row 8, in part).
- **Assessment:** SUPPORTED. **Basis:** SOURCE, EXECUTED.
- **Evidence:** tests at L205-L264; CLI golden `normalize_sdl_keeps_the_schema_description_directives_and_root_bindings`. Fault `drop-directives-on-implicit-roots` failed two core tests (`mutants/drop-directives-on-implicit-roots.out`). X3: directive on `schema` and on `extend schema` share a normal form; repeats keep source order and stay distinct.
- **Limits:** two schemas that differ only in the order of differently named schema directives share a normal form (X3 `schema directive order, different names`). They also share a registry hash, the same rule already applies to type directives, and the PR body and CHANGELOG disclose it. Whether that order is a semantic distinction under #1110 is the owner's call; I raise no finding.

### H-C-11

- **Proposition:** A schema description suffers no silent loss (#1110 row 8, in part).
- **Assessment:** SUPPORTED for single-line descriptions; REFUTED for the shapes in H-F-1. **Basis:** EXECUTED.
- **Evidence:** test at L266-L282 and fault `drop-schema-description`, which failed that test and the CLI golden (`mutants/drop-schema-description.out`); H-F-1.

### H-C-12

- **Proposition:** Every row of the #1110 table is tested by a test that executes code.
- **Assessment:** SUPPORTED as to form (every cited test calls the normalizer; none searches text); UNRESOLVED as to sufficiency for rows 5, 6 and 8, because the only description any test uses is the single line `Storefront API`.
- **Basis:** SOURCE, EXECUTED.
- **Evidence:** both test files; fixture `test/fixtures/normalized-sdl/schema-definition.graphql`.

### H-C-13

- **Proposition:** The two new refusals behave as documented: more than one `schema` definition, and a `schema` definition that binds no root.
- **Assessment:** SUPPORTED. **Basis:** SOURCE, EXECUTED.
- **Evidence:** tests at L284-L319; X3 case `description, braces-less, no roots` is refused, and `definition without braces plus extension binding` is accepted because a root is bound, consistent with the wording "binds no root".
- **Limits:** fault `allow-second-schema-definition` was planned and not run. The duplicate check is in the normalizer only; `lower_schema_sdl` still accepts such documents, which is outside this scope (issue 1115).

### H-C-14

- **Proposition:** The digest compatibility change is disclosed in `CHANGELOG.md`, and its statements match the code.
- **Assessment:** SUPPORTED, with one omission covered by H-F-1. **Basis:** SOURCE, EXECUTED.
- **Evidence:** `repo:CHANGELOG.md#L72-L76@957c0fa8f14082e439d847c9154e6c7cabb1c783`; the affected-file list matches X4; the unchanged-digest statement matches H-C-2 and H-C-3; X3 shows registry hashes equal across root-only differences, as stated.
- **Limits:** the entry does not say that a schema description is written through the existing description writer and inherits its limits.

### H-C-15

- **Proposition:** `crates/wesley-core/README.md` Listing 4 is what `normalize_schema_sdl` returns for Listing 3.
- **Assessment:** SUPPORTED. **Basis:** EXECUTED.
- **Evidence:** X3 case `readme-listing-3`; output equals Listing 4 line for line.

### H-C-16

- **Proposition:** Root resolution from pull request 1106 and normalization have joint regression coverage.
- **Assessment:** SUPPORTED for `list_schema_operations_sdl`; UNRESOLVED for `compile_operation_artifact` and `resolve_operation_selections_with_schema_input`. **Basis:** SOURCE.
- **Evidence:** the family test compares `list_schema_operations_sdl` over source and normalized text for 343 documents; `schema_definition_form` calls the same `resolve_root_types` and `implicit_root_types` that pull request 1106 introduced (`schema_roots.rs` L163, L172).
- **Limits:** no test compiles an operation against normalized text. The three readers share `resolve_root_types`, so I infer the same result, but I did not execute it.

### H-C-17

- **Proposition:** Counts in the PR body: 13 tests in `normalized_schema_roots.rs`, 2 generated-family tests, 1 CLI golden, 343 documents, 118 meanings.
- **Assessment:** SUPPORTED. **Basis:** EXECUTED. **Evidence:** `pr-tests-head.out`.

### H-C-18

- **Proposition:** Commit `92339db6` holds the tests alone, with 11 failing (red first).
- **Assessment:** "tests alone" SUPPORTED (SOURCE: `git show --stat` lists only test and fixture files); "11 failing" UNRESOLVED (REPORTED; I did not run that commit).

## Findings

### H-F-1: a schema description can make normalized SDL unparseable or not a fixed point

- **Related claims and contracts:** H-C-7, H-C-8, H-C-11, H-C-12; #1110 rows "Normalizing already-normalized SDL: identical bytes", "Parse, normalize, parse again: semantics preserved" and "descriptions: no silent information loss"; PR body "Normalizing stays idempotent".
- **Status:** CONFIRMED. **Basis:** EXECUTED, SOURCE.
- **Mechanism:** the new renderer writes the schema description through `push_description` (`repo:crates/wesley-core/src/domain/normalized_schema_definition.rs#L54-L55@3e1776095e279b152bfc7dbcfb6dcea35dd8bedb`), which wraps the string value in `"""` and escapes only an embedded `"""` (`repo:crates/wesley-core/src/domain/normalized_sdl.rs#L455-L460@5eda51b0d953ee25f06aec195d43eb0c92cfc0cf`). The text it writes is a block string, and a block string is read back by different rules from the value that was written:
  1. A value ending in `"` is written as `..."` followed by `"""`, four quotes, which does not parse.
  2. A value whose later lines are indented loses that common indentation when read back.
  3. A value with a leading (or trailing) blank line loses it when read back.
- **Evidence (head binary, X5, `description-cli.out`):**
  - `inputs/desc-ends-with-quote.graphql` (a three-line block description ending `"strict"`, with a custom query root): pass 1 exits 0 and prints `"""Storefront API. Set the header to "strict""""`; normalizing that output exits 2 with `pass1.graphql:1:1: expected definition`; `schema operations` on it fails the same way.
  - `inputs/desc-indented-list.graphql` (a description with an indented list): pass 1 digest `cc53e3c3...`, pass 2 digest `e01a84a6...`; the bytes differ and the list indentation is gone. A third pass equals the second (X3).
  - Base binary, same two inputs: pass 1 and pass 2 are byte-identical and parse (the description, and the root, are simply dropped).
  - X3 (`probe-1.out`) shows the same three shapes through `normalize_schema_sdl` directly, and shows single-line, empty, backslash, leading-space and embedded-`"""` descriptions are stable.
- **Impact:** a schema whose `schema` definition has a description of shape 1, 2 or 3 → a consumer who stores normalized SDL or its digest, or feeds normalized SDL to another Wesley command → for shape 1, the canonical text is rejected by Wesley's own parser, so it cannot be re-lowered, listed or re-normalized; for shapes 2 and 3, `normalize(normalize(x))` has different bytes and a different digest from `normalize(x)`, and the description read back from the canonical text is not the one in the source. Distinct descriptions still get distinct first-pass digests; I found no collision.
- **Severity:** MODERATE. The canonical output is invalid or unstable for the affected inputs, which is an integrity failure of the artifact; it is bounded to schemas with a description of these shapes, and shape 1 fails loudly on the next read. Shapes 2 and 3 are silent.
- **Prevalence:** UNKNOWN downstream. In this repository: none; the two tracked files with a schema description (`test/fixtures/cli-canon/qw.graphql` and the new fixture) use single-line values. Multi-line block descriptions with indented lists or a closing quoted word are ordinary GraphQL.
- **Origin:** EXPOSED. The writer's defect is PRE_EXISTING: type descriptions behave the same on base and head (X5 `type-desc-ends-with-quote`, X3 `type-desc-*`). This change routes a new element through it. For the affected schemas the base output was parseable and a fixed point, and the head output is not.
- **Intentionality:** UNKNOWN. **Disclosure:** UNDISCLOSED to all three audiences; the PR body, CHANGELOG entry, README and architecture page do not mention it.
- **Disposition:** REQUIRED_REPAIR (recommended; the front office adjudicates). It is CONFIRMED and violates recorded acceptance rows for an element this change introduces.
- **Decision relevance:** acceptance criterion 2 requires every row of the #1110 table to be established and tested; rows 5, 6 and 8 are not established for schema descriptions, and the one description test uses a value that cannot expose this.
- **Note for whoever repairs it:** fixing the shared writer also changes first-pass bytes, and so digests, for type, field and other descriptions of these shapes, which is a wider digest change than the CHANGELOG entry now describes. Confining the repair to the schema description avoids that but leaves the older defect.
- **Next check:** a test that, for descriptions ending in a quote, with indented later lines, and with leading or trailing blank lines, asserts that the normalized text parses, that a second pass is byte-identical, and that the description value read back equals the source value.

No other findings.

## Attempts

| ID | Hypothesis | Method | Outcome |
| --- | --- | --- | --- |
| H-A-1 | Description text does not round-trip | X3, X5 | CONFIRMED_FINDING (H-F-1) |
| H-A-2 | Some root shape outside the 343-document family loses or gains a root | X3: one type for two kinds, swapped default names, interface named `Mutation`, extension replacing an implicit root, subscription only, undefined type, duplicate kind | NOT_REPRODUCED |
| H-A-3 | An implicit-root or default-equal file changed digest | X4 | NOT_REPRODUCED |
| H-A-4 | Schema directive order differences are erased while the registry hash keeps them | X3 | NOT_REPRODUCED (both agree) |
| H-A-5 | The contract tests pass under a fault in the behavior they name | X7: `drop-schema-description`, `omitted-root-treated-as-implicit`, `drop-directives-on-implicit-roots` | NOT_REPRODUCED (each fault was detected) |
| H-A-6 | Same, for writing a definition whenever the source has one | X7 `write-definition-whenever-source-has-one` | INCONCLUSIVE (interrupted) |
| H-A-7 | Same, for allowing a second `schema` definition | planned | NOT_ATTEMPTED |

_Table 2. Attempts and their outcomes. A negative result applies to that method and those inputs only._

## Coverage limits

- Not examined: whether other GraphQL implementations accept the `extend schema @directive` normal form in a document with no `schema` definition. Wesley reads it back correctly (X3); no other parser was available offline.
- Not executed: `cargo xtask preflight`, the full workspace test suite, clippy, the Windows job, the red commit `92339db6`, and the author's reported calibrations.
- Not read: `docs/rust-standard.md`; the unchanged parts of `docs/testing-standard.md`. I made no judgment on Rust-standard compliance of the new code.
- Out of scope per the header and not pursued: invalid root bindings (issue 1115), roots in the IR and registry hash (issue 1121).
- X3 observed that an undefined root type and a duplicated kind are written as resolved, as the PR body states.

## Next checks

1. The description round-trip test named under H-F-1.
2. One test that compiles an operation against normalized text for a custom-root schema, to close H-C-16.
3. Complete H-A-6 and H-A-7 with `scripts/run_mutant.py` in a fair copy, not in an investigator's worktree.
