# Watson: recall (Repair Menu and Probe Triage)

Case `bs-wesley-pr1106-r3-retro`, round 3, phase: recall. Plain voice.
`WATSON_FIRST.md` is unchanged and remains my frozen first deposition. I am its original author (same context).

## Basis

Read for recall: `holmes/HOLMES.md`, `moriarty/MORIARTY.md`, `blind/BLIND_PASS.md`, and from the evidence beside them `blind/mutations.txt` (first 60 lines), the test names in `blind/blind_probe_more.rs`, `blind/cli_head.txt`, `blind/cli/s.graphql`, `blind/cli/out.rs` (search for `Mutation`), and three Moriarty mutant patches. Nothing was run. Everything the other roles executed is REPORTED here. All repairs and destinations are PROPOSED; none is validated.

### Blocking gap: the provisional findings file is absent

`front_office/FINDINGS_PROVISIONAL.md` does not exist (the directory holds `change.diff`, the three issue snapshots, `pr-meta.json` and `preflight-dc4928fd.log`; a search of the whole scratchpad found no such file). I therefore do not have the global IDs F-1..F-7 or the provisional adjudication.

Consequence: each repair below names findings by their role IDs (H-F, M-F, B-F, W-F). The only global ID I use is F-4, which the recall assignment itself identifies as the finding I first rated MODERATE (W-F-3, same subject as H-F-4). The "Global ID" lines are otherwise UNKNOWN and need the front office's mapping. I did not guess it.

## Corrections to my first deposition in light of the testimony

These are recall notes, not edits to the frozen file.

- **W-F-2 (README account of graphql-js).** Holmes read graphql-js v16.9.0 and supports the README sentence (H-C-12): `buildASTSchema` keeps the default-named types when there is no schema definition, and `UniqueOperationTypesRule` rejects a second binding in one document. The README is accurate. What remains is that issue #1115's Background reads as if graphql-js rejects the implicit case. The repair moves to the issue text (W-R-8).
- **W-F-5 (what `emit` does with the former root).** The blind pass ran `wesley emit rust` at head on `schema { query: RootQuery } type RootQuery {...} type Mutation {...}`; `blind/cli/out.rs` line 4 is `pub struct Mutation {`. So at head the type is emitted as an ordinary model. Nobody ran the CLI at base, so "this declaration is new" is still INFERENCE from the emitter READMEs ("omitting the root types named by the supplied operations").
- **W-F-3 / F-4 severity.** See the next section.

## Severity disagreement: F-4

I rated it MODERATE and said LOW was defensible. I now agree with LOW. Reasons:

1. Holmes's reading of graphql-js and the specification confirms that every document where the rustdoc's "replace" applies is one #1115 intends to reject. The wrong action is bounded to inputs the project already treats as invalid.
2. When #1115 lands those inputs fail, so no hash of a valid schema is affected by having trusted the sentence.
3. No investigator found a valid schema where the documented comparison on `implicit_root_types` gives a wrong answer (H-C-24, Moriarty's limits).

I do not agree with INFORMATIONAL (Holmes's primary rating). The author of PR #1104 is a named audience, the rustdoc is the text that reader builds on, and the README in the same change was corrected on this point while the rustdoc was not. That is a minor impairment, not none.

I have no other severity disagreement with the ratings given by Holmes, Moriarty or the blind pass. I cannot compare against the front office's ratings for the other findings because the file is absent.

## Repair Menu

Every scope is FOLLOW_UP (the change is merged). Every validation is PROPOSED. Order: impact and decision necessity, then yield per effort. "Before merge" states what I think the disposition would have been had the finding been raised before the merge.

### W-R-1: pin the object-types-only half of the implicit rule

- Findings: M-F-1 (first rule), B-F-1. Global ID: UNKNOWN.
- Type: TEST.
- Edit: in `crates/wesley-core/tests/explicit_schema_roots.rs`, add a test with no schema definition where the default names are non-object types (`interface Query`, `input Mutation`), asserting through `resolve_operation_selections_with_schema_input` that `{ ping }` and `mutation { m }` fail with "Schema does not define a <kind> root operation type". State the oracle in a comment: GraphQL October 2021 section 3.3.1 requires root operation types to be Object types.
- Audience: maintainers; whoever next edits `implicit_root_types` (PR #1104 and #1115 both touch this file).
- Disposition: FOLLOW_UP. Before merge: I think REQUIRED_REPAIR. The rule is stated in the CHANGELOG, it is a real behavior change (base returned `Ok(["Query.ping"])`), and the acceptance criterion asks for tests that fail on the unfixed code; this behavior has none. Severity stays LOW.
- Dependencies: none.
- Acceptance check: the new test fails when run against Moriarty's `implicit-roots-accept-any-type-kind` patch (or blind m5) and against the base `schema_roots.rs`, and passes at head.
- Bears on normalized-SDL work: yes. It protects `implicit_root_types`, which that work compares against.

### W-R-2: decide and implement what a `schema` definition without a root block means

- Findings: H-F-1, M-F-2. Global ID: UNKNOWN.
- Type: CODE plus TEST, with a CHANGELOG line.
- Edit: `schema @d` with no `{ ... }` block parses today and, since this change, yields zero roots and an empty successful listing. Choose one: reject it with a lowering error (the grammar requires the block), or do not count a block-less definition as the explicit form. Add a test through `list_schema_operations_sdl` for the chosen outcome. Either add the case to #1115's acceptance list or file it separately.
- Audience: users of `wesley schema operations` and `wesley emit`; the PR #1104 author.
- Disposition: FOLLOW_UP. Before merge: I think REQUIRED_REPAIR at least as a decision, because Holmes cites `docs/rust-standard.md` section 28 ("or Wesley refuses. No silent fallback") as the contract, and the consequence is a silent loss of every operation binding where base produced them. I did not read section 28 myself; that citation is REPORTED.
- Dependencies: a maintainer decision between the two options; overlaps #1115's "no query root is rejected" item.
- Acceptance check: Holmes probe case P13 (Moriarty case 23) no longer returns `OK []`; the test fails at head before the fix.
- Bears on normalized-SDL work: yes, directly. For this document the resolved map (all absent) differs from the implicit map (`Query`), and the difference cannot be written as a valid `schema { ... }` block.

### W-R-3: make the root-model rustdoc say which rules are the specification's and what `declared` means

- Findings: F-4 (W-F-3, H-F-4), W-F-8, W-F-9, B-F-4.
- Type: DOC (rustdoc in `crates/wesley-core/src/adapters/apollo/schema_roots.rs`).
- Edit:
  1. On `resolve_root_types` (L123-L131): limit the specification citation to the two forms and to extensions adding a kind. State separately that counting extension-only types and replacing an existing root (last binding in document order wins) are Wesley's current behavior, not the specification's, and that #1115 plans to reject replacement.
  2. On `declared` (L63-L64) and `is_declared` (L78-L80): say that the set holds every name bound by a `schema` definition or extension, including names a later binding replaced, and never an implicit default; it is not "the current roots".
  3. On `implicit_root_types` (L172-L175): say the slot-by-slot comparison is the intended use for normalized SDL and has no caller yet.
- Audience: the PR #1104 author; maintainers.
- Disposition: FOLLOW_UP. Before merge: the adverse-consequence rule's clause (b) is met on its face (a named reader and a wrong action), so REQUIRED_REPAIR was arguable; at LOW severity and three sentences of rustdoc I would have asked for it and not held the merge on it.
- Dependencies: none; item 1 should be revisited when #1115 lands.
- Acceptance check: a reader of the three doc comments alone can answer "is replacement specified behavior?" (no) and "does `is_declared` mean currently bound?" (no). New factual claims in the replacement text (graphql-js, the specification) are already supported by H-C-7, H-C-12.
- Bears on normalized-SDL work: yes, this is the repair aimed at that reader.

### W-R-4: complete the CHANGELOG entry's account of CLI effects

- Findings: H-F-6, M-F-6 (first item), B-F-3, W-F-4, W-F-5. Global ID: UNKNOWN.
- Type: CHANGELOG (the entry is under `[Unreleased]`, `CHANGELOG.md#L70-L70`).
- Edit: name `wesley operation selections --schema` beside `schema operations` and `emit`. Add that a type which is no longer a root is emitted as an ordinary model declaration, once the investigation below confirms that this is new.
- Audience: CLI users upgrading.
- Disposition: FOLLOW_UP for the command name. INVESTIGATE for the emit sentence: head behavior is REPORTED (`blind/cli/out.rs` line 4), base behavior was not run.
- Before merge: the missing command name alone would not have been REQUIRED_REPAIR (the core function is named in the same entry; INFORMATIONAL per three investigators). If the emit declaration is confirmed new, I think that sentence would have been REQUIRED_REPAIR: generated code gains a public struct and the entry says only "changes the same way".
- Dependencies: one base-versus-head run of `wesley emit rust` and `emit typescript` on `blind/cli/s.graphql`.
- Acceptance check: every command that calls one of the three named functions is listed; the emit sentence matches the two outputs.
- Bears on normalized-SDL work: no.

### W-R-5: align the other descriptions of root operations

- Findings: W-F-1, W-F-6, B-F-3 (related note), B-F-6, H-C-13. Global ID: UNKNOWN.
- Type: DOC, and CODE for the help text that `docs/cli.md` is generated from.
- Edit:
  1. `crates/wesley-core/README.md#L52-L52`: replace "tracks rejecting the implicit case" with wording that matches #1115's acceptance list (duplicate bindings of a kind are also to be rejected).
  2. `docs/getting-started.md#L110-L110`: describe the listing as the fields of the root operation types, as the README table now does.
  3. `crates/wesley-bin/src/help.rs#L20` and `#L139-L140`: same wording, then regenerate `docs/cli.md`.
- Audience: consumers reading the README; CLI users.
- Disposition: FOLLOW_UP. Before merge: item 1 I would have asked for (the README and CHANGELOG of one change disagree on scope) without calling it required; items 2 and 3 are pre-existing wording, not required.
- Dependencies: none.
- Acceptance check: README, CHANGELOG and #1115 name the same set of cases; no page says the listing is the fields of `Query`, `Mutation` and `Subscription` without qualification.
- Bears on normalized-SDL work: no.

### W-R-6: say which input an absent root is attributed to

- Findings: W-F-7. Global ID: UNKNOWN (no other role raised it).
- Type: DOC (rustdoc at `crates/wesley-core/src/adapters/apollo/selection_coordinates.rs#L48-L51`).
- Edit: add that an operation whose kind has no root in the schema reports `SelectionInput::Operation`, and that "a missing declared root" means a bound name with no type definition.
- Audience: consumers branching on `SelectionResolutionError::input`.
- Disposition: FOLLOW_UP. Before merge: not required; LOW, and the behavior is already pinned by `explicit_schema_roots.rs#L43-L54`.
- Dependencies: none. A maintainer may instead decide the attribution should be `Schema`; that would be a CODE change and a separate decision.
- Acceptance check: the doc comment lists the absent-root case under one input, and that input matches the pinned test.
- Bears on normalized-SDL work: no.

### W-R-7: bring the new test file up to the testing standard

- Findings: H-F-2, H-F-3, B-F-5, W-F-10. Global ID: UNKNOWN.
- Type: TEST.
- Edit: add an oracle comment to each of the six tests at `explicit_schema_roots.rs#L8-L291` (issue #1040 acceptance and section 3.3.1 serve). Add the selection-resolution assertion for the shorthand query (see W-P-5). Optionally split the three tests whose names contain "and". In the file header or beside the README-derived test, say that replacement and last-wins are deliberately unpinned pending #1115.
- Audience: future test maintainers.
- Disposition: FOLLOW_UP. Before merge: the missing oracles violate a recorded criterion (testing standard rule 6, REPORTED by Holmes and the blind pass; I did not read the rule), so clause (a) applies and REQUIRED_REPAIR was arguable for that item only. The "and" names are INFORMATIONAL and were not required.
- Dependencies: none.
- Acceptance check: nine of nine tests name an oracle; no assertion changes meaning.
- Bears on normalized-SDL work: no.

### W-R-8: extend and correct issue #1115's text

- Findings: H-F-5 (case P09), M-F-3, M-F-4, B-F-2, W-F-2; the second rule of M-F-1. Global ID: UNKNOWN.
- Type: DOC (issue text; no repository edit). Editing an issue is not authorized in this case; this is a proposal for the front office.
- Edit: add to #1115's acceptance list (a) one type bound to two kinds is rejected (section 3.3.1: the root types must all be different), (b) the compile path reports an undefined bound root as a schema fault, as selection resolution already does. Correct the Background so it does not read as if graphql-js rejects the implicit-rebinding case; per H-C-12 it keeps the default-named type. Note that last-wins has no test and that #1115's tests will replace it.
- Audience: whoever implements #1115.
- Disposition: FOLLOW_UP. Before merge: not required for this change; all of these are PRE_EXISTING and not worsened.
- Dependencies: none.
- Acceptance check: each invalid-binding form seen in the probes (Holmes P06, P09, P17; Moriarty 08, 09, 10; blind I, P, E) maps to one acceptance line of #1115.
- Bears on normalized-SDL work: indirectly. Until #1115 lands, a normalized `schema` block would reproduce these invalid bindings faithfully.

### W-R-9: count benchmark operations through the root model

- Findings: H-F-7, M-F-6 (second item). Global ID: UNKNOWN.
- Type: CODE (`xtask/src/bench_ir.rs#L252-L254`).
- Edit: derive the operation count from `list_schema_operations_sdl` instead of the three literal names.
- Audience: readers of the advisory benchmark report.
- Disposition: FOLLOW_UP, lowest priority; ACCEPTED is reasonable (INFORMATIONAL, gates nothing). Before merge: not required.
- Acceptance check: a fixture with custom roots reports the same count as the listing.
- Bears on normalized-SDL work: no.

### No repair proposed

- **H-F-8 (diagnostic begins with a capital letter).** ACCEPTED. It matches every neighboring message, the tests and any consumer match the string exactly, and changing it alone would break them for a style rule.
- **M-F-1 second rule (last-wins unpinned).** ACCEPTED until #1115. A test would pin behavior that is scheduled for removal and whose only oracle is the implementation.
- **M-F-5 (listing succeeds for a schema lowering rejects).** No repair from me; INFORMATIONAL and PRE_EXISTING. `docs/architecture.md#L26` already says the two paths are independent.

## Probe Triage

No probe or mutant below is a maintained or validated test. Destinations are PROPOSED.

| ID | Probe (origin) | Contract it would pin | Oracle independent of implementation? | Destination |
| --- | --- | --- | --- | --- |
| W-P-1 | Holmes probe `holmes_probe.rs`, 18 printed cases (runs 02, 04) | none as a whole; it asserts nothing | no oracle of its own | ARCHIVE. Extract P04 into W-R-1 and P13 into W-R-2 (MINIMIZE_THEN_PROMOTE for those two cases only) |
| W-P-2 | Moriarty probe `moriarty_probe_roots.rs`, 30 shapes (M-A-2) | none as a whole | no oracle of its own | ARCHIVE. Cases 12 and 13 feed W-R-1; case 23 feeds W-R-2; cases 08, 09, 10 are inputs to #1115 and must not be pinned at their current output |
| W-P-3 | Blind matrix `blind_probe_matrix.rs`, 30 cases (B-A-3, B-A-4) | none as a whole | no oracle of its own | ARCHIVE. Cases A, B, C feed W-R-1 |
| W-P-4 | Fixture sweep, 47 repository `.graphql` files, base against head (Holmes, Moriarty) | implicit-form schemas keep their listing | differential against base; no oracle once base is gone | ARCHIVE. The shipped implicit control covers the contract |
| W-P-5a | Blind `shorthand_query_selection_fails_against_mutation_only_explicit_schema` | a shorthand query against a schema with no query root fails in selection resolution | yes: the specification makes shorthand a query; CHANGELOG states the diagnostic | PROMOTE (into W-R-7). To validate: show it fails on Moriarty's `shorthand-query-falls-back-to-type-query` patch |
| W-P-5b | Blind `implicit_and_equivalent_explicit_schema_list_the_same_operations` | an implicit schema and its spelled-out explicit form have the same roots | yes: section 3.3.1 | PROMOTE. This is the equivalence the normalized-SDL comparison depends on. To validate: a mutant that kills it has not been run |
| W-P-5c | Blind `explicit_root_extension_fields_are_listed` | `extend type` fields of a bound root are operations | yes: type extensions add fields | MINIMIZE_THEN_PROMOTE, after checking it does not duplicate an existing test (not checked) |
| W-P-5d | Blind `duplicate_binding_inside_one_schema_block_last_wins` | last-wins | no: implementation behavior that #1115 will remove | ARCHIVE |
| W-P-5e | Blind `selected_query_compiles_when_document_also_holds_rootless_mutation`, `artifact_identity_unchanged_by_adding_unbound_default_named_type`, `missing_root_error_precedes_unknown_selected_operation_name` | per-operation root lookup; error ordering | no: these record current behavior, and I did not read their bodies | ARCHIVE |
| W-P-6 | Blind CLI run (`cli_head.txt`, `cli/out.rs`) | the CHANGELOG's CLI sentence | yes for exit status and message; none yet for emit output | ARCHIVE the transcript. It is the evidence for W-R-4; a base run is still missing. A CLI regression test is not justified while the commands are thin calls to tested functions |
| W-P-7 | Killed mutants: Holmes runs 05 to 07; Moriarty's four killed; blind m1 to m4 | calibration that the shipped tests detect those faults | n/a (calibration, not historical reproduction) | ARCHIVE. Whether the repository has a mutation suite to retain them in is UNKNOWN |
| W-P-8 | Survivor `implicit-roots-accept-any-type-kind` (Moriarty) and blind m5 | object-types-only rule | n/a | ARCHIVE the result; reuse the patch as the RED calibration in W-R-1's acceptance check |
| W-P-9 | Survivor `root-binding-first-wins` (Moriarty) | binding order | n/a | ARCHIVE; available as calibration for #1115's tests |
| W-P-10 | Moriarty `extension-subscription-binding-dropped` | none: mis-aimed | n/a | ARCHIVE with Moriarty's erratum. It drops any subscription binding once a query root is bound, so it establishes nothing about extension-declared subscriptions. A corrected fault needs a new name. Whether a shipped test pins a subscription bound by `extend schema` remains unestablished |
| W-P-11 | Shipped tests on base `schema_roots.rs` (Holmes run 03, Moriarty M-A-1, blind B-A-2) | RED evidence for five tests | n/a | ARCHIVE. One-file substitution, not a base checkout |

_Table 1. Probe dispositions. "Independent" means the expected value follows from the specification or a stated contract without reading the implementation._

## Repairs that bear on code built on `resolve_root_types` / `implicit_root_types`

- **W-R-2** (block-less `schema` definition): the one document form found where the resolved and implicit maps differ and no valid `schema` block can express the difference.
- **W-R-3** (rustdoc): tells that reader which rules are stable and what `is_declared` means.
- **W-R-1** and **W-P-5b** (tests): pin the object-only rule and the implicit-explicit equivalence that the comparison relies on.
- **W-R-8** (issue #1115 scope): until it lands, invalid bindings pass through the root model unchanged.

W-R-4, W-R-5, W-R-6, W-R-7 and W-R-9 do not bear on that work.

## Limits

- Global IDs and the provisional adjudication were not available; see the blocking gap above.
- Nothing was executed in recall. Every acceptance check is a proposal.
- I did not read `docs/testing-standard.md` or `docs/rust-standard.md`; rule citations are taken from Holmes and the blind pass.
- I did not read the bodies of the blind asserting probes beyond their names and one comment, nor PR #1104.
- "Before merge" dispositions are my reading of the adverse-consequence rule, not a decision.
