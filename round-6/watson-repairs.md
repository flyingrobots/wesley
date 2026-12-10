# Watson: recall, repair menu and probe triage, case wesley-pr1104-r6

Role: Watson, recall. Plain voice. Sealed head 9990ec6c9652274682640b3d2498df6e3b1ba11a.
My first deposition `WATSON_FIRST.md` is frozen and unchanged.

## What I received and read

- Read in full: `evidence/holmes/HOLMES.md`, `evidence/moriarty/MORIARTY.md`,
  `evidence/blind/BLIND_PASS.md`, `exhibits/prior-findings.md` (rulings (i) and (ii)).
- **Not available:** `papers/FINDINGS_PROVISIONAL_RECALL.md`. The `papers/` directory
  was empty when I looked, and a search of the case directory found no file newer than
  my deposition. So I do not have the provisional global IDs or dispositions. Below I
  use role IDs throughout. Where the request names "F-1 as REQUIRED_REPAIR" and "F-3 as
  ACCEPTED under ruling (ii)", I infer:
  - F-3 is my W-F-3 (the owner's answer on the wider digest scope). Ruling (ii) speaks
    to exactly that, so the inference is firm.
  - F-1 is most likely the blind pass's H-F-1/M-F-1: a schema-level `false` written as
    `true`, or a string written unescaped, survives every committed test. It could also
    be my W-F-1 (the CHANGELOG sentence). I give my position on both readings. The
    front office should check this mapping against its own paper.
- I ran nothing. Basis for everything below: SOURCE (testimony and earlier reading) and
  INFERENCE. All repairs are PROPOSED; none is validated.

## Consolidated findings as I read them

| Role ID | Gist | Sev. | Status | Origin |
| --- | --- | --- | --- | --- |
| B H-F-1 / M-F-1 (blind) | No committed test covers a Boolean or an escape-requiring string in a schema directive argument. Faults `directive-boolean-always-true` and `directive-string-unescaped` survive all tests | LOW | CONFIRMED (EXECUTED) | INTRODUCED |
| Holmes H-F-3 | No test compares `""` against an absent description. Fault `empty-schema-description-dropped` survives | LOW | CONFIRMED (EXECUTED) | INTRODUCED |
| Holmes H-F-1 | Acceptance of brace-less `schema @d` plus `extend schema { query: … }` has no test. Fault 1 survives | LOW | CONFIRMED (EXECUTED) | INTRODUCED |
| Holmes H-F-2 | No test pins the quoted form for control characters other than tab or line feed. Fault 2 survives, and its output is invalid GraphQL | LOW | CONFIRMED (EXECUTED) | INTRODUCED |
| Moriarty M-F-1 | No normalizer test has a default-named root known only through `extend type` | LOW | CONFIRMED gap; normalizer-local survival HYPOTHESIS (M-A-13 BLOCKED) | INTRODUCED |
| Watson W-F-1 | CHANGELOG L79: "They also fail" refers grammatically to the other commands | LOW | CONFIRMED (SOURCE) | INTRODUCED |
| Watson W-F-2 | The description's Table 2 does not name the joint #1106 coverage | LOW | CONFIRMED (SOURCE); Holmes H-C-6 and blind H-C-6 confirm the coverage exists | INTRODUCED |
| Watson W-F-3 | No recorded owner answer on the wider digest scope | UNKNOWN | Settled by ruling (ii) | N/A |
| Holmes H-F-4 | architecture.md says "declares"; the code also counts extended types | INFO | CONFIRMED | INTRODUCED |
| Moriarty M-F-2 | The hand-written root tests miss extension-only bindings; the generated family covers them | INFO | CONFIRMED | INTRODUCED |
| Blind H-F-2 | An operation-only document normalizes to `""`, which the normalizer then refuses. Also, "operation documents and invalid fixtures" in the PR body is loose | INFO | CONFIRMED | PRE_EXISTING (inference) |

All three investigators verified by execution that the code at the sealed head behaves correctly in every case above. Every finding is either a missing regression guard or a wording problem.

## Position on the named dispositions

**F-3 (W-F-3) ACCEPTED under ruling (ii): I agree.** Ruling (ii) records that the owner's
decision covers the digest change for schema directives and descriptions. My finding
asked only whether that acceptance existed. Holmes H-C-19 and H-C-12 found the
disclosure accurate. ACCEPTED with ruling (ii) as its stated basis is right. WITHDRAWN
would also be defensible, since the question my finding raised is answered. No repair is
needed, and no audience's action changes.

**F-1, if it is the blind pass's Boolean/escape gap, REQUIRED_REPAIR: I agree, narrowly.**
My reasons:
- The adverse-consequence rule needs a violated contract or criterion. Acceptance
  criterion 2 requires every #1110 row to be "established and tested by a test that
  executes code". The CHANGELOG (L78) and the description present
  `every_accepted_schema_directive_argument_reads_back_from_normalized_sdl` as the
  witness for "parse, normalize, parse again: semantics preserved" for directive
  arguments. A fault that turns `false` into `true` erases a semantic distinction,
  which is the non-negotiable principle. It survived every committed test in
  wesley-core and wesley-bin. So for one literal kind the row is not tested, although
  the PR's own text claims it is.
- The repair is small (W-R-1), with ready oracles (blind probes D and J) and ready
  calibration mutants.
- Against: nothing is broken today, and the severity is LOW. If the front office reads
  criterion 2 as satisfied once each row has some executing witness, this finding is
  FOLLOW_UP. I think that reading is too loose for a criterion whose stated principle is
  never erasing a distinction.

**Consistency point.** Holmes H-F-3 has the same shape. Fault
`empty-schema-description-dropped` merges `""` and an absent description, which
introspection distinguishes, and nothing fails. If F-1 is required on that reasoning,
H-F-3 should be too, through W-R-2. Holmes H-F-1 and H-F-2, and Moriarty M-F-1, are
weaker:
- H-F-1 guards against a refusal that is too wide, not against an erased distinction.
- H-F-2 guards against output that other parsers reject.
- M-F-1's survival is only a hypothesis.

Those stay FOLLOW_UP.

**If F-1 is instead my W-F-1, REQUIRED_REPAIR: I agree, at the front office's
discretion.** It names an audience (consumers reading the CHANGELOG) and a wrong
action: believing that `schema hash`, `schema lower` or `emit` now refuse repeated
directive arguments. That meets clause (b). The paragraph corrects itself by its end,
so FOLLOW_UP would also be defensible. The fix is one phrase, so I would take it in
this change.

## Does any finding change what an audience would do?

- **Consumers storing digests:** no. The re-pin guidance is accurate (Holmes H-C-12,
  H-C-19). Only W-F-1 could mislead them, about which commands refuse.
- **Maintainers:** yes, in one way. A later edit to the speller, the description rule or
  the implicit-root comparison could erase a distinction with CI green (blind H-F-1,
  Holmes H-F-1 to H-F-3, Moriarty M-F-1). Today they cannot rely on the suite for those
  inputs.
- **Owner:** only through the reading of acceptance criterion 2 above. Nothing in the
  testimony shows a present defect, a wrong digest or a missing disclosure.

## Repair menu

Ordered by decision necessity, then yield per effort. Effort assumes someone who knows
the test files.

### W-R-1: add Boolean and escape-requiring strings to the directive-argument read-back table

- Findings: blind H-F-1/M-F-1 (likely F-1).
- Type: TEST. Scope: THIS_CHANGE. Proposed disposition: REQUIRED_REPAIR.
- Edit: in `crates/wesley-core/tests/normalized_schema_directive_arguments.rs`, add
  `true`, `false`, `"q\"b\\"`, `"a\nb"`, a string holding a control character, and a
  block string `"""x"""` to the value table, with declared types (`Boolean`, `String`)
  so they count as accepted pairings. Alternatively, add a pinned-text test from blind
  probe J. Update the "22 values, 69 accepted pairings" figures in the description and
  in `docs/testing-standard.md` if they change.
- Audience: maintainers, and the owner checking criterion 2.
- Effort: 20 to 40 minutes, including calibration.
- Acceptance check: the new cases pass at head and fail under each of the blind pass's
  mutants `directive-boolean-always-true` (sha256 a320c90a…) and
  `directive-string-unescaped` (sha256 897b441b…), each run in its own fault tree.
- Dependencies: none.

### W-R-2: test that an empty description differs from no description

- Findings: Holmes H-F-3.
- Type: TEST. Scope: THIS_CHANGE if F-1 is required on the reasoning above, otherwise
  FOLLOW_UP. Proposed disposition: same as W-R-1 for consistency; FOLLOW_UP as the
  fallback.
- Edit: in `normalized_schema_description.rs`, assert that `"" schema { query: Query }`
  plus `type Query` normalizes to `""""""` plus a `schema` block, differs from the
  undescribed form, and is a fixed point. Holmes p03 and Moriarty m_a_2 give the oracle.
  Alternatively, add the undescribed schema to the distinctness set.
- Effort: 15 minutes.
- Acceptance check: fails under Holmes's `empty-schema-description-dropped.patch`
  (sha256 f4d204b0…).

### W-R-3: fix the subject of the CHANGELOG's directive-refusal sentence

- Findings: W-F-1.
- Type: CHANGELOG. Scope: THIS_CHANGE. Proposed disposition: REQUIRED_REPAIR (clause b),
  or FOLLOW_UP at the front office's discretion.
- Edit: in `CHANGELOG.md` L79, replace "They also fail, with a lowering error in the
  `directive` area," with "`normalize_schema_sdl` and `wesley normalize-sdl` also fail,
  with a lowering error in the `directive` area,".
- Audience: consumers reading the CHANGELOG.
- Effort: 2 minutes.
- Acceptance check: a reader can identify, from the sentence alone, which entry points
  refuse repeated arguments. The new wording claims nothing beyond what the code does:
  the refusal is only in `schema_directive_spellings`, called only from
  `normalize_schema_sdl` (Holmes H-C-7).

### W-R-4: name the joint #1106 coverage in the description

- Findings: W-F-2.
- Type: PR_BODY. Scope: THIS_CHANGE (cheap) or FOLLOW_UP. Proposed disposition:
  FOLLOW_UP. The coverage exists (Holmes H-C-6, blind H-C-6), so no wrong merge follows.
- Edit: add a row to Table 2: "Joint regression coverage with #1106 root resolution |
  `normalizing_a_rooted_schema_preserves_its_operations_ir_and_normal_form` and
  `rooted_schemas_share_a_normal_form_exactly_when_they_mean_the_same` (family; state 3
  is the #1040 replacement rule), `operations_compile_the_same_against_normalized_custom_roots`,
  `root_omitted_beside_a_default_named_type_stays_omitted_after_normalizing` (core)".
- Effort: 5 minutes.
- Acceptance check: each named test exists at head and runs `list_schema_operations_sdl`
  or `compile_operation_artifact` on both the source and the normalized text.

### W-R-5: test the accepted brace-less form with an extension binding

- Findings: Holmes H-F-1.
- Type: TEST. Scope: FOLLOW_UP. Disposition: FOLLOW_UP.
- Edit: in `normalized_schema_roots.rs`, assert that `schema @d` plus
  `extend schema { query: Query }` plus a decoy `type Mutation` normalizes to
  `schema @d { query: Query }`, keeps its operations and is a fixed point. Holmes p07,
  Moriarty m_a_8 and blind probe C give the oracle.
- Effort: 15 minutes.
- Acceptance check: fails under Holmes's
  `schema-definition-refusal-counts-only-its-own-bindings.patch` (fe38518d…).

### W-R-6: test the quoted form for a control character in a description

- Findings: Holmes H-F-2.
- Type: TEST. Scope: FOLLOW_UP. Disposition: FOLLOW_UP.
- Edit: add a pinned-text test for the description `"bell \u{7} inside"`, asserting
  `\u0007` in the output.
- Effort: 10 minutes.
- Acceptance check: fails under `description-block-form-admits-control-characters.patch`
  (b9062597…).

### W-R-7: cover a default-named root known only through `extend type`

- Findings: Moriarty M-F-1.
- Type: TEST. Scope: FOLLOW_UP. Disposition: FOLLOW_UP. First re-run M-A-13
  (`form-implicit-defaults-ignore-type-extensions`, 32d8dd73…), which was BLOCKED by
  registry loss.
- Edit: add Moriarty probe m_a_3's first input, or blind probe G, to
  `normalized_schema_roots.rs`. Or let the root family emit the default-named type as
  `extend type` in some states.
- Effort: 20 to 30 minutes.
- Acceptance check: kills M-A-10's and M-A-13's mutants.

### W-R-8: wording follow-ups

- Findings: Holmes H-F-4; blind H-F-2 (PR body wording).
- Type: DOC and PR_BODY. Scope: FOLLOW_UP. Disposition: FOLLOW_UP. These are
  INFORMATIONAL, so they cannot be required.
- Edit: in `docs/architecture.md` L71, change "the document declares" to "the document
  defines or extends". In the PR body's differential paragraph, change "operation
  documents and invalid fixtures" to "invalid fixtures and documents that do not
  lower". The front office should first confirm which 11 files are refused. The blind
  pass found that `rename_symbol.graphql` normalizes.
- Effort: 5 minutes.

### W-R-9: operation-only document has no fixed point

- Findings: blind H-F-2.
- Type: CODE or TEST, in its own issue. Scope: FOLLOW_UP. Disposition: FOLLOW_UP. The
  origin is pre-existing, outside this PR.
- Edit: file an issue. `normalize_schema_sdl` of a document with no type system
  definitions returns `""`, and `normalize_schema_sdl("")` is a parse error. Decide
  whether it should refuse or accept empty input.

### No repair

- W-F-3: ACCEPTED under ruling (ii).
- M-F-2: INFORMATIONAL. Keep in mind when reducing the generated family.

## Batched follow-ups (for the case file)

W-R-4 (if not taken now), W-R-5, W-R-6, W-R-7, W-R-8, W-R-9, plus W-R-2 if the front
office does not require it.

## Probe triage

| ID | Origin | Intended contract | Disposition | Rationale / link |
| --- | --- | --- | --- | --- |
| W-P-1 | Blind probe J (Boolean and escapes read back) | #1110 row 6 for directive arguments | MINIMIZE_THEN_PROMOTE | W-R-1. Calibrate against both surviving blind mutants. Probe J was written after the fault runs, so its detection power is not yet shown |
| W-P-2 | Blind probe D (block vs quoted, `\u` escapes, surrogate pair) | One value, one spelling | MINIMIZE_THEN_PROMOTE | Fold into W-R-1. It caught `directive-string-unescaped` |
| W-P-3 | Holmes p03, Moriarty m_a_2, blind B (empty description) | `""` ≠ absent | MINIMIZE_THEN_PROMOTE | W-R-2; mutant `empty-schema-description-dropped` |
| W-P-4 | Holmes p07, Moriarty m_a_8 (brace-less part), blind C | Refusal boundary for brace-less `schema @d` | MINIMIZE_THEN_PROMOTE | W-R-5; Holmes fault 1 |
| W-P-5 | Moriarty m_a_3, blind G (extend-type-only root) | Implicit-default comparison | MINIMIZE_THEN_PROMOTE | W-R-7, after M-A-13 is re-run |
| W-P-6 | Blind probe A (sweep over the 42 fixtures, corrected triple oracle) | No fixture loses roots, directives or fixed point | RETAIN_IN_SPECIALIZED_SUITE | Canonicalization conformance suite, #1119. Archive the faulty first oracle (full Debug comparison) with its correction |
| W-P-7 | Holmes p09 (BOM, NBSP, ideographic space); blind E (CRLF) | Description read-back | RETAIN_IN_SPECIALIZED_SUITE | #1119. CR is already covered by the family |
| W-P-8 | Moriarty m_a_4 (`scalar Mutation`, extension before definition); blind F (`interface Mutation`) | Implicit defaults count object types only | RETAIN_IN_SPECIALIZED_SUITE | #1119 |
| W-P-9 | Blind probe I (mixed list/object nesting at 65) | 64-level bound counts both kinds | MINIMIZE_THEN_PROMOTE, FOLLOW_UP | Cheap, beside the list-only limit tests. Optional |
| W-P-10 | Holmes p01, Moriarty m_a_1 (README Listing 3 → 4) | README example | ARCHIVE | The core #1035 test already pins the same shape. A test keyed to README text would sit close to the rule against testing documentation |
| W-P-11 | Holmes p02 (directive order across `extend schema` and `schema`) | Order of repeats | ARCHIVE | Order is the owner's open question, #1129. Promoting it would pin a contested contract |
| W-P-12 | Holmes p05, p06; Moriarty m_a_5 numbers | Number spelling | ARCHIVE | Ruling (i); #1137 |
| W-P-13 | Moriarty m_a_6 (depth 65 to 2000) | Deep nesting errors without crashing | ARCHIVE | Tests at 64 and 65 exist. The parser cap and lowering recursion belong to #1140 |
| W-P-14 | Holmes p04, p08, p10; Moriarty m_a_7; blind H | Various | ARCHIVE | Covered by maintained tests, or pre-existing lowering behavior. p08's count (69) is evidence for the description's figure |
| W-P-15 | Holmes fault 0; Moriarty's first M-A-12 patch | n/a | ARCHIVE | Failed setup (did not compile). Not diagnostic |
| W-P-16 | Surviving mutants: Holmes faults 1, 2, 3; blind `directive-boolean-always-true`, `directive-string-unescaped` | Calibration | ARCHIVE as calibration mutants | Each is the acceptance check of its repair (W-R-1, W-R-2, W-R-5, W-R-6). Keep them by name and sha256. Do not reuse a name for a different patch |
| W-P-17 | Moriarty M-A-13 (BLOCKED) | Normalizer-local extend-type fault | NOT_ATTEMPTED re-run | Needed before W-R-7 can be calibrated |

The promoted oracles all come from the #1110 contract or the GraphQL grammar, not from
the implementation. None is validated until its mutant has been shown to fail it.

## Addendum: provisional findings received (appended after the sections above were written)

The front office corrected the path. The provisional findings are in
`papers/findings-provisional-recall.txt`, which I have now read. The text above is left
as written; this addendum supersedes its ID inferences.

Mapping: F-1 = W-F-1, F-2 = W-F-2, F-3 = W-F-3, F-4 = Holmes H-F-1, F-5 = H-F-2,
F-6 = H-F-3, F-7 = H-F-4, F-8 = Moriarty M-F-1, F-9 = M-F-2, F-10 = blind
H-F-1/M-F-1, F-11 = blind H-F-2. My inference that F-1 was the blind pass's Boolean gap
was wrong: F-1 is my CHANGELOG sentence. Repair IDs map as follows:

| Repair | Finding |
| --- | --- |
| W-R-1 | F-10 |
| W-R-2 | F-6 |
| W-R-3 | F-1 |
| W-R-4 | F-2 |
| W-R-5 | F-4 |
| W-R-6 | F-5 |
| W-R-7 | F-8 |
| W-R-8 | F-7, F-11 (wording) |
| W-R-9 | F-11 |

Positions on the provisional dispositions:

- **F-1, REQUIRED_REPAIR via W-R-3 (CHANGELOG, THIS_CHANGE): I agree.** It confirms a
  violation of the recorded criterion "documentation claims match the code". It names
  consumers who would wrongly believe that `schema lower`, `schema hash`,
  `schema operations` and `emit` refuse repeated directive arguments and deep nesting.
  The repair is one phrase. One correction to the provisional text: the same sentence
  also covers the 64-level bound. With W-R-3's wording, the normalizer is the subject
  for all three refusals, which matches the code (the bound is in the speller only).
- **F-3, ACCEPTED under ruling (ii): I agree**, for the reasons given above.
- **F-2, FOLLOW_UP: I agree.** The coverage exists.
- **F-4, F-5, F-7, F-8, F-9, F-11: I agree** with the proposed dispositions.
- **F-10, FOLLOW_UP, and F-6, FOLLOW_UP: I partly disagree.** I would make F-10
  REQUIRED_REPAIR, and F-6 with it for consistency.
  - The reason is the same in both cases. A mutant that erases a semantic distinction
    (`false` written as `true`; `""` merged with an absent description) passes every
    committed test.
  - For F-10, the PR's text names
    `every_accepted_schema_directive_argument_reads_back_from_normalized_sdl` as the
    executing witness for #1110 row 6 on directive arguments, and that witness cannot
    see a whole literal kind.
  - That bears on acceptance criterion 2 and on the non-negotiable principle.
  - On the other side: there is no defect at head, the severity is LOW, and every row
    has some executing test. Under the records rule, the front office can defensibly
    keep both as FOLLOW_UP.
  - This is a disagreement about how strictly criterion 2 is read, not about the facts.
    Either way, W-R-1 and W-R-2 together cost under an hour, and their calibration
    mutants already exist.

Does the proposed decision change what an audience would do? CHANGES_REQUIRED on F-1
alone fixes the only finding that could lead a consumer to a wrong action. The test
findings affect only how far maintainers can rely on the suite in future. If F-10 and
F-6 stay FOLLOW_UP, the case file should list them under "Batched follow-ups" with
their mutants named as the acceptance checks, so they are not lost.

## Limits

I did not have the provisional findings paper, so the global ID mapping above is my
inference. I ran no probes or mutants. The acceptance checks are proposed, not
performed. My positions on disposition are a reader's judgement under the records
rules. The front office decides.
