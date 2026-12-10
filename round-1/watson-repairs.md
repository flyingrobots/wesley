# Watson recall: repairs and probe triage, wesley-pr1101-r1

- Case: wesley-pr1101-r1, round 1, phase: recall. Plain voice.
- Target head: 3e3f045c3696381b9cc5737bdbb8ece9386dbcbd (base 4a9b8a91c79142d504bec45305dccf5e326c4072).
- Author of this paper: the same context that wrote `WATSON_FIRST.md` (same agent, continued). `WATSON_FIRST.md` is frozen and unchanged.
- Read for recall: `PROVISIONAL_ADJUDICATION.md` (F-1..F-4), `evidence/holmes/HOLMES.md`, `evidence/moriarty/MORIARTY.md`, Moriarty's `probes/float-in-range-keeps-i64.patch`, both mutant records and `mutant-run-{1,2}/result.json`, the heads of `holmes_probe.rs`, `moriarty_probes.rs` and `moriarty_normalize_probe.rs`, the head test file's helpers, the PR template and CHANGELOG conventions for hash changes (CHANGELOG lines 120-130, 172-192 at head).
- Mapping from my first deposition: W-F-1 is part of F-1; W-F-2 is part of F-3; W-F-3 is part of F-4. I had no finding matching F-2.

## Execution in this phase

I ran the proposed tests to validate them. Nothing touched the repository: each trial ran in a fair copy made by `~/.agents/skills/baker-street/scripts/run_mutant.py` from `~/git/wesley` at the head commit, with output under `evidence/watson/`. No sandbox beyond that; network available; no credentials used. Timeout 900 s per trial.

| Record | Patch (sha256) | Target dir | Outcome | What it shows |
| --- | --- | --- | --- | --- |
| `watson-option-b-pin-at-head.json` | `probes/option-b-test.patch` (ad77bbb3cbf0b6ca50f41f7bcaadc9d283e00cc02915610cce3202d241b8155a) | `target` (cold) | PASSED, 1 passed | Option (b) test is green at head |
| `watson-option-b-pin-kills-mutant.json` | `probes/option-b-test-plus-mutant.patch` (75317041d2b8c7ee4897d72b91c3dafa1abb6b35c6acbb3edb0578c11a4236db) | `target` | FAILED (exit 101): `left: Some(Number(1))`, `right: Some(Number(1.0))` at test line 697 | Option (b) test kills `float-in-range-keeps-i64` with the expected assertion |
| `watson-option-a-pin-at-head.json` | `probes/option-a-test.patch` (d4c455fab40038a08046a13cf44bfcaa689de30b337d244983884e9e3db21b34) | `target` | PASSED, **faulty, see W-P-5** | Invalid: stale library from the previous trial |
| `watson-option-a-pin-at-head-fresh-target.json` | `probes/option-a-test.patch` (same) | `target-fresh-a` (cold) | FAILED (exit 101): `left: Some(Number(1.0))`, `right: Some(Number(1))` at test line 690 | Option (a) test is RED at head for the intended reason |
| `watson-option-a-pin-with-fix.json` | `probes/option-a-test-plus-mutant.patch` (7864808395bd11ee308c956e9e3e46f4b7a89686f6614e2bebb3da908bed17eb) | `target` | PASSED, 1 passed | Option (a) test is GREEN once the i64-first branch is applied |

_Table 1. Trials run in recall. Command in every record: `env CARGO_TARGET_DIR=<dir> cargo test -p wesley-core --test directive_definitions -- float_defaults_in_integer_form_inside_i64`. Result files: `run-<record name>/result.json`, stdout/stderr beside them._

Result digests (sha256):

- run-watson-option-b-pin-at-head/result.json 8cada791c1699aed0f437d074466af098cf4f8b3e51302fa0705b008d1321921
- run-watson-option-b-pin-kills-mutant/result.json f4b558a2f192331d1e23d080ab423170bda336fc52af8f08dc6cdcc990a93a9c
- run-watson-option-a-pin-at-head/result.json (faulty) f20398c57e6f6bc4517d5b227c2202cd4dfa6b799c36b1a58891ff6c1ffcfce7
- run-watson-option-a-pin-at-head-fresh-target/result.json 1fd45b806a1992fc43cb09ac37b0fdad9b571039cfb4d253db86e1e16871aa52
- run-watson-option-a-pin-with-fix/result.json 75a62a6fbe44585423d491f1b57d80bd8e60bec06717391edf941f63947e6d8c

Retained resources: `evidence/watson/target` (824 MB) and `evidence/watson/target-fresh-a` (755 MB), plus five fair copies of about 10 MB each. Nothing deleted.

Limits: the trials ran only the one new test each, not the full suite. Option (a)'s fix plus the PR's existing tests were run as a full `directive_definitions` file by Moriarty (mutant run 1, 23 passed) and as the whole crate (mutant run 2); I did not repeat that. I did not run either proposed test at base.

## Repair records

Order: F-1 (HIGH, decision-critical) first, then F-2 (required wording), then the follow-ups.

### F-1: the maintainer chooses option (a) or option (b)

Both options repair F-1. They are alternatives; pick one set. The adverse consequence common to both: a downstream consumer who stores or compares registry hashes, canonical IR or normalized SDL reads "Output for every other input is unchanged" and the CHANGELOG's outside-i64 wording, and does not expect or re-baseline the change that head makes to every schema with a default such as `Float = 0` or `Float = 1`. This violates acceptance criterion 6 (CHANGELOG and PR description accurate) and issue #1031's "Ordinary behavior elsewhere is preserved". `docs/testing-standard.md` line 68 (per Holmes) names the registry hash as a value other systems store and compare.

Trade-off, for the maintainer:

- Option (a) keeps every existing hash for in-range values. It leaves the old inconsistency in place inside i64: `Float = 1` lowers to `1` and `Float = 1.0` to `1.0`. The PR's stated invariant must then be narrowed to values outside i64.
- Option (b) delivers the PR's invariant for all top-level defaults. It changes hashes for an ordinary input class, which must be disclosed in the form this repository uses for hash changes (bold statement and a regenerate instruction, as in CHANGELOG lines 128, 190).

#### Option (a): keep integer JSON for in-range integer-form Float defaults

**W-R-1a** (F-1, option a)

- Type: CODE.
- Concrete edit: in `crates/wesley-core/src/adapters/apollo/schema_directives.rs`, `float_or_list_value_to_json`, `cst::Value::IntValue` arm, before `float_literal_to_json(&raw)`:

  ```rust
  if let Ok(parsed) = raw.parse::<i64>() {
      return Ok(serde_json::Value::Number(parsed.into()));
  }
  ```

  This is byte-for-byte Moriarty's mutant patch `probes/float-in-range-keeps-i64.patch` (sha256 c4e60cea9ea4fc109f32f43638951045f2aa880209108f8e1f6c9127000fb263). Literals from i64::MAX+1 upward still take the f64 path, so the PR's outside-i64 fix and its tests are kept (Moriarty mutant run 1: 23 passed).
- Audience: maintainer; downstream consumers (their in-range hashes do not move).
- Disposition: REQUIRED_REPAIR if option (a) is chosen. Scope: THIS_CHANGE. Dependencies: W-R-2a, W-R-3a.
- Acceptance check: W-R-2a passes; `cargo test -p wesley-core` passes.
- Validation: VALIDATED for W-R-2a's assertions only (trial `watson-option-a-pin-with-fix`, PASSED). Full-crate pass reported by Moriarty for the same patch, REPORTED here.
- Note: values in (i64::MAX, u64::MAX] lowered to integer `u64` numbers at base and lower to f64 numbers under both options. That change is real and is already the subject of the PR; the CHANGELOG text below names it.

**W-R-2a** (F-1, option a)

- Type: TEST. Add to `crates/wesley-core/tests/directive_definitions.rs` (helpers shared with W-R-1b, text in `probes/common.rs.txt`, sha256 baed429a23bf9b16e75f9a65ef0c399b296f8a2669eba31df252ba290cd6e05f; test in `probes/option_a_test.rs.txt`, sha256 1e91d20e7e3da05a2598b06f7b54a467004df140e5df521f6deb7d6792cd5de9):

  ```rust
  const IN_RANGE_INTEGER_FORM: &str = r#"
      directive @d(x: Float = 1, z: Float = 0, l: [Float] = [1, 2]) on FIELD_DEFINITION
      input I { f: Float = 1 }
      type Query { q(a: Float = 1, i: I): Boolean }
  "#;
  // plus helpers directive_default, query_argument_default, input_field_default
  // (look up the default by argument / field name in the lowered IR)

  #[test]
  fn float_defaults_in_integer_form_inside_i64_keep_their_integer_json_numbers() {
      // Oracle: issue #1031, "Safe intermediate state": ordinary behavior elsewhere
      // is preserved. Integer-form Float defaults that fit i64 lowered to integer
      // JSON numbers before #1031, and their IR and registry hashes must not move.
      let integer_ir = lower(IN_RANGE_INTEGER_FORM);
      assert_eq!(directive_default(&integer_ir, "x"), Some(json!(1)));
      assert_eq!(directive_default(&integer_ir, "z"), Some(json!(0)));
      assert_eq!(directive_default(&integer_ir, "l"), Some(json!([1, 2])));
      assert_eq!(query_argument_default(&integer_ir), Some(json!(1)));
      assert_eq!(input_field_default(&integer_ir), Some(json!(1)));
      let above_2_pow_53 =
          "directive @d(x: Float = 9007199254740993) on FIELD_DEFINITION type Query { ok: Boolean }";
      assert_eq!(
          directive_default(&lower(above_2_pow_53), "x"),
          Some(json!(9_007_199_254_740_993_i64))
      );
  }
  ```

  The oracle is the pre-change output, which is the contract option (a) chooses to keep. `serde_json::Value` equality distinguishes integer `1` from float `1.0`, so the test pins the JSON number kind, and with it the canonical JSON and registry hash.
- Disposition: REQUIRED_REPAIR if option (a). Scope: THIS_CHANGE.
- Acceptance check: RED at the current head, GREEN with W-R-1a.
- Validation: VALIDATED. RED at head for the intended reason (`watson-option-a-pin-at-head-fresh-target`: `left: Some(Number(1.0)) right: Some(Number(1))`); GREEN with W-R-1a (`watson-option-a-pin-with-fix`). The test therefore kills the inverse mutant, which is the current head behavior. Not run at base; by Holmes's and Moriarty's base probes it should pass there.

**W-R-3a** (F-1 and F-4, option a)

- Type: CHANGELOG and PR_BODY.
- CHANGELOG: replace the #1031 line under `### Fixed` with:

  > - GraphQL SDL lowering in `wesley-core` lowers an integer-form `Float` or `[Float]` default outside the signed 64-bit range on a directive-definition argument, field argument or input-object field through the declared `Float` type, so it lowers to the same JSON number, canonical JSON and registry hash as its decimal form. Such a default used to lower as a `u64` integer or a string, so a schema that writes one hashes differently. An integer-form `Float` default too large for a finite `f64` is now refused with a `LoweringError` where it used to lower as a string. Integer-form `Float` defaults inside the 64-bit range are unchanged (#1031).

  (The `Int` clause is replaced by W-R-4.)
- PR body, "Invariant affected": replace the first sentence with "Equivalent integer-form and decimal-form spellings of a finite `Float` default outside the signed 64-bit range lower to the same IR, canonical JSON and registry hash. Integer-form `Float` defaults inside that range keep their integer JSON output, so they still differ from their decimal form, as before."
- PR body, "Format and API compatibility": replace the second to fourth sentences with "Lowered output changes for integer-form `Float` defaults above the signed 64-bit range: they now lower to an `f64` JSON number (previously a `u64` integer or a string), so their IR and registry hash change. An integer-form `Float` default too large for `f64` is now refused. Integer-form `Float` defaults inside the 64-bit range lower exactly as before; `float_defaults_in_integer_form_inside_i64_keep_their_integer_json_numbers` pins this."
- PR body, "Approach": change "an integer-form literal is parsed as a finite `f64`" to "an integer-form literal that does not fit `i64` is parsed as a finite `f64`".
- PR body, "Tests added": add the W-R-2a test.
- Reader and wrong action prevented: downstream consumer (no unexpected re-baseline, and knows the outside-i64 and overflow cases do change); reviewer (sees the invariant's true scope).
- Disposition: REQUIRED_REPAIR if option (a). Scope: THIS_CHANGE. Validation: PROPOSED (wording checked against Holmes Table 3 and Moriarty M-A-1, M-A-5; not checked against a rebuilt head).

#### Option (b): keep the new f64 output, disclose it, pin it

**W-R-1b** (F-1, option b)

- Type: TEST. Add to `crates/wesley-core/tests/directive_definitions.rs` (helpers as in W-R-2a; test in `probes/option_b_test.rs.txt`, sha256 2e2700ae2bba54eefcb2a64c238ed9d3cfc985e23dcdd345c1d59f08ca5a6621):

  ```rust
  #[test]
  fn float_defaults_in_integer_form_inside_i64_lower_as_floats_like_their_decimal_form() {
      // Oracle: GraphQL specification section 3.5.2 (an integer literal supplied for
      // a Float is a Float value) and the decision recorded in #1031: a Float default
      // lowers to a floating-point JSON number whatever its spelling.
      let decimal_form = r#"
          directive @d(x: Float = 1.0, z: Float = 0.0, l: [Float] = [1.0, 2.0]) on FIELD_DEFINITION
          input I { f: Float = 1.0 }
          type Query { q(a: Float = 1.0, i: I): Boolean }
      "#;
      let integer_ir = lower(IN_RANGE_INTEGER_FORM);
      let decimal_ir = lower(decimal_form);
      assert_eq!(directive_default(&integer_ir, "x"), Some(json!(1.0_f64)));
      assert_eq!(directive_default(&integer_ir, "z"), Some(json!(0.0_f64)));
      assert_eq!(directive_default(&integer_ir, "l"), Some(json!([1.0_f64, 2.0_f64])));
      assert_eq!(query_argument_default(&integer_ir), Some(json!(1.0_f64)));
      assert_eq!(input_field_default(&integer_ir), Some(json!(1.0_f64)));
      assert_eq!(integer_ir, decimal_ir);
      assert_eq!(
          compute_registry_hash(&integer_ir).ok(),
          compute_registry_hash(&decimal_ir).ok()
      );
      assert_eq!(
          normalize_schema_sdl(IN_RANGE_INTEGER_FORM).ok(),
          normalize_schema_sdl(decimal_form).ok()
      );
  }
  ```

- Disposition: REQUIRED_REPAIR if option (b). Scope: THIS_CHANGE. Dependencies: W-R-2b, W-R-3b.
- Acceptance check: passes at head; fails under `float-in-range-keeps-i64`.
- Validation: VALIDATED. PASSED at head (`watson-option-b-pin-at-head`); FAILED under the mutant with the expected assertion (`watson-option-b-pin-kills-mutant`: `left: Some(Number(1)) right: Some(Number(1.0))`). This matches the mutant's `expected_red`. Recording KILLED is for the front office/checker.
- Note: the test adds an expectation and edits none, so under the PR template the kind stays "Bug fix". Whether the maintainer wants to treat a hash change for an ordinary input as a "Behavior change" needing explicit sign-off is their call (Holmes raised the same point).

**W-R-2b** (F-1 and F-4, option b)

- Type: CHANGELOG. Replace the #1031 line. Following the repository's habit of putting hash changes in bold with a regenerate instruction (CHANGELOG lines 128, 190), either under `### Changed` or kept under `### Fixed`:

  > - GraphQL SDL lowering in `wesley-core` lowers every integer-form `Float` or `[Float]` default on a directive-definition argument, field argument or input-object field through the declared `Float` type, so it lowers to the same JSON number as its decimal form (#1031). **This changes the IR, canonical JSON, registry hash and normalized SDL of every schema that writes such a default**: `Float = 1` now lowers to `1.0` (was `1`), `Float = -0` to `-0.0` (was `0`), and an integer above 2^53 rounds to the nearest `f64`, as its decimal form already did. Defaults above the signed 64-bit range, which used to lower as `u64` integers or strings, now lower as numbers. A consumer that stores or compares registry hashes or canonical IR must regenerate them. An integer-form `Float` default too large for a finite `f64` is now refused with a `LoweringError` where it used to lower as a string.

  Whether the new refusal also earns a `**Breaking:**` label, as line 176 does for new refusals, is the maintainer's call.
- Reader and wrong action prevented: downstream consumer who would otherwise not re-baseline stored hashes.
- Disposition: REQUIRED_REPAIR if option (b). Scope: THIS_CHANGE. Validation: PROPOSED; every factual clause is backed by executed evidence (Holmes Table 3; Moriarty M-A-1, M-A-5, M-A-6).

**W-R-3b** (F-1, option b)

- Type: PR_BODY.
- "Format and API compatibility": replace the second to fourth sentences with "Lowered output changes for every integer-form `Float` or `[Float]` default. It now lowers to an `f64` JSON number, so `Float = 1` lowers to `1.0` instead of `1`, and the IR, canonical JSON, registry hash and normalized SDL of any schema with such a default change. Values above 2^53 round, and `-0` lowers to `-0.0`. Each now matches its decimal form. Output for defaults of other types is unchanged."
- "Invariant affected": scope the first sentence: "Equivalent spellings of the same finite `Float` default on a directive-definition argument, field argument or input-object field lower to the same IR, canonical JSON and registry hash." (also serves F-3; see W-R-5).
- "Problem": add one sentence: "The same split applied inside `i64`: `Float = 1` lowered to `1` and `Float = 1.0` to `1.0`."
- "Tests added": add the W-R-1b test.
- "Kind of change": leave as is or tick "Behavior change", per the maintainer's reading of the template (see note under W-R-1b).
- Disposition: REQUIRED_REPAIR if option (b). Scope: THIS_CHANGE. Validation: PROPOSED.

### F-2: Int range-check wording

**W-R-4** (F-2)

- Type: CHANGELOG and PR_BODY.
- CHANGELOG: under either option, the #1031 line must not say `Int` retains a 32-bit check across all three positions. Option (a) and (b) texts above already drop the clause. If the maintainer wants to keep a clause, use: "`Int` defaults on directive-definition arguments keep their 32-bit range check; `Int` defaults on field arguments and input-object fields are not range-checked, as before."
- PR body, "Failure modes": replace "An `Int` default outside 32 bits is still refused, as before." with "An `Int` default outside 32 bits on a directive-definition argument is still refused, as before. `Int` defaults on field arguments and input-object fields were not range-checked before this change and are not now."
- PR body, "Invariant affected": replace "`Int` keeps its signed 32-bit range check." with "`Int` directive-definition defaults keep their signed 32-bit range check."
- Reader and wrong action: a reviewer or consumer reads the current text and believes `q(a: Int = 2147483648)` and `input I { f: Int = 9223372036854775808 }` are refused, and so does not guard against them; Holmes and Moriarty both executed that they lower at base and head. Violates acceptance criterion 6.
- Disposition: REQUIRED_REPAIR. Scope: THIS_CHANGE. Validation: PROPOSED; wording matches executed evidence (H-C-9, M-A-4).

**W-R-4f** (F-2, follow-up)

- Type: CODE (new issue). Decide whether field-argument and input-field `Int` defaults should get the 32-bit check that directive definitions get, and implement it with a test. This would be a new refusal and a behavior change.
- Disposition: FOLLOW_UP. Scope: FOLLOW_UP. Validation: PROPOSED.

### F-3: invariant scope and nested Float values

**W-R-5** (F-3)

- Type: PR_BODY. Scope the "Invariant affected" sentence to top-level defaults (text in W-R-3a or W-R-3b), and add under "Failure modes" or a "Not covered" line: "`Float` values inside input-object literal defaults (for example `r: R = { max: 18446744073709551616 }`) and in directive applications still lower through the untyped path, so their integer and decimal forms still differ."
- Disposition: FOLLOW_UP per adjudication (LOW). It costs one sentence and shares edits with the required W-R-3a/3b, so doing it in this change is cheap. Validation: PROPOSED.

**W-R-5f** (F-3, follow-up)

- Type: CODE (new issue). Type nested object-literal fields and directive-application arguments by their declared input types, so equivalent Float spellings agree there too. Under option (b), note that `{max: 1}` would then also move from `1` to `1.0`, another hash change. Moriarty's M-A-2/M-A-3 cases are the starting fixtures.
- Disposition: FOLLOW_UP. Validation: PROPOSED.

### F-4: error location and CHANGELOG mention

**W-R-6** (F-4)

- Type: CHANGELOG. The new refusal is mentioned in both W-R-3a and W-R-2b texts. No separate edit if either is applied.
- Disposition: FOLLOW_UP alone; included free with the F-1 repair.

**W-R-6f** (F-4, follow-up)

- Type: CODE (new issue). Give `float_literal_to_json` the lowering area and a location (for example `Invalid Float default '1000…' for argument 'a' of 'Query.q': not a finite double`) instead of the hardcoded `"directive"` area and "directive argument" wording when called from field-argument and input-field paths. Test: a non-finite default on an input field yields a `LoweringError` whose area or message names the input field.
- Disposition: FOLLOW_UP. Validation: PROPOSED.

### Batched follow-ups

W-R-4f, W-R-5f, W-R-6f (and W-R-5 if not folded into the F-1 PR body edit).

### Path to READY (as I see it, for the front office)

Option (a): W-R-1a + W-R-2a + W-R-3a + W-R-4. Option (b): W-R-1b + W-R-2b + W-R-3b + W-R-4. The choice between (a) and (b) is the maintainer's.

## Probe dispositions

**W-P-1: Holmes `holmes_probe.rs`** (sha256 0a765c526cc11d478ecaa546e536a21b7c0602b6a4aba2f4f21462de211769b6)

- Intended contract: compare default-value lowering and hashes for many spellings at base and head.
- Disposition: ARCHIVE.
- Rationale: print-only; its oracle is a human diff of base and head output, not an assertion. Its decision-relevant case (in-range integer-form Floats) is extracted into W-R-1b or W-R-2a, which are validated. Its nested-object and directive-application cases feed W-R-5f; its field-level Int cases feed W-R-4f.

**W-P-2: Moriarty `moriarty_probes.rs`** (sha256 7e92f56a65032cf77be4358a5cca063ef29aa157d44bff6619bbf0a4d0a39f3f)

- Disposition: MINIMIZE_THEN_PROMOTE for M-A-1 (done: minimized into W-R-1b / W-R-2a, VALIDATED as above); ARCHIVE for the rest.
- Rationale: M-A-2/M-A-3 (nested object, directive application) describe pre-existing behavior that the follow-up W-R-5f would change; promote them as tests then, not now, because today's expected output is the defect. M-A-4 (field Int range) waits on the W-R-4f decision. M-A-5 (non-finite on fields) waits on W-R-6f. A promoted test must be an assertion with a contract oracle; these are print-and-diff.

**W-P-3: Moriarty `moriarty_normalize_probe.rs`** (sha256 8af8b0b0b7e3f64bdc7fd7b0517894a6b3fdba9409873590700f6c3417a1a66c)

- Disposition: MINIMIZE_THEN_PROMOTE.
- Rationale: normalized SDL is a separately consumed output. Under option (b), W-R-1b already asserts that normalized SDL of the integer and decimal forms agree; that part is VALIDATED with the rest of W-R-1b. The second case, `Float = 18446744073709551616` (which at base normalized to a String literal, fixed by this PR), is worth a small assertion: normalize the integer form, re-lower, and compare with lowering the decimal form. That extraction is PROPOSED, not run. Under option (a), add a normalize assertion that `Float = 1` stays `Float = 1` (PROPOSED, not run).

**W-P-4: mutant `float-in-range-keeps-i64`** (patch sha256 c4e60cea9ea4fc109f32f43638951045f2aa880209108f8e1f6c9127000fb263)

- Disposition: ARCHIVE (calibration record), with this note per option.
- Option (b): the mutant is the calibration for W-R-1b, which kills it (`watson-option-b-pin-kills-mutant`, FAILED with the expected assertion). Keep the mutant record and result with the case so a later round can re-run it.
- Option (a): the mutant patch is the fix (W-R-1a). The current head is then the inverse mutant, and W-R-2a kills it (RED at head, fresh target).
- No maintained-test destination for the mutant itself.

**W-P-5: my faulty trial `watson-option-a-pin-at-head`** (result sha256 f20398c57e6f6bc4517d5b227c2202cd4dfa6b799c36b1a58891ff6c1ffcfce7)

- Disposition: ARCHIVE, as a faulty probe. It cannot establish anything about the product.
- What went wrong: the trial reused the cargo target directory of the previous trial, which had compiled the mutated `schema_directives.rs`. The fair copy's unpatched `schema_directives.rs` carries the archive's commit-time mtime, older than the existing build, so cargo treated the stale mutated library as fresh and recompiled only the test (stderr: `Compiling wesley-core`, `Finished ... in 0.44s`). Its stdout is byte-identical to the with-fix trial (sha256 05b1e0ddca0164cc85b192521203c0a0a273b62bd3d98263521b80c1e3bff2bf for both). The test "passed" against the mutated library.
- Correction: re-run with a cold target directory (`watson-option-a-pin-at-head-fresh-target`), which failed for the intended reason.
- Lesson for later rounds: with `run_mutant.py`, an unpatched source file is older than any build, so a target directory shared across trials with different patches can silently reuse a mutated build. Use a separate target directory per patch set, or run the trials in an order where every changed file is newer. Moriarty's two mutant runs used one patch, so they are not affected. My option (b) trials ran first-cold then with a patch (newer files), so they are not affected; my option (a) with-fix trial applied the patch (newer files), so it is not affected.

## Limits

- I validated only the test assertions for each option, one test per trial. I did not run the full crate with W-R-1a plus W-R-2a; Moriarty's runs cover W-R-1a with the PR's tests (REPORTED).
- CHANGELOG and PR body wording is PROPOSED; I checked it against Holmes's and Moriarty's executed outputs, not against a fresh run of every clause.
- I did not run `cargo xtask preflight`, the CLI, or other crates.
- The choice between options (a) and (b) is not mine.
