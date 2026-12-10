# Decision check: wesley-pr1101-r1

- Case: wesley-pr1101-r1, round 1, series github:flyingrobots/wesley/pull/1101. Plain voice.
- Head checked: 3e3f045c3696381b9cc5737bdbb8ece9386dbcbd; base and merge base 4a9b8a91c79142d504bec45305dccf5e326c4072.
- Draft checked: `case.json` as rendered in `papers/CASE_FILE.md` (case-input-sha256 04e78126597fac9e34e29b4ef2238947f4a53ade6fb4172d6fcf8b5f699c56b3).
- Exact draft decision: CHANGES_REQUIRED, path to READY [F-1, F-2], follow-ups [F-3, F-4].
- Checked: 2026-12-10, about 03:00Z.

## Reviewer basis

- Actual reviewer basis: FRESH_AGENT. I started in a new context and took no part in the inquiries, the adjudication or the repairs.
- Prior exposure: none. I did not author the PR. The PR author's session may share the same human principal as the front office, as the case header says.
- Read: the checker packet; `case.json`; `papers/CASE_FILE.md` (header, rulings, path to READY, probe triage); `PROVISIONAL_ADJUDICATION.md`; `WATSON_REPAIRS.md` in full; the needed parts of `HOLMES.md`, `MORIARTY.md` and `WATSON_FIRST.md`; the PR body snapshot; the full source diff; base `schema_directives.rs`; head `directive_definitions.rs` (lowering), `schema_delta/fields.rs` and `wesley-bin/src/schema.rs`; the issue #1031 snapshot (`evidence/moriarty/probes/issue-1031.txt`); CHANGELOG lines 120-192 at head; `docs/testing-standard.md` lines 60-72; the probe outputs, mutant records, Watson's patches and every `result.json`, stdout and stderr cited below.
- Frozen testimony digests match `frozen-testimony.sha256` (HOLMES 2aa04176..., MORIARTY b05b5f64..., WATSON_FIRST a2be692b...). WATSON_REPAIRS matches the digest in `case.json` notes (fa94cbdd...). The PR body matches b1d2125a....
- Sampling of SUPPORTED claims: not used. Cross-examination was not assigned.

## Execution in this check

Two fresh detached worktrees at the head, created with `git -C ~/git/wesley worktree add --detach`, each with its own cold `CARGO_TARGET_DIR`. Local macOS host, no sandbox beyond the worktrees, network available, no credentials used. Nothing in `~/git/wesley` was edited apart from the worktree registrations that command adds.

| Run | Worktree and patch | Command | Exit | Result |
| --- | --- | --- | --- | --- |
| K-1 | `wt-probe`, head plus `tests/checker_probe.rs` (copy of `checker_probe.rs`, sha256 54e4640e...) | `CARGO_TARGET_DIR=target-probe cargo test -p wesley-core --test checker_probe -- --nocapture --test-threads=1` | 0 | 6 passed, 0 failed |
| K-2 | `wt-option-a`, head plus Watson's `option-a-test-plus-mutant.patch` (sha256 78648083..., which is W-R-1a plus W-R-2a) | `CARGO_TARGET_DIR=target-option-a cargo test -p wesley-core` | 0 | 24 test binaries, 225 passed, 0 failed; the W-R-2a test ran and passed |

_Table 1. Runs in this check. Outputs: `probe-head.{stdout,stderr,exit}` (stdout sha256 70cc3768...), `option-a-fullcrate.{stdout,stderr,exit}` (stdout sha256 dc619ac0...). Both target directories were cold, so the stale-build fault in W-P-5 cannot apply._

What K-1 established at head, by execution:

- `Float = -0` and `Float = -0.0` lower to equal IR and equal registry hashes (both `-0.0`).
- `Float = 9007199254740993` and its decimal form lower equal (both `9007199254740992.0`).
- 2^63, -(2^63 + 1) and 2^64 in integer form lower equal to their decimal forms.
- `normalize_schema_sdl("type Query { q(a: Float = 1): Boolean }")` gives `q(a: Float = 1.0)`.
- An `Int` default of 2^31 on a directive definition is refused ("received an integer outside the 32-bit range"). On a field argument (2^31), an input field (2^63) and a root-operation argument (2^31) it lowers without error.
- A non-finite integer-form `Float` default (1 followed by 400 zeros) is refused on a directive definition, a field argument and an input field.

## Per-ID results

### Findings

| ID | Result | Evidence and reasoning |
| --- | --- | --- |
| F-1 | HOLDS | Mechanism confirmed from the source diff (`float_or_list_value_to_json` sends every `IntValue` through `f64`) and by the executed outputs: Holmes `probe-base.stdout` vs `probe-head.stdout` (`@d.a=1` becomes `1.0`, hash 87c8dd99... becomes e480e03c...; `-0` becomes `-0.0`; 2^53+1 rounds), Moriarty `probes/base.stdout` vs `head.stdout` (hash 5c01ba1f... becomes a6ea8538...), Moriarty `norm-*.stdout` and K-1 for normalized SDL. Base `directive_value_to_json` parsed `i64` first, so in-range values were integers. The PR body says "Output for every other input is unchanged", which is false. Adverse-consequence rule: met under (a), a violation of acceptance criterion 6, and (b), a consumer who stores hashes would not re-baseline. The mutant survives the PR's tests and the whole crate (mutant-run-1: 23 passed; mutant-run-2: all suites pass). Severity HIGH is defensible: the registry hash is a declared contract boundary that "other systems store and compare" (`docs/testing-standard.md`), and the repository marks such changes in bold in its CHANGELOG. MODERATE could also be argued; the decision does not change either way, because REQUIRED_REPAIR already blocks READY. |
| F-2 | HOLDS | K-1 and Holmes `probe-head.stdout` (`int_field_arg_big`, `int_input_field_big`): field-argument and input-field `Int` defaults outside 32 bits lower at base and head; only directive-definition defaults are checked. The PR body's failure mode "An `Int` default outside 32 bits is still refused, as before" is unscoped, so it violates acceptance criterion 6, which names failure-mode claims. REQUIRED_REPAIR for the wording is justified even at LOW. |
| F-3 | HOLDS | Holmes `nested_obj_*` and `usage_*` show string vs number at head as at base. #1031's acceptance does not require these paths. FOLLOW_UP is correct, and both option texts already narrow the invariant. |
| F-4 | HOLDS, with erratum E-C-1 | The refusal and the misnamed area/message are confirmed (Holmes `nonfinite_field_arg`, Moriarty M-A-5, K-1). The mechanism understates the scope: base also lowered a non-finite integer-form default on a directive-definition argument as a string (Holmes `red-base.stdout`, failure of `float_directive_default_rejects_non_finite_integer_literal`: "got: Ok(WesleyIR ..."). The disposition is unaffected. |

### Rulings

| ID | Result | Evidence |
| --- | --- | --- |
| RU-1 | HOLDS | As F-1. Two executed probes with different inputs and code (Holmes, Moriarty) over one shared source reading. |
| RU-2 | HOLDS | `red-base.stdout`: "20 passed; 3 failed", all three assertion failures, not setup. `green-head.stdout`: "23 passed; 0 failed". `full-head.stdout`: every suite passes. `git show --stat 49dcca84` contains both the source and the test file. |
| RU-3 | HOLDS | PR tests at head plus K-1 (2^63, -(2^63+1), 2^64). The PR's `Int` guard passed at base (it is among the 20) and at head. |
| RU-4 | HOLDS | As F-2. |
| RU-5 | HOLDS | `run-watson-option-b-pin-kills-mutant/stdout.txt`: `left: Some(Number(1))`, `right: Some(Number(1.0))`, which matches the mutant's `expected_red` ("lowers to JSON 1 instead of 1.0"). The library was rebuilt from the patched file, which is newer than the earlier build, and the failure value proves the mutant was active. KILLED is correctly recorded. |
| RU-6 | HOLDS | `run-watson-option-a-pin-at-head` built in 0.44 s, and its stdout is byte-identical to the with-fix run (both sha256 05b1e0dd...). The cold re-run failed with `left: Some(Number(1.0))`, `right: Some(Number(1))`. |

### Material reassurances

| Reassurance | Result | Basis |
| --- | --- | --- |
| #1031's acceptance for values outside i64 is met by the PR | HOLDS | Executed (PR tests, K-1). |
| `Int` directive-definition range check unchanged | HOLDS | Executed (PR guard on both revisions, K-1). |
| Tests execute behavior; no string-search tests | HOLDS | Source of the added tests: they lower, compare IR and hashes, and match errors. The 32-bit test checks a refusal message with `contains`, which is an output assertion, not a source search. |
| Emitters do not depend on the JSON spelling of defaults (M-A-9) | HOLDS within its source-only scope | `git grep`: codec, Rust and TypeScript emitters use only `default_value.is_some()`. See the note on schema diff below. |

### Repairs and the new claims in their wording

| ID | Result | Notes |
| --- | --- | --- |
| W-R-1a | HOLDS; validation strengthened | K-2 ran the whole wesley-core crate with W-R-1a plus W-R-2a: 225 passed, 0 failed. Watson had not run this combination on the full crate. |
| W-R-2a | HOLDS | Oracle (#1031 "Ordinary behavior elsewhere is preserved") is quoted accurately and does not depend on the implementation. RED at head, cold target; GREEN with the fix (Watson); GREEN in the full crate (K-2). |
| W-R-3a | HOLDS | Every clause checked: values outside i64 "used to lower as a `u64` integer or a string" (`red-base.stdout`: `Number(9223372036854775808)`, `String("18446744073709551616")`); after the fix they equal the decimal form (PR tests, K-1); non-finite literals "used to lower as a string" and are now refused, on all three positions (base: Holmes and Moriarty probes plus `red-base.stdout`; head: K-1); in-range values unchanged (W-R-2a, K-2, and the W-R-1a branch is identical to base's `i64` branch). |
| W-R-1b | FAILS on one claim; the assertions HOLD | The test is validated: it passes at head and kills the mutant. Its oracle comment says "the decision recorded in #1031: a Float default lowers to a floating-point JSON number whatever its spelling". Issue #1031 records no such decision. Its acceptance covers values outside i64 only, and its "Safe intermediate state" says "Ordinary behavior elsewhere is preserved", which points the other way. The GraphQL specification 3.5.2 citation is apt (integer input coerced to Float). Repair: see E-C-2. |
| W-R-2b | HOLDS | Executed backing for each clause: `1` becomes `1.0`, `-0` becomes `-0.0`, 2^53+1 rounds as its decimal form does (K-1), the normalized SDL changes (Moriarty `norm-*`, K-1), and values above i64 and non-finite literals behave as stated. Watson's supporting citation of "CHANGELOG lines 128, 190" for the bold-and-regenerate convention is slightly wrong: line 128 has neither bold text nor a regenerate instruction; lines 189-190 have both. This affects only the rationale, not the proposed text (E-C-4). |
| W-R-3b | HOLDS | "Each now matches its decimal form": executed for `1`, `0`, `[1, 2]`, `-0`, 2^53+1 (W-R-1b run, K-1). "Output for defaults of other types is unchanged": true at source for successful lowering, because non-`Float` types take the unchanged `directive_value_to_json`. One side effect: in both field paths the declared type is now built before the default, so for input that has both an invalid type and an invalid default, the error reported first may differ. This is informational and does not make the sentence false for lowered output. |
| W-R-4 | HOLDS | K-1 executed each stated case, including a root-operation argument. |
| W-R-5 | HOLDS | Holmes `nested_obj_int`, `usage_int` at head. |
| W-R-4f, W-R-5f, W-R-6, W-R-6f | HOLD as FOLLOW_UP | Proposed only; they do not gate this decision. |

### Probe dispositions

| ID | Result | Notes |
| --- | --- | --- |
| P-1 | HOLDS | Print-only; ARCHIVE is right. |
| P-2 | HOLDS | MINIMIZE_THEN_PROMOTE. Both extractions are validated by RED/GREEN or a mutant kill with cold targets. Contract oracles: W-R-2a's holds; W-R-1b's needs the E-C-2 correction before the test is promoted. |
| P-3 | HOLDS as PROPOSED | The normalize assertion folded into W-R-1b is validated. The 2^64 normalize case and the option-(a) assertion "`Float = 1` stays `Float = 1`" are PROPOSED and not run. `case.json` P-3 mentions only the first; see E-C-5. Optional; it does not block this decision. |
| P-4 | HOLDS | Calibration record. Same name, same patch digest c4e60cea... in both records, as the series rule requires. |
| P-5 | HOLDS | Faulty trial, archived. It establishes nothing. |

### Decision and path to READY

- Precedence: no BLOCKED disqualifier. No non-negotiable bar is recorded, and the defect has a bounded repair either way. No decision-critical uncertainty remains for INVESTIGATION_REQUIRED: the unexamined areas (`cargo xtask preflight`, other crates' suites, CLI end to end, per-type hashes, a redeclared `scalar Float`) do not bear on whether changes are required. Established required repairs exist (F-1, F-2). **CHANGES_REQUIRED HOLDS.**
- Path to READY: **FAILS in form.** The records require a non-READY decision to name, in one place, the exact minimal set of repair IDs, each tied to its findings. `path_to_ready` and the rendered "Path to READY" list only [F-1, F-2]. The repair IDs are spread over the finding `repair` fields, and F-1's field cites a global "R-1" that is not defined anywhere in the record. The path also needs the human gate under option (b). Proposed statement (E-C-3):
  - F-1: either option (a), W-R-1a + W-R-2a + W-R-3a; or option (b), W-R-1b (with E-C-2 applied) + W-R-2b + W-R-3b, plus the maintainer's explicit, recorded decision to accept a hash change for every integer-form `Float` default. Recording it on #1031 also reconciles its "Ordinary behavior elsewhere is preserved".
  - F-2: W-R-4.
  - Then a recheck at the repaired head, which must include CI (`cargo xtask preflight` was claimed by the PR and was not examined in this case).
- Coverage: the decision statement should keep the NOT EXAMINED row visible. It does, in the coverage matrix.

## Observation returned for investigation, not a finding

`crates/wesley-core/src/domain/schema_delta/fields.rs` line 247 reports any change in `default_value` as `breaking: true` with a Major semver bump. Under option (b), a library consumer who keeps IR lowered by an earlier release and runs `diff_schema_ir` against IR from this head would see a breaking, major "default value changed" for every unchanged `Float = 1`-style argument. The CLI's `schema diff` lowers both sides with the same build (`wesley-bin/src/schema.rs` lines 105-111), so it is not affected. Basis: SOURCE and INFERENCE only; not executed. This adds weight to F-1's existing impact and to W-R-2b's "must regenerate" instruction. It creates no new obligation.

## Proposed errata

- **E-C-1 (F-4 mechanism).** Original: "A non-finite integer-form Float default on a field argument or input field, which base lowered (as a string), is now refused". Correction: "on a directive-definition argument, field argument or input field". Evidence: `evidence/holmes/red-base.stdout` (base result `Ok` for the directive-definition case); K-1. Affected decision: none.
- **E-C-2 (W-R-1b oracle comment).** Original: "and the decision recorded in #1031: a Float default lowers to a floating-point JSON number whatever its spelling." Correction: drop the clause, or cite the place where the maintainer records the option-(b) decision once it exists. Evidence: `evidence/moriarty/probes/issue-1031.txt`. Affected: the P-2 promotion under option (b); the path to READY.
- **E-C-3 (path to READY).** Add the repair-ID path above to `path_to_ready`, or to the decision notes, so the rendered paper states it in one place. Replace "R-1" in F-1's `repair` field, and the "R-1" mentions in F-3 and F-4, with the option sets, or define R-1 as that alternative group. Affected: the form of the decision statement, not its value.
- **E-C-4 (W-R-2b rationale, WATSON_REPAIRS).** "CHANGELOG lines 128, 190" should read "CHANGELOG lines 189, 190" for the bold-and-regenerate convention. Rationale text only.
- **E-C-5 (P-3).** Record that the option-(a) normalize assertion is also PROPOSED and not run.

## Recommendation

**Revise and recheck.** The decision value, CHANGES_REQUIRED, holds, and so do all four findings and their dispositions. Before the decision is issued, the front office should:

- apply E-C-2, because a repair carries a false factual claim;
- apply E-C-3, so the decision names its repair IDs and the option-(b) human gate in one place.

E-C-1, E-C-4 and E-C-5 are small corrections to the record. A narrow recheck of the edited fields is enough; it does not need a new investigation.

## Unresolved or not checked here

- `cargo xtask preflight`, other crates' suites, CLI hash and diff end to end, per-type hashes, a redeclared `scalar Float`: not examined in this case, and not run by me.
- Option (b) has not been run against the whole crate. Only its one test ran (Watson). It adds a test and changes no source, so the risk is low, but it is not verified.
- The schema-diff observation above has not been executed.

## Retained resources

- `evidence/checker/wt-probe` and `evidence/checker/wt-option-a`: Git worktrees registered in `~/git/wesley`. Remove them with `git -C ~/git/wesley worktree remove --force <path>` when the case closes. `wt-option-a` carries an applied patch, so it needs `--force`.
- `evidence/checker/target-probe` (750 MB) and `evidence/checker/target-option-a` (1.1 GB).
- Nothing deleted.
