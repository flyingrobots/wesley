# Watson recall: Repair Menu and Probe Triage, bs-wesley-pr1106-r1

- Case: `bs-wesley-pr1106-r1`, round 1. Phase: Watson recall. Plain voice.
- Written: 2026-12-10 (UTC), after `WATSON_FIRST.md` was frozen. That file is unchanged.
- Author: the same agent context that wrote `WATSON_FIRST.md`, continued. This is not a fresh or independent reader.
- Head checked for factual claims in replacement wording: `e909533f881c777deea7a3e4e4f129080cdd75c8` (read-only `git show` and `git grep`).
- Run: nothing. I executed no probes, builds or tests. All validations below are PROPOSED.

## Material read for recall

- `evidence/holmes/HOLMES.md` and the probe source `holmes_probe.rs` (probe labels only).
- `evidence/moriarty/MORIARTY.md` and `moriarty_probes.rs` (probe labels only).
- `case/FINDINGS_PROVISIONAL.md` (case input `163020b1…c9b3`), `case.json` (rulings RU-1..RU-3, `path_to_ready` F-1..F-4, decision CHANGES_REQUIRED), `case/ERRATA.md` (empty).
- `evidence/front_office/mutants/`: `implicit-roots-ignore-extensions.patch`, the mutant JSON, `run-.../result.json`, `applied.diff`, and a count over `stdout.txt` and `stderr.txt`.
- I re-checked these at head for the wording below:
  - the README line 52;
  - `schema_roots.rs` `resolve_root_types` and `implicit_root_types` (L136-L187) and `update_root_types` (L295-L319);
  - `selection_coordinates.rs` L60-L76;
  - `wesley-bin/src/emit.rs` and `schema.rs`;
  - a `git grep` for the undefined-root message.

Mapping from my first deposition: W-F-1 → F-1 (RU-3: same source as the front office), W-F-3 → F-2, W-F-2 → F-3, W-F-4 → F-4, W-F-5 → F-6, W-F-7 → F-11, W-F-6/W-F-8/W-F-9 → F-12.

## Views on the provisional dispositions

- F-1 to F-4 as REQUIRED_REPAIR: I agree. Each meets the adverse-consequence rule through a named reader and a wrong action, and F-1 to F-3 also through a recorded acceptance criterion; see each repair.
- F-4 is the weakest of the four. The #1110 decision comment already states the directive and description rule, so a careful #1104 author has it elsewhere. It still qualifies under clause (b), because the PR body is the stated handoff and becomes the merge record. If the front office judged that the #1104 author would not act on the PR body alone, FOLLOW_UP would also be defensible. I do not press for a change.
- F-6 (FOLLOW_UP): I agree. My W-F-5 asked whether accepting a schema without a query root was intended. Holmes established that the gap is pre-existing and that graphql-js also builds such a schema and rejects it only at validation. That answers my reader question well enough for this merge.
- F-8 (FOLLOW_UP, RU-2): I agree with the disposition. A FOLLOW_UP leaves the maintainer question with nobody unless someone writes it down, so R-8 records it as a question for the maintainer. The question is a decision about the public identity contract, not a defect repair.
- F-10 (FOLLOW_UP): I agree, with one coupling. If R-3 is adopted, the CHANGELOG will state the "defined or extended" rule, and nothing tests it. R-5 is cheap and closes that gap, so I list it next to the required repairs as an optional THIS_CHANGE item. It is not required.
- F-11 and F-12 (ACCEPTED): I agree. Optional text is folded into R-3 and R-4.

New observation (not a finding I am raising, offered for the front office): the error `Schema root operation type '<name>' is not defined` exists only in `selection_coordinates.rs:74`. `git grep` at head finds no test that asserts it. The PR body lists it as an unchanged failure mode. Holmes probe P7 exercises that path, so see P-7 below. Basis: SOURCE (`git grep` over `crates`).

## Repair Menu

The menu is ordered by decision necessity and impact, then by yield per unit of effort. R-1 to R-4 make up the path to READY. R-5 is optional THIS_CHANGE work. R-6 onward are FOLLOW_UP.

### R-1: Re-pad README Table 1 so Prettier passes

- Finding: F-1 (MODERATE, CONFIRMED).
- Type: DOC (formatting), with CI as the acceptance check.
- Concrete edit: in `crates/wesley-core/README.md` at lines 41-48, narrow the second column of Table 1 to the width Prettier produces. Prettier's output is in `evidence/front_office/prettier/prettier.diff`: each second-column cell loses two padding spaces, and the separator row becomes `| ------------------------------------------------------------------ | -------------------------------------- |`. The simplest way is `pnpm exec prettier --write crates/wesley-core/README.md`, or the repository's equivalent, with the pinned Prettier 3.10.1.
- Audience: the maintainer who merges.
- Wrong action prevented: the maintainer merges on the strength of the PR checklist ("`cargo xtask preflight` passes", which is true per H-C-11), and the "Repository Hygiene - Preflight" job on main turns red.
- Violated criterion: "Nothing on the default branch breaks (build, tests, lint)."
- Rationale: the job passes on main at `4a9b8a91` and fails at the head only on this file.
- Effort: about 5 minutes. This assumes only whitespace changes and that R-2's new paragraph introduces no further Prettier changes. Prose paragraphs are not reflowed under the repository's settings, as far as the probe shows.
- Disposition: REQUIRED_REPAIR. Scope: THIS_CHANGE.
- Dependencies: apply R-1 after R-2, or re-run Prettier after R-2, since both edit the README.
- Acceptance check: the "Repository hygiene preflight" check passes on the new head, and `prettier --check crates/wesley-core/README.md` exits 0.
- Validation: PROPOSED. Prettier's output for the current file is REPORTED by the front office. I did not run it.

### R-2: README: stop presenting rebinding as GraphQL behavior

- Finding: F-2 (LOW, CONFIRMED; RU-1).
- Type: DOC.
- Concrete edit: in `crates/wesley-core/README.md`, replace line 52:

  Old:

  > Root operation types follow GraphQL's rules. A `schema` definition, together with any `extend schema` bindings, names the roots, and an operation kind it leaves out has no root, even when a type named `Mutation` or `Subscription` exists. Without a `schema` definition, the object types named `Query`, `Mutation` and `Subscription` are the roots, and `extend schema` bindings add to or replace them.

  New:

  > A `schema` definition, together with any `extend schema` bindings, names the root operation types. An operation kind it leaves out has no root, even when a type named `Query`, `Mutation` or `Subscription` exists. Without a `schema` definition, the roots are the object types named `Query`, `Mutation` and `Subscription` that the document defines or extends, and `extend schema` bindings can add the kinds those types leave out. GraphQL forbids binding a kind that already has a root. Wesley currently accepts such a binding and uses the last one in document order; flyingrobots/wesley#1115 tracks rejecting it.

- Factual check at head:
  - "leaves out has no root, even when a type named `Query`…": test `explicit_mutation_only_schema_omits_ordinary_query_object` and `resolve_root_types` L141-L147.
  - "defines or extends": `implicit_root_types` matches `ObjectTypeDefinition` and `ObjectTypeExtension` (L171-L177).
  - "uses the last one in document order": `update_root_types` assigns `Some(named_type)` and overwrites the slot (L309-L315). `resolve_root_types` seeds the implicit defaults first and then applies the bindings in document order (L148-L162). So an implicit default is always replaced by a binding of that kind, and of two explicit bindings the later one wins. This matches Holmes P6 and P10 and Moriarty P9.
  - "#1115 tracks": #1115 covers only the implicit mutation case today; R-7 asks for it to be widened. If R-7 is declined, change "tracks rejecting it" to "tracks rejecting it for implicit roots".
  - I removed the "follow GraphQL's rules" claim because of F-6 and F-7.
- Audience: schema authors and library users reading the README.
- Wrong action prevented: a schema author reads "follow GraphQL's rules … add to or replace them", writes `extend schema { mutation: Other }` beside `type Mutation` as if it were conforming GraphQL, and the schema breaks when #1115 lands.
- Violated criterion: "Docs (crates/wesley-core/README.md) … match the behavior" (as read under RU-1, the conformance framing is the inaccuracy).
- Effort: about 10 minutes.
- Disposition: REQUIRED_REPAIR. Scope: THIS_CHANGE.
- Dependencies: R-1 (run Prettier afterwards). It wording-depends on R-7 as noted above.
- Acceptance check: the README no longer claims GraphQL conformance for rebinding, and it names the spec-forbidden case and its tracking issue. The front office or a checker reads the paragraph against `schema_roots.rs` at the new head.
- Validation: PROPOSED; I checked the wording against source only.

### R-3: CHANGELOG: state the query case, "defines or extends", and replacement

- Finding: F-3 (LOW, CONFIRMED). This also offers the optional F-11 text.
- Type: CHANGELOG.
- Concrete edit: in `CHANGELOG.md`, replace the #1040 entry under `### Fixed` (line 70 at head) with:

  > - `wesley-core` (`list_schema_operations_sdl`, `compile_operation_artifact`, and `resolve_operation_selections_with_schema_input`) honors omitted operation kinds in explicit `schema { ... }` definitions instead of falling back to implicit `Query`/`Mutation`/`Subscription` names. Implicit defaults apply only when no `schema` definition is present, and only to object types of those names that the document defines or extends. A query, mutation or subscription against a schema without a root of that kind now fails with `Schema does not define a <kind> root operation type`; this includes a shorthand `{ ... }` query against a `schema` definition that binds no `query` root, even when a `type Query` exists. `extend schema { ... }` bindings fill an omitted slot without populating other omitted slots. On an implicit-root schema they add roots; a binding for a kind that already has a root replaces it, which GraphQL forbids and flyingrobots/wesley#1115 will reject. The output of `wesley schema operations` and `wesley emit` changes the same way for these schemas (#1040).

  The last sentence is optional (F-11, ACCEPTED). Drop it if the maintainer prefers the narrower entry.
- Factual check at head:
  - Shorthand query failing: test L106-L140 asserts `Schema does not define a query root operation type`.
  - "defines or extends": L171-L177.
  - "replaces it": L309-L315, Holmes P10, Moriarty P9.
  - CLI: `wesley-bin/src/schema.rs` `operations` and `emit.rs` `prepare_emit` both call `list_schema_operations_sdl`.
  - I did not check whether every `wesley emit` subcommand goes through `prepare_emit`. I saw only `emit_rust_command` use it. If that check is not made, narrow the sentence to "`wesley schema operations` and `wesley emit rust`".
- Audience: library and CLI users deciding whether an upgrade affects them.
- Wrong action prevented: a user of an explicit schema without a `query` binding reads that only mutations and subscriptions are affected. They upgrade without checking shorthand queries, which now fail.
- Violated criterion: "… CHANGELOG.md match the behavior."
- Effort: about 10 minutes.
- Disposition: REQUIRED_REPAIR. Scope: THIS_CHANGE.
- Dependencies: the same #1115 wording dependency as R-2 (R-7).
- Acceptance check: each clause maps to a test or a cited source line at the new head. The query case is named, and "defines or extends" and replacement are stated.
- Validation: PROPOSED.

### R-4: PR body: correct the #1104 handoff and tidy references

- Findings: F-4 (LOW, CONFIRMED, REQUIRED). This also carries the optional F-12 housekeeping and points to F-5.
- Type: PR_BODY.
- Concrete edit (required part): in the PR body section "Approach", replace the paragraph that begins "For #1104:" with:

  > For #1104: parse once, then call `schema_roots::resolve_root_types(&document)` and read `root_type_name(OperationType::Query | Mutation | Subscription)`. The root bindings mean the same as the implicit form exactly when, for every kind, that slot equals the default name if the document defines or extends an object type of that name, and is `None` otherwise. This test covers root bindings only. Under the #1110 contract, a schema whose `schema` definition or `extend schema` carries directives or a description still needs a `schema` block in normalized SDL, so the root test alone does not decide whether the block can be dropped. The "defines or extends" check is computed by the private `implicit_root_types`. Reuse it, for example by making it `pub(super)`, rather than writing a second copy.

- Factual check:
  - `resolve_root_types` and `root_type_name` are `pub(super)` and visible from `adapters/apollo.rs`, which holds `normalize_schema_sdl` (Moriarty M-A-7).
  - `implicit_root_types` is a private `fn` (L169).
  - The #1110 decision table's last row covers "schema-level directives and descriptions".
  - Schema definitions carry directives in Wesley's lowering (`schema_directives.rs:48`).
  - I did not verify that Wesley's IR keeps schema descriptions. The sentence rests on the #1110 contract, not on the current IR.
- Optional part (F-12, ACCEPTED):
  - Link flyingrobots/wesley#1115 in "Failure modes" ("Tracked as flyingrobots/wesley#1115").
  - Change the checklist line to "[x] Follow-on work is filed as issues (flyingrobots/wesley#1115)".
  - Replace the last line "Merged with a merge commit. No rebase, no squash." with "`origin/main` was merged into this branch with a merge commit (no rebase, no squash)."
- Audience: the author of PR #1104, and the maintainer, who reads the body as the merge record.
- Wrong action prevented: the #1104 author takes "exactly when" at face value and drops a `schema` block that carries a directive or description. That loses information and gives a digest that conflates two schemas, contrary to the #1110 contract.
- Violated criterion: "Maintainer decision on flyingrobots/wesley#1110 … the root model must let #1104 decide when explicit and implicit forms mean the same thing." The guidance misstates when they mean the same thing.
- Effort: about 10 minutes.
- Disposition: REQUIRED_REPAIR (required part); ACCEPTED (optional part). Scope: THIS_CHANGE.
- Dependencies: none.
- Acceptance check: the body no longer says "exactly when" about the block as a whole. It names directives and descriptions, and it uses "defines or extends".
- Validation: PROPOSED.

### R-5: Test that an extension-only default type is an implicit root (optional)

- Finding: F-10 (LOW, CONFIRMED, FOLLOW_UP).
- Type: TEST.
- Concrete edit: add to `crates/wesley-core/tests/explicit_schema_roots.rs` a test, for example `implicit_root_schema_counts_extension_only_mutation_type_as_root`. The schema is implicit, with `type Query { ping: String! }` and `extend type Mutation { createThing: String! }` and no `type Mutation` definition. The test asserts:
  - the listing includes `(Mutation, "Mutation", "createThing")`;
  - `compile_operation_artifact(schema, "mutation CreateThing { createThing }", Some("CreateThing"))` is `Ok` with kind `Mutation`;
  - selection resolution returns `["Mutation.createThing"]`.

  Derived from Holmes P9 and Moriarty P1, minimized.
- Oracle: the rule stated in the PR body, the code comment on `resolve_root_types`, and (after R-2 and R-3) the README and CHANGELOG. It is not derived from the implementation alone. graphql-js would reject extending an undefined type (Moriarty M-A-3), so the oracle is Wesley's documented rule, not GraphQL's.
- Audience: maintainers.
- Rationale: once R-2 and R-3 document the rule, the documentation would assert untested behavior. The mutant `implicit-roots-ignore-extensions` survives the current suite.
- Effort: about 20 minutes.
- Disposition: FOLLOW_UP (no criterion requires it). Scope: THIS_CHANGE is cheap and recommended, but not required.
- Dependencies: none.
- Acceptance check: the test passes at the new head and fails with the mutant patch applied (RED: listing lacks the Mutation entry, or compile returns `Schema does not define a mutation root operation type`).
- Validation: PROPOSED. Mutation calibration not yet run.

### R-6: Decide on and test the missing query root

- Finding: F-6 (LOW, FOLLOW_UP, PRE_EXISTING).
- Type: CODE + TEST, in a new issue.
- Concrete edit: file an issue to reject a schema with no query root (section 3.3.1: "The query root operation type must be provided"), at lowering or listing. That issue would change `explicit_mutation_only_schema_omits_ordinary_query_object` (a Behavior change under the repository's PR kinds) and add Holmes P5 (implicit schema with only `type Mutation`) as a test.
- Audience: maintainer; schema authors.
- Effort: about 2 to 4 hours. This assumes the error goes in lowering and existing fixtures all have query roots, which is unverified.
- Disposition: FOLLOW_UP. Scope: FOLLOW_UP.
- Acceptance check: per the new issue.
- Validation: PROPOSED.

### R-7: Widen #1115 to all root rebinding and other spec root rules

- Finding: F-7 (LOW, FOLLOW_UP, PRE_EXISTING).
- Type: CODE + TEST, by an edit to the issue.
- Concrete edit: widen flyingrobots/wesley#1115, or file a sibling, to cover each of the following:
  - rebinding a kind on an implicit schema for every kind, not only mutation (Moriarty P9);
  - explicit `schema { query: A }` plus `extend schema { query: B }` (Holmes P6);
  - two `schema` definitions (Moriarty P6);
  - one type bound to two kinds (Holmes P8, Moriarty P7).

  #1115's stated approach ("refuse an extension binding for a kind that already has a root") covers the first two.
- Audience: maintainer; the #1104 author, whose digests rest on this model.
- Effort: about 30 minutes to edit the issue. The code work is #1115's.
- Disposition: FOLLOW_UP. Scope: FOLLOW_UP.
- Dependencies: R-2 and R-3 wording.
- Acceptance check: the issue lists the four shapes with expected errors.
- Validation: PROPOSED.

### R-8: Ask the maintainer whether the #1110 principle reaches `schema_id`

- Finding: F-8 (MODERATE, FOLLOW_UP per RU-2).
- Type: DOC (a question recorded for the maintainer, in the case's follow-ups and, if the maintainer wishes, in an issue).
- Concrete edit: record this question.

  > `compile_operation_artifact` sets `schema_id` from `compute_registry_hash` of the IR, and the IR records no root bindings. So `schema { query: Query }` beside `type Mutation` and the same types with implicit roots share a `schema_id` and `artifact_id`, although after #1106 a mutation compiles against one and is refused by the other. Should "canonicalization must never erase a semantic distinction" (#1110) apply to `schema_id` and registry hashes too? If yes, root bindings need a place in the IR or in the identity seed, with its own hash-change decision.

- Audience: the maintainer (owner of the public hash contract per #1110).
- Wrong action prevented: none in this PR. It avoids leaving the question implicit while #1104 settles normalized-SDL identity.
- Effort: about 15 minutes to record. Any code change is a separate, contract-level decision that stays with the maintainer.
- Disposition: FOLLOW_UP. Scope: FOLLOW_UP.
- Acceptance check: the maintainer answers or files an issue.
- Validation: N/A (a question, not a change).

### R-9: Normalization round-trip test belongs to #1104

- Finding: F-9 (MODERATE, FOLLOW_UP, owned by #1104).
- Type: TEST, in #1104.
- Concrete edit: #1104 adds Moriarty P4 as a test: for `schema { query: Query }` beside `type Query` and `type Mutation`, `list_schema_operations_sdl(normalize_schema_sdl(s))` equals `list_schema_operations_sdl(s)`. This is the #1110 row "Parse, normalize, parse again: semantics preserved".
- Audience: the #1104 author; the maintainer releasing `0.4.0-alpha.3`.
- Effort: about 20 minutes inside #1104.
- Disposition: FOLLOW_UP. Scope: FOLLOW_UP. This is already disclosed through the #1110 joint-release decision.
- Acceptance check: the test is RED on #1106 alone and GREEN with #1104.
- Validation: PROPOSED. The RED side is supported by Moriarty's EXECUTED P4 output.

### R-10: Expose the default-type test to #1104 (F-5)

- Finding: F-5 (INFORMATIONAL, FOLLOW_UP).
- Type: CODE, in #1104.
- Concrete edit: when #1104 needs it, make `implicit_root_types` `pub(super)`, or add a `RootTypes` method that reports whether the bindings equal the implicit form. Do not duplicate the "defines or extends" rule.
- Disposition: FOLLOW_UP. Scope: FOLLOW_UP. Effort: about 15 minutes. It is pointed to from R-4's text.
- Validation: PROPOSED.

### Batched follow-ups

R-5 (if not taken in this change), R-6, R-7, R-8, R-9 and R-10. None is CRITICAL or HIGH, so none changes the decision.

## Probe Triage

The front office assigns final IDs. My P-n numbers are provisional (W-P-n mapped 1:1 here). "Hx" means Holmes `holmes_probe.rs` Px; "Mx" means Moriarty `moriarty_probes.rs` Px. Where Holmes and Moriarty probed the same shape, I give one destination for both.

| ID | Origin | Intended contract | Disposition | Rationale | Linked repair |
| --- | --- | --- | --- | --- | --- |
| P-1 | H1 (issue's literal shape: `schema { query: Query }` + `type Mutation`) | Omitted kind has no root even when the query root keeps the default name | MINIMIZE_THEN_PROMOTE (FOLLOW_UP) | The PR's test uses `RootQuery`; this shape is the exact #1040 report and the central #1110 contract case, where explicit and implicit share names. Base output (listing includes Mutation, compile Ok) shows it is diagnostic. | none required; candidate for the same file |
| P-2 | H2 and M2 (`extend schema` before `schema`) | Root resolution is independent of document order | MINIMIZE_THEN_PROMOTE (FOLLOW_UP) | The code computes `has_schema_definition` over the whole document; a test guards a plausible refactor (deciding mode on the first schema node). Needs calibration with a mutant that decides mode from definitions seen so far. | none |
| P-3 | H3 and M8 (`interface Mutation` / `input Subscription` on implicit schema) | Only object types become implicit roots; all entry points agree | MINIMIZE_THEN_PROMOTE (FOLLOW_UP) | Base was inconsistent across entry points (compile Err, selection Ok, Holmes H-A-2); head is consistent. A good regression guard. The oracle diverges from graphql-js, which assigns then fails validation, so the test should assert the operation-level error only. | none |
| P-4 | H4 and M10 (explicit mutation-only + shorthand query) | Omitted query kind | ARCHIVE | Duplicates the PR's `explicit_mutation_only_schema_omits_ordinary_query_object`. | R-6 may later change that test |
| P-5 | H5 (implicit schema with only `type Mutation`) | Missing query root (spec 3.3.1) | ARCHIVE now; seed for R-6 | Promoting now would pin spec-invalid acceptance; the intended contract (rejection) is not implemented. | R-6 |
| P-6 | H6 (`schema{query:A}` + `extend schema{query:B}`), M6 (two schema definitions), H8 and M7 (one type, two kinds), M9 (implicit query rebinding), H10 (#1115 shape) | Spec root validation (3.3.1, 3.3.2) | ARCHIVE now; seeds for R-7 / #1115 | Each pins current last-wins or merge behavior, which is the defect. As maintained tests they would lock in the wrong result. H10 also served its stated purpose (not worse than base: identical output, H-C-13). | R-7 |
| P-7 | H7 (`schema { query: Missing }` + `type Mutation`) | Declared root bound to an undefined type reports `Schema root operation type 'Missing' is not defined` as `SelectionInput::Schema` | MINIMIZE_THEN_PROMOTE (FOLLOW_UP) | `git grep` at head finds that message only in `selection_coordinates.rs:74` and in no test. The PR body names it as an unchanged failure mode, and `is_declared` is its only guard. A short test closes a pre-existing coverage gap. | none (new observation above) |
| P-8 | H9 and M1 (default-named type only via `extend type`) | Extension-only object types count as implicit roots | MINIMIZE_THEN_PROMOTE | It kills (by inference) the surviving mutant `implicit-roots-ignore-extensions`. The oracle is Wesley's documented rule. | R-5 |
| P-9 | M3 (`schema_id` equality across root sets) | Schema identity vs root bindings | ARCHIVE | Promoting would pin the conflation that F-8 questions; its future destination depends on the maintainer's answer to R-8. | R-8 |
| P-10 | M4 (normalize round trip) | Normalized SDL preserves root operation set | MINIMIZE_THEN_PROMOTE in #1104 (FOLLOW_UP) | This is the #1110 contract row; it is RED on this PR alone by design, so it cannot go into #1106. | R-9 |
| P-11 | M5 (operation without selection set) | Early return cannot hide a missing root | ARCHIVE | The parser rejects the input first; there is no root-resolution contract to maintain. | none |
| P-12 | Holmes base-RED replay (head test file on `4a9b8a91`; 5 failed, 3 passed) | The new tests detect the defect | ARCHIVE | It is RED evidence for tests that are already maintained, and it corroborates the PR's REPORTED red runs. Limit (H-C-9): each failing test stops at its first, listing assertion. | none |
| P-13 | Holmes run 1 and Moriarty first run in the shared `CARGO_TARGET_DIR` | none (faulty setup) | ARCHIVE (faulty probe) | Stale build from a sibling worktree; establishes nothing about the product. Holmes and Moriarty preserved them and re-ran everything with private targets. | none |
| P-14 | Front-office Prettier probe (`evidence/front_office/prettier/`) | README passes the repository's Prettier check | ARCHIVE | The contract is already maintained by the CI "Repository hygiene preflight" job, which caught it; a second copy adds nothing. | R-1 (acceptance uses the CI job) |
| P-15 | Front-office mutant `implicit-roots-ignore-extensions` (outcome PASSED, i.e. survived; 228 tests summed from `stdout.txt`) | Tests detect loss of extension-only implicit roots | ARCHIVE the run; reuse the mutant record to calibrate R-5 | No mutation suite is evident in the repository. The record's value is as the RED check for R-5. Validity note: `applied.diff` shows the patch applied, and `stderr.txt` has one `Compiling wesley-core` line, which supports the claim that the patched source was built. The run used its own `target-mutant` directory, so the shared-target staleness that affected Holmes and Moriarty is less likely, but I did not verify it independently. | R-5 |

Maintained-test requirements for every MINIMIZE_THEN_PROMOTE row:

- The oracle is the spec section or the documented Wesley rule named in the row, not the current output.
- Each test should be shown failing against a deliberate mutant before it counts as validated: for P-8 the existing mutant; for P-2 a mode-from-prefix mutant; for P-3 a mutant that also counts interface names; for P-7 a mutant that drops the `is_declared` check; for P-1 the base resolver.
- None of the promotions is validated yet; all are PROPOSED.
- Maintenance cost is low: pure library calls, no I/O, and the same file as the PR's tests.

## Limits

- I wrote this in the same context as my frozen deposition, so the recall is not independent of it.
- I ran nothing. Mutation calibrations, Prettier output after R-2, and every test proposal are unvalidated.
- R-3's CLI sentence is checked only for `wesley schema operations` and `wesley emit rust`.
- R-4's description clause rests on the #1110 contract, not on current IR behavior.
- Effort figures are estimates for someone already familiar with the files.
