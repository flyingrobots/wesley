# Watson recall: wesley-pr1104-r7

Case: wesley-pr1104-r7, round 7. Phase: recall. Plain voice.
Reviewed head: 05f574c0e53d8d68bc42e6d016e943fa1cce66b7.
My first deposition, `WATSON_FIRST.md` in this directory, is frozen and unchanged. Where this paper differs from it, this paper says so.

## Basis

- Read in full for this phase: `evidence/holmes/HOLMES.md`, `evidence/moriarty/MORIARTY.md`, `evidence/blind/BLIND_PASS.md`, `exhibits/prior-findings.md`, `papers/findings-provisional-recall.txt`.
- I did not open the fault patches, result files or probe sources the three reports cite. Their outcomes are REPORTED here.
- I ran nothing in this phase and in the first phase. Everything I say about execution comes from the three reports.
- I have not read `docs/testing-standard.md` or `docs/rust-standard.md` in full. So I cannot say whether either standard requires an exact-spelling test for a documented rule. I judge the dispositions below against the records rules and the case's acceptance criteria only.

## Position on each provisional finding

| ID | Provisional | My position | Reason |
| --- | --- | --- | --- |
| F-1 (W-F-1) | INFORMATIONAL, CONFIRMED, FOLLOW_UP | Agree | No reader acts differently. 1,146 comes from `git diff --numstat` at the sealed head (first deposition). It can go in the same description edit as F-3. |
| F-2 (W-F-2) | WITHDRAWN, ACCEPTED | Agree | Ruling (ii) records that the owner accepts the wider digest change. My finding asked only whether that acceptance existed. One note for the record: the question asked on #1110 (comment of 2026-12-10T05:53:31Z) still has no reply on the issue itself. A later reader of #1110 will find the question but not the answer unless someone posts it there. That is optional and does not affect this decision. |
| F-3 (W-F-3) | LOW, CONFIRMED, FOLLOW_UP | Agree | Holmes H-C-12 and the blind pass H-C-16 confirm that the joint coverage exists. The gap is only that the description does not point to it. No wrong action follows. This is the same as round 6 F-2 and was not changed when the description was edited this round. It takes about five minutes, so I recommend doing it with F-1 even though it is not required. |
| F-4 (Moriarty M-F-1) | LOW, CONFIRMED, FOLLOW_UP | Agree; not REQUIRED_REPAIR | See the analysis below. |
| F-5 (Moriarty M-F-2) | LOW, CONFIRMED, FOLLOW_UP | Agree | The product matches the documented rule (P17 at the head). Nothing is violated or misleading at this head. The trigger is a future edit. |
| F-6 (Holmes H-F-1) | LOW, CONFIRMED, FOLLOW_UP | Agree; not REQUIRED_REPAIR; highest-yield follow-up | See the analysis below. |
| F-7 (blind M-F-1) | INFORMATIONAL, CONFIRMED, FOLLOW_UP | Agree | The suite as a whole kills the fault through the #1040 test. Criterion 4 asks for joint coverage, and the suite has it. |
| F-8 (blind M-F-2) | INFORMATIONAL, CONFIRMED, ACCEPTED | Agree | A maintained test (the generated fixed-point family) detects the fault. This narrows something I said in the first deposition: I wrote that the description-distinctness argument "holds in general because `render_description` is injective". The blind pass shows that the 30-value test and the injectivity test alone did not catch a tab-only fault. Only the generated family did. My statement was about the code, not about the 30-value tests, and the two do not conflict. Detection of this fault depends on the generated test. |

_Table 1. Positions on the provisional findings._

### Does F-4 or F-6 meet the adverse-consequence rule for REQUIRED_REPAIR?

No. The rule needs a CONFIRMED finding whose impact chain names one of the following: (a) a violated recorded contract or acceptance criterion, (b) a named audience that would act wrongly, or (c) a loss of integrity, security, compatibility or essential use. I checked each in turn.

- **(a) Contract or criterion.** Criterion 2 needs every row of the #1110 table "established and tested by a test that executes code".
  - F-4 is a sub-case of row 1: a non-object type with a default root name. Row 1 has executing tests: two core tests and the 343-document family. The row's own example in #1110 is `schema { query: Query }` "with no `Mutation` or `Subscription` type", and the existing tests cover it.
  - F-6 concerns the exact spelling of a description. That is not a row of the table. The rows it touches are "identical bytes" on renormalizing and "no silent loss", and both have executing tests that pass.
  - Criterion 5 (documentation matches code) holds at the head for both. Holmes's probe shows the head follows the blank-line rule, and Moriarty's P16 shows correct row-1 behavior.
  - No criterion is violated.
- **(b) Audience.** No reader of the head's code or documentation would act wrongly. The documentation is true at the head.
- **(c) Integrity or compatibility.** No digest is wrong today. The compatibility loss would come only from a future regression, and today's tests would not catch it. That is a guard gap, not a present loss.

So both stay FOLLOW_UP.

One point on F-6 for the follow-up order, not the decision. Moriarty describes F-4's trigger input (a non-object type named `Mutation`) as unusual. A schema description with an inner blank line is ordinary: any description with two paragraphs has one. If a later edit to `block_string_holds` slipped through, it would silently move the digest of a common class of schemas. I therefore rank F-6's repair first among the follow-ups. I keep its severity at LOW because the trigger is a future change and the head is correct. Even at MODERATE, a FOLLOW_UP finding would not block READY under the decision rules, so the severity question does not change the decision.

F-4, F-5, F-6 and F-7 show one pattern. The new tests mostly check meaning (round trip, fixed point, distinctness) and pin exact bytes for few shapes. A spelling change that keeps meaning but moves a digest can pass them. F-5 also shows a limit of round-trip oracles: Wesley's own parser accepts raw control characters that a GraphQL October 2021 lexer refuses. So only a pinned-spelling test can detect that fault.

### Does the draft decision READY hold?

Yes, if the decision statement names its coverage limits. Under the rules there is:

- no open CRITICAL or HIGH finding;
- no REQUIRED_REPAIR;
- no INVESTIGATE;
- no disqualifier.

Round 6's two required repairs are verified at the head. Holmes checked F-1 by SOURCE. For F-6, Holmes EXECUTED the byte-identical round 6 patch, and only the new test failed.

The READY statement should name these limits:

1. `cargo xtask preflight` was not run as a whole by any investigator. Its docs-check and docs-replay steps read the edited Markdown. AGENTS.md makes preflight the finishing gate. Before stating READY, the front office should confirm that CI's preflight (or equivalent) passed at `05f574c0`. That is a read of existing results, not a new investigation. If it failed, READY does not hold until the failure is understood.
2. The 46-file base-versus-head digest differential is REPORTED only. Nobody re-ran it this round. The blind pass H-C-8 supports the "no definition or extension, no change" part from source.
3. The probes and faults are finite. The negative results cover only their inputs and apollo-parser 0.8.7.
4. The scope exclusions in the header stand: #1115, #1121, #1119, #1133, #1128, #1129, #1139, #1140, #1134, #1135, #1138, #1141, and #1137 for numbers.

## Repair Menu

All entries are FOLLOW_UP and PROPOSED. None is required for READY. They are ordered by impact, then by yield per unit of effort. The repository rule "Follow-on work is filed as issues" points to one issue for the test entries.

| ID | Findings | Type | Concrete edit | Audience | Effort (assumes the fault patches in the case directories are reused) | Acceptance check |
| --- | --- | --- | --- | --- | --- | --- |
| W-R-1 | F-6 | TEST | In `normalized_schema_description.rs`, add a change-detection test that pins the full normal form of a description with an inner blank line, for example `"blank\n\nline in the middle"`, as a block string. The oracle is the documented rule "a block string when a block string holds the value as written". | maintainers; digest consumers | 15-30 min | Fails with Holmes's fault `description-quoted-when-a-line-is-blank` (SHA-256 `be01f89d2d7a15889aae4e429ac6cbbe0067b2b6c8802d11007c77fe2c50ed8d`); passes at the head. |
| W-R-2 | F-5 | TEST | Beside W-R-1, pin the exact quoted spelling of a description holding U+0001, for example `"a\u0001b"`, taken from the documented rule. Do not use a round-trip oracle: apollo-parser accepts the raw character, so a round trip cannot detect the fault. | consumers who read normalized SDL with other GraphQL tools; digest consumers | 15-30 min | Fails with Moriarty's mutant `block-string-admits-control-characters` (`054d9e1e25fc8092633e51d67bb5dfbc09b47a0610f576c3a38d17a7a8beb291`); passes at the head. |
| W-R-3 | F-4 | TEST | In `normalized_schema_roots.rs`, add a row-1 case: `schema { query: Query }` beside `type Query` and `input Mutation` (and one with `interface Subscription`) normalizes to the same bytes as the implicit document. | maintainers of the shared root model (#1040/#1106) | 20-30 min | Fails with Moriarty's mutant `implicit-roots-count-any-type-kind` (`b4b54cdb48ff6e0d5b5290e9e2749369bed56449378ca147f8c5e97ad887bcc3`); passes at the head. |
| W-R-4 | F-7 | TEST | Add a normalization test, or extend the rooted family, with a default-named root type that exists only through `extend type Mutation`, with and without a `schema` definition (the blind pass's P4/P4b). Compare operations and IR before and after normalizing. | maintainers | 30-60 min (longer if the family generator changes; watch the family's runtime budget) | Fails with the blind fault `implicit-roots-ignore-type-extensions` in a test this PR's files own, not only in `explicit_schema_roots.rs`. |
| W-R-5 | F-3, F-1 | PR_BODY | In the description, add one sentence or Table 2 row for the #1110 obligation "joint regression coverage with #1106". Name `normalizing_a_rooted_schema_preserves_its_operations_ir_and_normal_form` and `rooted_schemas_share_a_normal_form_exactly_when_they_mean_the_same` (`generated_contracts.rs`), `operations_compile_the_same_against_normalized_custom_roots` (core), and #1106's `explicit_schema_roots.rs`. In "Size", change "1,118" to "1,146". | repository owner | 5-10 min | The new text names tests that exist at the head (the names are in Holmes's runs and the blind pass's listing). The 1,146 figure matches `git diff --numstat 713a6cd0..05f574c0` over the seven test and fixture files. |
| W-R-6 | none (Holmes H-C-13) | PR_BODY | Optional. Replace "The at-the-limit test was not calibrated against a fault of its own" with the round 7 result: Holmes's `literal-depth-bound-refuses-at-limit` and the blind pass's `literal-depth-bound-off-by-one` were each killed by `schema_directive_argument_nested_to_the_limit_normalizes`. | maintainers | 5 min | The text matches HOLMES.md section 4 and BLIND_PASS.md M-A-12. This is an accuracy refresh. The current text was true when written, and no wrong action follows from it. ACCEPTED if not done. |

_Table 2. Repair Menu._

Dependencies:

- W-R-1 and W-R-2 can share one commit and one red run.
- W-R-3 and W-R-4 touch the root model shared with #1106. Review them against #1115, which will change what invalid bindings do, so that the oracles do not depend on behavior #1115 will change.
- Round 6 follow-ups F-4 (brace-less `schema @d` bound by an extension) and F-10 (Boolean and escaped string in a schema directive argument) are the same kind of gap. Holmes's probe cases E and D already exercise them. They fit in the same follow-up issue.

None of these repairs adds a new claim that tells any audience it has nothing to do.

## Probe Triage

| ID | Origin | Intended contract | Disposition | Rationale |
| --- | --- | --- | --- | --- |
| W-P-1 | Holmes fault `description-quoted-when-a-line-is-blank` (H-E-6) | the documented block-string rule | ARCHIVE; serves as the calibration for W-R-1 | A fault patch is calibration, not a test. |
| W-P-2 | Moriarty probe P17 and mutant `block-string-admits-control-characters` | the documented quoted form for control characters | P17: MINIMIZE_THEN_PROMOTE into W-R-2. Mutant: ARCHIVE as its calibration. | Use the head's exact output as the oracle. Do not add U+0001 to the generated description family (RETAIN_IN_SPECIALIZED_SUITE): that family checks round trip, which cannot see this fault, and a ninth piece raises the case count from 4,096 to 6,561. |
| W-P-3 | Moriarty probe P16 and mutant `implicit-roots-count-any-type-kind` | #1110 row 1 | P16: MINIMIZE_THEN_PROMOTE into W-R-3. Mutant: ARCHIVE. | P16 already has a control at the head and a non-equivalence result under the mutant. |
| W-P-4 | Blind probes P4/P4b and fault `implicit-roots-ignore-type-extensions`; Holmes probe case C2 | joint root-model and normalization coverage | MINIMIZE_THEN_PROMOTE into W-R-4. Fault: ARCHIVE. | Blind and Holmes reached this shape separately. They used different probes but read the same source, so this is not strong corroboration. |
| W-P-5 | Holmes probe cases D and E | round 6 follow-ups F-10 and F-4 | MINIMIZE_THEN_PROMOTE if that follow-up is taken; otherwise ARCHIVE | Each needs its own calibrating fault first. Holmes did not calibrate them. |
| W-P-6 | Holmes faults `literal-depth-bound-refuses-at-limit` and `literal-depth-ignores-object-levels`; blind `literal-depth-bound-off-by-one` | depth bound of 64 | ARCHIVE as calibration records for the two existing depth tests (see W-R-6) | The maintained tests already exist and now have calibration evidence. |
| W-P-7 | Holmes fault `empty-schema-description-dropped` (round 6 patch, same SHA-256) | `""` differs from no description | ARCHIVE | Verifies the round 6 repair. The maintained test already exists. |
| W-P-8 | Blind faults `implicit-roots-compare-ignores-subscription` and `extension-schema-directives-dropped`; blind `block-string-blank-line-ignores-tab` (F-8) | rows 2 and 8; read-back | ARCHIVE | Killed by existing maintained tests. Nothing to promote. |
| W-P-9 | Remaining probes: Holmes probe; Moriarty P1-P15 (surrogates, validation bypass, order, orphan extensions); blind P1-P17 not named above | various | ARCHIVE | Investigative, with broad or print-only oracles and negative results. Moriarty's probe asserts nothing. Neither Moriarty's nor the blind pass's stdout was saved verbatim; both replay deterministically. |
| W-P-10 | Moriarty `implicit-roots-ignore-type-extensions` patch (M-A-7, NOT_ATTEMPTED) | same as W-P-4 | ARCHIVE | Never run. The blind pass ran a fault of the same name and killed it. The front office should not treat these as one patch: under the records' mutant naming rule, one name in one series must mean one patch SHA-256. Unless the two digests match, rename one of them. |

_Table 3. Probe Triage._

Every promotion above is PROPOSED, not validated. Each extracted test must fail with its named fault and pass at the head before it can be called validated.

## Limits

- I did not inspect the patches, probe sources or result files. Kill and survival outcomes are REPORTED from the three reports.
- I did not compare the SHA-256 of Moriarty's unexecuted patch (W-P-10) with the blind pass's patch of the same name.
- Whether the repository's testing standard requires an exact-spelling test for a documented rule is UNKNOWN to me. If it does, the front office should reconsider W-R-1 and W-R-2 under criterion 5 ("repository rules").
