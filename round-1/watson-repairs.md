# Watson: recall (Repair Menu and Probe Triage)

Case `wesley-pr1104-r1`, pull request flyingrobots/wesley#1104, sealed head `4ca023d30aff46613a1502fcdc534c741f9a4d8a`, base `713a6cd0eee2cf7679d3d77de7baad80008f1822`. Phase: Watson recall. This paper recommends; the front office adjudicates and issues the decision.

## Declarations

- **Authorship:** I am a new context. I did not write `WATSON_FIRST.md` and cannot speak for its author's reading. It is unchanged.
- **Read:** the Watson packet in full; `PROVISIONAL_ADJUDICATION.md`; `WATSON_FIRST.md`, `HOLMES.md`, `MORIARTY.md`, `BLIND_PASS.md`; `evidence/holmes/differential.sh` and the composition and total lines of `differential.out`; both blind mutant patches; the helper functions and the `d_` and `e_` tests of `moriarty_probe.rs`, the head of `holmes_probe.rs`, the function list of `blind_probe.rs`; the collision pair in `evidence/moriarty/probe-run-1.out`; `exhibits/issue-1110.md` lines 95-136 and `exhibits/pr-body.md` lines 40-72. In the subject worktree: `CHANGELOG.md` lines 68-78, `docs/architecture.md` lines 67-72, `crates/wesley-core/README.md` lines 50-56 and 84-88, `adapters/apollo.rs` lines 100-140 and 196-212, `adapters/apollo/schema_roots.rs` lines 125-180, `domain/normalized_sdl.rs` lines 340-405 and 448-462, `domain/normalized_schema_definition.rs` lines 40-75, the description test in `tests/normalized_schema_roots.rs`, and the `schema-definition` golden.
- **Ran:** read-only file listing, text display, search and one `git diff --stat` of the sealed range. No build, test, probe, mutant or `wesley` command. Nothing edited in any worktree.
- **Not read:** the probe output files other than the lines named; Holmes's mutant outputs; `docs/rust-standard.md`; the CI log (the preflight failure is REPORTED by the front office).
- **Basis:** SOURCE and INFERENCE for everything I state myself; the investigators' executions are REPORTED to me. Every repair is PROPOSED unless marked otherwise, and no proposed test has been written or calibrated.

## Repair Menu

Ordered by impact and decision necessity. "Rule" is the adverse-consequence rule: (a) violated contract or acceptance criterion, (b) named reader's wrong action, (c) loss of integrity, compatibility or essential use.

| ID | Findings | Type | Disposition, scope | Can it be REQUIRED_REPAIR? |
| --- | --- | --- | --- | --- |
| W-R-1 | F-1 (schema description) | CODE, TEST | REQUIRED_REPAIR, THIS_CHANGE | Yes: CONFIRMED; (a) issue 1110 rows "Normalizing already-normalized SDL: identical bytes", "Parse, normalize, parse again: semantics preserved", "descriptions: no silent information loss", and criterion 2; (c) canonical text that does not parse |
| W-R-2 | F-2 (schema-level directives) | CODE, TEST | REQUIRED_REPAIR, THIS_CHANGE | Yes: CONFIRMED; (a) the same two round-trip rows and "schema-level directives: no silent information loss" |
| W-R-3 | R-0 (front office; no F-ID) | CI, DOC | REQUIRED_REPAIR, THIS_CHANGE | Yes, as reported: (a) the repository's preflight gate (`AGENTS.md`, "Before you finish"). I did not see the log |
| W-R-4 | F-6 | DOC, CHANGELOG | REQUIRED_REPAIR, THIS_CHANGE | Yes, by (a) only: criterion 5, "documentation claims match the code". Not by (b): the first deposition found no wrong action beyond a wrong prediction |
| W-R-5 | F-9 | CHANGELOG | REQUIRED_REPAIR, THIS_CHANGE (replacement spelling only) | Yes, by (b), narrowly; see note. The other parts of F-9 are not |
| W-R-6 | F-11 | TEST | FOLLOW_UP | No as recorded: the finding is an UNRESOLVED claim, not CONFIRMED |
| W-R-7 | F-7, F-8 | DOC (issue thread, outside the tree) | FOLLOW_UP; F-8 ACCEPTED only by the owner | F-8 no: INFORMATIONAL. F-7 not for this merge; see note |
| W-R-8 | F-10 | CHANGELOG | FOLLOW_UP | No: INFORMATIONAL |
| W-R-9 | F-1, F-2 (shared writers, other descriptions and directives) | CODE, TEST, CHANGELOG | FOLLOW_UP, with an owner decision before the release | Meets (a) and (c), but changes existing digests; see note |
| W-R-10 | F-3, F-4, F-5 | Issues for the owner | FOLLOW_UP | No: F-3 and F-4 are HYPOTHESIS as defects; F-5 is INFORMATIONAL |

_Table 1. Repair records in order. My recommended path to READY is W-R-1 to W-R-5; the front office decides._

### W-R-1. Write the schema description in a form that reads back (F-1)

- **Edit:** in `render_schema_definition` (`domain/normalized_schema_definition.rs`), stop sending the schema description through `push_description`. Write it on one line as an ordinary quoted GraphQL string with escapes, using the string rendering that `render_graphql_value` already applies to directive string arguments. Leave `push_description` as it is for every other description. A block-string printer that follows the specification's rules is an acceptable alternative if it passes the same check; it has more rules to get wrong.
- **Also changes:** the pinned text in `schema_description_survives_normalizing`, the golden `test/fixtures/normalized-sdl/schema-definition.normalized.graphql`, and the digests of the two described fixtures on this branch.
- **Audience:** consumers who store or re-read normalized SDL; maintainers.
- **Rationale:** the base never wrote a schema description (Holmes X5), so no digest outside this branch contains one. Choosing the form now is free; after `0.4.0-alpha.3` it costs consumers a second re-pin.
- **Effort:** about one to two hours, assuming the existing string rendering escapes everything the parser decodes.
- **Dependencies:** none. W-R-4 wording does not depend on the form chosen.
- **Acceptance check:** tests written first and seen to fail at the sealed head, over at least: a value ending in `"`; ending in a backslash; with an indented later line; with a leading blank line; with a trailing line feed; with a carriage return; containing `"""`; containing the six characters backslash-quote three times; empty; and one multi-line block description as an author writes it. Each asserts the exact expected first line (derived from the GraphQL string grammar, not from the output), that the text parses and lists the same operations, and that a second normalization is byte-identical. One assertion checks that the `"""` value and the backslash-quote value give different text.
- **Validation:** PROPOSED. The mechanism is VALIDATED against source (`normalized_sdl.rs` lines 455-460; `apollo.rs` lines 202-206). That the quoted form round-trips through this parser is inferred from Moriarty's `directive-string-escapes` control and is not executed for descriptions.

### W-R-2. Render enum values nested in input objects by their field type (F-2)

- **Edit:** the object arm of `render_graphql_value` (`domain/normalized_sdl.rs` lines 390-402) renders every field with no expected type. Supply the input object's field types (input type name, then field name, to type reference) and pass each field's type down, including through lists and nested input objects.
- **Scope choice for the owner:** the function is shared. The direct fix also changes first-pass bytes for type-level and field-level directives of this shape, whose present normalized text Wesley already rejects (Moriarty `control-type-directive-nested-enum`). Either accept that with a CHANGELOG line, or pass the field-type map only from the schema-level call (lines 28-32) and leave the rest to W-R-9.
- **Audience:** consumers who re-read normalized SDL.
- **Effort:** about two to three hours; assumes input object field types are available from the IR at render time.
- **Acceptance check:** a test, red first, on Moriarty's minimal document (`directive @c(i: I) on SCHEMA`, `extend schema @c(i: { e: X })`) and its custom-root variant: the text contains `{ e: X }`, lowers to the source's IR, and is a fixed point. Add a list of input objects.
- **Validation:** PROPOSED. Mechanism VALIDATED against source. One investigator executed it; the base behavior is corroborated by Holmes X4 (the base wrote no schema-level directive).

### W-R-3. Clear the hygiene preflight (R-0)

- **Edit:** reformat the changed table in `docs/testing-standard.md` so markdownlint MD060 and Prettier pass. **Acceptance:** `cargo xtask preflight` passes and the CI job is green on the new head. **Dependencies:** run after W-R-4 and W-R-5, which edit documents. **Validation:** PROPOSED; failure REPORTED, not inspected.

### W-R-4. State the description condition on "default roots are not written" (F-6)

- **Edits:**
  - `crates/wesley-core/src/adapters/apollo.rs`, rustdoc on `normalize_schema_sdl`: "Root bindings that equal the implicit defaults (...) are not written unless the `schema` definition has a description, which only a definition can hold; so a schema that binds ...".
  - `crates/wesley-core/README.md` line 54: "When the roots are exactly the implicit defaults and the schema has no description it writes no binding".
  - `docs/architecture.md` line 71: add "and the schema has no description" to the first rule, and "a description always causes the `schema` definition to be written" to the third.
  - `CHANGELOG.md`, "Normal form": "roots that equal the implicit defaults are not written, unless the `schema` definition has a description: then the definition is written with its roots."
- **Audience:** maintainers and consumers who predict output text.
- **Effort:** under 30 minutes.
- **Acceptance check:** each sentence agrees with `schema_definition_form` and with what `schema_description_survives_normalizing` executes.
- **Validation:** VALIDATED as wording against `schema_roots.rs` lines 171-174 and the test's expected text; the blind mutant `description-guard-dropped` shows a test pins the behavior (REPORTED). Not implemented.

### W-R-5. Say what to write instead of the brace-less form (F-9)

- **Reader and wrong action:** a consumer whose `schema @directive` input is newly refused, in a document that also has a `Mutation` or `Subscription` type. The nearest valid spelling, `schema @directive { query: Query }`, leaves those kinds without a root under the root model of pull request 1106; the consumer loses roots they had. The spelling that keeps them is `extend schema @directive`. This wrong action is my inference at recall; the first deposition recorded only "must infer the replacement". If the front office finds the trigger too speculative, the finding falls to FOLLOW_UP.
- **Edit:** add to "New refusals" in `CHANGELOG.md`: "Write `extend schema @directive` instead of the brace-less form; it keeps the implicit roots. A `schema` definition with braces leaves every kind it does not list without a root."
- **Not required:** a "Breaking" marker (issue 1110 allowed "a breaking or fixed heading"; a preference); the clarification of `schema @...` in `docs/architecture.md` line 69; and the statement that `wesley schema lower` still accepts what `normalize-sdl` refuses. That last claim rests on source only: add it only after running both commands on both inputs.
- **Effort:** 15 minutes. **Acceptance check:** run `normalize-sdl` and `schema operations` on `extend schema @d` beside `type Query` and `type Mutation` and confirm both roots are listed.
- **Validation:** PROPOSED; the two new factual claims are consistent with the pull request 1106 CHANGELOG entry and with `schema_directives_on_an_implicit_root_schema_survive_as_a_schema_extension`, not executed by me.

### W-R-6. A maintained test that compiles operations against normalized text (F-11)

- **Edit:** extract Moriarty's `e_` test into `tests/generated_contracts.rs` (see W-P-2). **Why not required:** the finding is not CONFIRMED, and criterion 4 has joint coverage through `list_schema_operations_sdl`, which the blind mutant `implicit-check-query-slot-only` turned red. To require it, the front office would have to restate it as a CONFIRMED gap and read criterion 4 as covering all three entry points of pull request 1106. **Effort:** one hour. **Acceptance:** the test reports how many comparisons were successes, and goes red under that mutant. **Validation:** PROPOSED.

### W-R-7. Correct the last comment on issue 1110 and put the wider scope to the owner (F-7, F-8)

- **Edit:** a comment on flyingrobots/wesley#1110: digests also change for schemas with a schema-level directive or a description; five tracked fixtures change that way, none through a root binding; ask the owner to confirm that this scope is what option A accepts. **Audience:** the owner; consumers who follow the CHANGELOG link. **Why not gating:** the misleading text is outside the sealed range, the CHANGELOG is unambiguous, and posting is the front office's or owner's action. F-8 is INFORMATIONAL; its acceptance must come from the owner, not from reviewers. **Effort:** 10 minutes. **Validation:** the five-file statement is VALIDATED against `evidence/holmes/differential.out`.

### W-R-8. Account for `game` and `protocol` (F-10)

- **Edit:** append to the "Changed digests" bullet: "The other two files in that directory, `game` and `protocol`, do not normalize on their own, before or after." **Validation:** VALIDATED against `evidence/holmes/differential.out` lines 12-13 (`BOTH_REFUSE`, exit 2 from both binaries). The cause is not shown there; do not state one. May ride with W-R-4 if the owner authorizes it.

### W-R-9. The shared writers outside the schema definition (F-1, F-2)

- **Edit:** file one issue: `push_description` and the object arm of `render_graphql_value` do not round-trip for type, field, argument, enum-value and directive-definition descriptions, or for type-level directive arguments. Include a description dimension and a directive-argument dimension in the generated families (`docs/testing-standard.md` section 5 lists idempotence as a promise over a space). Unexecuted lead from source: object default values go through the same arm.
- **Timing:** `0.4.0-alpha.3` already asks consumers to re-pin. Deciding this before that release means one re-pin, not two. **Validation:** PROPOSED; type-level behavior executed at the head by all three investigators and at the base by Holmes.

### W-R-10. Owner rulings (F-3, F-4, F-5)

- File F-3 (enum literal and string of one spelling on an undeclared `wes_` directive) as an issue; add F-4 and F-5 to flyingrobots/wesley#1129. Each changes digests if ruled a defect, so the same release timing applies. No repair until the owner rules.

## Where I differ from the provisional adjudication

1. **F-1, collision.** Two different descriptions sharing bytes is a direct case of the non-negotiable principle on a surface this change adds. I do not re-grade the severity, but the decision statement should address that sub-case by name, and W-R-1's acceptance check must cover distinctness, not idempotence alone.
2. **F-6** has no stated disposition. It can be REQUIRED_REPAIR, through criterion 5 only.
3. **F-9** is required only for the replacement spelling. The rest is preference or needs execution first.
4. **F-10** is INFORMATIONAL and cannot carry a THIS_CHANGE obligation. Its wording is already checkable from Holmes's run.
5. **F-11** is not a CONFIRMED finding and cannot be a required repair as recorded.
6. **F-7** is a follow-up outside the tree, not part of the path to READY.
7. **The type-level halves of F-1 and F-2** should not be open-ended follow-ups: they need the owner's decision before the release that already moves digests.

## Probe Triage

| ID | Probe | Intended contract | Disposition | Rationale and remaining work |
| --- | --- | --- | --- | --- |
| W-P-1 | Moriarty `moriarty_probe.rs`, tests `a_`, `c_`, `d_` (M-A-1, M-A-3) | Issue 1110 rows 5, 6 and 8 for descriptions and schema-level directive arguments | MINIMIZE_THEN_PROMOTE | The widest input list, including the backslash, carriage-return, collision and nested-enum cases. The probe asserts nothing, so the extracted tests need their own oracles (W-R-1, W-R-2). Destination `tests/normalized_schema_roots.rs`. PROPOSED until red at the sealed head and green after repair |
| W-P-2 | Moriarty `moriarty_probe.rs`, test `e_` (M-A-6) | Criterion 4: a normalized schema compiles and resolves operations as its source does | MINIMIZE_THEN_PROMOTE | A metamorphic relation that follows from row 6. Add a count of successful comparisons, compare more than `registration`, and calibrate with `implicit-check-query-slot-only`. Destination `tests/generated_contracts.rs` (W-R-6) |
| W-P-3 | Moriarty `moriarty_probe.rs`, test `b_` (M-A-5) | Root rows 1 to 4 on shapes outside the 343-document family | ARCHIVE | No finding. The generated family carries the contract; seventeen hand-picked documents add upkeep without a failing case |
| W-P-4 | Holmes `holmes_probe.rs` (H-A-1, H-A-2, H-A-4) | Rows 5, 6, 8; README Listing 4 | ARCHIVE | Its description cases are a subset of W-P-1. The README check is a documentation check, which the repository does not test. Its three CLI inputs under `inputs/` can serve W-R-1 if a CLI-level case is wanted |
| W-P-5 | Holmes `differential.sh` and `differential.out` (H-A-3) | Row 7 and the CHANGELOG's list of changed fixtures | ARCHIVE | A one-time comparison of two named builds; after the merge base and head coincide. The script discards stderr, has no error handling and assumes a build path. It is sound evidence for H-C-9 and W-R-8. The lasting form of this contract is pinned corpus digests, which belongs to flyingrobots/wesley#1119 |
| W-P-6 | Blind `blind_probe.rs` (B-A-1 to B-A-5) | Rows 5, 6, 8; fixture list | ARCHIVE | Overlaps W-P-1. Its two author-style block descriptions (Markdown list, closing quoted word) should join the W-P-1 extraction. The fixture sweep infers "changed" from a schema line and reads the whole tree; not a test |
| W-P-7 | Blind mutant `description-guard-dropped` (B-A-6) | A description on default roots is kept | ARCHIVE as calibration evidence | Applied in place, not in a fair copy. Re-run through `scripts/run_mutant.py` on the repaired head; it calibrates the test that W-R-4's wording rests on. The reviewer records KILLED, not the runner |
| W-P-8 | Blind mutant `implicit-check-query-slot-only` (B-A-7) | Non-query roots are compared (rows 2 and 3) | ARCHIVE as calibration evidence | Same handling. Use it as the deliberate fault for W-P-2's extracted test |

_Table 2. Probe dispositions. None of these destinations is a maintained or validated test yet._

Holmes's own mutant directory was not in my assignment. For completeness: its three completed faults are calibration evidence of the same kind; the interrupted trial and the two that failed to compile establish nothing and stay archived as such.

## Limits

- I executed nothing. Every statement about behavior is the investigators' report or my reading of source.
- No proposed wording has been built, linted or run through preflight.
- W-R-1's choice of the quoted form is a recommendation, not a tested design; the acceptance check decides.
- W-R-5 rests on a wrong action I inferred, not one the first reader reported.
- I did not check `docs/cli.md`, the repository `README.md` or `docs/testing-standard.md` line 365 for text that W-R-1 would make stale; whoever applies W-R-1 should search for the `"""Storefront API"""` spelling.
