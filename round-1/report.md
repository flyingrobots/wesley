### Decision: CHANGES_REQUIRED

This decision covers only the reviewed head `3e3f045c3696381b9cc5737bdbb8ece9386dbcbd`, the recorded environment and the scope examined. Reassess the affected claims if any of these change.

The fix does what #1031 asks for `Float` defaults outside the signed 64-bit range. The integer and decimal forms now lower to the same IR, canonical JSON and registry hash, and the author's RED/GREEN claim reproduced. The problem is that the fix also changes output for every integer-form `Float` default inside the 64-bit range, such as `Float = 1` or `Float = 0`. That changes registry hashes for ordinary schemas. The PR description says "Output for every other input is unchanged", and the CHANGELOG does not mention it.

### Findings that require a repair

**F-1 (HIGH, CONFIRMED, introduced): every integer-form `Float` default changes output, not only those outside i64.**

`float_or_list_value_to_json` sends every integer-form literal declared `Float` through `f64`. Holmes and Moriarty each wrote a probe, ran it at base and at head, and confirmed the following:

- `Float = 1` lowered to `1` at base and lowers to `1.0` at head.
- `[Float] = [1, 2]` and `Float = 0` change the same way.
- `Float = -0` becomes `-0.0`.
- `9007199254740993` used to stay exact and now rounds to `9007199254740992.0`.
- Canonical JSON and the registry hash change. On Holmes's probe schema the hash moved from `87c8dd99…` to `e480e03c…`.
- Normalized SDL also changes: `Float = 1` now normalizes to `Float = 1.0`. Moriarty ran this.

The new output does match the decimal form. However, issue #1031 requires that "ordinary behavior elsewhere is preserved", and the PR body and CHANGELOG say nothing about this change. No test pins the in-range behavior. Moriarty's mutant `float-in-range-keeps-i64` restores the base output for in-range integers, and it passes both the PR's test file and the whole `wesley-core` suite.

Repair R-1 is your choice of one of two options:

- **(a) Keep integer JSON for in-range values.**
  - Add an `i64`-first branch to `float_or_list_value_to_json`, and use `f64` only for literals that do not fit `i64`.
  - Add a test pinning `Float = 1`, `= 0`, `[1, 2]`, a field argument, an input field, and `2^53+1` kept exact. Watson ran this test: it fails at head (got `1.0`, expected `1`) and passes with the change.
  - Narrow the CHANGELOG and the PR's "Invariant affected", "Approach" and "Format and API compatibility" text to values outside i64.
- **(b) Keep the new `f64` output and disclose it.**
  - Add a test pinning `1.0`, which also checks that IR, registry hash and normalized SDL equal the decimal form. Watson ran this test: it passes at head and kills the mutant (`left: Some(Number(1))`, `right: Some(Number(1.0))`).
  - Rewrite the CHANGELOG entry to state in bold that the change alters the IR, canonical JSON, registry hash and normalized SDL of every schema with an integer-form `Float` default, and tell consumers to regenerate stored hashes, as earlier hash-changing entries do.
  - Correct the PR's compatibility section.
  - This is a hash-changing behavior change, so it needs your explicit decision.

Watson's recall paper on the evidence branch has the full test and wording for both options. One correction to that paper: the option (b) test comment cites "the decision recorded in #1031". #1031 records no such decision, so drop that clause or cite your recorded decision. Under option (b), also consider this, which was found by reading the source and not run: `schema_delta` treats any change to a default value as breaking, so a diff against IR saved by an earlier release would report these defaults as breaking changes.

**F-2 (LOW, CONFIRMED): the `Int` range check claim covers more than the code does.**

The CHANGELOG says "`Int` retains its 32-bit range check", in a sentence covering directive arguments, field arguments and input-object fields. The PR body says "An `Int` default outside 32 bits is still refused, as before." Only directive-definition defaults are range-checked. `q(a: Int = 2147483648)` and `input I { f: Int = 9223372036854775808 }` lower without error at both base and head. Moriarty ran those exact inputs, and Holmes ran the same positions with the values swapped.

Repair R-2: limit the wording to directive-definition defaults. The missing check on field-argument and input-field `Int` defaults is a follow-up issue, not part of this PR.

### Path to READY

1. **F-1:** apply R-1, either option (a) or option (b). Option (b) also needs your recorded acceptance of the hash change, on #1031 or this PR.
2. **F-2:** apply R-2.
3. **Recheck:** review the resulting head again, including CI and `cargo xtask preflight`. This case did not examine either.

### Batched follow-ups (do not block this PR)

- **F-3 (LOW, pre-existing):** the PR body's invariant does not state its scope. `Float` values inside input-object literal defaults (`R = { max: 18446744073709551616 }`) and in directive applications still lower through the untyped path, so their integer and decimal forms still differ: an integer-form value beyond the unsigned 64-bit range lowers to a string, and an in-range one to an integer rather than a float. Suggested now: add one sentence to the PR body stating that scope. Later: a follow-up issue to type those values too.
- **F-4 (LOW):** a non-finite integer-form `Float` default is now refused on directive-definition arguments, field arguments and input fields. Base lowered it as a string. That refusal is correct, but its `LoweringError` has area `"directive"` and the message "Invalid finite float directive argument". The CHANGELOG text under either R-1 option mentions the new refusal. A follow-up issue should make the error name the real location.

### Checks

- **Passed, run in this case:**
  - The head test file against base `4a9b8a91` sources: 20 passed, 3 failed, all real assertion failures.
  - The test file at head: 23 passed.
  - The full `wesley-core` suite at head: all passed.
  - The fix and its tests are in one commit, `49dcca84`, as the author says.
  - The `Int` 32-bit check on directive-definition defaults is unchanged.
  - The decision checker (a fresh agent) applied option (a) to the whole crate: 225 passed, 0 failed.
  - The tests run the behavior; none searches for strings.
- **Not examined:**
  - `cargo xtask preflight`
  - the CLI's `schema hash` and `schema diff` end to end
  - other crates' test suites
  - per-type hashes
  - a schema that declares its own `scalar Float`
  - Emitters were checked by reading the source only. They test only whether a default is present.
