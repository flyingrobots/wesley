# Watson, recall: Repair Menu and Probe Triage

Case: wesley-pr1130-r4, round 2. Head `9d739797cc3ad0f8ab603abc8055494f3a407575`.
Phase: recall. Plain voice. Same context as the first deposition; that
deposition (`watson/WATSON_FIRST.md`, SHA-256 `49d550fa…7cbf`) is frozen and
unchanged. No new probes were run. Facts below are checked against source or
against the saved Holmes and Moriarty evidence, cited by path relative to the
case directory.

Read for this phase: `front/PROVISIONAL_ADJUDICATION.md`, `holmes/HOLMES.md`,
`moriarty/MORIARTY.md`, `moriarty/evidence/make-standin.sh`,
`moriarty/evidence/packaged-tests-ignores-cargo-test-exit-status.patch`,
`moriarty/evidence/gate-standin-doc-{at-head,with-mu1}.log` (grep),
`holmes/evidence/e3-mutant-schema-include.stderr` and
`holmes/evidence/e4-mutant-doctest-include.{stderr,stdout}` (grep).

## Erratum to my first deposition (W-E-1)

- Original (WATSON_FIRST.md, W-F-4 and the contributor section): "The
  `<path>` is inside a scratch directory that `TempDir` deletes ... so the
  contributor cannot inspect it."
- Correction: Cargo's error names a path relative to the unpacked crate, for
  example ``couldn't read `tests/../../../schemas/wesley-cli-canon-v1.schema.json` ``
  with `--> tests/canon_vectors.rs:19:30` (`holmes/evidence/e3-mutant-schema-include.stderr`
  lines 95-96). That path is readable and points at the right source line in the
  repository too. The remaining parts of W-F-4 stand: the failing-command label
  is not a runnable command, and neither the output nor docs/ci.md names the
  remedy.
- Effect: lowers W-F-4's weight inside F-11; F-11 stays LOW, FOLLOW_UP.

A second fact found while checking, which bears on the F-5 repair: a doctest's
compile error is printed on **stdout** (`holmes/evidence/e4-mutant-doctest-include.stdout`
line 43), while a test target's compile error is on **stderr** (E3). The
existing helper `assert_refused_for_the_file_outside_the_crate` looks only at
stderr, so it cannot be reused unchanged for a documentation-example test.

## Dispositions: agreement and challenges

| Finding | Provisional | My view |
| --- | --- | --- |
| F-1 | ACCEPTED (repaired) | Agree. |
| F-2 | LOW, FOLLOW_UP (#1136) | Agree; #1136 is filed and its body already carries the repair. |
| F-3 | INFORMATIONAL, ACCEPTED | Agree. |
| F-4 | LOW, REQUIRED_REPAIR (PR_BODY) | Agree. Violated criterion: #1131 Acceptance 3 ("stated in the pull request, against the 10 minute preflight budget"). Reader: the maintainer deciding the merge, who cannot check that criterion from the body. |
| F-5 | LOW, REQUIRED_REPAIR (TEST) | Agree on disposition. Violated criterion: #1131 Test plan, "Edges: ... a documentation example that includes a file outside the crate"; also `docs/testing-standard.md` rule 4 for load-bearing code. On severity I side with the front office (LOW): the consequence if triggered is the #1120 defect class, which #1120 records as "only `cargo test` from the `.crate` tarball fails". |
| F-6 | LOW, REQUIRED_REPAIR (PR_BODY) | Agree on disposition, with a narrower basis than stated. At the head the crate has no benches and no features, so "every file that a packaged target reads ... preflight proves it" is literally true of today's targets. It is false as an *invariant*, which is what the heading "Invariant affected" asserts and what the merge commit will carry. The reader who acts wrongly is a later maintainer or contributor who adds a bench (or a feature) to this crate and relies on preflight, as the body says they may. Clause (a) holds on the invariant reading, and clause (b) on that reader. The repair is one paragraph, so I do not contest it. |
| F-7 | LOW, FOLLOW_UP | Agree. |
| F-8 | LOW, FOLLOW_UP | Agree: both paths fail closed, so no wrong verdict follows. |
| F-9 | INFORMATIONAL, ACCEPTED | Agree. |
| F-10 | HYPOTHESIS, LOW, FOLLOW_UP | Challenge the wording, not the effect. Records say unconfirmed findings "may need INVESTIGATE"; FOLLOW_UP is a disposition for confirmed findings. I recommend INVESTIGATE with scope FOLLOW_UP and an explicit basis that it is not decision-critical (needs a shared target directory and overlapping runs; five parallel repetitions did not reproduce it, Holmes E13). If the case builder would count an INVESTIGATE as withholding READY, record the basis in `notes` and keep FOLLOW_UP; either way the decision should not turn on it. |
| F-11 | LOW, FOLLOW_UP | Agree, with W-E-1 applied. |

_Table 1. Dispositions._

W-F-2 (head run only implied) folded into F-4: agree. Moriarty M-A-15 shows a
passing gate in the hosted job at the head, so the fact exists; W-R-1 puts it in
the body. W-F-6 not registered: agree, given the front office's search of
`RELEASE.md` and `package_archives.rs` and that the crate is not yet published.

## Repair Menu

Ordered by decision necessity, then impact, then yield per effort.

### W-R-1 (F-4; covers W-F-2) — PR_BODY — REQUIRED_REPAIR, THIS_CHANGE

- Audience: maintainer deciding the merge.
- Concrete edit: add this section to the PR body after "Failure modes" (numbers
  are this case's measurements; the author may substitute their own, keeping
  the same four facts: gate time, preflight total, integration-test cost, the
  budget):

  > ## Cost
  >
  > The step adds about 30 seconds to `cargo xtask preflight`. A local
  > preflight at `9d739797` with a warm Cargo cache took 174 s, of which the
  > step took 30 s; in the hosted product job at `9d739797` the step took
  > 30.4 s. The two integration tests in `xtask/tests/packaged_tests.rs` add a
  > few seconds to `cargo test --workspace`. That is well inside the 10-minute
  > preflight budget of `docs/testing-standard.md` rule 9. Each run builds in
  > about 0.5 GB of scratch space under `$TMPDIR`, which is removed when the run
  > ends, passing or failing.

  And add a row to Table 2:

  > | Gate on the head, hosted | `9d739797`, product job | Exit 0: 17 tests passed from the unpacked archive |

- Fact check of the new wording: 174 s / 30 s from Holmes E11
  (`holmes/evidence/e11-result.txt`); 30.4 s and the hosted pass from Moriarty
  M-A-15 (`moriarty/evidence/ci-preflight-excerpt.txt`); "a few seconds" from
  Holmes E1 (1 to 6 s); 0.5 GB from Holmes E9 (534 MB). "Removed when the run
  ends, passing or failing" is supported (E2, E3, E11; M-A-1 to M-A-3), and
  deliberately says nothing about interruption, which F-7 covers. Do not write
  "always removed".
- Rationale: satisfies the letter of #1131 Acceptance 3 and its Definition of
  Done at the actual head.
- Effort: 10 minutes. Dependencies: none. If W-R-2 lands first, re-measure or
  leave the integration-test figure as "a few seconds".
- Acceptance check: the body names the gate's time, the preflight total, the
  10-minute budget and rule 9, and a passing run at the head commit.
- Validation: PROPOSED (wording checked against evidence by source).

### W-R-2 (F-5) — TEST — REQUIRED_REPAIR, THIS_CHANGE

- Audience: maintainer and contributors relying on a green preflight; future
  editors of `xtask/src/packaged_tests.rs`.
- Concrete edit, in `xtask/tests/packaged_tests.rs`:

  ```rust
  const DOCUMENTATION_EXAMPLE_THAT_READS_OUTSIDE_THE_CRATE: &str = "\
  //! Stand-in.
  //!
  //! ```
  //! let _outside = include_str!(\"../../../outside.txt\");
  //! ```
  ";

  // The integration test target passes first, so the run's output holds a
  // `test result: ok. 1 passed` line before the documentation example fails.
  // Only the exit status of `cargo test` can refuse this run.
  #[test]
  fn a_documentation_example_that_reads_outside_the_crate_fails_after_a_test_target_passed() {
      let workspace = workspace();
      put(
          workspace.path(),
          &format!("{CRATE_DIRECTORY}/src/lib.rs"),
          DOCUMENTATION_EXAMPLE_THAT_READS_OUTSIDE_THE_CRATE,
      );

      let output = packaged_tests(workspace.path(), &[]);

      let stdout = String::from_utf8_lossy(&output.stdout);
      assert!(
          !output.status.success()
              && stdout.contains("couldn't read")
              && stdout.contains("outside.txt")
              && !stdout.contains("tests passed from the unpacked archive"),
          "expected the documentation example's failure to fail the run\n{}",
          transcript(&output)
      );
  }
  ```

  The stand-in is the existing `workspace()` (one member
  `crates/wesley-cli-canon`, no dependencies, `tests/reads.rs` holding the
  passing `PASSING_TEST`, `outside.txt` at the workspace root) with only
  `src/lib.rs` replaced. The `include_str!` path resolves from
  `src/lib.rs`: `src/..` is the crate, two more `..` reach the workspace root,
  so the read succeeds in the workspace and fails from the archive. This is the
  same shape as Moriarty's `doc` variant (`moriarty/evidence/make-standin.sh`).

  It asserts on **stdout** because rustdoc reports a doctest compile error on
  stdout (`holmes/evidence/e4-mutant-doctest-include.stdout` line 43). Reusing
  `assert_refused_for_the_file_outside_the_crate`, which reads only stderr,
  would fail at the head for a setup reason, not a diagnostic one. The last
  clause, no success line, is the precise discriminator for the mutant.

- How its red is shown: apply mutant
  `packaged-tests-ignores-cargo-test-exit-status`
  (`moriarty/evidence/packaged-tests-ignores-cargo-test-exit-status.patch`,
  SHA-256 `2db96ab7fce2c3624581a387e52fa617a043cd7fe18b02911cd96c2895c61244`,
  which turns `require_success(&label, &output)?;` into
  `let _ = require_success(&label, &output);`) to `xtask/src/packaged_tests.rs`
  in a throwaway tree, run
  `cargo test -p xtask --locked --test packaged_tests a_documentation_example`,
  and expect FAILED with `exit status: Some(0)` and
  `xtask: packaged wesley-cli-canon-0.0.0: 1 tests passed from the unpacked archive`
  in the transcript. Revert; the same command passes. Moriarty's probe already
  shows the binary-level behaviour on this fixture (head exit 1,
  `gate-standin-doc-at-head.log`; mutant exit 0 with "1 tests passed",
  `gate-standin-doc-with-mu1.log`), but the test itself has not been run.
- Also in this change: list the new test under "Tests added" in the PR body,
  with its red against the named mutant, and mention that it covers #1131's
  documentation-example edge.
- Effort: 30 to 60 minutes including the red run. Adds one stand-in run (about
  a second, no dependencies) to `cargo test --workspace`; the file's header
  size class "large" and 60 s budget still hold.
- Dependencies: none. W-R-1's integration-test figure may move by a second.
- Acceptance check: green at the repaired head; red under the named mutant with
  the transcript above; the two existing integration tests unchanged.
- Validation: PROPOSED. Stream placement and fixture path checked by source and
  saved evidence; the test has not been compiled or run.

### W-R-3 (F-6) — PR_BODY — REQUIRED_REPAIR, THIS_CHANGE

- Audience: maintainer merging, and any later reader of the merge commit who
  adds a bench or a feature to this crate.
- Concrete edit: replace the "Invariant affected" paragraph with:

  > Every file that the library, the integration tests, the examples and the
  > documentation example of `wesley-cli-canon` read at compile time is inside
  > the package, and preflight proves it by running plain `cargo test` from the
  > archive. Plain `cargo test` uses the default features and does not build
  > bench targets; the crate has neither benches nor features today, so a bench
  > or a feature-gated read added later is not covered by this gate.

- Fact check: examples are built by plain `cargo test` (Moriarty M-A-5, exit 1
  on an example reading outside); benches are not (M-A-4); non-default features
  are not (M-A-6); the crate has no `[[bench]]`, `benches/` or `[features]`
  (`crates/wesley-cli-canon/Cargo.toml` at the head, as both investigators
  report).
- Alternative (not recommended for this change): extend the gate. Note that
  `cargo test --all-targets` does not run documentation examples, so an
  extension would need a second command (for example `cargo bench --no-run`),
  with its own cost and its own calibrated test.
- docs/ci.md and CHANGELOG.md already scope the gate correctly; no change.
- Effort: 5 minutes. Dependencies: none.
- Acceptance check: the body no longer claims coverage of every packaged target
  and names the two exclusions.
- Validation: PROPOSED (wording checked against evidence).

### W-R-4 (F-11: W-F-4 as corrected) — DOC — FOLLOW_UP

- Audience: contributor whose preflight fails on this step; contributor adding
  `include_str!` reads to the crate.
- Concrete edit: append to the "Packaged crate" bullet in `docs/ci.md`:

  > If it fails with Cargo's `couldn't read` error, a test or documentation
  > example of `wesley-cli-canon` includes a file outside the crate directory.
  > Move the file under the crate, or, if it must stay at the repository root as
  > the JSON Schema does, put the test in a file of its own and add that file to
  > `exclude` in the crate's `Cargo.toml`, as `tests/repository_schema.rs` is.
  > To rerun the step alone, run `cargo xtask packaged-tests`.

- Why not required: the gate stops the defect regardless; the cost is a
  slower diagnosis, not a wrong merge.
- Effort: 10 minutes. Validation: PROPOSED.

### W-R-5 (F-7) — DOC (or CODE) — FOLLOW_UP

- Audience: contributor who interrupts preflight.
- Concrete edit (DOC): add to the same bullet:

  > The step builds in a new `.tmp…` directory under `$TMPDIR`, about 0.5 GB by
  > the end of the build. It is removed when the run ends, passing or failing; a
  > run interrupted with Ctrl-C leaves it behind.

- CODE alternative: give the scratch a fixed prefix (for example
  `wesley-packaged-tests-`) and remove stale ones at the start of a run. That
  changes deletion behaviour on the user's temp directory and needs its own
  review; not proposed for this change.
- Effort: 10 minutes (DOC). Validation: PROPOSED (facts from Holmes E10,
  Moriarty M-A-14).

### W-R-6 (F-11: W-F-3) — CODE — FOLLOW_UP

- Audience: contributor watching preflight.
- Concrete edit: before the captured `cargo test`, print one line such as
  `xtask: building the unpacked crate in a new directory; its output appears when it finishes`.
  Streaming the output while still counting results would need a tee of the
  child's stdout; heavier, and not needed for the verdict.
- Effort: 5 minutes for the line. Validation: PROPOSED.

### W-R-7 (F-8) — TEST — FOLLOW_UP

- Audience: future editors of the refusal.
- Concrete edit: an integration test that runs the command in the stand-in with
  `TMPDIR` (and `TMP`, `TEMP`) set to an existing directory inside the stand-in
  workspace, asserting exit status 2 and stderr containing
  `is inside the workspace; set TMPDIR to a directory outside it`. Show red
  against `packaged-tests-never-refuses-scratch-in-workspace`
  (SHA-256 `e430bf71…83c6`), under which the run exits 1 with Cargo's
  `current package believes it's in a workspace when it's not`
  (`moriarty/evidence/gate-standin-tmp-inside-with-mu2.log`). For
  `output_without_a_result_line_counts_no_tests`: either record a calibration
  or note it as an equivalent-mutant tax under rule 4.
- Effort: 30 to 45 minutes. Validation: PROPOSED.

### W-R-8 (F-10) — investigation, FOLLOW_UP scope

- Check: two trees sharing one `CARGO_TARGET_DIR`, one carrying the #1131
  mutant, gates started together, repeated; outcome either NOT_REPRODUCED with
  stated limits or a CODE repair (package into a per-run directory, accepting
  the extra verification build). Not decision-critical.

### No repair

- F-1: repaired. F-2: #1136 already filed. F-3, F-9: ACCEPTED (F-9's optional
  wording "reads a workspace file outside the crate" can ride with W-R-4).

## Minimal path to READY

W-R-1 (F-4), W-R-2 (F-5), W-R-3 (F-6). Two are body edits; one is a single
integration test with a recorded red against the named mutant. No CRITICAL,
HIGH or MODERATE finding is open on the provisional record.

## Probe Triage

| ID | Probe | Disposition | Rationale |
| --- | --- | --- | --- |
| W-P-1 | Holmes E2, Moriarty M-A-1: gate at head | PROMOTE | Already expressed by the preflight step itself, which runs on every pull request (M-A-15). |
| W-P-2 | Holmes E3, Moriarty M-A-2: #1131 mutant on the real crate | PROMOTE | The existing integration tests express the same contract on a stand-in (a test target reading a workspace file outside the crate); M-A-10 and M-A-11 show they detect their named defects. |
| W-P-3 | Holmes E3c: workspace control | ARCHIVE | Control for E3's discrimination; no ongoing contract. |
| W-P-4 | Holmes E4, Moriarty M-A-3 + M-A-8 (doc stand-in, mutant `packaged-tests-ignores-cargo-test-exit-status`) | MINIMIZE_THEN_PROMOTE | Becomes W-R-2. The minimized form is the stand-in doc example; the oracle (the run must fail when a doctest cannot compile) follows from #1131, not from the implementation. Calibrated by the named mutant. |
| W-P-5 | Holmes E5a/E5b: ambient `CARGO_BUILD_BUILD_DIR` on the real crate | ARCHIVE | The author explains why the environment form cannot fail on the dependency-free stand-in; the config-file form is maintained and killed M-A-11. A real-crate version would add about 30 s and a shared build directory per run; not worth a maintained slot. |
| W-P-6 | Holmes E6, E7; Moriarty M-A-10, M-A-11, M-A-12 | ARCHIVE | Calibration records for the existing integration tests (and one equivalent mutant). Keep with the case as evidence that those tests can fail. |
| W-P-7 | Holmes E8 (nonexistent TMPDIR) | ARCHIVE | Setup-shaped run; it failed inside `cargo package` before the refusal. Not evidence about the refusal. |
| W-P-8 | Holmes E8b, Moriarty M-A-9 | MINIMIZE_THEN_PROMOTE (FOLLOW_UP) | Becomes W-R-7. Oracle (exit 2 with the TMPDIR message) is the stated contract of `require_outside_workspace`. |
| W-P-9 | Holmes E9: #1120 acceptance by hand | PROMOTE | The gate is the maintained form of that command. |
| W-P-10 | Holmes E10, Moriarty M-A-14 (second attempt) | ARCHIVE | Signal-timing probe; brittle as a maintained test. Supports F-7. |
| W-P-11 | Moriarty M-A-14 first attempt | ARCHIVE (faulty probe) | Trigger never fired because output is captured; Moriarty labels it faulty. No conclusion either way. |
| W-P-12 | Holmes E11 preflight timing, Moriarty timing notes | ARCHIVE | Single-sample measurements supporting W-R-1's wording; not a benchmark (no repetitions or variance). |
| W-P-13 | Holmes E12: gate on unfixed crate | ARCHIVE | Historical red for the fix; the base state is not maintainable as a test. |
| W-P-14 | Holmes E13 race; Moriarty M-A-16 | ARCHIVE | NOT_REPRODUCED / NOT_ATTEMPTED; W-R-8 is the next check. |
| W-P-15 | Holmes E14: unit mutant returning `Ok(1)` | ARCHIVE | Calibration of `a_run_with_passed_tests_reports_their_number`; the author may cite it in the body. |
| W-P-16 | Moriarty M-A-4: bench stand-in, `bench-from-archive.sh` | ARCHIVE | With W-R-3's wording the gate makes no claim about benches. If the gate is later extended to benches, MINIMIZE_THEN_PROMOTE it then. |
| W-P-17 | Moriarty M-A-5 (example), M-A-7 (run-time failure) | ARCHIVE | Behaviour holds today; M-A-7's path (exit status) is covered by W-R-2 once it lands. |
| W-P-18 | Moriarty M-A-6 (feature) | ARCHIVE | Informational; no features exist. |
| W-P-19 | Moriarty M-A-13 (`CARGO_TERM_QUIET`) | ARCHIVE | Counter held; low value as a maintained test. |
| W-P-20 | Moriarty M-A-15 (hosted log excerpt) | ARCHIVE | Evidence for W-R-1's hosted figure. |
| W-P-21 | Moriarty E-1 failed setup runs (`gate-real-issue-mutant{,-2}`) | ARCHIVE | Setup failures from the external registry-cache deletion; not product results. |

_Table 2. Probe dispositions. No probe is RETAIN_IN_SPECIALIZED_SUITE: the repository has no packaging or concurrency suite these would join, and none justifies starting one._

## Limits

- No probes run in this phase. W-R-2 is unvalidated as a test; its oracle and
  red are inferred from Moriarty's binary-level runs on the same fixture and
  from where rustdoc prints its errors.
- Coverage gaps left by all roles: `cargo package --allow-dirty` with untracked
  files; Windows and Linux local runs; a rustup-managed host, where the unpacked
  crate lies outside the directory `rust-toolchain.toml` governs (Holmes's
  limit; I did not check whether rustup's proxy carries the toolchain to the
  nested Cargo).
- Severity and disposition views here are recommendations to the front office.
