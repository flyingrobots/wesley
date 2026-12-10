# Decision check, case wesley-pr1104-r6

Role: decision checker. Plain voice. Sealed head `9990ec6c9652274682640b3d2498df6e3b1ba11a`.

## Reviewer basis

- Actual basis: FRESH_AGENT. A new context with no part in the change, the investigations or the draft.
- Prior exposure: none to this series before this packet. I read the packet, the draft case papers (CASE_FILE.md, FINDINGS_PROVISIONAL.md, ERRATA.md at input digest `e811671e…`), the exhibits issue-1110.md and prior-findings.md, WATSON_REPAIRS.md in full, and targeted parts of HOLMES.md, MORIARTY.md, BLIND_PASS.md and two fault result files.
- Author overlap: none. I wrote none of the branch, testimony or draft.
- Subject: `tree-holmes`, `git rev-parse HEAD` = `9990ec6c9652274682640b3d2498df6e3b1ba11a`, `git status --porcelain` empty.
- Execution: none. I ran no cargo, no probe and no fault. Every result below is SOURCE (reading the repository at the sealed head), REPORTED (testimony) or INFERENCE. I did not build the base commit.
- Sampling: not assigned; none done.

## Rulings applied as binding scope

- Ruling (i), numbers: no finding in the draft depends on number spelling. Nothing to apply.
- Ruling (ii), the wider digest change: applied to F-3 below.

## Per-ID results

| ID | Draft disposition | Result | Basis and evidence |
| --- | --- | --- | --- |
| F-1 | REQUIRED_REPAIR, LOW | HOLDS | SOURCE. `CHANGELOG.md` L79 at head: "The other commands (`schema lower`, `schema hash`, `schema operations`, `emit`) still accept both documents ... flyingrobots/wesley#1128 tracks refusing them there too. They also fail, with a lowering error in the `directive` area, ...". The nearest antecedent of "They" is "the other commands". The same paragraph later says lowering keeps the last value "and the other commands still do". The refusal code is `schema_directive_spellings` (`crates/wesley-core/src/adapters/apollo/schema_directive_spelling.rs` L56-68, L95-102, L33-44), whose only call is `normalize_schema_sdl` (`apollo.rs` L59, L143). Meets clause (a): acceptance criterion 5, documentation claims match the code. Clause (b) also holds for audience 3. |
| F-1 repair (W-R-3) | Replace "They also fail," with "`normalize_schema_sdl` and `wesley normalize-sdl` also fail," | HOLDS | SOURCE. New claims checked: `wesley normalize-sdl` reaches `normalize_schema_sdl` on user input (`crates/wesley-bin/src/schema.rs` L28-29). The only other binary caller, `doctor.rs` L131-132, normalizes a fixed constant, so naming only these two entry points is accurate. Both refusal paths use the `directive` area: the speller (`schema_directive_spelling.rs` L24-30, L98-101) and, for a declared directive, lowering (`directive_usage.rs` L358-361, L463-464). The 64-level bound is the speller's only. The replacement widens nothing. |
| F-2 | FOLLOW_UP, LOW | HOLDS | SOURCE. The tests named in W-R-4 exist: `generated_contracts.rs` L241, L279; `normalized_schema_roots.rs` L348. No audience takes a wrong action. |
| F-3 | ACCEPTED, UNKNOWN, HYPOTHESIS | HOLDS for the decision; record form inconsistent | SOURCE. Ruling (ii) answers the question that W-F-3 raised. Under the records rule, a finding of UNKNOWN severity whose consequence bears on the decision is INVESTIGATE. Ruling (ii) removes that bearing. HYPOTHESIS with ACCEPTED is an irregular record. See erratum C-E-1. Holmes H-C-19 (SOURCE) supports the accuracy of the CHANGELOG disclosure. |
| F-4 | FOLLOW_UP, LOW | HOLDS | REPORTED (Holmes fault 1, EXECUTED by Holmes). A test gap. The code is correct at head. No contract is violated and no claim overstates the coverage. |
| F-5 | FOLLOW_UP, LOW | HOLDS | REPORTED (Holmes fault 2). As F-4. |
| F-6 | FOLLOW_UP, LOW (disputed) | FAILS | See "Disputed dispositions". |
| F-7 | FOLLOW_UP, INFORMATIONAL | HOLDS | SOURCE (`docs/architecture.md` L71; `CHANGELOG.md` L71 says "defines or extends"). No adverse consequence. |
| F-8 | FOLLOW_UP, LOW | HOLDS | REPORTED (Moriarty M-A-10 KILLED by the #1106 test, MORIARTY.md L124-131; M-A-13 BLOCKED, L158-162). The repository suite caught the fault. |
| F-9 | ACCEPTED, INFORMATIONAL | HOLDS | REPORTED (MORIARTY.md M-F-2). The maintained generated family detects the fault. |
| F-10 | FOLLOW_UP, LOW (disputed) | HOLDS | See "Disputed dispositions". |
| F-11 | FOLLOW_UP, INFORMATIONAL | HOLDS for the decision; rationale incomplete | REPORTED (BLIND_PASS.md L38, L55). `normalize_schema_sdl` of an operation-only document returns `""`, and normalizing `""` is a parse error. For that input the #1110 row "normalizing already-normalized SDL: identical bytes" does not hold. The draft's "no adverse consequence identified" omits this. The origin is PRE_EXISTING by inference only (the base was not built). The input is not a schema, and no semantic distinction is erased, so this does not prevent the scoped decision. AGENTS.md requires follow-on work to be filed as an issue; see erratum C-E-3. |

## Disputed dispositions

The rule (records, Findings): REQUIRED_REPAIR needs a CONFIRMED finding whose impact chain names (a) a violated recorded contract or acceptance criterion, (b) a named audience that would take a wrong action, or (c) a loss of integrity, security, compatibility or essential use.

Acceptance criterion 2 requires every #1110 row to be "established and tested by a test that executes code", under the principle "canonicalization must never erase a semantic distinction". Read as written, the criterion requires an executing test for each row. It does not require every literal kind or value to be covered, and I cannot widen it. Mutant survival alone therefore does not meet clause (a). Watson's reading would need that widening.

### F-10: FOLLOW_UP HOLDS

- The witness is `every_accepted_schema_directive_argument_reads_back_from_normalized_sdl` (`crates/wesley-core/tests/normalized_schema_directive_arguments.rs` L97-110). Its table holds 22 values (L19-42) and contains no Boolean and no string that needs escapes.
- The description states the witness's scope exactly: "8 declared types by 22 values, 69 accepted pairings" (`exhibits/pr-body.md` L46). Neither the test, the description nor the CHANGELOG claims that this test covers Booleans or escaped strings.
- At head the code keeps both distinctions (blind probes D and J, REPORTED and EXECUTED by the blind pass). No contract is violated, no audience is misled by a stated claim, and nothing is lost.
- It remains a real regression-guard gap. It belongs in the batched follow-ups, with the mutants `directive-boolean-always-true` and `directive-string-unescaped` as the acceptance checks.

### F-6: FOLLOW_UP FAILS; it should be REQUIRED_REPAIR

The draft's rationale is that "every #1110 row has an executing test". It does not address a stated claim that the evidence refutes.

- `""` is the second entry of the test's own value list (`crates/wesley-core/tests/normalized_schema_description.rs` L14-16).
- The test `distinct_schema_descriptions_have_distinct_normal_forms` (L79-97) says, at L81-85, that together with the fixed-point test "this also shows the description reads back unchanged".
- The family test (`crates/wesley-core/tests/generated_contracts.rs` L368-370) makes the same claim: "With the fixed point above, that makes the description read back unchanged."
- The description presents these tests to the owner as the witness for the #1110 row "parse, normalize, parse again: semantics preserved" for descriptions: "the fixed point together with ... shows the value reads back unchanged" (`exhibits/pr-body.md` L46).
- The argument is valid only when the value that is read back is also in the compared set. "No description" is not in either set. Holmes's fault `empty-schema-description-dropped` makes `""` read back as no description. Under that fault both tests and the fixed-point test passed: generated_contracts 9/9 and normalized_schema_description 6/6 (REPORTED, EXECUTED by Holmes; `evidence/holmes/faults/fault-3-result.md`). The probe p03 failed.
- So the claim that these tests show read-back for every listed description is REFUTED for a value the test itself lists.

Impact chain, clause (a): acceptance criterion 5 (documentation and test claims match the code), and criterion 2 as the pull request itself presents its evidence. Clause (b): the owner, deciding the merge on criterion 2, would take the description read-back row as established by tests for every listed value, including `""`, when it is not. The severity stays LOW, because the code is correct at head (Moriarty's attack, REPORTED). This finding differs from F-10 because here a stated claim of coverage is false. In F-10 the stated scope is accurate.

Minimal repair: W-R-2, TEST, THIS_CHANGE. In `normalized_schema_description.rs`, compare the undescribed schema with the described forms: add it to the distinctness set, or assert that `"" schema { query: Query }` differs from `schema { query: Query }` and is a fixed point. Holmes's p03 is the oracle. Acceptance check: the new assertion passes at head and fails under `evidence/holmes/faults/empty-schema-description-dropped.patch`, each run in its own fault tree. Holmes's run showed p03 detecting that mutant; the extracted test still needs that demonstration before it is VALIDATED.

A weaker alternative would narrow the comments at L81-85 and `generated_contracts.rs` L369-370, and the description's L46, to exclude "absent against empty". That would make the claim true but leave a listed value of a principle row without a test. I do not recommend it.

## Material reassurances

| Reassurance | Result |
| --- | --- |
| CHANGELOG L72-80 digest disclosure (criterion 3) | Supported by SOURCE (Holmes H-C-19) for the general rules. The repository list (five files, "nothing pinned their digests") rests on the author's base/head differential, which no role reproduced. Holmes H-C-12 supports it in part by construction. Missing coverage: it does not prevent the decision, because the disclosure gives the general rule and the accuracy of the repository list changes no consumer's action. It should stay visible in the decision statement. |
| CI green at head | REPORTED by the front office (`gh pr checks`). No investigator ran `cargo xtask preflight`. Acceptable as REPORTED, and it should be named in the decision statement. |
| "Code correct at head" for F-4, F-5, F-6, F-8, F-10 | REPORTED (EXECUTED by the investigators). I did not re-run them. |
| Every #1110 row has an executing test (coverage matrix) | Holds, except the description read-back claim for `""` (F-6). |

## Probe triage

There is one entry: Watson's 17 dispositions, all PROPOSED. This is correct; none is validated. W-P-3 (empty description) becomes required work with W-R-2. Its extracted test must be shown red against `empty-schema-description-dropped.patch`. The other promotions are optional follow-ups and do not block. W-P-1 (probe J) has not yet been shown to detect its mutant (WATSON_REPAIRS.md L232); it stays PROPOSED. Archival of the faulty probe A oracle and the failed-setup faults is correct.

## Decision

The drafted decision, CHANGES_REQUIRED, is the right class:

- No CRITICAL or HIGH finding is open.
- No disqualifier exists.
- No decision-critical uncertainty remains.
- At least one established REQUIRED_REPAIR exists.

The drafted path to READY (F-1 only) is incomplete; it must add F-6.

## Proposed errata, for the front office (I edit nothing)

- **C-E-1 (F-3):** record F-3 as WITHDRAWN, with ruling (ii) as its basis, or keep it ACCEPTED with its status changed from HYPOTHESIS. The present combination (UNKNOWN, HYPOTHESIS, ACCEPTED) does not match the records rules. It has no effect on the decision.
- **C-E-2 (F-6):**
  - Change the disposition to REQUIRED_REPAIR, with the impact chain above.
  - Narrow the mechanism. "Survived the maintained tests" should read "survived the three maintained targets run (normalized_schema_description, generated_contracts, normalized_schema_roots)". Holmes did not run wesley-bin or the other wesley-core targets under fault 3.
  - Add the refuted claims: `normalized_schema_description.rs` L81-85, `generated_contracts.rs` L369-370 and `exhibits/pr-body.md` L46.
- **C-E-3 (F-11):** add to the rationale that the #1110 fixed-point row fails for a document with no type-system definitions. State that the origin is PRE_EXISTING by inference only. File it as an issue under AGENTS.md "follow-on work is filed as issues".

## Recommendation

**Revise and recheck.** The disposition of F-6 and the path to READY change. That is a material change to the draft, so it needs rechecking.

Exact decision I support:

> CHANGES_REQUIRED at `9990ec6c9652274682640b3d2498df6e3b1ba11a`. Path to READY:
>
> - W-R-3 (F-1): in `CHANGELOG.md` L79, replace "They also fail," with "`normalize_schema_sdl` and `wesley normalize-sdl` also fail,".
> - W-R-2 (F-6): add a test that an empty schema description and no description have distinct normal forms and each is a fixed point. Show it red against `empty-schema-description-dropped.patch`.
>
> No CRITICAL, HIGH or MODERATE finding is open. Batched follow-ups, which do not decide this round: F-2, F-4, F-5, F-7, F-8, F-10, F-11. Not reproduced in this case: the base/head digest differential, and `cargo xtask preflight` (CI green is REPORTED).

## Recheck of edition 779d0154

Scope: only the conclusions that changed since the first check. The same reviewer (FRESH_AGENT for the first check) continues; this recheck is a SEQUENTIAL_SELF_CHECK of the edition against that check. Basis: SOURCE.

I read:

- `case.json`, using jq on: decision, path_to_ready, followups, errata, rulings, and findings F-3, F-6 and F-11.
- In the rendered `case-papers/CASE_FILE.md` (input digest `779d0154c16d…`): the decision, the reckoning, "Why READY is withheld", the path to READY and the batched follow-ups.
- The count of errata entries in `case-papers/ERRATA.md`: 3.
- The `versions/` listing, which holds both `779d0154…` and `e811671e…`.

I ran nothing.

| Changed item | Result | Evidence |
| --- | --- | --- |
| E-1, F-3 | HOLDS | F-3 is WITHDRAWN, with ruling (ii) as the stated basis. Its disposition is ACCEPTED, which matches the records rule ("WITHDRAWN is ACCEPTED with no active repair"). The reckoning still counts it under UNKNOWN; the records rules count every recorded finding, including withdrawn ones. It is absent from "Why READY is withheld", correctly. |
| E-2, F-6 | HOLDS | The finding is CONFIRMED, LOW and REQUIRED_REPAIR, and it carries the impact chain through criteria 5 and 2. The mechanism is narrowed to the three targets Holmes ran, and it cites `normalized_schema_description.rs` L81-85, `generated_contracts.rs` L368-370 and `pr-body.md` L46. Repair W-R-2 is stated with its calibration mutant and remains PROPOSED. This matches the first check. |
| E-3, F-11 | HOLDS | The rationale now names the failed fixed-point row, states that the origin is PRE_EXISTING by inference only, and gives the reason it does not decide this round and the duty to file an issue. It stays INFORMATIONAL and FOLLOW_UP. |
| Rulings, F-6 and F-10 | HOLDS | The draft ruling is kept and marked superseded. The current ruling restates the first check's reasoning accurately, including why Watson's reading would widen criterion 2 for F-10. |
| Path to READY | HOLDS | [F-1, F-6] in both `case.json` and CASE_FILE.md, matching "Why READY is withheld". |
| Batched follow-ups | HOLDS | Derived as F-2, F-4, F-5, F-7, F-8, F-10 and F-11, which are the active FOLLOW_UP findings. |
| Decision | HOLDS | CHANGES_REQUIRED. No CRITICAL or HIGH finding is open. No disqualifier and no decision-critical uncertainty remain. |
| Retention | HOLDS | The former edition `e811671e…` is retained, and the errata are recorded in a separate list rather than by erasing the original assertions. |

Recommendation: **issue the edition as drafted.**

The decision statement, when posted, should keep the coverage limits named in the first check visible: the base/head digest differential was not reproduced in this case, and preflight is REPORTED from CI only.
