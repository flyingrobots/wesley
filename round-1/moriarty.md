# Moriarty report: wesley-pr1101-r1

Role: Moriarty (initial inquiry, fresh context). Plain voice.
Target: flyingrobots/wesley#1101 at head `3e3f045c3696381b9cc5737bdbb8ece9386dbcbd`, base `4a9b8a91c79142d504bec45305dccf5e326c4072`.

## Execution and isolation basis

- Host: local macOS (Darwin 25.6.0, aarch64), rustc/cargo 1.100.1. No sandbox. Network available; no credentials used. Separation is by git worktree only.
- Head runs: scratch worktree `bs-wesley-1101/tree-moriarty` (detached at head). Probe test files were copied into `crates/wesley-core/tests/` and removed afterwards; `git status --short` was empty at the end.
- Base runs: my own worktree `evidence/moriarty/base-copy`, created with `git -C ~/git/wesley worktree add --detach ... 4a9b8a91`, target dir `evidence/moriarty/base-target`. It still holds copied probe files and the head test file; it is case scratch, not a source of record.
- Mutants: `~/.agents/skills/baker-street/scripts/run_mutant.py` fair copies under `evidence/moriarty/mutant-run-{1,2}`, target dir `evidence/moriarty/mutant-target`.
- Every cargo run was bounded with `timeout` and `-p wesley-core`. Commands are in `probes/COMMANDS.txt`.
- Read: packet, PR diff (base..head), PR body snapshot, issue #1031 (`probes/issue-1031.txt`), `schema_directives.rs`, `schema_fields.rs`, `directive_literal.rs`, `normalized_sdl.rs` (default rendering), `ir.rs` (canonical JSON, registry hash), downstream emitter uses of `default_value`, repo `AGENTS.md` and `CHANGELOG.md` excerpts.
- Not read: `docs/testing-standard.md` in full; sibling reports (none seen).

## Evidence manifest

| ID | Locator | Identity |
| --- | --- | --- |
| S1 | repo:crates/wesley-core/src/adapters/apollo/schema_directives.rs@head | blob 365f0c1122b6b28c74e697827cf9256c2e38952b (base blob ee8ffc4809ac6a919f2ebaa4e968f03d8c0a6823) |
| S2 | repo:crates/wesley-core/src/adapters/apollo/schema_fields.rs@head | blob efd18174e53b88d5cc1a4edb36a1db77ae0a7c0d |
| S3 | repo:crates/wesley-core/tests/directive_definitions.rs@head | blob 708e64ae0a3bf0c958cc0629bd9798872f1b2bb0 |
| S4 | repo:CHANGELOG.md@head (line 70) | blob 34f8496282afc01773e8e6c8941ad0fffcb1b3d6 |
| S5 | repo:crates/wesley-core/src/adapters/apollo/directive_literal.rs@head | blob 337ddb204e85115b56f40f750dc4c7014b08c707 |
| S6 | repo:crates/wesley-core/src/domain/normalized_sdl.rs@head (L175-L184, L360) | blob 0f8fd9d71a9ba3350d6cff31bfe675441894a52a |
| S7 | repo:crates/wesley-core/src/adapters/apollo/directive_application.rs@head (L22) | blob b9ba17322463a007a764e7235cab78eb5a227a6a |
| S8 | evidence/front_office/pr-body.md | sha256 b1d2125a... (per header) |
| E1 | probes/moriarty_probes.rs | sha256 7e92f56a65032cf77be4358a5cca063ef29aa157d44bff6619bbf0a4d0a39f3f |
| E2 | probes/head.stdout | sha256 116ab65a99465609ba40e22d31a6dcd2fb8f01a94e93917b4e595f6640033ecc |
| E3 | probes/base.stdout | sha256 347e28f5c4debcd9954928a3dff5c64af3d7339c5f9e4c278237541588e5362c |
| E4 | probes/moriarty_normalize_probe.rs | sha256 8af8b0b0b7e3f64bdc7fd7b0517894a6b3fdba9409873590700f6c3417a1a66c |
| E5 | probes/norm-head.stdout / probes/norm-base.stdout | sha256 ccfdecaf... / 06a958fe... |
| E6 | probes/green.stdout / probes/red.stdout | sha256 3d36946a... / 982a0d91... |
| E7 | probes/float-in-range-keeps-i64.patch | sha256 c4e60cea9ea4fc109f32f43638951045f2aa880209108f8e1f6c9127000fb263 |
| E8 | mutant-run-1/result.json, mutant-run-2/result.json | sha256 c40581f7... / 58012690... |
| E9 | probes/issue-1031.txt (retrieved 2026-12-10 via gh) | sha256 7d931e25cbae1e2998be55b7bd5665233d5385898da4bd8b0a80f0e7b37912f9 |

## Attempts

### M-A-1: in-range integer-form Float defaults (`= 0`, `= 1`, `= -5`, `[1, 2]`)

- Hypothesis: the new typed path sends every `IntValue` under a `Float` type through `f64`, so in-range integer-form defaults, not only those outside i64, change their JSON, contradicting the PR's "Output for every other input is unchanged".
- Contract attacked: PR body "Format and API compatibility"; CHANGELOG line; issue #1031 "Ordinary behavior elsewhere is preserved".
- Method: lower the same schema at base and head (directive argument, field argument, input field, list); print `defaultValue` fragments of canonical JSON and the registry hash. Control: the decimal-form spelling at both revisions.
- Outcome: CONFIRMED_FINDING (M-F-1). Base: `"defaultValue":1`, `0`, `-5`, `[1,2]`, hash `5c01ba1f...`. Head: `1.0`, `0.0`, `-5.0`, `[1.0,2.0]`, hash `a6ea8538...`. The decimal-form control hashes `a6ea8538...` on both revisions, so only the integer form moved. Additional cases (M-A-4 rows): `Float = -0` went from `0` to `-0.0`; `Float = 9007199254740993` (inside i64) went from exact `9007199254740993` to `9007199254740992.0`.
- Artifacts: E1, E2, E3.
- Limits: one toolchain; serde_json with `preserve_order`, no `arbitrary_precision`.

### M-A-2: Float field inside an input-object-typed default literal

- Hypothesis: the declared type of `r: R = {max: 18446744073709551616}` is `R`, not `Float`, so the untyped helper still turns the nested Float into a string.
- Outcome: CONFIRMED_FINDING (M-F-3). At head the integer form gives `{"max":"18446744073709551616"}`, the decimal form `{"max":1.8446744073709552e+19}`; hashes differ (`fddd9c79...` vs `4281ef57...`). Same at base. PRE_EXISTING, not fixed by this PR.
- Artifacts: E1, E2, E3.

### M-A-3: Float argument in a directive application

- Hypothesis: applications use `directive_value_to_json` untyped (S7 L22), so `@w(x: 18446744073709551616)` and `@w(x: 18446744073709551616.0)` still differ.
- Outcome: CONFIRMED_FINDING (M-F-3). Hashes differ at head (`1e3af920...` vs `37afb59a...`), unchanged from base. Outside the issue's stated scope ("defaults"), inside the PR's stated invariant wording.
- Artifacts: E1, E2, E3.

### M-A-4: non-Float types must not take the Float path; Int range check

- Hypothesis A: `ID`, custom scalars and `Int` defaults outside i64 are unchanged. Result: unchanged at head (ID and custom scalar remain strings; Int stays as before). NOT_REPRODUCED for a regression.
- Hypothesis B: the "Int retains its 32-bit range check" claim covers field arguments and input fields too. Result: CONFIRMED_FINDING (M-F-2). `type Query { q(a: Int = 2147483648): Boolean }` and `input I { f: Int = 9223372036854775808 }` lower successfully at both base and head, producing `2147483648` and `9223372036854775808`. The 32-bit check (S5 `check_int_range`) applies to directive-definition defaults and directive usages; the PR's own Int guard test exercises only directive definitions.
- Also observed: list coercion `[Float] = 18446744073709551616` and nested `[[Float]]` now lower to numbers (base: strings). `Float = null` unchanged.
- Artifacts: E1, E2, E3.

### M-A-5: non-finite integer-form Float on field arguments and input fields

- Hypothesis: these positions previously accepted the literal and now refuse it; the refusal is labelled as a directive error.
- Outcome: CONFIRMED_FINDING (M-F-4). Base: lowers, default stored as string `"1000...0"`. Head: `LoweringError { area: "directive", message: "Invalid finite float directive argument '1000...'" }` for both a field argument and an input field.
- Artifacts: E1, E2, E3.

### M-A-6: normalized SDL output

- Hypothesis: `normalize_schema_sdl` renders defaults from the lowered JSON (S6 L175-L184, L360), so the M-A-1 change also reaches normalized SDL.
- Outcome: CONFIRMED_FINDING (part of M-F-1). `q(a: Float = 1)` normalizes to `Float = 1` at base and `Float = 1.0` at head. Also observed, a base defect fixed by this PR: at base, `Float = 18446744073709551616` normalized to the String literal `"18446744073709551616"`; at head to `1.8446744073709552e+19`. Both re-lower.
- Artifacts: E4, E5.

### M-A-7: replay of author's RED/GREEN claim

- Method: head `directive_definitions.rs` run against base sources (base-copy worktree), and at head.
- Outcome: NOT_REPRODUCED as a defect; the claim holds. RED: `20 passed; 3 failed` (exit 101), the three failures are assertion panics at test lines 575, 619, 646 (diagnostic, not setup). GREEN: `23 passed; 0 failed` (exit 0). The single-commit claim (`49dcca84` holds tests and fix) was not independently checked beyond the PR body; not attempted.
- Artifacts: E6.

### M-A-8: mutant `float-in-range-keeps-i64`

- Patch (E7): in `float_or_list_value_to_json`, return the old i64 JSON number when the integer literal parses as i64, otherwise use the f64 path. This restores base output for every in-range integer-form Float default while keeping the PR's outside-i64 fix.
- `expected_red`: a test asserting that an in-range integer-form Float default lowers to the same IR, canonical JSON and registry hash as its decimal form.
- Outcome: the mutant SURVIVED. Run 1 (`--test directive_definitions`): PASSED, `23 passed; 0 failed`. Run 2 (whole `wesley-core` suite): PASSED, exit 0, 24 `test result: ok` lines, none failed. No test in the crate pins the behavior that actually changes for ordinary schemas (M-F-1). Not recorded as KILLED.
- Artifacts: E7, E8, `mutant-float-in-range-keeps-i64*.json`, `mutant-run-{1,2}/stdout.txt`.

### M-A-9: downstream consumers of `default_value`

- Method: source inspection, `git grep` for `default_value` outside wesley-core.
- Outcome: NOT_REPRODUCED. `wesley-emit-codec`, `wesley-emit-rust`, `wesley-emit-typescript` test only `is_some()`; generated code does not depend on the value's JSON spelling. Source basis only.

## Findings

### M-F-1: integer-form Float defaults inside the i64 range also change IR, canonical JSON, registry hash and normalized SDL; the PR and CHANGELOG say they do not

- Related claims: PR body "Lowered output changes for one input class: a finite Float default written in integer form outside i64 ... Output for every other input is unchanged" (S8); CHANGELOG line 70 frames the change as about literals outside i64 (S4); issue #1031 "Ordinary behavior elsewhere is preserved" (E9). Acceptance criterion: "the PR description's compatibility and failure-mode claims are accurate".
- Status: CONFIRMED. Basis: EXECUTED (M-A-1, M-A-6, M-A-8) and SOURCE (S1 `float_or_list_value_to_json` sends every `IntValue` to `float_literal_to_json`; serde_json writes an f64 as `1.0`).
- Evidence: base `"defaultValue":1` hash `5c01ba1f...`; head `"defaultValue":1.0` hash `a6ea8538...` (E2, E3). Normalized SDL `Float = 1` becomes `Float = 1.0` (E5). `Float = -0` becomes `-0.0`; an in-i64 value above 2^53 (`9007199254740993`) now rounds to `9007199254740992.0`, where base kept it exact.
- Impact: a schema with any integer-form Float default (for example `limit: Float = 10`, `ratio: Float = 0`) → downstream consumers who store or pin registry hashes, canonical IR bytes or normalized SDL → those values change on upgrade, while the PR body states that output for every other input is unchanged and the CHANGELOG describes only the outside-i64 case. A consumer relying on the stated claim would not expect or re-pin the hash change. The new behavior is self-consistent (integer and decimal spellings now agree, which matches the PR's stated invariant); the defect is the inaccurate compatibility statement, plus no test pinning the changed behavior (M-A-8).
- Severity: HIGH, proposed. Rationale: an undisclosed change of registry hash and canonical IR for a common input class is a compatibility failure for the named downstream audience, and this repository's CHANGELOG records hash changes explicitly (for example lines 123, 128, 190). If the front office judges the disclosure gap alone as bounded, MODERATE is the floor; the acceptance-criterion violation stands either way.
- Prevalence: UNKNOWN in the field. In this repository no tracked schema or fixture contains an integer-form Float default (`git grep` found only the new tests), which explains why no golden file changed.
- Origin: INTRODUCED. Intentionality: UNKNOWN (the PR text indicates the author believed only outside-i64 inputs change). Disclosure: UNDISCLOSED to downstream consumers and reviewers; the PR body states the opposite.
- Proposed disposition: REQUIRED_REPAIR (violates a recorded acceptance criterion). Next check: decide whether in-range integer-form Floats should lower as `1.0` (consistent with the invariant, needs CHANGELOG and PR body correction and a pinning test) or keep base output (would reintroduce the inconsistency for in-range values). Either way add a test that kills `float-in-range-keeps-i64` or its inverse.

### M-F-2: "Int retains its 32-bit range check" is true only for directive-definition defaults; field-argument and input-field Int defaults have no range check

- Related claims: CHANGELOG line 70 "while `Int` retains its 32-bit range check", in a sentence covering directive arguments, field arguments and input-object fields; PR body failure mode "An `Int` default outside 32 bits is still refused, as before."
- Status: CONFIRMED. Basis: EXECUTED (M-A-4) and SOURCE (S5 range check reached from directive paths only).
- Evidence: `q(a: Int = 2147483648)` and `input I { f: Int = 9223372036854775808 }` lower without error at base and head (E2, E3).
- Impact: reviewers and consumers reading the CHANGELOG → believe out-of-range Int defaults on fields are refused → they are accepted and stored as wide integers. Behavior is unchanged by this PR; the new text overstates it.
- Severity: LOW (documentation accuracy; no behavior regression). Origin: behavior PRE_EXISTING; inaccurate claim INTRODUCED. Intentionality: UNKNOWN. Disclosure: N/A.
- Proposed disposition: REQUIRED_REPAIR for the wording, since it violates the acceptance criterion on accurate claims; the missing field-level Int check itself is FOLLOW_UP. Also note the asymmetry: Float field defaults now get a finiteness refusal, while Int field defaults get no range check.

### M-F-3: equivalent Float spellings still diverge inside object-literal defaults and in directive applications

- Related claims: PR "Invariant affected: Equivalent spellings of the same finite Float value lower to the same IR, canonical JSON and registry hash" (stated without scope). Issue acceptance is narrower (defaults of Float type).
- Status: CONFIRMED. Basis: EXECUTED (M-A-2, M-A-3), SOURCE (S1 typing considers only the top-level declared type; S7 untyped applications).
- Evidence: object-literal default hashes `fddd9c79...` vs `4281ef57...`; application hashes `1e3af920...` vs `37afb59a...` (E2), identical behavior at base (E3).
- Impact: a schema author writing `R = {max: 18446744073709551616}` or `@w(x: 18446744073709551616)` → gets a string-valued Float in IR and a hash different from the decimal spelling. Bounded to values outside i64 (and, after M-F-1, inside i64 too: `{max: 1}` gives `1` while a top-level `Float = 1` gives `1.0`, which was not probed directly but follows from S1).
- Severity: LOW. Origin: PRE_EXISTING (the in-range object case is a new inconsistency relative to top-level defaults; INFERENCE, not executed). Disclosure: UNDISCLOSED; the invariant sentence implies a wider guarantee.
- Proposed disposition: FOLLOW_UP for the code; the PR body's invariant wording could be scoped to top-level defaults.

### M-F-4: new refusal of oversized integer-form Float defaults on field arguments and input fields is labelled as a directive error, and the CHANGELOG does not list the new refusal

- Related claims: PR failure mode "A Float literal too large for f64 ... is refused with a LoweringError instead of being stored as a string" (disclosed in the PR body); CHANGELOG line 70 (silent on it).
- Status: CONFIRMED. Basis: EXECUTED (M-A-5), SOURCE (S1 `float_literal_to_json` hard-codes area `"directive"` and "directive argument" text).
- Evidence: base lowers both schemas; head returns `LoweringError { area: "directive", message: "Invalid finite float directive argument '1000...'" }` for a field argument and an input field.
- Impact: a schema that previously lowered now fails (rare input) → user sees an error naming a directive argument for a field default, which misdirects the fix. The repository marks new refusals as Breaking in its CHANGELOG (for example line 176); this one is not mentioned there.
- Severity: LOW. Origin: INTRODUCED. Intentionality: YES for the refusal (PR body), UNKNOWN for the label. Disclosure: DISCLOSED in the PR body; UNDISCLOSED in the CHANGELOG.
- Proposed disposition: FOLLOW_UP (message/area), with an optional CHANGELOG mention.

## Faulty-probe corrections

None. The M-A-1..M-A-6 probes print observations and contain no assertions; their oracle is the base/head comparison and the decimal-form control, applied by reading E2/E3/E5. The mutant runs used a shared `mutant-target` cargo directory (fast incremental builds, 22 s and 14 s); the 23-test result in run 1 confirms the patched test binary actually ran.

## Limits and untried vectors

- Not attempted: verifying the single-commit claim against git history (`49dcca84` contents); `cargo xtask preflight`; other crates' test suites; `wesley` CLI output (`schema hash`) end to end; registry per-type hashes (`compute_type_registry_hashes`) beyond the whole-IR registry hash; Wasm/browser path.
- Not probed directly: in-range object-literal Float (`{max: 1}`) vs top-level `Float = 1` divergence (M-F-3, INFERENCE).
- Severity of M-F-1 depends on how the front office weighs disclosure versus behavior; the execution evidence is not in doubt.
- Stateful code review reference: not applicable; the change has no polling, retries, saved evidence, readiness decisions or generated recovery commands.
