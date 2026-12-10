# Decision check: bs-wesley-1107-r2

Role: decision checker, round 2. Plain voice. Draft checked: `case-papers/CASE_FILE.md` with case input sha256 `e587e8754fc3cb01970da368a6376820a47cdf738dbdcb888ca4eac1c33857a4` (`case.json`).

## Reviewer basis

- **Actual basis:** FRESH_AGENT. I am a new subagent context. I had no exposure to this round or to round 1 before this task. I did not write the target or any testimony.
- **Read:**
  - my role packet;
  - the draft case file and `case.json`;
  - `HOLMES.md`, `MORIARTY.md`, `WATSON_FIRST.md`, `WATSON_REPAIRS.md` and `BLIND_PASS.md`;
  - the Holmes and Moriarty Ajv scripts and outputs, and Moriarty's compound-mutant `result.json` and `stdout.txt`;
  - in `evidence/front_office/`: the PR snapshot body, the body diff, and issues 1052, 1116 and 1117;
  - from round 1: the `case.json` repair menu, and a grep of the round-1 papers for "insert".
- **Read with `git show` at cc534ef0:** CHANGELOG.md L60-L72, AGENTS.md (the Working section and L65), `docs/testing-standard.md` rule 6 and its ledger rows, `target.rs` L360-L375, the schema, the test helpers and the two split tests. I also compared the two fixtures as JSON.
- **Checked with git:** `git merge-base --is-ancestor 7d7e6ad3 cc534ef0` succeeded, and `git diff --stat` between them names only CHANGELOG.md and `generated_json_artifacts.rs`.
- **Ran** (EXECUTED; all artifacts are in `evidence/checker/`, with digests in `evidence/checker/SHA256SUMS`):

| Run | Tree / input | Command | Exit | Result |
| --- | --- | --- | --- | --- |
| head | `tree-head` (cp -R of CASE/copy) | touch test file; `cargo test --locked -p wesley-core --test generated_json_artifacts` | 0 | 10 passed. The Compiling line names `evidence/checker/tree-head` (`head-core.*`). |
| req-network | `tree-req-network`: the schema with `requiresNetwork` added to `capabilities.required` (`req-network.schema.diff`) | same, filter `target_descriptor_schema` | 101 | The accepts test FAILED with `"requiresNetwork" is a required property`. The refuses test passed. Compiling names this tree. |
| noconst-ambient | `tree-noconst-ambient`: the schema with `const` removed from `requiresAmbientFilesystem` | same | 101 | The refuses test FAILED with `target descriptor requesting ambient filesystem capability unexpectedly satisfied …`. The accepts test passed. Compiling names this tree. |
| Ajv | `ajv/checker_ajv.cjs`. Ajv 8.20.0 was loaded read-only by absolute path from the checkout's pnpm store. `$schema` was kept. Schemas came from `git show` of 4a9b8a91 and cc534ef0. | `node checker_ajv.cjs evidence/checker/ajv` | 0 | `ajv/checker_ajv.out` (`f3e33e06…`). Four omission variants against two schemas, each with `useDefaults` false and true. |

_Table 1. Checker runs. All used a private `CARGO_TARGET_DIR=evidence/checker/target` with `CARGO_INCREMENTAL=0`._

- **Environment.** cargo 1.100.1 and Node v26.13.1 on the macOS host. There was no sandbox beyond the scratch directories. No network was used. Nothing was deleted, and the trees are retained.
- **Not run:**
  - CLI tests;
  - a full preflight;
  - other validators.

  CI at cc534ef0 is REPORTED by the front office.
- **Sampling:** not performed. Cross-examination sampling was not assigned.

## Per-ID results

### F-6 (LOW, REQUIRED_REPAIR): HOLDS, with a narrow basis

- **Evidence that the sentence is false.** CHANGELOG.md L70 at cc534ef0 says: "The `default` keyword is an annotation: JSON Schema validators do not insert it into the descriptor." In my run, Ajv 8.20.0 with `useDefaults: true` and the head schema inserted the missing flags as `false` in every omission variant (`checker_ajv.out`, `head … useDefaults=true` rows). This matches Holmes's `ajv_defaults.out` and Moriarty's `ajv.out`. Ajv 8.20.0 is the version pinned in package.json (`"ajv": "8.20.0"`). The universal clause is REFUTED by execution.
- **Where the wording came from.** The round-1 checker judged it accurate (`prior-case/DECISION_CHECK.md` L181). Round-1 Watson had already noted Ajv `useDefaults` as an exception (`prior-case/WATSON_REPAIRS.md` L148). The origin field in the draft is accurate.
- **Adverse-consequence rule.** I checked this from the evidence, not from the testimony.
  - Clause (b), a named audience taking a wrong action, is not met. The inserted value is `false`, which is valid and matches `target verify`. All three roles and I agree on this.
  - Clause (c), loss of integrity or essential use, is not met.
  - Clause (a), violation of a recorded criterion, is met through the recorded acceptance criterion "Docs and CHANGELOG match the behavior". The CHANGELOG states a behavior of validators, and real output from the repository's own pinned validator contradicts it. The violation is CONFIRMED by execution.
- **Caveat on the AGENTS.md citation.** The draft also cites AGENTS.md "taking every claim from the code or from real command output". Read grammatically, that rule governs "the page that describes" changed behavior. The `CHANGELOG.md` entry is a separate clause of the same sentence (`AGENTS.md`, Working section). The acceptance-criterion summary in the header extends it to "docs claims", which arguably includes the CHANGELOG. Clause (a) does not depend on this second citation: the "Docs and CHANGELOG match the behavior" criterion carries it alone. I recommend that RU-2 lead with that criterion.
- **Opposing reading.** "Validators do not insert it" can be read as a statement of draft-07 semantics, with Ajv's default options as the norm. Under that reading the finding would be FOLLOW_UP. I do not adopt it. The sentence is unqualified, it names validators as a class, and it was not taken from any output. LOW severity and REQUIRED_REPAIR are consistent with the rule.

### R-1 (THIS_CHANGE, CHANGELOG): HOLDS AFTER ONE PHRASE IS CHANGED

I checked each claim in the RU-6 / R-1 replacement against executed output:

| # | Clause | Evidence | Result |
| --- | --- | --- | --- |
| 1 | "The `default` keyword is an annotation" | draft-07 semantics (SOURCE). The text is kept from the shipped sentence. | Holds |
| 2 | "read a missing flag as `false`, as `target verify` does" | `target.rs` L368-L371 `#[serde(default)] requires_network: bool` and the ambient equivalent (SOURCE). Holmes and the blind pass both ran `target_verify_accepts_descriptor_with_omitted_capability_defaults` green, and the blind mutants show the default drives the verdict (REPORTED to me; EXECUTED in this case). | Holds |
| 3 | "Ajv 8.20.0 leaves a missing flag out by default" | `checker_ajv.out`, head rows with `useDefaults=false`: both-omitted, network-omitted and ambient-omitted each stay absent and valid. Holmes and Moriarty cover both-omitted only. | Holds; now executed for single omission as well |
| 4 | "with `useDefaults: true`, adds both flags as `false`" | True when both flags are missing (`ajv_defaults.out` L2, `ajv.out` row 2, my both-omitted row). When one flag is missing, Ajv adds only that flag (`head network_omitted useDefaults=true`: before `requiresAmbientFilesystem`, after both). | **Inexact.** The sentence's subject is "a missing flag", so "adds both flags" overstates the single-omission case. |
| 5 | "the descriptor is valid either way" | All eight head rows are `valid`. | Holds for the current schema. The earlier copy rejects omission whatever the option (base rows), and the preceding CHANGELOG sentence already says so. |
| 6 | No general statement about validators | The text names only Ajv 8.20.0 and `target verify`. | Holds |

_Table 2. Each claim in the R-1 replacement wording, checked against executed output._

**Recommended wording**, every clause backed by `checker_ajv.out` and the sources above:

> The `default` keyword is an annotation; read a missing flag as `false`, as `target verify` does. Ajv 8.20.0 leaves a missing flag out by default and, with `useDefaults: true`, adds each missing flag as `false`; the descriptor is valid either way.

Add `evidence/checker/ajv/checker_ajv.out` to R-1's acceptance check: it is the only run of the single-omission rows.

R-1 resolves F-6 without widening scope. It also states directly the round-1 F-2 residue ("read a missing flag as `false`"). It invents no guarantee.

### F-1 (round 1 REQUIRED_REPAIR; now ACCEPTED as repaired): HOLDS

The old test is gone, and the two split tests match R-1 of round 1 (source at cc534ef0, L759-L791).

- **My runs.** Restoring `requiresNetwork` to `required` kills only the accepts test, with that flag's error. Removing the ambient `const` kills only the refuses test, with the ambient message. Both runs printed Compiling lines naming their own trees.
- **Other runs in this case.** Holmes (`runs/`), Moriarty (M-A-2) and the blind pass (B-A-2 to B-A-5) each ran their own schema mutant sets with the same kill pattern. Theirs and mine are the same method against the same validator, so they show the result replicates, not that it is independent.
- **PR body.** The body now carries per-test evidence (`pr-body.r1-to-r2.diff`).

### F-2 (round 1 FOLLOW_UP; now ACCEPTED as repaired except F-6): HOLDS

The `$id`, older-copy and explicit-`false` clauses each hold:

- jsonschema-rs results from Holmes, Moriarty and the blind pass;
- Ajv results from my run, with base rows: network-omitted invalid with only `requiresNetwork` required, ambient-omitted invalid with only `requiresAmbientFilesystem` required, and both-false valid under both copies. This is a second validator for claims (b) and (c).

The README half (round-1 R-3) remains a follow-up, now listed as R-4.

### F-3 (INFORMATIONAL; ACCEPTED as repaired): HOLDS

The "Invariant affected" paragraph of the PR body is now limited to the two flags and names `timeoutMs` (snapshot body).

One point that does not affect the decision, which Moriarty raised: "Both treat an omitted flag as `false`" is loose for the schema, which accepts omission and only annotates the default. The PR body does not ship.

### F-4 (LOW, FOLLOW_UP, PRE_EXISTING): HOLDS

The schema and `target.rs` are unchanged in the delta (`git diff --stat`). Issue #1116 is OPEN and has acceptance items for both cases.

### F-5 (LOW, FOLLOW_UP): HOLDS, as a judgment call

- No test reads the `default` value. This is executed by Holmes and Moriarty (the flip survives), and my head run is consistent with it.
- **The acceptance criteria.** I considered whether "Tests demonstrate the contract", together with #1052's "match … documented defaults", makes this REQUIRED_REPAIR.
- **Why FOLLOW_UP still holds.** At head the value is correct (SOURCE, schema L62/L67). Under draft-07 the value does not change any verdict. The only executed harm needs a future edit of the value plus a consumer that uses `useDefaults`. That is a regression-protection gap, not a present mismatch.
- **Tracking.** Issue #1117 tracks it and is `blocked_by` #1052.

### F-7 (INFORMATIONAL, FOLLOW_UP): HOLDS

- The checklist line is stale (snapshot body). Neither `pr-api.json` nor the author response mentions 1116 or 1117: `grep -c` returned 0 for both.
- The impact claim is accurate. AGENTS.md L65 reads "Follow-on work is filed as issues, not left in comments.", and the issues exist. The PR body does not ship.

Minor point: Holmes's H-F-2 marks this DISCLOSED "in the author's PR comment", but the supplied comment names neither issue. The draft's N/A is closer to the facts.

### F-8 (INFORMATIONAL, FOLLOW_UP): HOLDS

Moriarty's `schema-network-const-removed-ambient-required` `result.json` shows exit 101. In its `stdout.txt` the refuses test is `ok` and the accepts test is FAILED. I read the source of `assert_schema_invalid` (L163-L171), which passes on any validation error. The suite as a whole still catches the mutant, so there is no adverse consequence.

### F-9 (WITHDRAWN): HOLDS, but the withdrawal basis overstates

- **What rule 6 asks.** It asks the author to "State in one sentence where the expected value comes from". It does not say where. The ledger (testing-standard L316, L332) records that inherited tests do not name oracles. Some files carry in-code oracle headers (`cli_canon.rs` L3, `directive_definitions.rs` L4); `generated_json_artifacts.rs` has none, as `git grep` confirms.
- **What the PR body actually says.** It never names an oracle or an oracle class: it does not contain "oracle" or "specified". It does state where the expected values come from:
  - "Problem": `target verify` accepts omission;
  - "Approach": "Keep the CLI's existing contract and change the schema to match it";
  - "Invariant affected";
  - `Closes #1052`.
- **My conclusion.** That meets rule 6's text, so the withdrawal holds. The withdrawal_basis should not say the body "states the oracle (specified: …)", because that classification is the front office's own reading. Proposed wording: "The PR body states where each expected value comes from (Problem, Approach and Invariant affected: the CLI's existing contract under #1052). Rule 6 does not require the statement to be in code."

### F-10 (INFORMATIONAL, FOLLOW_UP): HOLDS

I compared the two fixtures as JSON. Besides the two flags, the omitted fixture also lacks `command.args` and the `wesley.schema-operations/v1` input. Every capability mutant run in this case, including mine, failed with a message naming its flag.

RU-7's sentence "kept FOLLOW_UP since no user acceptance is needed for an INFORMATIONAL item" mixes the two dispositions: either FOLLOW_UP or ACCEPTED with a stated basis is permitted. This does not affect the decision.

## Record defects found

1. **E-1 is cited but not recorded.** F-6's `origin` says "that was an Agency error (see E-1)", but `case.json` `errata` is `[]` and ERRATA.md is empty. Proposed erratum E-1:
   - **Original assertion:** round-1 decision check, `prior-case/DECISION_CHECK.md` L181: "'validators do not insert default' is accurate for draft-07 and for jsonschema-rs as used here", which accepted round-1 R-2's proposed CHANGELOG text.
   - **Correction:** as a statement about validators in general, it is refuted. Ajv 8.20.0 with `useDefaults: true` inserts the defaults (Holmes `ajv_defaults.out`, Moriarty `ajv.out`, checker `checker_ajv.out`). Round-1 R-2 was PROPOSED and was never checked against output.
   - **Affected decisions:** none retroactively, because round 1's decision rested on F-1. It is the origin of F-6 in round 2.
2. **Holmes's Ajv note is wrong** (proposed erratum for the record, not an edit to testimony). Holmes says Ajv 8's default class "does not register the draft-07 meta-schema" and therefore deletes `$schema`. Moriarty's probe and mine compile the schema with `$schema` kept, and give the same results. This has no effect on any conclusion.
3. **Repair-ID collisions.** F-5's `tracking` field, the header scope and the decision statement use round-1 IDs ("R-4's witness-count guard", "no acceptance item for R-3", "R-3, R-4 (F-5) and R-6 (F-4)"). This round's menu reuses R-3 and R-4 for different repairs. Prefix the round-1 IDs, for example "round-1 R-4".
4. **Repair menu details.**
   - R-3 is an edit to issue #1117, but is typed `CI`. `DOC` fits better, as Watson proposed; there is no ISSUE type.
   - R-4's finding is F-2, which is ACCEPTED, so R-4 is not among the batched FOLLOW_UP findings. Yet the decision statement says "Batched follow-ups F-4, F-5, F-7, F-8, F-10 (R-2 to R-6)". Either attach R-4 to F-5/#1117, since #1117 carries it, or say R-4 is a follow-up residue of ACCEPTED F-2.
   - None of these changes the decision.
5. **Decision statement wording.** "Round-1 findings F-1, F-2 and F-3 are repaired and verified" should say that F-2 is repaired except for F-6 and the README residue (R-4).

## Probe dispositions (P-1 to P-5): HOLD

- **All five are ARCHIVE.** No maintained-test destination is proposed, so the promotion gates in records do not apply.
- **P-5 note (W-P-9).** Single-flag CLI refusal has no maintained test, but `check_capabilities` is unchanged in this delta and the both-true CLI test asserts both codes. This is not decision-critical.
- **New archive item.** My runs (`evidence/checker/`) are calibration and claim checks, so ARCHIVE.

## Coverage, precedence and decision

- **Precedence.** There are no CRITICAL or HIGH findings and no INVESTIGATE items. The one active REQUIRED_REPAIR is F-6, which is LOW and meets clause (a). The decision rules therefore give CHANGES_REQUIRED, not BLOCKED or INVESTIGATION_REQUIRED.
- **Path to READY.** It is R-1 (F-6), or a recorded maintainer acceptance of F-6. That acceptance must come from the user, and the draft says so correctly. The path is minimal and complete.
- **Coverage limits.** The decision statement names them:
  - delta basis;
  - two validators;
  - no local preflight, with CI REPORTED;
  - external consumers not examined.

  I add one: single-flag `useDefaults` behavior was executed only by the checker.
- **Acceptance criteria at cc534ef0:**

| Criterion | Status at cc534ef0 |
| --- | --- |
| #1052 (1) and (2) | Met. Holmes, Moriarty and the blind pass EXECUTED. My head run is consistent. |
| Schema and CLI default agreement | Met |
| No narrowing | Met within one fixture body and two validators (blind B-A-1; my base/head Ajv rows) |
| Tests demonstrate the contract | Met, with F-5 as a follow-up |
| Docs and CHANGELOG match the behavior | **Not met**, because of F-6 |
| AGENTS.md and the standards | Met as far as examined (F-9 withdrawn; clippy and rustfmt by Holmes and the blind pass) |

_Table 3. Acceptance criteria and their status at cc534ef0._

**Exact draft decision checked:** CHANGES_REQUIRED at cc534ef055ec2943859daf76975267b370be873e. Path to READY: R-1 (F-6).

## Recommendation

Revise and recheck. The changes are narrow, and the decision value stays CHANGES_REQUIRED:

1. Amend R-1 and RU-6 to say "adds each missing flag as `false`", and add `evidence/checker/ajv/checker_ajv.out` to R-1's acceptance.
2. Record erratum E-1 (record defect 1). Optionally record the Holmes Ajv-note erratum (record defect 2).
3. Restate F-9's withdrawal_basis as proposed above.
4. Optionally fix record defects 3 to 5.
5. Lead RU-2 with the "Docs and CHANGELOG match the behavior" criterion.

None of these changes a finding's status, severity or disposition. A recheck can therefore be limited to confirming that the edits match this report. When the author applies R-1, the merged sentence must be rechecked against `checker_ajv.out` and the Holmes and Moriarty outputs, not against this proposal.

## Recheck

- **Edition rechecked:** `case.json` e0fb8521df51891a76945c9f6b573c1aed185b1f8b2b993fa2329801fcbb0fa7. I recomputed the canonical sha256 and it matches the header of `case-papers/CASE_FILE.md` and `manifest.json` `current`.
- **Scope:** only the revisions listed in RU-8. Same reviewer basis as above, with no new execution. Each revised field is compared below with this check's recommendations and with `evidence/checker/ajv/checker_ajv.out`.

| Item | Result | Note |
| --- | --- | --- |
| R-1 edit and acceptance | HOLDS | The wording is now "adds each missing flag as `false`". Every clause maps to executed output, and the acceptance cites `checker_ajv.out` and says to check the merged sentence, not the proposal. |
| F-6 decision_relevance | HOLDS | It rests on clause (a) through "Docs and CHANGELOG match the behavior", cites AGENTS.md only as support, and states that (b) and (c) are not met. Status, severity and disposition are unchanged. |
| F-6 origin points to E-1 | HOLDS | E-1 now exists. |
| E-1 | HOLDS | It preserves the original assertion, corrects it, cites the three Ajv outputs, and leaves the round-1 decision unaffected. |
| E-2 | HOLDS | It matches my record defect 2. |
| F-9 withdrawal_basis | HOLDS | It no longer claims the body names an oracle class. |
| Round-1 ID prefixes (header scope, F-5 tracking) | HOLDS | The scope now reads "Round-1 follow-ups round-1 R-3, …", which repeats "round-1" but is unambiguous. |
| R-3 typed DOC; R-4 labeled as F-2 residue | HOLDS | |
| Decision statement | HOLDS | F-2 is described as repaired apart from F-6 and the README residue. The path to READY is unchanged: R-1 (F-6), or a maintainer's written acceptance. |
| RU-6 | **FAILS (stale)** | RU-6 still quotes the superseded wording "adds both flags as `false`". It still maps that clause only to the Holmes and Moriarty both-omitted outputs. RU-8 says the R-1 wording changed, but it does not say that RU-6 is superseded. A reader of the rulings sees two different R-1 texts. |
| RU-2 | Not revised (minor) | It still leads with AGENTS.md. F-6's own field now carries the correct basis, so this is cosmetic. |

_Table 4. Recheck of the RU-8 revisions in edition e0fb8521._

- **Decision.** No finding's status, severity or disposition changed. `path_to_ready` is `["F-6"]` and the decision is CHANGES_REQUIRED, both unchanged and still correct.
- **Recommendation: issue after one more edit.** Either amend RU-6 to quote the current R-1 wording and cite `checker_ajv.out`, or have RU-8 state that the R-1 text quoted in RU-6 is superseded by `notes.repair_menu` R-1. That is a text-consistency edit only and needs no further recheck beyond confirming it. Optionally, have RU-2 lead with the Docs/CHANGELOG criterion.

Confirmation (edition f3bb5729): HOLDS. I verified the digest f3bb5729af12272659b519b550368e24e0dc19e65c4c82b728b85c01839fe55e (it matches CASE_FILE.md and manifest.json) and diffed the record against e0fb8521. RU-8 now states that RU-6's R-1 text and RU-2's AGENTS.md lead are superseded. The only other change is `header.phase`, from "issue (after decision check revisions)" to "issued", which is a procedural field. My recommendation is to issue CHANGES_REQUIRED with path to READY R-1 (F-6), as drafted.
