## What holds

Round 1's required repair is done, except one clause: the added time stated against the preflight budget. That clause is now F-4. This examination ran these at `9d739797` on macOS with cargo 1.100.1, and read the hosted product job at the same head:

- **F-1 (round 1) is repaired, apart from that cost clause.** `cargo xtask packaged-tests` packages `wesley-cli-canon`, unpacks it outside the workspace and runs `cargo test` there. `cargo xtask preflight` runs it, and so does the hosted product job at this head (17 tests, 30.4 s). It fails on the crate files of the unfixed tree (four `couldn't read` errors) and on #1131's mutant (`couldn't read`). On that mutant the workspace tests pass. It passes at the head with 17 tests. A full local preflight passed in 174 s, of which the step took 30 s.
- Issue #1120's acceptance command, run by hand, passes with 17 tests (12 + 4 + 1 documentation example).
- A documentation example, an example target, and a test that fails at run time each fail the gate. An ambient `CARGO_BUILD_BUILD_DIR` does not let a stale build pass the mutant. A scratch directory inside the workspace is refused with exit 2.
- Both integration tests fail against the gate at `a25df6f0` and pass at the head. Each kills the mutant for the defect it names.
- A completed run, passing or failing, leaves nothing in `$TMPDIR`.

## F-4 (LOW, confirmed, repair required): the added time is not stated against the preflight budget

Issue #1131, acceptance item 3: "The gate's added time is measured and stated in the pull request, against the 10 minute preflight budget in `docs/testing-standard.md` rule 9." The body says only that the fresh build "compiles the crate's dependencies each time: about 28 seconds on the author's machine". It names no budget, no preflight total and no cost for the integration tests, so a maintainer cannot check the criterion from the pull request.

**R-1 (PR body).** Add a short section that gives the step's measured time, the preflight total and the integration tests' added time, compares them with the 10-minute budget of rule 9, and records a passing gate run at the head that carries the repairs. This case measured 30 s of a 174 s local preflight (warm cache) and 30.4 s in the hosted job at `9d739797`. The integration tests add a few seconds. The author may give their own measurements.

## F-5 (LOW, confirmed, repair required): no test covers #1131's documentation-example edge, and none notices if the gate stops checking the exit status

Issue #1131's test plan names the edge "a documentation example that includes a file outside the crate". The gate handles that edge correctly today: it exits 1, because `cargo test` exits non-zero. The pull request neither tests the edge nor shows a run of it. The doctest fails after 16 tests have already passed, so the exit status of `cargo test` is the only thing that catches it.

Moriarty changed `require_success(&label, &output)?;` to `let _ = require_success(&label, &output);` (mutant `packaged-tests-ignores-cargo-test-exit-status`). All six unit tests and both integration tests still passed. On a stand-in crate whose documentation example reads `../../../outside.txt`, the gate then exited 0 with `1 tests passed from the unpacked archive`. The existing integration tests miss this because a compile error in a test target leaves no result line, so the zero-tests refusal fails the run anyway.

Moriarty proposed MODERATE. The case rates it LOW: if triggered, the consequence is the #1120 defect, which #1120 records as "only `cargo test` from the `.crate` tarball fails".

**R-2 (test or recorded run).** The test plan asks that this edge be exercised and shown. Either of two forms meets it.

**Form A (recommended).** This form also closes the gap that lets the mutant survive. Add one integration test to `xtask/tests/packaged_tests.rs`:

- **Stand-in:** the existing stand-in workspace, with `src/lib.rs` replaced by a documentation example containing `include_str!("../../../outside.txt")`.
- **Assertions:** the command exits non-zero; stdout contains `couldn't read` and `outside.txt`; no `tests passed from the unpacked archive` line appears.
- **Stream:** rustdoc prints a doctest compile error on stdout, so the existing stderr-only helper does not fit.
- **Red and green:** show it red under the mutant above and green at the new head.
- **PR body:** list it under "Tests added" with that red.

**Form B.** Record in the PR body a run of the gate on a documentation example that reads a file outside the crate, failing with `couldn't read`. Make the run at the head that carries the repairs. Under this form, the surviving mutant remains a follow-up.

Evidence: `evidence/moriarty/packaged-tests-ignores-cargo-test-exit-status.patch`, `gate-standin-doc-with-mu1.log`, `gate-standin-doc-at-head.log`, `gate-real-doc-mutant.log`, and `xtask-tests-mu1-ignores-exit-status.log`.

## F-6 (LOW, confirmed, repair required): the stated invariant covers targets the gate does not build

"Invariant affected" says every file that a packaged target of `wesley-cli-canon` reads at compile time is inside the package, "and preflight proves it". Plain `cargo test` builds neither bench targets nor non-default features. On a stand-in crate, a bench that reads a file outside the crate passed the gate (exit 0), and `cargo bench --no-run` on the same archive failed with `couldn't read`. A feature-gated read also passed. The crate has no benches or features today, and `docs/ci.md` and `CHANGELOG.md` already scope the gate correctly. A later contributor who adds a bench and trusts the stated invariant would be wrong.

**R-3 (PR body).** Reword the invariant to name what plain `cargo test` builds: the library, integration tests, examples and documentation example. Say that bench targets and non-default features are not covered. The alternative is to extend the gate, with its own calibrated test.

## Follow-ups (do not block merge)

- **F-2 (round 1, LOW):** the packaged manifest still declares `jsonschema`, which no packaged test uses. This is disclosed in the body and tracked by #1136.
- **F-7 (LOW):** interrupting the step with Ctrl-C leaves its scratch build in `$TMPDIR`: 85 MB to 362 MiB as observed, up to about 0.5 GB. Completed runs clean up. R-5 is a `docs/ci.md` note.
- **F-8 (LOW):** two behaviours have no calibrated test. One is `output_without_a_result_line_counts_no_tests`, which the body already says was never shown red. The other is the refusal of a scratch directory inside the workspace. Both paths fail closed. R-6 adds a test of the refusal.
- **F-10 (LOW, hypothesis):** two runs sharing one target directory write the same `.crate` path. This was not reproduced in five parallel repetitions. R-7 is the next check.
- **F-11 (LOW):** the step prints nothing while the captured build runs, and a `couldn't read` failure does not say what to do. R-4 and R-5 add notes to `docs/ci.md`.
- **F-3 and F-9 (informational, accepted):** "The `qw` digest fixture" in `CHANGELOG.md` names two files. One `docs/ci.md` sentence is broader than the gate, and the sentence before it qualifies it.

## Checks and limits

- **Decision check:** a fresh reviewer checked every finding, ruling, repair, probe disposition and the decision. It recommended `CHANGES_REQUIRED` with corrections, all applied (errata CE-1 to CE-8), and then rechecked them. See `checker.md` in this round.
- **Blind code pass:** not required. Holmes and Moriarty examined every code revision since round 1 at this head, in fresh contexts that received no round 1 findings, repairs or probes. Their one exposure was the PR body, which is part of the target.
- **Not tested:** Linux locally (only through the hosted job), Windows, a rustup-managed host, a cold Cargo cache, `--allow-dirty` with untracked files, concurrent gates from two trees, and #1114 at this head.
- **Interference:** another process deleted the shared Cargo registry cache once during the round. The two affected runs were repeated and are archived as failed setup.
- **Formal review:** none was filed, because GitHub does not accept a review from the pull request's author account. This comment carries the verdict.
- **Draft:** the pull request is marked draft.

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
