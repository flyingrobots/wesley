# Provisional adjudication, case wesley-pr1130-r4 (round 2)

Front office, plain voice. Head `9d739797cc3ad0f8ab603abc8055494f3a407575`. Frozen testimony:

| Report | SHA-256 |
| --- | --- |
| holmes/HOLMES.md | 5d9c63b60d699965d9f26368f29556f1f7354bc52938bfe2dde74f88a5373310 |
| moriarty/MORIARTY.md | 89b77959814fba4635acd077a3dfac90aaae43ab952d2851befe2f87f001dbc7 |
| watson/WATSON_FIRST.md | 49d550fae240576492d02e73556e08a27bcba33f88dc348625e2bbb5b3637cbf |

Global IDs continue the series: F-1 to F-3 come from round 1 (case wesley-pr1130-r1 at `36822211`) and are rechecked here at the candidate. New findings start at F-4.

## Prior findings rechecked at the candidate

- **F-1 (round 1, LOW, was REQUIRED_REPAIR): the bug fix shipped no automated test.** Rechecked: the head adds `cargo xtask packaged-tests`, run by preflight (source `xtask/src/preflight.rs`; hosted run at the head prints the step, Moriarty M-A-15). It fails on the unfixed crate with four `couldn't read` errors (Holmes E12) and on the #1131 mutant (Holmes E3, Moriarty M-A-2), and passes at the head (Holmes E2, E11; Moriarty M-A-1). The PR body now declares the test was added after the fix and shows its red out of history (Table 2). Provisional: REPAIRED at this head. Kept as ACCEPTED with basis "repaired and verified", not WITHDRAWN.
- **F-2 (round 1, LOW, FOLLOW_UP): packaged manifest keeps the unused `jsonschema` dev-dependency.** Rechecked by source: `crates/wesley-cli-canon/Cargo.toml` line 24 still declares it; the PR body now discloses it under Failure modes and issue #1136 tracks it; Holmes E9 compiled 86 crates. Provisional: still CONFIRMED, LOW, FOLLOW_UP (#1136).
- **F-3 (round 1, INFORMATIONAL, ACCEPTED): small wording points.** Rechecked by source: the packaging warning is now explained in docs/ci.md (that sub-point repaired); CHANGELOG still says "The `qw` digest fixture moved" for two files; the README still links the schema on `main` (Watson also notes this). Provisional: INFORMATIONAL, ACCEPTED.

## New findings (provisional)

| ID | Local IDs | Mechanism | Status | Severity | Disposition |
| --- | --- | --- | --- | --- | --- |
| F-4 | H-F-2, W-F-1 (W-C-4) | Issue #1131 Acceptance 3 asks that the gate's added time be stated in the pull request "against the 10 minute preflight budget". The body gives "about 28 seconds on the author's machine" inside a Failure modes bullet, without naming the budget or a preflight total, and without the integration tests' cost. Measured here: gate step 30 s of a 174 s preflight (Holmes E11); hosted job 30.4 s (Moriarty M-A-15); the integration tests add about 1 to 6 s (Holmes E1). | CONFIRMED | LOW | REQUIRED_REPAIR (PR_BODY), clause (a): recorded acceptance criterion #1131 Acceptance 3 |
| F-5 | M-F-2 (M-A-3, M-A-8) | No test fails if the gate stops checking `cargo test`'s exit status. Both integration tests use a compile error in a test target, which leaves no result line, so the zero-tests refusal catches it anyway. A documentation example that reads outside the crate fails after 16 passing tests on the real crate, so only the exit status catches it. With the exit check dropped, all 8 xtask tests pass and the gate passes a stand-in doc example that cannot compile (exit 0, "1 tests passed"). Issue #1131's Test plan names this edge ("a documentation example that includes a file outside the crate"); the PR neither tests it nor shows a run of it. The head is correct (Holmes E4, Moriarty M-A-3). | CONFIRMED | LOW (Moriarty proposed MODERATE; see note) | REQUIRED_REPAIR (TEST), clause (a): #1131 Test plan edge |
| F-6 | M-F-1, M-F-6 | The PR body's "Invariant affected" says every file a packaged target reads at compile time is inside the package "and preflight proves it". Plain `cargo test` does not compile bench targets, nor non-default features: a stand-in bench reading outside the crate passes the gate (exit 0) and fails `cargo bench --no-run` from the same archive. The crate has no benches or features today. docs/ci.md and CHANGELOG scope it correctly (tests and documentation example). | CONFIRMED | LOW | REQUIRED_REPAIR (PR_BODY), clause (a): the recorded criterion that body claims are true of the head; repair is one sentence |
| F-7 | H-F-1, M-F-3 | An interrupted gate (Ctrl-C) leaves its scratch build in `$TMPDIR` (85 MB at 5 s, 362 MiB at about 15 s into the build; up to about 534 MB). Completed runs, passing or failing, clean up. Undisclosed. Watson W-F-3 (no output while the captured build runs) makes an interruption more likely. | CONFIRMED | LOW | FOLLOW_UP |
| F-8 | H-F-3, M-F-4 | Two gate behaviours have no calibrated test: `output_without_a_result_line_counts_no_tests` was never shown red (disclosed), and the scratch-inside-workspace refusal has no test (mutant survives). In both cases the gate still fails closed (compile failure fails on exit status; Cargo itself rejects a scratch inside this workspace), so no false pass. | CONFIRMED | LOW | FOLLOW_UP |
| F-9 | H-F-4 | docs/ci.md: "It fails when a test or documentation example reads a file that the archive does not hold" is broader than the gate (absolute paths, paths climbing above the workspace root). The next sentence and the PR body qualify it. | CONFIRMED | INFORMATIONAL | ACCEPTED |
| F-10 | H-F-5, M-F-5 | Two gate runs (or the two integration tests) sharing one target directory write the same `.crate` path between `cargo package` and `tar`; one could unpack the other's archive. Five parallel repetitions of the integration tests did not reproduce it (Holmes E13); the two-tree form was not attempted. | HYPOTHESIS | LOW | FOLLOW_UP (not decision-critical: requires a shared target dir and overlapping runs) |
| F-11 | W-F-3, W-F-4, W-F-5 | Reader points on the gate's console behaviour: no output during the captured `cargo test` (fresh dependency build, about 30 s); an outside-the-crate failure names a path in a deleted scratch directory and gives no remedy (move the file into the crate or exclude the test from the package); a spawn failure points to `--help` (existing convention). | CONFIRMED (SOURCE) | LOW | FOLLOW_UP |

Note on F-5 severity: judged by impact if triggered. If the guard were lost, the gate would pass a packaged documentation example that cannot compile from the archive: the #1120 defect class, whose consequence #1120 itself records as "only `cargo test` from the `.crate` tarball fails". That is LOW. Moriarty's MODERATE is preserved as a disagreement on severity; it does not change the disposition.

Watson W-F-2 (gate run at the exact head only implied in the body): the head's hosted preflight prints the passing step (Moriarty M-A-15), and both investigators ran it at the head. #1131's Definition of Done asks for the runs "in the pull request"; Table 2 records them at `642e0475`, which differs from the head only in the gate's build-directory and unpack-location changes. Provisional: folded into F-4's PR_BODY repair as an optional clarification, not a separate finding.

Watson W-F-6 (Cargo warning and the release operator): front office searched `RELEASE.md` and `xtask/src/package_archives.rs` at the head for any handling of warnings: none found; `wesley-cli-canon` is not in the published set until #1114. No wrong action identified. Not registered.

Watson's question on `--allow-dirty` and untracked files: not examined by any role. A consequence would be a local pass followed by a CI failure, not a missed defect. Coverage limit.

## Environment event

Moriarty E-1: at about 23:37 PST the shared `~/.cargo/registry/cache` and `src` were deleted and recreated by a process outside this case. Two of Moriarty's runs failed in setup and were rerun after `cargo fetch --locked`. Holmes's E8 `failed to download typenum ... --offline` may be the same event or the nonexistent TMPDIR; Holmes's E8b supersedes it either way.

## Provisional decision

CHANGES_REQUIRED. Path to READY: repairs for F-4 (PR body), F-5 (one integration test), F-6 (PR body). No CRITICAL, HIGH or MODERATE finding is open.
