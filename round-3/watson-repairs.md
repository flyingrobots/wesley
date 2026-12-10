# Watson: recall, Repair Menu and Probe Triage

Case `wesley-pr1130-r6`, round 3, head `fe7807f09dfb15ae34a480688380563884142876`. Phase: recall. Plain voice.

The first deposition stays frozen at `watson/WATSON_FIRST.md` (SHA-256 `f18750885a46332fd964841f339742a24081dff9b80d33f735c1f34a9bab92a7`). Nothing below edits it.

## Basis and exposure

- Same context as the first deposition, continued.
- Read since the first deposition: `front/PROVISIONAL_ADJUDICATION.md`, `holmes/HOLMES.md`, `moriarty/MORIARTY.md`, `blind_pass/BLIND_PASS.md`, and the headings and probe-triage index of `evidence/case/source/prior-round-2-case.md`. I did not open the evidence subdirectories file by file. Where I cite a probe result, I am relying on the investigator's report (REPORTED).
- Read in `tree-watson` for these repairs: `docs/rust-standard.md` §13 (lines 195 to 203) and its ledger row 13 (line 377); `docs/testing-standard.md` rule 8 (lines 162 to 168) and ledger row 8 (line 334); the `Error` enum in `xtask/src/main.rs` (lines 223 to 233); and grep results for `tempdir(`, `TempDir` and `.close()` in `xtask/src`, plus a search for any existing check that a tool is present (none found).
- Executed: nothing. Every repair below is PROPOSED and untested.

## Dispositions I agree or disagree with

| Finding | Provisional | My view | Reason |
| --- | --- | --- | --- |
| F-12 | REQUIRED_REPAIR | Agree | `docs/rust-standard.md` §13 line 202 says "`Drop` is not relied on for anything that can fail." `tempfile::TempDir`'s `Drop` ignores a failed removal, and `xtask/src/packaged_tests.rs` lines 51 to 96 rely on it for every outcome. `AGENTS.md` says new code complies from its first commit, so the older precedent in `xtask/src/bench_ir.rs` line 158 does not excuse this. That meets limb (a) of the adverse-consequence rule. The reader harm also exists: a contributor's `$TMPDIR` keeps about 0.5 GB per failed removal and nothing tells them. |
| F-13 | REQUIRED_REPAIR | Agree | `docs/testing-standard.md` rule 8 line 164 says "No dependence on a tool the harness did not verify is present." `xtask/tests/packaged_tests.rs` is new and depends on `tar` and `cargo` being on `PATH` without checking. That meets limb (a). The harm is a false alarm, never a false pass: someone without `tar` gets a spawn error buried in a transcript. |
| F-15 | FOLLOW_UP | Agree, with one condition | No wrong merge action is left now that hosted CI is green at the head. But landing W-R-1 and W-R-2 makes the body's test inventory and commit list false at the new head ("Six unit tests", "Three integration tests", the gate's commit list). Acceptance criterion 4 requires the body's claims to be true at the head. So W-R-3 becomes required as soon as W-R-1 or W-R-2 lands. |
| F-17 | FOLLOW_UP | Raise for the front office to rule on | `AGENTS.md` ("Working"): "When behavior changes, change the page that describes it in the same pull request." `CONTRIBUTING.md` line 51 describes what preflight runs, and preflight's behaviour changed. The counter-reading: `docs/ci.md` is *the* page and was updated, and `CONTRIBUTING.md` had already fallen behind (it omits `docs-replay` and `rust-file-limits`). The fix takes five minutes, so I recommend bundling it into this change (W-R-4) whichever way the ruling goes. |
| F-14, F-16, F-2, F-8 | FOLLOW_UP | Agree | No contract is violated. Each is tracked by #1136 or #1142, or needs a tracking line (W-R-6). |
| F-18 | ACCEPTED | Agree | I found no wrong action for any reader. |

## Repair Menu

Repairs are ordered by decision necessity, then by impact, then by yield per effort.

### W-R-1: Remove the scratch directory explicitly and report a failed removal (F-12)

- Type: CODE, TEST, DOC (one line), CHANGELOG (one clause).
- Finding: F-12. Disposition: REQUIRED_REPAIR. Scope: THIS_CHANGE.
- Audience: contributors running preflight; the maintainer checking §13.
- Concrete edit to `xtask/src/packaged_tests.rs`:
  1. After `tempfile::tempdir()`, move everything that uses the scratch directory into one helper: the `require_outside_workspace` refusal, the unpack, the `cargo test` run and the count. It should take `scratch: &Path` and return `Result<usize, Error>`, the passed count. `run_packaged_tests` keeps ownership of the `TempDir`.
  2. In `run_packaged_tests`:

     ```rust
     let outcome = test_unpacked_archive(workspace, crate_name, &archive, scratch.path());
     let scratch_path = scratch.path().to_path_buf();
     let removal = scratch.close();
     let passed = finish(outcome, removal, &scratch_path)?;
     println!("xtask: packaged {unpacked_name}: {passed} tests passed from the unpacked archive");
     ```

  3. Add a pure function `finish(outcome: Result<usize, Error>, removal: std::io::Result<()>, scratch: &Path) -> Result<usize, Error>` with this behaviour:
     - Run passed, removal succeeded: return `Ok(passed)`.
     - Run passed, removal failed: return `Err(Error::CheckFailed { check: "packaged-tests scratch directory".into(), failures: vec![format!("failed to remove {}: {source}", scratch.display())] })`.
     - Run failed, removal succeeded: return the run's error unchanged.
     - Run failed, removal failed: print `xtask: failed to remove <path>: <source>` on stderr and return the run's error, so the verdict's cause is not hidden.

     I chose `CheckFailed` over `Usage` so that the failure does not end with "Run `cargo xtask --help` for usage." (Moriarty O-3). If the author prefers `Usage`, to match the existing scratch-creation error at line 52, that also satisfies §13.
  4. Keep the `TempDir` itself. Its `Drop` remains only as a backstop for a panic or an interrupt, which is F-7 and #1142.
- Tests, in the `#[cfg(test)]` module of `packaged_tests.rs`, each with a synthesized `std::io::Error::other("denied")`:
  - `a_failed_scratch_removal_fails_a_passing_run_and_names_the_directory`: `finish(Ok(17), Err(..), path)` returns `CheckFailed` whose failure names the path.
  - `a_failed_run_keeps_its_own_error_when_removal_also_fails`: `finish(Err(CommandFailed{..}), Err(..), path)` returns the `CommandFailed`.
  - `a_passing_run_with_a_removed_scratch_directory_reports_its_count`: `finish(Ok(17), Ok(()), path)` returns `Ok(17)`.
- Showing red first: write the three tests against a stub `fn finish(outcome, _removal, _scratch) { outcome }`. That stub is today's behaviour, since removal errors are ignored. The first test must fail and the other two pass. Then implement, and all three pass. As a deliberate mutant, put the stub back after implementing: the first test must fail.
- Optional stronger test, Unix only, not required: give the stand-in crate a test that creates `$CARGO_MANIFEST_DIR/locked/f` and sets `locked/` to mode `0o555`. Then the real removal fails, and the integration test asserts a nonzero exit naming the scratch path. It must restore the permissions under its own `TMPDIR` afterwards. It cannot go red when run as root (as the contributor container may be), so I would not make it the acceptance check.
- Docs: add to the "Packaged crate" bullet in `docs/ci.md` line 97: "It removes its scratch directory when it finishes and fails, naming the directory, if it cannot." In the existing #1131 entry in `CHANGELOG.md` line 23, add: "and it fails if it cannot remove its scratch directory." No new changelog entry is needed, because #1131's entry is still unreleased.
- Effort: 45 to 90 minutes, assuming the helper split stays under the file-size limits. The file is 319 lines against a 500-line limit.
- Acceptance check: the three unit tests are red against the stub and green after the change; `cargo xtask packaged-tests` still prints `17 tests passed` at the new head; a full `cargo xtask preflight` passes; and nothing in `packaged_tests.rs` relies on `Drop` on a normal return path (by reading the code).
- Dependencies: none. Validation: PROPOSED.
- Limit: test code across the repository also relies on `TempDir`'s `Drop`, including this pull request's `xtask/tests/packaged_tests.rs`. I do not read §13 ("a tool that reads and writes files") as covering a test's own sandbox, and I do not ask for that here. If the front office reads §13 more widely, that is a repository-wide question and belongs in a separate issue.

### W-R-2: Verify `tar` and `cargo` before the integration tests rely on them (F-13)

- Type: TEST. Finding: F-13. Disposition: REQUIRED_REPAIR. Scope: THIS_CHANGE.
- Audience: a contributor running `cargo test --workspace` or preflight on a machine without one of the tools; the maintainer checking rule 8.
- Concrete edit to `xtask/tests/packaged_tests.rs`:
  1. Add `fn tool_is_present(name: &str, path: Option<&OsStr>) -> Result<(), String>`. It spawns `name --version` with stdout and stderr captured, with `PATH` replaced by `path` when one is given. It returns `Err` naming the tool and the spawn error or exit status. `--version` works for GNU tar, bsdtar (macOS, and Windows `tar.exe`) and cargo.
  2. Add `fn require_tools()`. It calls `tool_is_present` for `"tar"` and `"cargo"` with the inherited `PATH` and panics with `"`{name}` must be on PATH for the packaged-tests integration tests: {error}"`. Call it as the first line of `packaged_tests(...)`, the helper every scenario uses, so no scenario can reach the xtask binary without the check. The child inherits the test's `PATH` because the helper removes only the three Cargo directory variables, so checking that `PATH` checks the one the gate will use.
  3. Add a test showing that the check can fail (rule 4): `a_tool_missing_from_the_path_is_named`. It creates an empty `tempfile::tempdir()` and asserts that `tool_is_present("tar", Some(empty.path().as_os_str()))` returns `Err` containing `tar`.
  4. Update the module header (lines 5 to 7). Today it says "One test runs it twice and the other two run it once". Add that a fourth test runs no command and checks the presence check itself.
- Not a repair: skipping when a tool is absent. Rule 4 forbids a test that returns early without asserting, so the check must fail loudly.
- Showing red first: write `a_tool_missing_from_the_path_is_named` against a stub `tool_is_present` that returns `Ok(())`. It must fail. Then implement it, and it passes. For the wiring, put `PATH` pointing at an empty directory into the `ambient` set of one scenario in a throwaway worktree. That scenario should panic with the "must be on PATH" message rather than a transcript containing `failed to spawn`. Record this as a calibration, not a maintained test.
- Effort: 30 to 60 minutes.
- Acceptance check: the new test is red against the stub and green after; all four integration tests pass in `cargo test -p xtask --test packaged_tests`; preflight passes; the header comment matches the tests.
- Dependencies: none. It touches a different file from W-R-1. Validation: PROPOSED.
- Limit: this verifies that the tools are present, not that they are the right ones (GNU tar on Windows, Moriarty M-A-18). Rule 8 asks only for presence.

### W-R-3: Bring the pull request body up to the head (F-15)

- Type: PR_BODY. Finding: F-15. Disposition: FOLLOW_UP at `fe7807f0`. It becomes required once W-R-1 or W-R-2 lands, because the body's test counts and commit list then become false at the new head (acceptance criterion 4). Scope: THIS_CHANGE (body edit only).
- Audience: the maintainer deciding the merge, and anyone reading the merge record later.
- Concrete edit:
  1. Under "The gate", after the commit list, add a paragraph: "The head is `<new head>`. `bcaf2735` merges `main` (#1104) and changes nothing under `xtask/`, `crates/wesley-cli-canon/` or `docs/ci.md`. `fe7807f0` changes only the header comment of `xtask/tests/packaged_tests.rs`." Then list the W-R-1 and W-R-2 commits with one line each.
  2. "Cost against the preflight budget": add a row for the hosted "Rust product preflight" gate step at the new head (the time from the log, and the run ID), or say that the measurements are at `7dab12f6` and that the gate code is unchanged since then.
  3. "Tests added": change the count to the new number of unit tests (nine if W-R-1 lands as proposed) and integration tests (four if W-R-2 lands). For each new test, say how it was shown red (the stubs in W-R-1 and W-R-2).
  4. "Relation to #1114": restate the `git merge-tree` result at the new head, not at `7dab12f6`.
  5. Checklist: write "`cargo xtask preflight` passes (at `<head>`, local and hosted run `<id>`)".
- New factual claims to check before posting: that `git diff 7dab12f6 bcaf2735 -- xtask crates/wesley-cli-canon docs/ci.md` is empty (Holmes reports it was, at F-4); that `fe7807f0` touches only that comment (the case header says so, but I have not checked it); the hosted run ID and step time at the final head; the merge-tree result at the final head.
- Effort: 15 to 30 minutes. Acceptance check: every commit ID, count and time in the body refers to the final head or carries its own commit. Validation: PROPOSED.

### W-R-4: Name the new step where `CONTRIBUTING.md` and `docs/architecture.md` list preflight and `xtask` (F-17)

- Type: DOC. Finding: F-17. Disposition: FOLLOW_UP as adjudicated. I recommend the front office consider REQUIRED_REPAIR under `AGENTS.md`'s "change the page that describes it in the same pull request". Scope: THIS_CHANGE recommended, because it takes minutes.
- Concrete edit:
  - `CONTRIBUTING.md` line 51: "That is formatting, clippy with warnings denied, the documentation checks, the workspace tests, the lean-core check, the packaged-crate tests of `wesley-cli-canon`, a CLI smoke run and the documentation replay."
  - `docs/architecture.md` line 121: add `packaged-tests` to the list of `cargo xtask` commands.
- Reader and wrong action: a new contributor reading `CONTRIBUTING.md` does not expect a step that needs `tar` and a `TMPDIR` outside the checkout. They then hit a failure they were not told about, although its message names the fix.
- Acceptance check: both lists name the step, and `cargo xtask docs-check` passes. Effort: 5 to 10 minutes. Validation: PROPOSED.

### W-R-5: Follow-ups already tracked (F-2, F-7, F-8, F-10, F-11, F-16)

- Type: CODE, TEST or DOC as each issue states. Disposition: FOLLOW_UP. Scope: FOLLOW_UP.
- F-2 (and the blind pass's B-F-1): #1136, as written.
- F-7, F-16: #1142 Acceptance 1. If the guard is not simple, its "or document" branch covers F-16: one sentence in `docs/ci.md` saying where an interrupted run leaves its scratch build and how large it can be. W-R-1 does not cover interruption.
- F-8 (and B-F-3): #1142 Acceptance 2. See W-P-9 below for a ready-made form.
- F-10: #1142 Acceptance 3. Moriarty's M-A-10 (11 of 11 trials clean) is input to that work.
- F-11: #1142 Acceptance 4.
- No new issue is needed for these. Validation: N/A, since they are tracked rather than designed here.

### W-R-6: Record F-14 and the surviving depth mutant where follow-up work will see them

- Type: DOC (an issue comment or an amendment to the issue body), done by a human; reviewers make no GitHub writes. Findings: F-14, and observation O-2 for the mutant. Disposition: FOLLOW_UP.
- Concrete edit: add to #1142, or to a new `triage:*` issue:
  - (a) Make the gate state which test targets ran from the archive, or compare them with a checked-in list, so that a new `exclude` entry cannot quietly shrink the packaged suite (F-14, Moriarty M-F-1).
  - (b) Make the `couldn't read` failure's remedy line, already in #1142 Acceptance 4, say to move the file into the crate rather than to exclude the test.
  - (c) The `packaged-tests-drops-crate-depth` mutant survives (W-P-6).
- Reader and wrong action: a contributor adding tests copies the `exclude` precedent to quiet the gate, and the packaged suite shrinks with every gate green.
- Effort: 10 minutes to file. Validation: PROPOSED.

### No repair: F-18

F-18 is ACCEPTED: the README links the schema on `main`, the issue suggested reusing `package_archives.rs`, rule 19 does not name the gate, and `docs/ci.md` says "no test ran" where the code checks "no test passed". I found no reader who would take a wrong action.

## Path to READY as I see it

- W-R-1 (F-12) and W-R-2 (F-13).
- Then W-R-3, which they make necessary.
- W-R-4, if the front office rules that the `AGENTS.md` docs rule binds.

All findings are LOW or INFORMATIONAL, so severity precedence adds nothing.

## Probe Triage

PROMOTE here means that a maintained test already expresses the contract and has killed this mutant. All validation statements rest on the investigators' reports.

| ID | Probe(s) | Contract | Destination | Rationale and remaining work |
| --- | --- | --- | --- | --- |
| W-P-1 | Holmes M1 `packaged-tests-ignores-cargo-test-exit-status`; blind `gate-ignores-cargo-test-exit` | A nonzero `cargo test` exit fails the gate even after tests passed | PROMOTE | Killed only by `a_documentation_example_that_reads_outside_the_crate_fails_the_run_after_other_tests_passed` (REPORTED by both). Keep the patch and its SHA-256 in the case. Nothing left to do. |
| W-P-2 | Moriarty M-A-7 `packaged-tests-drops-build-dir-env`; blind `gate-keeps-ambient-build-dir` | An ambient build directory is not reused | PROMOTE | Killed by `a_cargo_configuration_above_the_scratch_directory_...`. The environment-variable form is still covered only by Cargo's precedence rules (the PR body, Table 4). Nothing left to do. |
| W-P-3 | Moriarty M-A-8 `packaged-tests-unpacks-at-scratch-root`; blind `gate-unpacks-at-scratch-root` | A file beside the scratch directory cannot stand in | PROMOTE | Killed by `a_file_beside_the_scratch_directory_...`. Nothing left to do. |
| W-P-4 | Holmes M2b, Moriarty M-A-4 `canon-vectors-includes-repository-schema`, blind `test-reads-repository-schema` | #1131 Acceptance 2 on the real crate | ARCHIVE | This is the issue's named calibration and Definition-of-Done evidence. The class is maintained on the stand-in by W-P-3's tests and in practice by the gate itself. A maintained copy would duplicate the gate at about 30 s or more per run. |
| W-P-5 | Moriarty M-A-6 `cli-canon-doc-example-reads-repository-schema`; blind `doc-example-reads-repository-schema` | The doc-example edge on the real crate | ARCHIVE | Already PROMOTED in stand-in form (W-P-1's test). Keep these as evidence that the real crate behaves like the stand-in. |
| W-P-6 | Moriarty M-A-9 `packaged-tests-drops-crate-depth` (SURVIVED) | The `crates/` depth mirror | MINIMIZE_THEN_PROMOTE, scope FOLLOW_UP (W-R-6 c) | Untested idea: with the mutant, `../../../` from a stand-in test resolves to the scratch root, which holds the fresh `target/`. A stand-in test that reads `include_str!("../../../target/CACHEDIR.TAG")` compiles in the stand-in workspace, which has its own `target/`. It should be refused by the real gate, since `<scratch>/workspace/target` does not exist, and pass under the mutant, if Cargo writes `CACHEDIR.TAG` before compiling the test. That last step is a HYPOTHESIS: validate it by running the mutant before adopting the test. If it does not kill the mutant, ARCHIVE with Moriarty's near-equivalence reading. |
| W-P-7 | Holmes M2 (faulty: stale mutant xtask binary from a shared target directory) | None | ARCHIVE | Faulty probe, corrected by erratum H-E-1 and rerun as M2b. It establishes nothing about the gate. The hazard it shows (fair copies sharing a target directory) concerns the case's own method, not the product. Future runs of `run_mutant.py` should use one fresh `CARGO_TARGET_DIR` per mutant. |
| W-P-8 | Moriarty M-A-5 `cli-canon-fix-reverted` | #1120 defect restored; gate fails | ARCHIVE | An independent historical reproduction of the PR body's Table 3 row 1. It is the restored defect itself, so not a maintainable test. |
| W-P-9 | Moriarty M-A-11 (TMPDIR inside the workspace refused) | #1131 known failure mode; F-8 | MINIMIZE_THEN_PROMOTE, scope FOLLOW_UP (#1142 Acceptance 2) | Form: an integration test that sets `TMPDIR` to a directory inside the stand-in workspace and asserts a nonzero exit, stderr containing `is inside the workspace`, and no `tests passed` line. Show it red with `require_outside_workspace` made to return `Ok(())`: the run then either tests a workspace member or fails differently, and the message check tells which. PROPOSED. |
| W-P-10 | Moriarty M-A-10 (shared target directory, 11 runs) | F-10 | ARCHIVE now; RETAIN_IN_SPECIALIZED_SUITE when #1142 Acceptance 3 is done | 11 of 11 clean on one host does not exclude the race. #1142 names a stress test as its form. This run is its seed design: a `.cargo/config.toml` above `TMPDIR` naming one `target-dir`. |
| W-P-11 | Moriarty M-A-2, blind B-A-6 (the `.crate` path under a build directory) | The gate reads the archive Cargo just wrote | ARCHIVE | This is a Cargo behaviour on 1.100.1, not the gate's logic. If #1142 Acceptance 3 gives the archive a run-specific location, the assumption goes away. |
| W-P-12 | Blind B-A-8 (`CARGO_TERM_COLOR=always`) | The count parser sees plain result lines | ARCHIVE | Not reproduced under one condition. The unit tests already pin the parser on plain lines. |
| W-P-13 | Controls and golden runs: Holmes E1, E4, E5, E6; Moriarty M-A-1, M-A-3, M-A-12 to M-A-16; blind gate-run-head, preflight, B-A-7 | Acceptance, cost, file limits, package contents | ARCHIVE | Evidence for this decision and for the issues' Definition of Done. Preflight already runs the gate on every change, so none needs a further maintained home. |
| W-P-14 | Proposed by this recall: the unit tests in W-R-1 and the presence test in W-R-2 | §13, rule 8 | PROMOTE once written | Proposed maintained tests, not probes. Each W-R gives the red-first stub. Validation: PROPOSED until shown red and green. |

## Limits

- I executed nothing. The repairs are designs. The test names, the `finish` signature and the error wording are proposals for the author to adjust.
- I rely on Holmes, Moriarty and the blind pass for every mutant outcome. I did not open their result files.
- I have not verified that `tar --version` succeeds on every `tar` the contributor container and Windows hosts might resolve.
- The W-P-6 test idea rests on an unverified assumption about when Cargo writes `CACHEDIR.TAG`.
- The scope of rule §13 for test sandboxes (W-R-1, Limit) is left to the front office.
