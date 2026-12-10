# Holmes report: wesley-pr1101-r1 (initial inquiry)

Case: `wesley-pr1101-r1`. Series `github:flyingrobots/wesley/pull/1101`, round 1. Tier: standard. Plain voice.
Head `3e3f045c3696381b9cc5737bdbb8ece9386dbcbd`; base and merge base `4a9b8a91c79142d504bec45305dccf5e326c4072`.
Report written 2026-12-10 (UTC).

## Basis

**Read.** I read the packet. I read the PR body snapshot at `evidence/front_office/pr-body.md`. I read issue #1031 through `gh issue view`, read-only. I read the full diff from base to head: `CHANGELOG.md`, `schema_directives.rs`, `schema_fields.rs` and `tests/directive_definitions.rs`. I also read these sources:

- the untyped helper `directive_value_to_json`;
- `directive_literal.rs`, the literal type checker that owns the Int 32-bit check;
- the caller of that checker in `directive_usage.rs`;
- `to_canonical_json` and `compute_registry_hash` in `domain/ir.rs`;
- the IR structs in `crates/wesley-ir/src/ir.rs`;
- every caller of `directive_value_to_json` and of `argument_parts_from_input_value`;
- `AGENTS.md` and `docs/testing-standard.md` for the test rules and the status of the registry hash.

**Ran.** All runs were on this host in this case. The only isolation was separate worktrees and target directories.

- A probe test, `holmes_probe.rs`, run at head (in my own worktree `evidence/holmes/wt-head`) and at base (in `tree-base`). The test file was identical in both runs.
- The head revision of `tests/directive_definitions.rs`, run against the base sources. This is the RED replay.
- The same file run at head. This is the GREEN replay.
- The full `cargo test -p wesley-core` at head.

**Not inspected.**

- `cargo xtask preflight`. I did not run it.
- Consumers outside wesley-core, such as the CLI `schema hash` and `schema diff`. I did not execute them.
- The earlier PR comment that records the author's first red/green run.

**Already knew.** Nothing case-specific.

## Evidence manifest

| ID | Locator | Identity |
| --- | --- | --- |
| H-E-1 | repo:crates/wesley-core/src/adapters/apollo/schema_directives.rs@head | blob 365f0c1122b6b28c74e697827cf9256c2e38952b |
| H-E-2 | repo:crates/wesley-core/src/adapters/apollo/schema_fields.rs@head | blob efd18174e53b88d5cc1a4edb36a1db77ae0a7c0d |
| H-E-3 | repo:crates/wesley-core/tests/directive_definitions.rs@head | blob 708e64ae0a3bf0c958cc0629bd9798872f1b2bb0 |
| H-E-4 | repo:CHANGELOG.md@head | blob 34f8496282afc01773e8e6c8941ad0fffcb1b3d6 |
| H-E-5 | repo:crates/wesley-core/src/adapters/apollo/directive_literal.rs@head | blob 337ddb204e85115b56f40f750dc4c7014b08c707 |
| H-E-6 | repo:crates/wesley-core/src/domain/ir.rs@head | blob 7e54141442010eb817ea66c806dd0c4c269867a3 |
| H-E-7 | repo:docs/testing-standard.md@head | blob e16d84e477a3692842335f94ad28d1887a68f2e8 |
| H-E-8 | evidence/holmes/holmes_probe.rs | sha256 0a765c526cc11d478ecaa546e536a21b7c0602b6a4aba2f4f21462de211769b6 |
| H-E-9 | evidence/holmes/probe-head.stdout / .stderr | sha256 672c0ac4e3ba55ccb4dbdde899ef8b52fd379f5205d3d70edda0e5aa7bb5cae9 / 8b23092f3f30b9545379e7be6c58e0d0ec87fc89955b14fca5e21ee4025d876f |
| H-E-10 | evidence/holmes/probe-base.stdout / .stderr | sha256 49544ed670ccb7e4a7831cc0c3dcf2254309b52f0f4a0c8476cb26f73f596f8c / cf646b62afbbe046303473d72d411f2a4775a526ab4857896252259380a155d5 |
| H-E-11 | evidence/holmes/holmes_red_directive_definitions.rs | the head test file, byte-identical (git blob 708e64ae0a3bf0c958cc0629bd9798872f1b2bb0); sha256 27f6918a87b6f9fe30b7311610eaac58431853946cf4c0f8b98a848ffc682247 |
| H-E-12 | evidence/holmes/red-base.stdout / .stderr | sha256 aa813075e88e16ac64df80b5d1945ff1577979b851243410a9387bfad6b99bd7 / fdee2853f1d837c00c6f35737caa2567bd21c27ca9b0ae9b6b659c6f9911e323 |
| H-E-13 | evidence/holmes/green-head.stdout / .stderr | sha256 b7e3330ba5f1cd62c6728df38ff9d293a73dce94ef3b515537873ac4c5c786f1 / 85fae05ba23d7b51a0d6fb3062458a6df3a8e2d04a31fb2c594d281c0bed9353 |
| H-E-14 | evidence/holmes/full-head.stdout / .stderr | sha256 f400b3bfaa97cb2c89c3e627d21acba27b42513a37f87d5fe62bf30403fa5445 / 4da3b42e32829edac1d4f059ac59179c3d1bd703bb15e02adc600932a0dc777b |

_Table 1. Evidence for this report, with full digests._

### Commands

All commands ran with the rustc 1.100.1 toolchain on macOS aarch64. Each ran under `timeout 900`, except the full run, which ran under `timeout 580`. Network access was available, and no new crates were fetched beyond the normal build.

| Run | Working directory | Command | Exit status |
| --- | --- | --- | --- |
| Probe at head | `evidence/holmes/wt-head` | `CARGO_TARGET_DIR=evidence/holmes/target-head cargo test -p wesley-core --test holmes_probe -- --nocapture` | 0 |
| Probe at base | `tree-base` | Same command, with `CARGO_TARGET_DIR=evidence/holmes/target-base` | 0 |
| RED | `tree-base`, with the head test file added as `tests/holmes_red_directive_definitions.rs` | `cargo test -p wesley-core --test holmes_red_directive_definitions` | 101: 20 passed, 3 failed |
| GREEN | `wt-head` | `cargo test -p wesley-core --test directive_definitions` | 0: 23 passed, 0 failed |
| Full | `wt-head`, with the probe file present | `cargo test -p wesley-core` | 0: 25 result lines, 225 passed, 0 failed |

_Table 2. Commands run in this case. The full-run count includes the one probe test._

**Cleanup.** I removed the two files I had added under `tree-base`, using literal paths, and `tree-base` is clean again. I kept copies in `evidence/holmes`. The worktree `evidence/holmes/wt-head` and both target directories remain; they hold about 2 GiB.

## Claims

**H-C-1.** The fix and its tests landed in one commit, `49dcca84`.

- Assessment: SUPPORTED. Basis: SOURCE.
- Evidence: `git show --stat 49dcca84` lists `schema_directives.rs`, `schema_fields.rs` and `tests/directive_definitions.rs`. The CHANGELOG change is in `0d8d5815`.

**H-C-2.** RED replay: the head test file, run against the base sources, gives 20 passed and 3 failed. The three new Float tests fail, and the Int guard passes.

- Assessment: SUPPORTED. Basis: EXECUTED (H-E-11, H-E-12).
- The failures are diagnostic, not setup failures:
  - two are `assert_eq` failures on the IR or on the directive definitions;
  - the non-finite test panics with `expected LoweringError ..., got: Ok(...)`.
- Limit: this replay runs at the merge base `4a9b8a91`, not at the `origin/main` the author used.

**H-C-3.** GREEN at head gives 23 passed and 0 failed.

- Assessment: SUPPORTED. Basis: EXECUTED (H-E-13).

**H-C-4.** Integer-form and decimal-form Float defaults outside i64 now lower to equal IR, equal canonical JSON and equal registry hashes. This holds on directive-definition arguments, field arguments and input-object fields, for both scalar and list types.

- Assessment: SUPPORTED within the tested inputs. Basis: EXECUTED (H-E-13) and SOURCE (H-E-1, H-E-2).
- The tested inputs were 2^63, ±2^64 and the list `[±2^64]`.
- The probe also shows that a single value coerced to `[Float]` now agrees between the two forms (probe `single_as_list_*`). At base the integer form lowered to a string.

**H-C-5.** The typed path also covers root-operation arguments.

- Assessment: SUPPORTED. Basis: SOURCE.
- `schema_roots.rs` builds operation arguments through `argument_parts_from_input_value`. The PR body does not mention these arguments.

**H-C-6.** "Lowered output changes for one input class... Output for every other input is unchanged." (PR body, "Format and API compatibility")

- Assessment: REFUTED. Basis: EXECUTED (H-E-9, H-E-10) and SOURCE.
- At head, every integer-form literal for a declared `Float` or `[Float]` goes through `f64`, and `serde_json::Number::from_f64` serializes it with a fractional part. Integers inside i64 are included.

| Probe input | Base output | Head output |
| --- | --- | --- |
| `Float = 1`, `[Float] = [1, 2]`, `Float = 0`, a field argument `= 1`, an input field `= 1` | `1`, `[1,2]`, `0`, `1`, `1` | `1.0`, `[1.0,2.0]`, `0.0`, `1.0`, `1.0` |
| Registry hash of the same schema | `87c8dd99…329a` | `e480e03c…8e50` |
| `Float = -0` | `0` | `-0.0` |
| `Float = 9007199254740993` (2^53 + 1, inside i64) | exact | `9007199254740992.0` |

_Table 3. Output for inputs that the PR body describes as unchanged._

The new head output does match the decimal form, which is consistent. But the input class is all integer-form Float defaults, not only those outside i64.

**H-C-7.** The CHANGELOG entry matches the actual behavior.

- Assessment: REFUTED, in part. Basis: SOURCE and EXECUTED.
- The entry describes only "finite integer-form literals outside `i64`". It omits two changes:
  - the output and hash change for integer-form Float defaults inside i64 (see H-C-6);
  - integer-form Float defaults too large for `f64` are now refused with a `LoweringError`. They used to lower as a string. The probe `nonfinite_field_arg` shows `Ok` with a string at base and `LoweringError` at head.
- The PR body discloses the refusal. The CHANGELOG does not.

**H-C-8.** "Equivalent spellings of the same finite `Float` value lower to the same IR, canonical JSON and registry hash." (PR body, "Invariant affected")

- Assessment: REFUTED as a general statement. SUPPORTED for top-level defaults. Basis: EXECUTED (H-E-9).
- Float-typed values inside input-object literals still diverge at head:
  - default `{max: 18446744073709551616}` gives the string `"18446744073709551616"`;
  - the decimal form gives the number `1.8446744073709552e+19`;
  - `[{max: [2^64]}]` behaves the same way;
  - so the two spellings get different hashes.
- Directive applications such as `@d(a: 18446744073709551616)` with `a: Float` also still diverge.
- The PR does not claim these sites, and issue #1031 names definition defaults, so this is a scope limit rather than a regression.

**H-C-9.** "An `Int` default outside 32 bits is still refused, as before." (PR body, "Failure modes")

- Assessment: SUPPORTED for directive-definition arguments. REFUTED for field arguments and input-object fields. Basis: EXECUTED and SOURCE.
- At both base and head, `ok(x: Int = 9223372036854775808)` and `input R { n: Int = 2147483648 }` lower without error.
- The 32-bit check lives in `directive_literal::check_int_range`, which only `directive_usage.rs` reaches, for directive definitions and usages.
- This is not a regression. The PR body's sentence is broader than the behavior.

**H-C-10.** The tests execute behavior, and none is a string-search test.

- Assessment: SUPPORTED. Basis: SOURCE.
- Each test calls `lower_schema_sdl`. The tests assert the IR, the canonical JSON, the hash, or a refusal. `message.contains("32-bit")` reads a refusal message, which `docs/testing-standard.md` line 88 permits. No test reads documentation or source text.

**H-C-11.** No public Rust API changed.

- Assessment: SUPPORTED. Basis: SOURCE.
- The new functions are private or `pub(super)`. `directive_value_to_json` keeps its signature.

**H-C-12.** The Int range check is unchanged by the PR.

- Assessment: SUPPORTED. Basis: SOURCE and EXECUTED.
- The Int path still goes through the untyped helper and `check_literal`. The guard test passes at both revisions.

**H-C-13.** "The page that describes changed behavior is updated."

- Assessment: UNRESOLVED. Basis: SOURCE.
- I found no documentation page in `docs/` that describes how default values are lowered. Only the CHANGELOG changed.

## Findings

### H-F-1. Undisclosed IR and registry-hash change for every integer-form Float default

- **Related claims:** H-C-6, H-C-7. Issue #1031, "Safe intermediate state": "Ordinary behavior elsewhere is preserved."
- **Status:** CONFIRMED. Basis: EXECUTED (H-E-9 against H-E-10) and SOURCE (H-E-1, `float_or_list_value_to_json` → `float_literal_to_json`).
- **Impact.** Any schema with a Float default written as an integer, such as `Float = 0` or `[Float] = [1, 2]`, lowers to different IR. Its `defaultValue` changes from `1` to `1.0`, and its canonical JSON, registry hash and `schema_id` change with it. Downstream systems that store or compare registry hashes see a changed hash for an unchanged schema, and `docs/testing-standard.md` line 68 names the hash as "a value other systems store and compare". The PR body says this class is unchanged, and the CHANGELOG does not mention it. Values inside i64 that are above 2^53 also lose exactness: 2^53 + 1 becomes 2^53.
- **Severity:** HIGH. This is a compatibility failure in a stored, compared output, and the target audience was told it would not happen. The new output is internally consistent, which mitigates correctness but not compatibility or disclosure.
- **Prevalence:** UNKNOWN in user schemas. Small integer-form Float defaults are an ordinary GraphQL spelling. No fixture in the repository contains one, so no existing test catches the change. The full wesley-core suite passes at head.
- **Origin:** INTRODUCED.
- **Intentionality:** UNKNOWN. The PR states that other inputs are unchanged, which suggests the author did not intend this change.
- **Disclosure:** UNDISCLOSED to the PR reviewers, to CHANGELOG readers and to downstream consumers.
- **Disposition:** REQUIRED_REPAIR. The finding violates a recorded acceptance criterion (the CHANGELOG and PR description must be accurate) and the issue's "ordinary behavior preserved" condition, and downstream consumers would act on a wrong compatibility statement.
- **Decision relevance:** acceptance criteria 6 (CHANGELOG and PR accuracy) and 2.
- **Next check.** The front office should choose between two directions:
  - (a) Keep integer-form literals that fit i64 as integer JSON numbers, which preserves old output. This removes the hash change, but integer form and decimal form then differ inside i64, as they did at base.
  - (b) Keep the new behavior, then disclose it in the CHANGELOG and the PR body, and add a regression test that pins the in-range output.

  Either direction is open to the maintainer. Option (b) may need maintainer sign-off under the "Behavior change" category in the PR template.

### H-F-2. Float values inside input-object literals and directive applications still lower inconsistently

- **Related claims:** H-C-8.
- **Status:** CONFIRMED. Basis: EXECUTED (probes `nested_obj_*`, `list_obj_int`, `usage_*`; identical at base and head).
- **Impact.** A schema author who writes `{max: 18446744073709551616}`, or the same value as a directive-application argument, gets string-valued IR and a hash that differs from the decimal spelling. This contradicts the invariant that the PR body states in general terms.
- **Severity:** MODERATE. The inconsistency is real but bounded, and it leaves things no worse than at base.
- **Prevalence:** UNKNOWN.
- **Origin:** PRE_EXISTING. The PR exposes it by stating an invariant broader than the fix.
- **Intentionality:** N/A.
- **Disclosure:** UNDISCLOSED.
- **Disposition:** FOLLOW_UP. Issue #1031 scopes the work to definition defaults. The PR body's invariant wording could be narrowed in this change.
- **Decision relevance:** does not block issue #1031's acceptance. It bears on acceptance criterion 6, the accuracy of the PR description.

### H-F-3. PR body overstates the reach of the Int 32-bit check

- **Related claims:** H-C-9.
- **Status:** CONFIRMED. Basis: EXECUTED (probes `int_field_arg_big`, `int_input_field_big`) and SOURCE (H-E-5).
- **Impact.** A reviewer who reads "An `Int` default outside 32 bits is still refused" believes that field arguments and input fields are refused. They are not, at base or at head.
- **Severity:** LOW. The sentence is inaccurate, but no behavior regresses.
- **Origin:** PRE_EXISTING behavior, with an INTRODUCED wording overreach.
- **Disposition:** FOLLOW_UP. The PR body wording can name "directive-definition arguments". Whether field-argument and input-field Int defaults should get the 32-bit check is a separate issue.
- **Decision relevance:** acceptance criterion 6, in minor form.

### H-F-4. Float lowering errors on field, input-field and operation arguments name the wrong area

- **Status:** CONFIRMED. Basis: EXECUTED (probe `nonfinite_field_arg`) and SOURCE.
- **Impact.** A non-finite Float default on a field argument returns `LoweringError { area: "directive", message: "Invalid finite float directive argument '…'" }`, which names neither the field nor the argument. Users get a misleading diagnostic.
- **Severity:** LOW.
- **Origin:** PRE_EXISTING for decimal-form literals such as `1e400`. EXPOSED by this PR for integer-form literals, which now reach the error.
- **Disposition:** FOLLOW_UP.
- **Decision relevance:** none for the merge gate.

## Coverage limits

- I did not run `cargo xtask preflight` or the Windows job.
- I did not execute the CLI, `schema diff` or other downstream consumers. I did not check whether `schema diff` reports the `1` → `1.0` change as a default change.
- I did not compare a type defined as `scalar Float` against the built-in Float. The fix keys on the base name `"Float"`.
- The probes are finite examples. They do not establish parity across all inputs.
- Error-precedence order changed when both the type and the default are malformed, because the type is now built first. I did not probe this. I believe it has little impact.

## Next checks

1. Ask the maintainer whether the in-range change in H-F-1 is wanted, then require either preserving the old output or disclosing the change and adding a test that pins it.
2. Run `wesley schema diff` between base and head IR for a schema with `Float = 1`, to see how a downstream consumer classifies the change.
3. Run `cargo xtask preflight` at head if the merge decision depends on the PR's checklist claim.
