# Decision check: case wesley-pr1104-r1, round 1

Subject: pull request flyingrobots/wesley#1104 at sealed head `4ca023d30aff46613a1502fcdc534c741f9a4d8a`, base `713a6cd0eee2cf7679d3d77de7baad80008f1822`. Draft decision checked: **CHANGES_REQUIRED**, path to READY F-1, F-2, F-6, F-9, F-12 (case input `360cb153...`).

**Recommendation: return for adjudication on two points, then recheck.** No outcome of either point leads to READY. F-1, F-2, F-6 and F-12 are sound required repairs. The draft does not rule on whether the F-1 collision breaks the recorded non-negotiable bar, which decides between CHANGES_REQUIRED and BLOCKED. F-9 does not meet the adverse-consequence rule as a required repair.

## Reviewer basis

- **Basis:** FRESH_AGENT. No prior exposure to the case. I did not write the target, the testimony or the draft.
- **Read in full:** the checker packet; `papers/CASE_FILE.md`; `PROVISIONAL_ADJUDICATION.md`; `HOLMES.md`, `MORIARTY.md`, `BLIND_PASS.md`, `WATSON_FIRST.md`, `WATSON_REPAIRS.md`; `exhibits/issue-1110.md`.
- **Reopened (source, at the sealed head in `tree-holmes`):** `domain/normalized_schema_definition.rs`; `domain/normalized_sdl.rs` (`render_directives`, `render_directive`, `render_graphql_value`, `push_description`); `adapters/apollo/schema_roots.rs` lines 1-290; `adapters/apollo.rs` lines 98-140; `tests/normalized_schema_roots.rs` lines 100-319; `CHANGELOG.md` lines 68-78; `crates/wesley-core/README.md` line 54; `docs/architecture.md` lines 69-71; the range diff of `docs/testing-standard.md`; `docs/ci.md` workflow lines; `exhibits/pr-body.md` lines 28-72.
- **Reopened (saved outputs):** `moriarty/probe-run-1.out` (collision pair, backslash case), `probe-run-2.out` (nested enum), `probe-run-3.out` (tail), `cli-run.out`, `suite-run.out`; `holmes/differential.out`, `description-cli.out`, `pr-tests-head.out`, every file in `holmes/mutants/`; both blind patches, `run-01`, `run-04`, `run-05`, `run-06`.
- **Ran:** read-only file display, search, `git rev-parse`, `git status`, `git diff` of the sealed range. No build, test, probe or GitHub access. Nothing edited outside this file.
- **Not opened:** the CI run behind F-12; `exhibits/issue-1035.md`; `docs/rust-standard.md`; the probe sources beyond what the outputs show; the repair and calibration exhibits made after the round, which are outside this check.
- **Sampling:** none. Cross-examination was not assigned.

## Required repairs against the adverse-consequence rule

| ID | Result | Evidence reopened |
| --- | --- | --- |
| F-1 | HOLDS as REQUIRED_REPAIR, MODERATE | Source: `render_schema_definition` sends the description to `push_description`, which writes `"""value"""` and replaces only `"""` with `\"\"\"`. Executed by others, outputs reopened: `cli-run.out` shows `"""The API we call "storefront""""` written with exit 0, then exit 2 `expected definition` on its own output; the indented case gives digest `bf0c4ef2...` then `08feb649...`; `probe-run-1.out` lines 375-397 show two different descriptions with `same normalized bytes: true`; `description-cli.out` shows the base binary gave parseable, stable text for the same inputs. Rule (a): rows 5, 6 and 8 of the contract. Rule (c): canonical text that Wesley cannot read |
| F-2 | HOLDS as REQUIRED_REPAIR, MODERATE | Source: the object arm of `render_graphql_value` passes `None` as the expected type of every field, and `render_normalized_sdl` now renders `ir.schema_directives` through it. `probe-run-2.out`: `extend schema @c(i: { e: X })` normalizes to `{ e: "X" }`, and normalizing or lowering that text fails with `expects 'E' but received a String value`. Rule (a): rows 5, 6 and 8. One investigator executed it; the source reading agrees |
| F-6 | HOLDS as REQUIRED_REPAIR, LOW | Source: `schema_roots.rs` line 172 requires `description.is_none()` for the implicit form, and `schema_description_survives_normalizing` pins `schema { query: Query }` under a description. The rustdoc on `normalize_schema_sdl` (lines 112-117), README line 54, `docs/architecture.md` line 71 and the CHANGELOG "Normal form" bullet each state the rule without that condition. Rule (a): acceptance criterion 5 |
| F-9 | **FAILS** as REQUIRED_REPAIR | See below |
| F-12 | HOLDS as REQUIRED_REPAIR, LOW, on a REPORTED failure | See below |

_Table 1. The five required repairs. "Executed by others" means I read the saved output and did not rerun it._

**F-9.** The omission is real: the "New refusals" bullet names no replacement spelling. The mechanism is also real by source: `resolve_root_types` starts from empty roots whenever a `schema` definition exists, so `schema @d { query: Query }` leaves `Mutation` unbound, and `extend schema @d` keeps the implicit roots. What the evidence does not show is a reader taking the wrong action. The only reader evidence, `WATSON_FIRST.md` W-F-4, says the reader "must infer the replacement spelling" and that the answer "can be inferred from the bullet above it". The wrong action was added at recall as an inference, and the recall says so: "If the front office finds the trigger too speculative, the finding falls to FOLLOW_UP." The draft carries no ruling on that. A hypothesis cannot carry a repair obligation, no contract row or criterion is broken by the omission, and rule (c) does not apply. Under the rule the default is FOLLOW_UP. The edit is cheap and may still ride with an authorized repair run, but it does not belong on the path to READY unless the front office rules on the trigger with evidence.

**F-12.** I could not open the CI run. The failure is REPORTED, not EXECUTED in this case, and the finding's `basis` should say so. Source corroborates the cause: in the table this change edits in `docs/testing-standard.md`, rows on lines 331 and 343 are 624 and 536 characters wide against 523 for every other row, so the table is not aligned at the sealed head. `docs/ci.md` confirms that the hygiene workflow runs markdownlint and Prettier. Rule (a) is met through criterion 5 (`AGENTS.md`, "Before you finish") if the report is accurate. Correct basis: REPORTED and SOURCE.

## Material reassurance: all root-binding rows held

**HOLDS, within the stated scope ("under all inputs tried").**

- The change's tests pass at the head in three separate runs: 13, 7 and 5 tests, with `checked 343 rooted schemas: 118 meanings, 118 normal forms` (`pr-tests-head.out`, `suite-run.out`, `run-01`, `run-04`).
- The tests for rows 1 to 4 execute the normalizer, and several pin exact expected text taken from the GraphQL specification, not from the output (lines 107-203).
- Deliberate faults were detected for the expected reason: Holmes `omitted-root-treated-as-implicit` (three tests red, including the row 3 test) and blind `implicit-check-query-slot-only` (three tests red, `118 meanings, 79 normal forms`). I read both patches; each changes only the implicit-form comparison.
- Row 7: `differential.out` ends `TOTAL 46 SAME 29 BOTH_REFUSE 11 DIFFER 6`. Every file with no schema line is SAME or refused by both, and the two files whose `schema` definition equals the defaults are SAME.

Limits that the case should state beside this ruling:

1. The ruling cites `run-05` as a root-binding kill. That fault is the description guard, and Holmes's other two completed faults concern directives and the description. Root-binding kills are two, one per investigator.
2. Rows 1 and 4 have no completed fault trial (Holmes H-A-6 interrupted; reorder "not fault-tested"). The two refusals have none either (H-A-7, B-A-9 not attempted).
3. The generated family takes its "meaning" from `list_schema_operations_sdl`, which calls the same `resolve_root_types` as the normalizer. A wrong resolver would be wrong on both sides (BLIND_PASS, "Not examined"). The hand-written tests with pinned text partly cover this.
4. Row 7 by execution of the base is Holmes alone. The coverage matrix says so on its next line, which is accurate.

## Rulings

| Ruling | Result | Note |
| --- | --- | --- |
| F-1: Moriarty's collision stands over Holmes's "no collision" | HOLDS | Executed output and source agree: the value `\"\"\"` contains no `"""` and is written unchanged, the same bytes the escape gives |
| F-2: required for schema-level directives only | HOLDS | Consistent with the recorded scope. The type-level half changes existing digests, which is the owner's decision |
| F-6: required through criterion 5 | HOLDS | As Table 1 |
| F-11: not a required repair | HOLDS, reasoning to correct | The recall excluded it because the finding was not CONFIRMED. The draft now records it CONFIRMED. It still fails the rule: criterion 4 asks for joint regression coverage, and the family test supplies it through `list_schema_operations_sdl`. Give that reason |
| Root bindings | HOLDS | Above |

_Table 2. Rulings in the draft._

## Other findings

- **F-3, F-4 (HYPOTHESIS, FOLLOW_UP):** HOLDS. The behavior is executed; whether either is a defect is the owner's question. F-3 touches the same principle as F-1 (two spellings, one digest), but the IR also treats them as equal and the path predates this change. Not decision-critical. Say so in the decision statement.
- **F-5, F-8, F-10 (INFORMATIONAL, FOLLOW_UP):** HOLDS. F-8's acceptance can only come from the owner.
- **F-7 (LOW, FOLLOW_UP):** HOLDS. `differential.out` shows five existing fixtures change, none through a root binding. The text is outside the sealed range.
- **Counts:** 2 MODERATE, 7 LOW, 3 INFORMATIONAL match the findings.
- **Issue numbers** in the notes (1129, 1133, 1134) are REPORTED. I could not check that they exist or say what the notes claim.

No severity is wrong on the evidence. MODERATE for F-1 matches three independent gradings and a bounded trigger. The open point about F-1 is the bar, not the grade.

## Probe dispositions

| ID | Result | Note |
| --- | --- | --- |
| W-P-1 MINIMIZE_THEN_PROMOTE | HOLDS as PROPOSED | The probe asserts nothing, so each extracted test needs an oracle from the contract or the GraphQL string grammar, red at the sealed head and green after repair. This one is tied to the F-1 and F-2 acceptance checks, so it is decision-relevant for the repaired head |
| W-P-2 MINIMIZE_THEN_PROMOTE | HOLDS as PROPOSED | Serves F-11, a follow-up. It may stay unvalidated without blocking. The extracted test must count successful comparisons: `probe-run-3.out` reports only `disagreements: 0` |
| W-P-3, W-P-4, W-P-5, W-P-6 ARCHIVE | HOLDS | No maintained contract is lost; the useful inputs move to W-P-1 |
| W-P-7, W-P-8 ARCHIVE | HOLDS | Applied in place and reversed. The outputs do show diagnostic RED for the named reason |
| Holmes's mutants | MISSING | Three completed faults, one interrupted trial and two setup failures have no disposition. Add ARCHIVE, and record that the interrupted and setup-failed trials establish nothing |

_Table 3. Probe dispositions. The draft should label both promotions PROPOSED._

## New claims in the proposed repairs

- **W-R-1:** "the base never wrote a schema description" is supported by `description-cli.out`. That a quoted single-line form round-trips is inferred, not executed; the acceptance check decides.
- **W-R-4:** each sentence agrees with `schema_roots.rs` lines 164-177. Note that `docs/architecture.md` line 71 also says the description is kept "otherwise as a single `extend schema @...` line", which cannot hold a description; the repair should fix that clause too.
- **W-R-5:** both claims agree with `resolve_root_types`. "Leaves every kind it does not list without a root" needs "unless `extend schema` binds it".
- **W-R-8:** agrees with `differential.out` (`BOTH_REFUSE`, exit 2 from both binaries). It gives no cause, correctly.

## The decision

| Check | Result |
| --- | --- |
| Acceptance criteria | Criterion 2 fails for rows 5, 6 and 8 on the description and schema-directive surfaces (F-1, F-2). Criterion 5 fails for the four documents (F-6) and, as reported, the hygiene gate (F-12). Criteria 1, 3 and 4 are met within the examined scope |
| Not READY | HOLDS. Established required repairs exist |
| No CRITICAL or HIGH finding | HOLDS |
| CHANGES_REQUIRED against BLOCKED | **UNRESOLVED** |
| Path to READY | HOLDS for F-1, F-2, F-6, F-12. F-9 should leave it (above) |
| Coverage | Two gaps not shown (below) |

_Table 4. The draft decision against the decision rules._

**The unresolved point.** The header records a non-negotiable bar: "canonicalization must never erase a semantic distinction". The decision rules apply BLOCKED to a demonstrated violation of an explicit non-negotiable bar, before CHANGES_REQUIRED. F-1 includes an executed case in which two schemas that differ only in their description share normalized bytes on first normalization, on a surface this change adds. The change's own text treats the description as part of what must stay distinct: the doc comment on `SchemaDefinitionForm` says two documents "that differ in a root binding or in the description get different ones", and the CHANGELOG lists the description among what was wrongly dropped. The draft's F-1 ruling records the collision but not whether it is a disqualifier, and the recall asked for exactly that ("the decision statement should address that sub-case by name"). Arguments exist both ways: the bar is absolute and the violation is demonstrated; against that, the finding is MODERATE, the rules' severity-precedence text ties a disqualifier to a CRITICAL finding, the pair is one unusual value against another, and the base erased every description. I do not settle it. The front office must rule and state the reason in the decision. The repairs are the same either way.

**Coverage gaps the decision statement should show.**

1. No investigator read `docs/rust-standard.md` or judged the new code against it, and none read `docs/testing-standard.md` in full. Both are named in criterion 5. The matrix has no line for this.
2. The shared-oracle limit of the family test (limit 3 above).

Also correct in the matrix: it says CI ran `cargo xtask preflight` and it passed, while F-12 says the hygiene preflight failed. `docs/ci.md` shows these are two workflows, so both can be true, but the line should name them and mark both REPORTED.

## Proposed errata and edits

1. F-12 `basis`: REPORTED and SOURCE, not EXECUTED.
2. F-9: FOLLOW_UP, or an explicit ruling with evidence for the wrong action.
3. Add a ruling on F-1 and the non-negotiable bar, and name the collision in the decision statement.
4. Root-bindings ruling: cite the two root-binding faults correctly and add the limits listed above.
5. F-11 ruling: give the criterion 4 reason.
6. Probe triage: add Holmes's mutants; mark W-P-1 and W-P-2 PROPOSED.
7. Coverage matrix: add the two gaps; fix the CI line.
8. Carry two points from the testimony that the draft drops: the recall's point that the type-level halves of F-1 and F-2 need the owner's decision before the release that already moves digests; and the provisional adjudication's note that the front office also ran three in-place calibrations in its own worktree.
9. The header's `evidence_locations.exhibits` holds a machine-specific absolute path. Redact it before any posting.

## Summary

- **Exact draft decision:** CHANGES_REQUIRED; path F-1, F-2, F-6, F-9, F-12.
- **Checked IDs:** F-1 to F-12; five rulings; W-P-1 to W-P-8; the coverage matrix; the decision.
- **HOLDS:** F-1, F-2, F-6, F-12 (reported), F-3, F-4, F-5, F-7, F-8, F-10, F-11; all five rulings; all eight probe dispositions.
- **FAILS:** F-9 as REQUIRED_REPAIR.
- **UNRESOLVED:** CHANGES_REQUIRED against BLOCKED, pending a ruling on the non-negotiable bar.
- **Incomplete checks:** the CI run (F-12); the existence and content of the cited follow-up issues; nothing was rerun.
- **Recommendation:** return for adjudication on the bar and on F-9, apply the edits above, and recheck the changed conclusions. Do not issue as drafted.

## Recheck of the second edition

Edition checked: case input `0d4e00d3f0ca45d619062f71a76d45bc661adbf1f3b218ba110d9770da5d22be`, decision **BLOCKED**, path to READY F-1, F-2, F-6, F-12. The first edition (`360cb153...`) is kept under `papers/versions/`. This recheck covers only the changed material conclusions. The text above is unchanged.

**Recommendation: issue as drafted.**

- **Basis:** the same fresh context as the check above, now with exposure to my own first check and to the front office's summary of its changes. I read the second edition's `case.json` in full for the changed fields, and the decision, reckoning, path and follow-up sections of `papers/CASE_FILE.md`. I ran nothing and reopened no new evidence; the evidence behind each point was reopened in the first check.

| Changed conclusion | Result | Note |
| --- | --- | --- |
| Decision BLOCKED, with the ruling "F-1 and the non-negotiable bar" | HOLDS | See below |
| Path to READY: F-1, F-2, F-6, F-12 | HOLDS, exact and minimal | See below |
| F-9 is FOLLOW_UP, with a ruling and a note giving the reason | HOLDS | It appears in the batched follow-ups and not in the path |
| F-12 basis REPORTED and SOURCE | HOLDS | The note says who could not open the run |
| Root-bindings ruling | HOLDS | It cites the two root faults and `run-06` only, and states the four limits |
| F-11 ruling | HOLDS | It gives the criterion 4 reason |
| F-6 ruling | HOLDS | It adds the `extend schema` clause in `docs/architecture.md` |
| Probe triage | HOLDS | Holmes's mutants are archived; W-P-1 and W-P-2 are marked PROPOSED |
| Coverage matrix | HOLDS | It adds the standards gap and the shared-oracle limit, and names the two CI workflows as REPORTED |
| Notes | HOLDS | They carry the front office's in-place calibrations, the F-3 and F-4 statement, and the history of the first edition. The release-timing point is in the F-2 ruling |
| Header exhibits location | HOLDS | No absolute or home path remains in the paper |

_Table 5. Changed conclusions in the second edition._

**BLOCKED.** The decision rules apply BLOCKED to a demonstrated violation of an explicit non-negotiable bar, ahead of CHANGES_REQUIRED. The three facts the ruling rests on are ones I reopened in the first check: the header records the bar; `probe-run-1.out` lines 375-397 show two schemas that differ only in their description sharing normalized bytes on first normalization; and the change's own text (the doc comment on `SchemaDefinitionForm`, the CHANGELOG entry) treats the description as something that must stay distinct. The ruling states the contract that makes the defect disqualifying, records the arguments against, and says the defect is repairable, as the rules ask. The finding stays MODERATE with no CRITICAL or HIGH finding; the rules do not require a CRITICAL grade for BLOCKED under the decisions table, and the ruling names that tension openly. The decision follows.

**Path to READY.** Each of the four is a CONFIRMED finding that meets the adverse-consequence rule on evidence I reopened: F-1 lifts the bar and restores rows 5, 6 and 8; F-2 restores the same rows for schema-level directives; F-6 and F-12 restore criterion 5. Removing any one leaves an acceptance criterion failing. No follow-up is CRITICAL or HIGH, so none belongs on the path. The notes add "a new full round at the repaired head", which is correct: this check does not cover repairs.

**Remaining, none of which changes the decision:**

1. `errata` is empty. The first edition was a draft that was never issued, and the notes and `papers/versions/` preserve it, so I do not require an erratum. If the first edition was shown to anyone as a decision, add one.
2. The wording note on W-R-5 ("unless `extend schema` binds it") is not recorded in the case. F-9 is now a follow-up; whoever applies the edit should use the qualified sentence.
3. The follow-up issue numbers (1128, 1129, 1133, 1134) and the CI results remain REPORTED. The case now says so.
4. The acceptance checks for F-1 and F-2 are still PROPOSED. They bind the repaired head, not this decision.

Nothing I raised in the first check remains unaddressed in a way that bears on the decision.
