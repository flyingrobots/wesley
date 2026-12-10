# Decision check: bs-wesley-1107-r1

Role: decision checker. Plain voice. Target: flyingrobots/wesley pull request #1107, base `4a9b8a91c79142d504bec45305dccf5e326c4072`, head `7d7e6ad36c3dda8dc49eabfae3a5340c3c59a2c3`.

In this document, CASE means `$TMPDIR/…`.

## Basis

- **Reviewer basis:** FRESH_AGENT. This is a new subagent context.
- **Prior exposure:** none before this check. I did not author the target, any testimony, the case record or the errata.
- **Author overlap:** none.
- **Draft checked:** `CASE/case.json`, canonical SHA-256 `42215c07967573d192247d3942b172138f311a8ec73ce3de370b4f482f1e888a`. I recomputed this digest, and it matches `case-papers/manifest.json` (`current`). I also checked the rendered `CASE_FILE.md` and `ERRATA.md` (E-1).
- **Read:**
  - The role packet.
  - `HOLMES.md`, `MORIARTY.md`, `WATSON_FIRST.md` and `WATSON_REPAIRS.md`, all in full.
  - From front-office evidence: the PR body, issue #1052, and the head of the pilot log.
- **Read at head (`CASE/copy`):**
  - The new test, `crates/wesley-core/tests/generated_json_artifacts.rs` L759-L784, and that file's list of test names.
  - Schema L45-L70.
  - `CHANGELOG.md` L60-L75.
  - The hello target README.
  - `AGENTS.md`, in full.
  - `docs/testing-standard.md`: L1-L130 (profile, Table 1, rules 1-4) and L384-L431 (reviewer checklist, positions, compressed standard).
  - The test names and status assertions in `crates/wesley-bin/tests/cli/target.rs`.
- **Spot-checked evidence:**
  - Moriarty `mutant-rerun-schema-network-default-true/` (`result.json`, its `Compiling` line, `test result`) and that mutant's patch.
  - Holmes `nodefault-core.*` and `tree-nodefault.schema.diff`.
- **Repository:** `git diff --stat base head`, read-only. It lists the same 6 files as the scope.
- **Greps of the head export:**
  - Files that mention `requiresNetwork` or `requires_network`. They are the schema, `target.rs`, the CLI test, two fixtures, the hello README and descriptor, `CHANGELOG.md` and the core test file. Only `target.rs` reads the flags.
  - The schema `$id` (`https://wesley.dev/schemas/wesley-target-descriptor-v1.schema.json`).
  - Workflow references to `schemas/`. There were none.
- **Ran:** one mutation trial, CK-A-1 below.
- **Not done:**
  - I did not re-run the investigators' probes.
  - I did not check the PR comments or GitHub checks. CI status is REPORTED by the front office.
  - I did not inspect merge commit `bd71cfc2`.
  - I did not sample SUPPORTED claims: cross-examination was not assigned.

## Execution performed in this check

**CK-A-1. Does the PR's schema test detect removal of `"const": false` from `requiresAmbientFilesystem`?**

Before this check, this was REPORTED only: the PR body reports it, and Holmes H-C-8 recorded it as NOT_ATTEMPTED.

- **Tree:** `CASE/evidence/checker/tree-ambient-noconst`. It is `cp -R CASE/copy` with one edit: the `"const": false` line under `requiresAmbientFilesystem` is removed. The diff is saved as `CASE/evidence/checker/tree-ambient-noconst.schema.diff`, SHA-256 `09433f81…db1`.
- **Command, run from that tree:**

  ```
  CARGO_TARGET_DIR=CASE/evidence/checker/target CARGO_INCREMENTAL=0 timeout 900 cargo test --locked -p wesley-core --test generated_json_artifacts target_descriptor
  ```

  The target directory is fresh and private to this check.
- **Result:** exit 101.
  - stderr shows `Compiling wesley-core v0.4.0-alpha.2 (.../evidence/checker/tree-ambient-noconst/crates/wesley-core)`, so the mutated tree is what ran.
  - stdout shows `target_descriptor_omitted_capability_flags_default_to_false_in_schema` panicking with `target descriptor requesting ambient filesystem capability unexpectedly satisfied`.
  - Summary line: 0 passed, 1 failed, 8 filtered out.
- **Outcome:** the mutant is killed for the right reason. The failure names the ambient-filesystem assertion, so it is not a setup failure.
- **Artifacts:** `ambient-noconst.stdout` (`12e12ed2…a955a`), `ambient-noconst.stderr` (`ae85f7b9…cafd4`) and `ambient-noconst.exit` (`39b8dc3f…`), all in `CASE/evidence/checker/`.
- **Environment and isolation:**
  - Host: macOS, cargo/rustc 1.100.1, no sandbox beyond the scratch directory.
  - Network: none observed. Crates came from the local registry cache.
  - Nothing was deleted.
- **Limits:**
  - This calibrates the current combined test. It does not validate R-1's split tests.
  - It reproduces the author's reported ambient mutation result. It does not reproduce historical commits.
- **Proposed disposition:** ARCHIVE, as calibration evidence. It feeds R-1's acceptance check.

## Per-ID results

### Decision obligations

#### F-1 (REQUIRED_REPAIR, CONFIRMED, LOW)

**Result:** the disposition HOLDS. The record FAILS on internal consistency and needs revision before issue.

**Adverse-consequence test, from the evidence:**

- **Clause (a), violation of a recorded acceptance criterion: met.** It rests on three facts.
  1. The acceptance criteria make `docs/testing-standard.md` binding. So does `AGENTS.md` ("Binding standards … every automated assertion"), and the standard's front matter says `Binding: true`.
  2. Rule 3 (L96-L100) says to name a test "as a sentence about behavior" and that "Needing 'and' in a name means two tests".
  3. The test body (L759-L784) asserts two separately breakable promises. The first is new: the omitted fixture is valid. It is killed by restoring `required` (Holmes `red-core`, Moriarty `schema-requires-ambient-again`). The second is preserved: `true` is invalid for each flag. It is killed by removing `const` (Holmes `noconst-core`, Moriarty `schema-network-allows-true`, and CK-A-1 above). Issue #1052 lists these as two acceptance items. So the body joins two promises.
- **What the name claims.** The name, `..._default_to_false_in_schema`, most naturally refers to the schema's `default` keyword. No assertion reads that keyword. Neither removing it (Holmes `tree-nodefault`, exit 0, `Compiling` from its own tree) nor flipping it to `true` (Moriarty `schema-network-default-true`, `PASSED`, 9 passed, `Compiling` from its own scratch tree) turns any test red.
- **A further rule in the standard.** The reviewer checklist (L387, item 8: "Is the name a sentence about behavior …") states that "A 'no' needs a revision or a written risk decision". That turns the rule-3 failure into a concrete obligation: a revision, or a written risk decision.
- **Interpretive residue, recorded and not hidden.** A reader could take "default to false" behaviorally: omission is accepted, `true` is refused, so omission behaves as `false`. Under that reading, the name describes what the body shows. I do not adopt that reading, because draft-07 validation performs no defaulting. The only thing in the schema that "defaults to false" is the annotation. The two-promise point holds under either reading. The status stays CONFIRMED.
- **Clause (b) is not established by the evidence.** The PR body's "Tests added" section describes exactly what the test checks: it validates the fixture and rejects `true`. So the maintainer deciding the merge is not misled. The audience that the name would mislead is a later maintainer who reads the suite or the failure output. Nothing in the evidence shows that person taking a wrong action. The disposition should rest on clause (a) alone.
- **Severity LOW is consistent** with impact "if triggered". Validation outcomes do not depend on the annotation.

**What FAILS in the record:**

1. **The `impact` field still states the superseded regression-protection chain.** It reads "A later edit removes or flips the published default -> … no test failing". The same is true of `mechanism`, `severity_rationale`, and `corroborated_by` (Moriarty M-F-1, which proposed FOLLOW_UP for exactly that gap).
   - E-1 and RU-5 moved the basis to rule 3. R-1 deliberately leaves the `default` untested, so after R-1 the recorded impact still occurs.
   - The finding's impact chain must name the consequence that the required repair removes.
   - Proposed wording for `impact`: "A test name states a promise (the schema's default) that the body does not check, and the body joins two promises → maintainers reading the suite or failure output → acceptance criterion 'binding docs/testing-standard.md' (rule 3; reviewer checklist item 8) is not met."
   - Move the residual default-regression gap to R-4 explicitly. Either record it as FOLLOW_UP residue under F-1, or split it into its own LOW FOLLOW_UP finding (Moriarty's M-F-1 proper). The records rule is to split independently assessable propositions. This is a split, not inflation.
2. **`next_check` and R-1's acceptance check do not cover the flip mutant.** They say "default-removal mutants expected green" but are silent on the flip mutant (`schema-network-default-true`, patch `5825da20…`). That mutant also stays green after R-1. Record it as expected green under R-1 and as R-4's red input, so that its survival is not read as R-1 failing.
3. **The decision statement should name the alternative path.** Per checklist item 8 and the records rule on FOLLOW_UP or ACCEPTED findings, the alternative to R-1 is a written risk decision by the user accepting F-1. Reviewers cannot supply it. Watson's recall already states this, but the path to READY does not.

#### F-2 (FOLLOW_UP, CONFIRMED, LOW)

**Result: HOLDS.** F-2 should not be REQUIRED_REPAIR.

- **Clause (a): not met.**
  - `AGENTS.md` requires a `CHANGELOG.md` entry and requires docs claims to come from code or real output.
  - The entry exists under Unreleased › Fixed (L70), and every statement in it is accurate: both flags are optional, `"default": false`, `const: false` is kept, and `true` is refused.
  - No repository rule I found requires migration or compatibility notes in the CHANGELOG. I read `AGENTS.md` in full; the CHANGELOG header cites Keep a Changelog and Semantic Versioning, with no compatibility-note rule.
  - The criterion "Docs and CHANGELOG match the behavior" is met.
  - "Fixed" rather than "Changed" is a classification choice consistent with #1052 being typed a bug. It is not a contract violation.
- **Clause (b): not established.** The wrong-action chain needs one of two things:
  - a validator that holds the pre-change copy of the schema; nobody has identified one, and whether `wesley.dev` serves the schema is UNKNOWN; I found no workflow that publishes `schemas/`;
  - a consumer that reads the flags from a validated descriptor and assumes they are present; my grep finds only `target.rs`, which uses `#[serde(default)]`.

  Watson's W-F-1 half is still a HYPOTHESIS. The records say a hypothesis cannot justify a repair obligation.
- **Clause (c): not met.** Both conditional consequences fail closed: a rejection by an old-copy validator, or a missing-key error. Neither grants a capability. That fits LOW, and because the worst case is assessed, the UNKNOWN-severity INVESTIGATE exception does not apply.
- **Record fix (minor).** F-2's status is CONFIRMED for the text omission, but its impact chain carries W-F-1's HYPOTHESIS trigger unlabeled. Add "trigger: HYPOTHESIS (no old-copy validator or presence-reading consumer identified)" to `impact`.
- R-2 and R-3 are cheap, and the user may fold them into this change. That does not change the disposition.

#### F-3 (FOLLOW_UP, CONFIRMED, INFORMATIONAL)

**Result: HOLDS.**

- An INFORMATIONAL finding cannot be REQUIRED_REPAIR, so FOLLOW_UP is correct.
- One sub-claim is UNRESOLVED and immaterial: "the PR body does not ship (merge commit carries only the title)". I did not inspect a merge commit or repository merge settings. That does not affect the decision.

#### F-4 (FOLLOW_UP, CONFIRMED, LOW, PRE_EXISTING)

**Result: HOLDS.**

- The base controls (Moriarty `schema-controls.tsv`, as cited) show that the divergence class predates the PR.
- Moriarty notes that the PR makes the omitted-flag forms of cases 16 and 17 newly schema-valid. That is a slight exposure. The `impact` text could mention it; the disposition does not change.
- `AGENTS.md` "Before you finish" item 2 says follow-on work is filed as issues. R-6 (filing the issue) is the place for that. It is the front office's or the author's action, and investigators hold no GitHub write authority. It is not this PR's own follow-on work, so it is not a merge obligation.

#### Material uncertainty

- **H-C-18 (local preflight):** UNRESOLVED locally. CI is REPORTED green at head, including "Rust product preflight". This is not decision-critical for a LOW-only case, and the record correctly labels it REPORTED.
- No INVESTIGATE obligation exists.

### Material reassurances

- **RU-4, acceptance criteria met for behavior: HOLDS** on the evidence I reopened.
  - The schema diff and the source argument that the change only widens the valid set agree with H-C-3 and M-A-1.
  - The README sentence matches the schema and `target.rs`.
  - The CHANGELOG entry is accurate.
  - The new tests execute the validator and the binary. Neither searches text (rule "What is not a test here", `AGENTS.md`).
  - Addition: CK-A-1 closes the ambient-`const` gap that RU-4 does not mention, so `true` refusal is now calibrated for both flags in this case.
  - Wording fix: RU-4 says "all required checks pass". The front-office observation is "all PR checks passing". Use the observation's wording, with basis REPORTED.
- **RU-3, stale-binary handling: HOLDS** for the runs I spot-checked. The Holmes `nodefault` and Moriarty `rerun-default-true` logs each show `Compiling wesley-core` from their own tree. The pilot log is a first build. Moriarty's residual race in the shared target, between compile and run, remains a stated limit. My run used a private target directory.
- **RU-6 and E-1: HOLD.**
  - The rule-4 basis is correctly withdrawn. Removal of `default` is an equivalent mutant for `jsonschema` 0.64 in draft-07 mode (rule 4, third trap).
  - The flip to `true` is not equivalent for default-inserting consumers, which is an inference: Ajv `useDefaults` was not executed. Leaving it to R-4 as FOLLOW_UP is consistent.
  - The README exit-status claim rests on two executions (Holmes H-C-5, Moriarty M-A-2). I did not re-execute it.
- **"No previously valid descriptor becomes invalid": HOLDS.**
  - It is universal by source reasoning about draft-07 `required`, `type` and `default`.
  - Execution covered 36 combinations and an 18-case corpus, with one validator only. The coverage limit is recorded.

### Required repair R-1 and its acceptance check

**Result: HOLDS, with three wording corrections.**

- **Claims in the edit.**
  - `target_descriptor_schema_accepts_omitted_capability_flags` and `target_descriptor_schema_refuses_requested_capabilities` each state exactly what their assertions read. Neither name needs "and".
  - The refusal test's two assertions together establish one promise, as rule 3 allows.
  - R-1 invents no guarantee and does not widen scope.
  - Editing the PR's own unmerged test is still "adds a test" for the declared kind, Bug fix.
- **Correction 1: R-1's PR-body update must not imply that both split tests were red on the unfixed code.**
  - At base, `const: false` already existed. The refusal test therefore passes on the unfixed schema.
  - It is a preservation control, shown able to fail only by the `const` mutations.
  - Only the accepts-omitted test is the rule-12 red-first test, using Holmes's RED replay and the author's reported RED.
  - The PR body's "Tests added" should say this per test.
- **Correction 2: add the flip mutant (`5825da20…`) to the expected-green list beside the removal mutants** (see F-1, item 2).
- **Correction 3: record R-5 as two repairs.**
  - R-5 is recorded as disposition FOLLOW_UP with a split scope. Its PR-body evidence lines are required by rule 4 ("the pull request says how") and are already inside R-1's edit text.
  - Splitting R-5 into a THIS_CHANGE part (folded into R-1) and a FOLLOW_UP part (invariant wording) removes a disposition that contradicts its own scope.
- **Acceptance check.** It is feasible: CK-A-1 shows the ambient `const` mutation kills the current assertion and is attributed correctly. The check must still be run against the split tests, each in a tree whose `Compiling` line names that tree. A private `CARGO_TARGET_DIR` is preferable to touching files in the shared one.
- **Validation:** R-1 remains PROPOSED. Nothing has been implemented or run against the split.

### New factual claims in the other repairs (source check)

- **R-2:**
  - "still rejects" and "stays valid under both" match the executed base and head results.
  - "validators do not insert default" is accurate for draft-07 and for jsonschema-rs as used here.
  - Keep "do not", not "cannot": Ajv can opt in with `useDefaults`.
  - "the $id is unchanged" matches schema L3.
- **R-3:** the hello `target-descriptor.json` writes `"requiresNetwork": false` (L18) and `"requiresAmbientFilesystem": false` (L19). The claim HOLDS, by SOURCE.
- **R-4:** proposed and unvalidated. The `$ref` resolution effort is an assumption, as recorded.
- **R-5:** the scoped invariant sentence matches Holmes's 36/36 result and Moriarty's cases 01-13.
- **R-6:** no new product claim.

### Probe dispositions P-1 to P-8

**Result: all HOLD.**

- Every probe is ARCHIVE, so no maintained-test validation gate applies.
- P-6's later MINIMIZE_THEN_PROMOTE is correctly conditioned on the F-4 fix.
- P-8 correctly archives faulty and setup-failed runs as establishing nothing.
- None of these probes is decision-critical.
- CK-A-1 should be added as ARCHIVE (calibration; R-1 acceptance input).

### Decision: CHANGES_REQUIRED

**Result: HOLDS.** Statement revisions are needed.

**Precedence:**

- No CRITICAL or HIGH finding is open, so the case is not BLOCKED and severity precedence does not apply.
- No decision-critical uncertainty exists, so INVESTIGATION_REQUIRED does not apply.
- F-1 is an established REQUIRED_REPAIR under clause (a), so the decision is CHANGES_REQUIRED.

**Contrafactual:** if F-1 failed the adverse-consequence rule, the case would be READY with F-1 to F-4 batched. I find that it does not fail. The rule-3 violation is established from the source and the mutation evidence, and the repository's binding standard requires a revision or a written risk decision for it.

**Required statement fixes:**

1. The decision statement in `CASE_FILE.md` is the bare line "Decision: CHANGES_REQUIRED." The records require the statement itself to do three things:
   - name the repair IDs on the path to READY;
   - keep material missing coverage visible;
   - list the remaining obligations.

   `path_to_ready` names only `F-1`. R-1 appears only under `notes.repair_menu`. Proposed statement:

   > CHANGES_REQUIRED at 7d7e6ad3. Path to READY: R-1 (F-1), including its per-test PR-body evidence lines, with its acceptance check run, or a written risk decision by the user accepting F-1. Batched follow-ups F-2, F-3 and F-4 (R-2 to R-6) do not affect the decision.
   >
   > Coverage limits:
   >
   > - one JSON Schema implementation (jsonschema-rs 0.64, draft-07);
   > - no local preflight (CI reported green);
   > - external schema consumers and `wesley.dev` publication not examined;
   > - merge commit not separately examined.

2. Rewrite F-1's `impact`, `mechanism` and `severity_rationale`, and annotate `corroborated_by`, as set out under F-1.

## Observation returned for adjudication (not raised as a finding)

**The Wesley profile's red-first position and the CLI test.**

- The "Positions" section (L401-L407) says: "in Wesley, write the test first and watch it fail … for every kind of change".
- The new CLI test, `target_verify_accepts_descriptor_with_omitted_capability_defaults`, cannot be red on the unfixed code, because the CLI did not change. The PR body discloses this.
- Issue #1052's "Risks" section asks for positive controls.
- Rule 4 calibration is shown: the author reports the `requires_network` variant, and Moriarty's `cli-ambient-serde-default-removed` was killed.

My reading: this is not a violation. Rule 12 binds the bug-fix test, which the schema test satisfies, and red-on-unfixed is impossible for a control of unchanged behavior. I return it rather than rule on it. No action is proposed.

## Summary of results

| ID | Result |
| --- | --- |
| F-1 disposition (REQUIRED_REPAIR, clause a) | HOLDS |
| F-1 record (impact, mechanism, severity_rationale, corroborated_by, next_check) | FAILS (stale basis; revise) |
| F-2 FOLLOW_UP (not REQUIRED_REPAIR) | HOLDS (label the HYPOTHESIS trigger) |
| F-3 FOLLOW_UP | HOLDS (one immaterial sub-claim UNRESOLVED) |
| F-4 FOLLOW_UP | HOLDS |
| RU-3, RU-4, RU-6, E-1 | HOLD (RU-4: use "all PR checks reported passing") |
| R-1 and its acceptance check | HOLDS with corrections 1-3 |
| R-2 to R-6 new claims | HOLD |
| P-1 to P-8 | HOLD; add CK-A-1 as ARCHIVE |
| Decision CHANGES_REQUIRED | HOLDS; the statement must name R-1, the alternative path, and the coverage limits |

_Table 1. Result for each checked item in the draft case._

- **Sampling:** not performed, because cross-examination was not assigned. No eligible IDs, seed or selection.
- **Exact draft decision checked:** CHANGES_REQUIRED; `path_to_ready` `["F-1"]`; case input `42215c07…888a`.

## Recommendation

Revise and recheck (narrow). The decision value does not change.

Make the record edits listed above:

1. Rewrite the F-1 impact chain to the rule-3 basis, and move the default-regression residue to R-4 or a split FOLLOW_UP finding.
2. Add the flip mutant to R-1's expected-green list.
3. In R-1, require per-test PR-body evidence that marks the refusal test as a preservation control.
4. Split R-5.
5. Label F-2's hypothesis trigger.
6. Correct RU-4's CI wording.
7. Expand the decision statement with R-1, the user-risk-decision alternative and the coverage limits.
8. Add CK-A-1 to the evidence and to the probe triage.

These edits change F-1's material wording, so they need a brief recheck before issue. No original testimony should be edited. The F-1 changes belong in a new erratum (E-2) that supersedes the impact text and preserves it.

## Recheck (edition 8c4b4f72)

This is a narrow recheck of the material changes the front office made after the check above. The text above is unchanged.

- **Reviewer basis:** FRESH_AGENT, the same context that did the check above. This is my own earlier work, so it is not an independent review of it.
- **Edition checked:** `CASE/case.json`. I recomputed its canonical digest as `8c4b4f72ad9143f9b2555fca7de1283e362f1546e000d57a97fd4b74be33610b`.
  - It matches `case-papers/manifest.json` (`current`).
  - The prior editions `42215c07…` and `a918bcaf…` are kept under `case-papers/versions/`.
- **Method:**
  - A key-sorted JSON diff of `versions/42215c07…/case.json` against the current record.
  - The rendered `CASE_FILE.md`: decision line, reckoning, why READY is withheld, path to READY, batched follow-ups.
- **Not done:** no new execution. Nothing outside the changed entries was re-examined.

| Changed item | Result | Evidence and note |
| --- | --- | --- |
| E-2 (new erratum) | HOLDS | It quotes the full prior F-1 `mechanism`, `impact`, `severity_rationale`, `corroborated_by` and `next_check` as `original_assertion`. It gives a reason and its affected decisions. The prior edition is retained. Nothing is erased. |
| F-1 `impact` | HOLDS | It now names the rule-3 chain and clause (a): the binding testing standard, rule 3, and checklist item 8. R-1 removes that consequence. |
| F-1 `mechanism` | HOLDS | It matches the source at L759-L784 and the mutation evidence: restoring `required` kills the test; removing `const` kills it (Holmes, Moriarty, CK-A-1); `default` removal and flip both survive. |
| F-1 `severity_rationale` | HOLDS | It is consistent with LOW. |
| F-1 `next_check` | HOLDS | It lists both default mutants as expected green, and the flip as R-4's input. |
| F-1 `corroborated_by` | HOLDS, minor | The CK-A-1 note says it confirms "the two-promise structure". Strictly, CK-A-1 shows only that the ambient refusal assertion is breakable on its own. The two-promise point rests on that together with the restore-`required` kills. Not material. |
| RU-5a (clause b withdrawn) | HOLDS | Matches my finding that clause (b) is not established. RU-5 is retained and amended, not erased. |
| F-5 (new, LOW, FOLLOW_UP, CONFIRMED) | HOLDS | See note 1 below. |
| F-2 `impact` | HOLDS | The trigger is labeled HYPOTHESIS and both consequences are marked fail-closed. FOLLOW_UP is unchanged. |
| F-4 `impact` | HOLDS | It notes the exposure Moriarty reported in M-A-3. |
| RU-4 | HOLDS, one stale pointer | The CI wording is corrected to "all PR checks reported passing … (REPORTED by GitHub checks)", and CK-A-1 is added. It still reads "default not tested (F-1)". After the split, that gap is F-5, and F-1 is the test-name and structure defect. This is a cross-reference error in a reassurance. It changes no conclusion. |
| R-1 `edit` and `acceptance` | HOLDS | See note 2 below. |
| R-4 / R-5 | HOLDS | R-4 now links F-5 only. R-5 is FOLLOW_UP for the invariant wording only, with F-3 only. It has a note that the THIS_CHANGE evidence lines are folded into R-1. The contradiction between its disposition and its scope is gone. |
| P-9 (CK-A-1, ARCHIVE) | HOLDS | It matches the proposed disposition. |
| RU-7 and `notes.decision_statement` | HOLDS | See note 3 below. |
| RU-8 | HOLDS | Matches my returned observation and its reasoning. No action. |
| Builder-derived fields | HOLD | See note 4 below. |

_Table 2. Recheck result for each changed item in edition 8c4b4f72._

1. **F-5.**
   - Its proposition (no regression protection for the `default` value) is separate from F-1's. Splitting it out is the split the records rules call for, not inflation.
   - Its status is CONFIRMED on executed evidence: Moriarty's rerun `PASSED` with `Compiling` from its own tree, and Holmes's `nodefault` run passed.
   - The default-inserting consumer is labeled INFERENCE and was not executed.
   - FOLLOW_UP is correct. There is no present adverse consequence, and no consumer has been identified.
2. **R-1.**
   - The edit now says, per test, that the accepts-omitted test is the red-first bug-fix test and that the refuses-requested test is a preservation control. The control passes on the unfixed schema and is shown able to fail by removing `const`. This is correct: base already had `const: false`.
   - The acceptance check names the mutations for each test, requires a `Compiling` line from the test's own tree, and lists both default mutants as expected green.
   - Validation remains PROPOSED.
3. **The decision statement (RU-7 and `notes.decision_statement`).**
   - It names R-1 (F-1) with its PR-body evidence lines and acceptance check.
   - It names the alternative path, a written risk decision by the user, and says reviewers cannot supply it.
   - It lists the batched follow-ups F-2 to F-5 (R-2 to R-6).
   - It lists the four coverage limits.
   - The rendered top line of `CASE_FILE.md` is still the builder's bare "Decision: CHANGES_REQUIRED." The full statement is under RU-7 and Notes. Acceptable, as long as any public post quotes RU-7, not the bare line.
4. **Builder-derived fields.**
   - The decision is still CHANGES_REQUIRED, and `path_to_ready` is still `["F-1"]`.
   - The derived follow-ups are F-2, F-3, F-4 and F-5.
   - The reckoning shows LOW 4 and INFORMATIONAL 1, which matches five findings.
   - There is no open CRITICAL or HIGH finding, and no INVESTIGATE obligation.
   - The header phase now reads "issue (after decision check revisions)", which assumes this recheck. That is consistent if this recheck is accepted.

**Decision recheck.** CHANGES_REQUIRED HOLDS.

- The precedence is unchanged: no CRITICAL or HIGH finding is open; there is no decision-critical uncertainty; F-1 is the only REQUIRED_REPAIR.
- F-1 meets clause (a).
- F-2 and F-5 correctly fail the adverse-consequence rule and stay FOLLOW_UP.

**Recommendation: issue as drafted.**

- One non-blocking correction remains: RU-4's "default not tested (F-1)" should point to F-5. Fold it into the next edition if one is cut, or record it as a one-line erratum. It does not affect any finding, repair or the decision, so it does not need another recheck.
