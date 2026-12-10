# Decision check, case wesley-pr1104-r7

Role: decision checker, round 7. Plain voice.
Target: flyingrobots/wesley#1104 at sealed head `05f574c0e53d8d68bc42e6d016e943fa1cce66b7` (base and merge base `713a6cd0eee2cf7679d3d77de7baad80008f1822`).
Draft checked: `case-papers/CASE_FILE.md`, `FINDINGS_PROVISIONAL.md`, `ERRATA.md` and `case.json` (case input SHA-256 `247c763fbce114e245b77cbdd733c23d781c5d59f99e0046663964837024ee78`). Draft decision: READY.

## 1. Reviewer basis

- Actual basis: FRESH_AGENT. A new context (Claude, Opus 5.5). I wrote no commit, no description text, no testimony and no part of the draft.
- Prior exposure: none to this repository or series beyond this packet. I read `exhibits/prior-findings.md` as the header allows. I did not open any round 6 file, or any directory outside the r7 case directory.
- Author overlap: the front office (same model family) wrote the two newest commits and the description edit. I share the model, not the context.

## 2. What I read, ran and did not do

Read: the packet; CASE_FILE, FINDINGS_PROVISIONAL (by search), ERRATA, `case.json` (by `jq`); all five testimonies (HOLMES, MORIARTY, WATSON_FIRST, WATSON_REPAIRS, BLIND_PASS); exhibits `pr-body.md`, `issue-1110.md`, `prior-findings.md`; `docs/testing-standard.md` in full at the head; the fault patches and result files named below.

Ran (read-only, in `tree-holmes`, which is at the sealed head with a clean `git status --short`):

| Command | What it showed |
| --- | --- |
| `git rev-parse HEAD` | `05f574c0e53d8d68bc42e6d016e943fa1cce66b7` |
| `git show --stat` and `git show` of `7671f931` and `05f574c0` | each commit changes only the file the draft names (one test, 28 lines; one CHANGELOG line) |
| `git diff --numstat 713a6cd0..05f574c0` | test and fixture additions 5 + 229 + 175 + 318 + 376 + 24 + 19 = 1,146 |
| `shasum -a 256` over six fault patches | digests match HOLMES.md, MORIARTY.md and erratum E-1 (see section 4) |
| `grep` for `normalize_schema_sdl` in `crates/wesley-bin/src` | `wesley normalize-sdl` calls `normalize_schema_sdl` (`schema.rs` line 29) |
| `grep` of the refusal tests in `normalized_schema_directive_arguments.rs` | both repeat refusals and the depth refusal assert `LoweringError` with `area: "directive"` |

Not run: no cargo build or test. The decision does not need one: test outcomes are EXECUTED by Holmes, Moriarty and the blind pass with saved result files, and I re-read those files. No disk was used for builds, so no `cargo clean` was needed. I did not do the optional sampling of SUPPORTED claims, because cross-examination was not assigned; the re-opened citations above are the ones the mandatory checks needed.

## 3. Per-item results

### 3.1 Round 6 required repairs at this head

| Item | Result | Evidence |
| --- | --- | --- |
| r6 F-1 (CHANGELOG subject of the directive refusals) | HOLDS | SOURCE, mine: the `05f574c0` diff replaces "They also fail," with "`normalize_schema_sdl` and `wesley normalize-sdl` also fail,". The new claim is true: the CLI path calls `normalize_schema_sdl`, and the three refusal tests assert a `LoweringError` in the `directive` area. The same paragraph still says the other commands keep the last value (#1138) and that lowering has no depth bound (#1140). |
| r6 F-6 (no test told `""` from no description) | HOLDS | SOURCE, mine: the `7671f931` test asserts `assert_ne!(empty, absent)` and two fixed points. EXECUTED, Holmes (`faults/empty-schema-description-dropped.result.txt`): with the patch (SHA-256 `f4d204b0...`, which I recomputed) applied, the run exits 101 at `normalized_schema_description.rs:111` on that `assert_ne`, and the other six tests in the file and all nine family tests pass. The patch filters an empty description to `None` in `schema_definition_form`, so the red is the intended contract violation, not a setup error. Limit: that this patch is byte-identical to the round 6 patch rests on Holmes's report; I did not open the round 6 copy. |

### 3.2 Findings and their dispositions

| ID | Draft | Result | Reason |
| --- | --- | --- | --- |
| F-1 | INFORMATIONAL, FOLLOW_UP | HOLDS | My numstat gives 1,146 against the description's 1,118; the difference is the 28-line test. No audience acts differently. |
| F-2 | WITHDRAWN, ACCEPTED | HOLDS | Coordinator ruling (ii) is binding and covers the wider digest scope. Watson's note stays true: the question on #1110 (comment of 2026-12-10T05:53:31Z) still has no reply on the issue itself. That is a record-keeping point for the owner, not an obligation of this decision. |
| F-3 | LOW, FOLLOW_UP | HOLDS | Joint coverage exists (Holmes H-C-12, EXECUTED; blind pass H-C-16, EXECUTED, and fault `implicit-roots-ignore-type-extensions-r7-blind` killed by the #1040 test). Only the description's pointer is missing. Criterion 4 is met. |
| F-4 | LOW, FOLLOW_UP | HOLDS | See 3.3. |
| F-5 | LOW, FOLLOW_UP | HOLDS | See 3.3. |
| F-6 | LOW, FOLLOW_UP | HOLDS | See 3.3. |
| F-7 | INFORMATIONAL, FOLLOW_UP | HOLDS | The blind result file shows the fault killed only by `implicit_root_schema_counts_extension_only_mutation_type_as_root`; the suite as a whole detects it. |
| F-8 | INFORMATIONAL, ACCEPTED | HOLDS | Explicit basis recorded: a maintained test (the generated fixed-point family) detects the fault. The description's read-back argument names the fixed point together with distinctness, which matches. |

The severity counts (LOW 4, INFORMATIONAL 4, nothing higher) match the eight findings.

### 3.3 Do F-4, F-5 or F-6 meet the adverse-consequence rule for REQUIRED_REPAIR?

No, for all three. I checked each limb against the evidence, not only the testimony.

- **(a) Recorded contract or acceptance criterion.** None is violated at the head.
  - F-4: Moriarty's P16 at the unmutated head gives the same bytes for `schema { query: Query }` beside `input Mutation` and for the implicit form (`mutant-implicit-roots-count-any-type-kind.txt` records the mutant output, and MORIARTY.md records the head control). So row 1 is established for that input. Row 1 has executing tests, and its own example in #1110 ("with no `Mutation` or `Subscription` type") is among them. Criterion 2 asks that each row is established and tested, not that every sub-case of a row is pinned.
  - F-5 and F-6: the exact spelling of a description is not a row of the #1110 table. The rows it touches (identical bytes on renormalizing, no silent loss) have executing tests that pass. The documented spelling rule is true at the head: Holmes's probe and Moriarty's P17 show the head writes the block and quoted forms as the CHANGELOG says.
  - Criterion 5: I read `docs/testing-standard.md` in full. It does not require a test for every documented rule. Rule 4 requires each new load-bearing assertion to be shown able to fail; it governs the assertions that exist. Criterion 5 as written names two rules (tests execute code; documentation matches code), and both hold.
- **(b) An audience that would act wrongly.** None. This is what separates these gaps from round 6 F-6, which was required: there the tests and description claimed that `""` reads back, and no test showed it, so a reader was misled. Here I found no text that claims the inner-blank-line spelling (F-6), the control-character spelling (F-5) or the non-object default-name case (F-4) is tested. The description's calibration list claims only the shapes it names.
- **(c) Loss of integrity, security, compatibility or essential use.** None at the head. Each impact chain needs a second, later event: an edit that breaks the behavior. That edit would be the defect; these findings are a missing detector for it.

Severity. The records say to judge severity by impact if triggered, not by likelihood. I considered whether that raises F-6, since a description with an inner blank line is ordinary (any two-paragraph description has one), and a missed regression would move many public digests silently. I hold LOW because what is triggered is a future defect elsewhere, not this finding; this finding removes one of several possible detectors (code review, the CHANGELOG, the four pinned shapes and the CLI golden remain). Even at MODERATE, a FOLLOW_UP finding would not change the decision. HIGH is not supported: no integrity or compatibility failure exists or follows from the head alone. Watson's recommendation to do F-6's repair first among the follow-ups is sound.

### 3.4 Material reassurances

| Reassurance | Result | Note |
| --- | --- | --- |
| No product-code defect at the sealed head | HOLDS, scoped | Three independent passes (Holmes, Moriarty, blind) with executed probes and 11 executed faults found none, within their stated scope and finite inputs. This is not a universal guarantee. |
| Every #1110 row established and tested | HOLDS | Holmes H-C-3 to H-C-10 and blind H-C-1 to H-C-8, EXECUTED, cite named tests; Table 2 of the description maps them. |
| #1035 acceptance | HOLDS | Holmes H-C-11 and blind H-C-1, SOURCE and EXECUTED. |
| Digest change disclosed in CHANGELOG | HOLDS | Holmes and blind pass, SOURCE; the `05f574c0` context lines I read contain the changed and unchanged cases and the refusals. |
| Joint #1104/#1106 coverage | HOLDS | 3.2, F-3. |
| Directive-argument refusals, bound and order | HOLDS | Holmes H-C-13 with two killed depth faults; my grep of the refusal assertions. |
| Existing implicit-root fixtures unchanged | HOLDS for the pinned goldens | EXECUTED by Holmes (CLI goldens, pinned digest). The 46-file differential is REPORTED only; see 3.6. |
| `cargo xtask preflight` and CI | HOLDS as REPORTED | The front office (author overlap) reports preflight and legacy-preflight exit 0, and CI green on every job at `05f574c0`. No investigator ran the whole preflight. The decision statement must say so. |

### 3.5 Probe dispositions

| Item | Result | Note |
| --- | --- | --- |
| Watson W-P-1 to W-P-10 | HOLDS | Every promotion is PROPOSED, FOLLOW_UP scope, each with a named calibrating fault. None is claimed validated. W-P-2 correctly rejects a round-trip oracle for F-5, because apollo-parser accepts the raw control character (Moriarty's mutant record shows this). None is decision-critical. |
| Holmes H-P-1, H-P-2 (ARCHIVE) | HOLDS | Investigative probe; fault patches kept as calibration records. |
| Draft probe-triage row | HOLDS, with a wording note | The draft folds ten entries into one row labelled MINIMIZE_THEN_PROMOTE, while most entries are ARCHIVE. The notes say so and point to WATSON_REPAIRS.md, so no reader is misled about what is validated. Optional to split. |
| Erratum E-1 (fault-name collision) | HOLDS | I recomputed `6826ced4...` (r7 Moriarty, never run) and `d5e69fd1...` (r7 blind, run): they differ, so the renaming is needed and correct. The round 6 digest `8c075159...` is outside the paths I may read; it rests on E-1. I did not check whether any other round 7 fault name was also used in round 6 for a different patch. |

### 3.6 Coverage matrix and decision statement

| Item | Result | Correction wanted |
| --- | --- | --- |
| Coverage row "Base-commit digest differential: NOT REPRODUCED this round" | FAILS (wording) | `NOT_REPRODUCED` is the attempt outcome for an experiment that was run and did not show the effect. Nobody ran this one. Say instead: "NOT_ATTEMPTED this round; the 46-file result is REPORTED by the author (PR description, #1110 comment of 2026-12-10T05:53:31Z). The 'no definition or extension, no change' part is supported by source (blind pass H-C-8) and by the pinned CLI goldens (Holmes, EXECUTED)." As written, a reader of the posted case could take it to mean the differential was run and failed. |
| Decision statement "Decision: READY." | FAILS (form) | The records require material missing coverage to stay visible in the decision statement. The draft lists limits only in the coverage matrix. Use the statement in section 5. |
| Every other coverage row, and "Stateful code review: N/A" | HOLDS | The change has no polling, retries, saved evidence or readiness state, as Moriarty and the blind pass also state. |
| Path to READY (empty) and "Why READY is withheld" (empty) | HOLDS | No open CRITICAL or HIGH finding, no REQUIRED_REPAIR, no INVESTIGATE, no disqualifier. |
| Batched follow-ups F-1, F-3, F-4, F-5, F-6, F-7 | HOLDS | These are exactly the active FOLLOW_UP findings. The repository rule "Follow-on work is filed as issues" applies to them; that is the front office's action, not a condition of READY. |

## 4. New claims in repair wording

No repair is required, so no repair wording enters the decision. The CHANGELOG sentence from `05f574c0` is the one new product-facing claim, and it is true (3.1). Watson's proposed W-R-5 text (1,146 lines; named tests) matches the head: I recomputed the count, and the named tests appear in the run outputs Holmes and the blind pass saved.

## 5. Observations returned, not promoted

These are not findings. Neither changes the decision, and neither falls under criterion 5 as written.

- `docs/testing-standard.md` rule 3 says "Needing 'and' in a name means two tests." The new test `empty_schema_description_and_no_description_each_read_back_as_themselves` joins two subjects, not two behaviors, so it reads as one promise. The earlier test `normalizing_custom_query_and_extended_mutation_roots_preserves_operations_and_is_idempotent` joins two behaviors. No earlier round raised it.
- Rule 4 asks for each new load-bearing assertion to be shown red. In the new test only the `assert_ne` was shown red. The two fixed-point assertions there repeat what the 30-value fixed-point test already shows for `""`, so I do not count them as load-bearing on their own.

## 6. Decision recommended

Recommendation: revise the two wording items in 3.6, then issue as READY. The revisions change no conclusion, so the recheck is limited to confirming the exact text below.

Exact decision statement:

> READY at `05f574c0e53d8d68bc42e6d016e943fa1cce66b7`, as the resolution of flyingrobots/wesley#1035 under the decision in flyingrobots/wesley#1110, within the examined scope. No CRITICAL, HIGH or MODERATE finding; no required repair; no open investigation. Round 6's two required repairs (r6 F-1, r6 F-6) hold at this head. Follow-ups, none blocking: F-1, F-3 (PR description), F-4, F-5, F-6, F-7 (tests; F-6 first). Coverage limits: `cargo xtask preflight` as a whole and CI are REPORTED by the front office, not run by an investigator; the 46-file base-against-head digest differential was not re-run and is REPORTED; probes and faults cover finite inputs with apollo-parser 0.8.7; the scope exclusions in the header stand (#1115, #1121, #1119, #1133, #1128, #1129, #1139, #1140, #1134, #1135, #1138, #1141, and numbers under #1137). The owner's question on #1110 about the wider digest scope is answered by coordinator ruling (ii), but not yet on the issue. This decision does not replace the owner's merge authorization.

Path to READY: none needed.

## Recheck (after erratum E-2)

Checked: the rebuilt `case-papers/CASE_FILE.md` (case input SHA-256 `bf8b5fdcab4caa412860505b7c243f419c99f52dd2f49acbbb00a9f457d1978e`), `ERRATA.md` and `case.json`. Method: `diff` of the prior edition `versions/247c763f.../CASE_FILE.md` against the current one, and `jq` over the record.

| Correction | Result | Evidence |
| --- | --- | --- |
| 1. Coverage row wording | HOLDS | The row now reads "NOT_ATTEMPTED this round; the author's 46-file result is REPORTED". It no longer implies a run. It leaves out my suggested sentence on source and golden support; that sentence was supporting detail, and its content is in HOLMES.md and BLIND_PASS.md. |
| 2. Decision statement names missing coverage | HOLDS | The record's `notes` carry the statement from section 6 word for word, followed by the earlier notes. The heading line stays "Decision: READY." because the builder refuses an extra field. The statement is in the paper; the public post should quote it with the decision. |
| Erratum E-2 | HOLDS | Appended after E-1, which is unchanged. It records the original text, the correction, the reason and "affected decisions: None; wording only". |
| Nothing else changed | HOLDS | The diff shows exactly three changed lines: the input digest, the coverage row and the notes. Findings F-1 to F-8 (severity, status, disposition), the rulings, the empty path to READY, the follow-ups, probe triage and the decision value are the same as in the prior edition. |

Recommendation: issue READY as recorded.
