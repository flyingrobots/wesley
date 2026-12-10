# Moriarty testimony: bs-wesley-1107-r2

Role: Moriarty (initial inquiry, round 2, delta basis). Plain voice. Pull request flyingrobots/wesley#1107. Review basis `DELTA_ANCESTOR` from `7d7e6ad36c3dda8dc49eabfae3a5340c3c59a2c3` to `cc534ef055ec2943859daf76975267b370be873e`; `git merge-base --is-ancestor` confirmed the ancestry.

This testimony contains attempts, findings and limits only. It gives no case verdict, no Repair Menu and no probe-graduation decisions. Paths starting with `evidence/` and `mutant-` are relative to CASE.

## What I read, ran and already knew

- Read: my role packet; `evidence/front_office/delta.diff` and `pr-body.r1-to-r2.diff`; `evidence/front_office/issue-1116.json` and `issue-1117.json`; from round 1, `prior-case/case.json` (findings F-1 to F-5, path to READY, decision) and `prior-case/MORIARTY.md`; at the candidate (`CASE/copy`), the test helpers and the two split tests in `crates/wesley-core/tests/generated_json_artifacts.rs`, the omitted-capabilities fixture, the schema, the CHANGELOG entry, and lines 50 to 60 of `AGENTS.md`.
- Not read: `CASE/HOLMES.md`, `CASE/WATSON*.md`, `CASE/BLIND_PASS.md`, any other role's evidence directory for this round, and any `baker-street/*` branch. Round-1 Holmes, Watson and decision-check papers under `prior-case/` were not opened; I used only the findings as recorded in `case.json`.
- Already knew: draft-07 treats `default` as an annotation; Ajv has a `useDefaults` option. I checked the latter by execution this round (M-A-5) and did not rely on memory for it.

## Execution and isolation basis

- Host macOS; no sandbox beyond scratch directories. No network used. Credentials not otherwise protected.
- Toolchain: cargo 1.100.1 (3acc79c0c 2026-11-05), rustc 1.100.1 (20ddd0171 2026-11-25), Homebrew. Node v26.13.1. Python `~/.local/bin/python3.13` for the runner and record writing.
- Private target: `evidence/moriarty/target`, used only by me, with `CARGO_INCREMENTAL=0` and `--locked`. All builds ran one after another, never at the same time.
- Every Rust run touched `crates/wesley-core/tests/generated_json_artifacts.rs` (or the probe file) first. Every log shows `Compiling wesley-core v0.4.0-alpha.2 (<that run's own tree>/crates/wesley-core)`. I checked this line for each run before reading its result.
- Trees: `evidence/moriarty/tree-head` (plain copy of `CASE/copy`, control); `evidence/moriarty/tree-probe` (copy of `CASE/copy` plus one probe test file); mutant fair copies made by `run_mutant.py` under `evidence/moriarty/runs/<name>/scratch`. `CASE/copy`, `CASE/prior-copy` and the repository checkout were not modified. The Ajv probe loaded modules from the checkout's `node_modules` by `NODE_PATH`, read-only.
- Mutant records: `CASE/mutant-moriarty-r2-<name>.json`. Patches: `evidence/moriarty/mutants/`. Patches were made with `git diff` in a throwaway repository (`evidence/moriarty/patchwork`) holding the candidate's schema.
- Nothing was deleted. Digests: `evidence/moriarty/SHA256SUMS`.

Repository identities checked with `git rev-parse`:

- The delta touches only `CHANGELOG.md` and `crates/wesley-core/tests/generated_json_artifacts.rs` (`git diff --stat`). `diff -r CASE/copy CASE/prior-copy` shows only those two files differ.
- Schema blob `68bc5d802c29216cc75e7498df18e5dbadf73520` at both `7d7e6ad3` and `cc534ef0`.
- Test file blob `2d4b54a16f104d92524040c418b78d4e464304dd` at both `76f339c1` and `cc534ef0`, so runs at `cc534ef0` stand for the commit the PR body names.
- `CHANGELOG.md` blob at the candidate: `711c4fcb84950de5baebce2b9fcbb3bfe952f035`.
- The schema file has exactly two versions on the candidate's history: `03534e38` (published 2026-07-05, equal to base) and `c306d9b5` (this PR).

## Mutant naming

Round 1 used `schema-requires-ambient-again` (`876fa868…`), `schema-network-allows-true` (`9b6ff502…`), `schema-network-default-true` (`5825da20…`) and `cli-ambient-serde-default-removed` (`126f430f…`). I recreated equivalent edits, but the patch bytes differ (my digests below), so under the naming rule none of the old names is reused. Every name below is new to the series.

## Attempts

### M-A-1: Control: do the split tests pass at the candidate?

- **Method:** `tree-head`, touch, `cargo test --locked -p wesley-core --test generated_json_artifacts`.
- **Outcome:** exit 0, 10 passed, including `target_descriptor_schema_accepts_omitted_capability_flags` and `target_descriptor_schema_refuses_requested_capabilities`. Compiling line names `tree-head`. No finding.
- **Artifact:** `evidence/moriarty/control-head.log` (`9429c45c…`).

### M-A-2: Does each split test go red under its own mutation, and only under its own? (F-1 re-check)

- **Hypothesis:** After the split, one test still covers both promises, or a test goes red for a mutation that is not its promise.
- **Method:** Six single-promise mutants at `cc534ef0`, each run in its own fair copy with `run_mutant.py` and the full `generated_json_artifacts` binary.
- **Oracle:** The accepts test must fail on each restored `required` entry and pass on each `const` removal; the refuses test the reverse.

| Mutant | Patch SHA-256 | Outcome | accepts test | refuses test | Failure text | Reading |
| --- | --- | --- | --- | --- | --- | --- |
| `schema-required-network-restored` | `19317f711c287baa7991f347d4dbf52f306a252eef6299b826b434806e4fd033` | FAILED 101 | FAILED | ok | `"requiresNetwork" is a required property` | KILLED, by the right test only |
| `schema-required-ambient-restored` | `eb42c9ccc084c9b26d10f63465952d53011a9d4e0f6a16258a7c4164e5d52080` | FAILED 101 | FAILED | ok | `"requiresAmbientFilesystem" is a required property` | KILLED, by the right test only |
| `schema-network-const-removed` | `01e08a81a8778f418ce1ae3595e91203f70a600b3e76ea5c632b4e58b03c4d92` | FAILED 101 | ok | FAILED | `target descriptor requesting network capability unexpectedly satisfied …` | KILLED, by the right test only |
| `schema-ambient-const-removed` | `4d2fe0a235449fd32c28c82037e6b253153ace8a399732c126facc104d928aa5` | FAILED 101 | ok | FAILED | `target descriptor requesting ambient filesystem capability unexpectedly satisfied …` | KILLED, by the right test only |
| `schema-base-restored` (whole schema replaced by `main`'s) | `727196c7af56c110b4c1ed39d4180b2fea93e957b619bc045b4a06c9a0a90d5f` | FAILED 101 | FAILED | ok | both `is a required property` errors | KILLED; refuses test passes on `main`'s schema |
| `schema-network-default-flipped-true` | `7e176d7ef0e97877c403bb77d0595021d8417bce93fcfd7c6bbb974e8aadb327` | PASSED 0 | ok | ok | none (10 passed) | SURVIVED (expected; F-5) |

  In every case the other nine tests passed, and the Compiling line named `runs/<name>/scratch`.

- **Outcome: NOT_REPRODUCED** for the hypothesis. Each split test carries one promise and is killed by the mutation of that promise only. The test names now state what the bodies check; neither name claims the `default` keyword.
- **PR body claims checked by these runs (EXECUTED at `cc534ef0`, test blob equal to `76f339c1`):** red against `main`'s schema with both "required property" errors; restoring either flag to `required` gives that flag's error; removing either `const` gives the quoted "unexpectedly satisfied" message; the refuses test passes on `main`'s schema; flipping the default leaves every test green. All held.
- **Artifacts:** `evidence/moriarty/runs/<name>/{result.json,stdout.txt,stderr.txt,applied.diff}`; result digests in `SHA256SUMS`.
- **Limits:** Mutation calibration at the candidate, not a historical reproduction of the author's runs (those remain REPORTED). One validator (jsonschema-rs 0.64.0, as locked). The default-removal mutant was not run this round; that no test reads `default` is SOURCE.

### M-A-3: Can the refuses test be fooled because it does not check why a descriptor is invalid?

- **Hypothesis:** `assert_schema_invalid` (`generated_json_artifacts.rs#L163-L171@2d4b54a1`) passes on any validation error. Each "true" copy omits the other flag, so if the other flag were required again, the copy would be invalid for that reason and a lost `const` would go unseen by this test.
- **Method:** Compound mutant `schema-network-const-removed-ambient-required` (`95696cfbbda65c9c4c6b346b332837ac4146669fb2d18638e5b0846e203dcc9f`): remove `const: false` from `requiresNetwork` and add `requiresAmbientFilesystem` back to `required`.
- **Outcome: CONFIRMED_FINDING (M-F-2).** The refuses test passed although network `true` is no longer refused by the schema on its own terms. The suite still went red, through the accepts test (`"requiresAmbientFilesystem" is a required property`). Compiling line names the mutant's tree.
- **Artifacts:** `evidence/moriarty/runs/schema-network-const-removed-ambient-required/`.
- **Limits:** Needs two edits at once; any single edit in M-A-2 is caught. The existing helper was used by other tests before this PR; the PR did not write it.

### M-A-4: Are the CHANGELOG's compatibility sentences true for the two schema copies that exist?

- **Claims attacked** (`CHANGELOG.md#L70@711c4fcb`): (a) `$id` unchanged; (b) "a validator holding an older copy still rejects a descriptor that omits either flag"; (c) "writing both as `false` is valid under every copy".
- **Method:** (a) source: `"$id"` line of the schema at `4a9b8a91` and `cc534ef0`. (b), (c): probe `evidence/moriarty/moriarty_r2_probe.rs`, run in `tree-probe`, validating five descriptors built from the fixture against `base-descriptor.schema.json` and `head-descriptor.schema.json` (each written by `git show` of that commit) with `jsonschema::draft7`. "Every copy" was taken to mean every version of the file in history; `git log` shows exactly two.
- **Results** (`evidence/moriarty/changelog-probe.log`, `47fc3223…`):

| Descriptor | Base schema | Candidate schema |
| --- | --- | --- |
| both flags omitted | invalid: both `is a required property` | valid |
| only `requiresNetwork` omitted | invalid: `"requiresNetwork" is a required property` | valid |
| only `requiresAmbientFilesystem` omitted | invalid: `"requiresAmbientFilesystem" is a required property` | valid |
| both `false` | valid | valid |
| `requiresAmbientFilesystem: true` | invalid: `false was expected` | invalid: `false was expected` |

- **Outcome: NOT_REPRODUCED** against (a), (b) and (c). `$id` is `https://wesley.dev/schemas/wesley-target-descriptor-v1.schema.json` in both versions. The older copy rejects omission of either flag alone, not only both. Both-false is valid under both versions. Ajv 8.20.0 gave the same verdicts on the fixture (M-A-5).
- **Limits:** Copies outside the repository history (for example whatever `wesley.dev` serves) were not examined. Two validators.

### M-A-5: Do JSON Schema validators insert `default`? (CHANGELOG claim (d))

- **Claim attacked:** "The `default` keyword is an annotation: JSON Schema validators do not insert it into the descriptor."
- **Method:** `evidence/moriarty/ajv-probe/probe.cjs` with the repository's own pinned dev dependency Ajv 8.20.0 (`package.json` line 84, `"ajv": "8.20.0"`), loaded from the checkout by `NODE_PATH`. It validates the omitted-flags fixture against the base schema, the candidate schema, and the `schema-network-default-flipped-true` schema, each with `useDefaults: false` and `useDefaults: true`, and prints `capabilities` after validation. Control: the jsonschema-rs probe in M-A-4 checked that validation left the value unchanged (it takes `&Value`, so it cannot change it).
- **Results** (`evidence/moriarty/ajv-probe/ajv.out`, `04113fef…`):
  - Candidate schema, `useDefaults: false`: valid; `capabilities` unchanged.
  - Candidate schema, `useDefaults: true`: valid; `capabilities` now contains `"requiresNetwork":false,"requiresAmbientFilesystem":false`. Ajv inserted the default.
  - Base schema, either setting: invalid, both "must have required property" errors.
  - Flipped-default schema, `useDefaults: true`: Ajv inserted `"requiresNetwork":true` and then rejected the descriptor: `/capabilities/requiresNetwork must be equal to constant`.
- **Outcome: CONFIRMED_FINDING (M-F-1)** against the general clause "JSON Schema validators do not insert it". The first clause ("an annotation") is accurate for draft-07; the jsonschema-rs part is accurate. The flipped-default result also executes the impact chain that round 1 recorded for F-5 as INFERENCE.
- **Limits:** One Ajv version; Ajv's documented option, not its default. The inserted value at the candidate is `false`, which agrees with `target verify`.

### M-A-6: Re-check of F-2 to F-5 at the candidate

- **F-1** (test name claims the default; one body joins two promises): the name no longer mentions the default, and each split body holds one promise (M-A-2). Not reproduced at the candidate.
- **F-2** (CHANGELOG lacks compatibility notes): the new sentences supply the unchanged `$id`, older-copy rejection, the portable both-false form, and the annotation point. (a) to (c) hold (M-A-4). The annotation sentence overstates (M-F-1). The remaining F-2 point, that readers of a validated descriptor must treat a missing key as `false`, is implied by "validators do not insert it" rather than stated; once that clause is qualified, the implication needs saying directly.
- **F-3** (PR body invariant too broad): the new PR body sentence limits itself to the two flags and names `timeoutMs` as a place they still disagree. The parts I could check hold: omission and explicit `false` are schema-valid (M-A-4) and `true` is refused (M-A-2, M-A-4). CLI behaviour for these cases was executed in round 1 (prior M-A-2) and `target.rs` is unchanged; I did not rerun the CLI. Minor wording point, not raised as a finding: "Both treat an omitted flag as `false`" is loose for the schema, which accepts omission and only annotates the default; the PR body's new last bullet says so itself.
- **F-4** (timeoutMs float and duplicate keys): files unchanged; tracked by issue #1116, whose acceptance names both cases. Not re-run.
- **F-5** (no test protects the default's value): still open, now disclosed in the PR body ("No test reads the value of `"default": false`. Removing it, or changing it to `true`, leaves every test green."). The flip half is confirmed by `schema-network-default-flipped-true` SURVIVED. The impact is now EXECUTED on that mutant with Ajv `useDefaults` (M-A-5): a flipped default makes a default-applying validator reject descriptors that omit the flag. Tracked by issue #1117. Removal is harmless under both validators: absence still means `false` to Ajv without insertion and to the verifier.

### M-A-7: Do any references to the old test name remain?

- **Method:** grep of `CASE/copy` for the old and new names; read of the PR body diff.
- **Outcome: NOT_REPRODUCED.** Only the two new definitions match. The PR body names the new tests.

## Findings

### M-F-1: The CHANGELOG says JSON Schema validators do not insert `default`; the repository's own Ajv does when asked

- **Related contract:** acceptance criteria "Docs and CHANGELOG match the behavior" and AGENTS.md "taking every claim from the code or from real command output" (`AGENTS.md#L55-L57@cc534ef0`).
- **Status:** CONFIRMED. **Basis:** EXECUTED (M-A-5), SOURCE (`CHANGELOG.md#L70@711c4fcb`).
- **Evidence:** `evidence/moriarty/ajv-probe/ajv.out` (`04113fef2b3bfbe4cd002ac31e7607ad8b3141b1a8decc0a9ad36f062dc3c019`), `probe.cjs`.
- **Impact:**
  - Trigger: a schema consumer validates descriptors with a validator that applies defaults, such as Ajv with `useDefaults: true`.
  - Affected: consumers of the published schema who read the CHANGELOG.
  - Consequence: they expect the flags to stay absent after validation, but the flags appear as `false`. At the candidate the inserted value matches the verifier, so I found no wrong verdict. The adverse part is the shipped claim itself: it is stated as a general fact, is not taken from real output, and real output contradicts it.
- **Severity:** LOW. A small inaccuracy in a shipped note; no wrong outcome at the candidate.
- **Prevalence:** UNKNOWN. No repository script validates descriptors with Ajv (grep of `scripts/` for `target-descriptor` and `useDefaults` found none).
- **Origin:** INTRODUCED (commit `cc534ef0`). **Intentionality:** NO (the PR body's matching bullet is correctly scoped to "the repository's validator"). **Disclosure:** UNDISCLOSED.
- **Proposed disposition:** REQUIRED_REPAIR. The finding is CONFIRMED and violates a recorded acceptance criterion (docs claims from code or real output), which is condition (a) of the adverse-consequence rule. The front office may instead read the sentence as a statement of draft-07 semantics, which would make it FOLLOW_UP.
- **Decision relevance:** Bears on the CHANGELOG acceptance criterion. Wording change only. An accurate form, from the M-A-5 output, would say that validators do not insert it by default, that a validator configured to apply defaults (for example Ajv's `useDefaults`) inserts `false`, and that a consumer must therefore treat a missing flag as `false`.
- **Next check:** Re-read the revised sentence against `ajv.out`.

### M-F-2: The refuses test accepts any validation error, so a compound regression can hide from it

- **Related claim:** the PR body calls `target_descriptor_schema_refuses_requested_capabilities` a preservation control for "`true` is refused".
- **Status:** CONFIRMED. **Basis:** EXECUTED (M-A-3), SOURCE (`generated_json_artifacts.rs#L163-L171,L771-L790@2d4b54a1`).
- **Impact:**
  - Trigger: one change removes a flag's `const` and also makes the other flag required again.
  - Affected: maintainers relying on the refuses test.
  - Consequence: the refuses test stays green. The suite still fails through the accepts test, so the regression is not missed overall.
- **Severity:** INFORMATIONAL. No combination I found gets past the whole suite.
- **Prevalence:** N/A. **Origin:** INTRODUCED (the copies are built from the omitted fixture), using a helper the PR did not write. **Intentionality:** UNKNOWN. **Disclosure:** UNDISCLOSED.
- **Proposed disposition:** FOLLOW_UP. No adverse consequence, so it cannot be REQUIRED_REPAIR.
- **Decision relevance:** None for the merge gate.
- **Next check:** If wanted, build each `true` copy with the other flag set to `false`, or check that the error names the flag's `const`.

## Faulty-probe corrections

None this round. No run reused a stale binary: each Compiling line names that run's own tree.

## Limits and vectors not tried

- I did not rerun the CLI (`target verify`) or the CLI mutant; `target.rs` and the CLI tests are byte-identical to round 1.
- No workspace-wide or preflight test run; no clippy run on the split tests.
- Two validators only: jsonschema-rs 0.64.0 and Ajv 8.20.0. No Python `jsonschema`.
- The `wesley.dev` copy of the schema and its update policy were not examined.
- The PR body sentence "each run printed a `Compiling wesley-core` line naming that scratch tree" describes the author's runs; it remains REPORTED. My runs follow the same procedure and show such lines.
- The PR body says the serde-default CLI mutation was a "round 0, in the worktree" run. I did not re-examine it; round 1 killed an equivalent mutant at `7d7e6ad3`, and the files involved are unchanged.
