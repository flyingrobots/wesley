<!-- markdownlint-disable MD041 -->

## Linked issue

Closes flyingrobots/wesley#1120
Closes flyingrobots/wesley#1131

## Kind of change

- [ ] Refactoring: no test and no golden file changes
- [ ] New feature: adds tests, edits none
- [x] Bug fix: adds a test that was observed red on the unfixed code
- [ ] Behavior change: the only kind that edits an existing expectation

The executing test is the new `cargo xtask packaged-tests` step. It was added after the fix commit, not before it; Tests added says how its red was shown. No existing expectation is edited: one test moves to another file unchanged.

## Scope grew beyond the first issue

flyingrobots/wesley#1120 says "Contracts touched: None" and names only `crates/wesley-cli-canon`. This pull request also adds a `cargo xtask` command, a preflight step and a `docs/ci.md` entry, which is the work of flyingrobots/wesley#1131. The first review of this pull request (at `36822211`) found that the fix shipped with no executing test, so the defect could return with every gate green. The gate cannot land before the fix, because it fails on `main` until the fix exists, and the fix should not land without it. The coordinator decided to deliver both here.

## Problem

`cargo test` fails to compile when it is run from the packaged `wesley-cli-canon` crate (the `.crate` archive that `cargo package` builds and crates.io serves). The integration tests and the documentation example in `src/lib.rs` use `include_str!` paths that leave the crate directory: two `qw` fixtures under `test/fixtures/cli-canon/` and the JSON Schema under `schemas/`. Those files are not in the archive. No gate ran tests from an archive, so nothing reported it.

## Invariant affected

Every file that a packaged target of `wesley-cli-canon` reads at compile time is inside the package, and preflight proves it by running the tests from the archive.

## Approach

### The fix (`36822211`)

- The two fixtures that only this crate reads, `qw.canon.json` and `qw.canon.sha256`, move to `crates/wesley-cli-canon/tests/fixtures/`. Git records both as renames with no content change. `test/fixtures/cli-canon/qw.graphql` stays, because `wesley-bin` reads it.
- The tests and the documentation example include the fixtures from their new place.
- The JSON Schema stays in `schemas/`. The one test that reads it, `qw_canon_fixture_validates_against_draft_2020_12_schema`, moves unchanged from `tests/canon_vectors.rs` to the new `tests/repository_schema.rs`, and `Cargo.toml` excludes that file from the package. It still runs in the workspace.
- `crates/wesley-cli-canon/README.md` names the new fixture path and says the schema is in the repository, not in the package.

### The gate (`a9899a76`, `9a4f18e2`, `728a6f6e`, `642e0475`, `a25df6f0`, `9d739797`)

- `cargo xtask packaged-tests` (new file `xtask/src/packaged_tests.rs`) runs `cargo package -p wesley-cli-canon --locked --offline --allow-dirty`, unpacks the archive with `tar` into a scratch directory, refuses a scratch directory inside the workspace, and runs `cargo test --locked --offline` in the unpacked crate.
- It fails when that command fails and when no test passed. On success it prints the count: `xtask: packaged wesley-cli-canon-0.4.0-alpha.2: 17 tests passed from the unpacked archive`.
- The build directory is inside the scratch directory, so it is new on every run. See Failure modes for why.
- Since `9d739797` the run sets both `CARGO_TARGET_DIR` and `CARGO_BUILD_BUILD_DIR`, so a target or build directory named in the environment or in a Cargo configuration file is not used. The archive is unpacked as deep below an empty directory as the crate lies below the workspace root (`<scratch>/workspace/crates/` here), so a path that climbs out of the crate and stays in the workspace ends in that empty directory.
- `cargo xtask preflight` runs the step after the lean core check, so the hosted product job (`rust-native.yml`) runs it without a workflow change.
- `docs/ci.md` describes the step, and `CHANGELOG.md` has entries under Added and Fixed.

## Alternatives rejected

| Alternative | Why not |
| --- | --- |
| Copy the schema into the crate | Two copies of a wire contract can drift, which is the risk the issue names. |
| Move the schema into the crate | `docs/rust-standard.md` rule 14.2 makes `schemas/` the definition, and the schema sweep in `crates/wesley-core/tests/generated_json_artifacts.rs` reads that directory. |
| A symbolic link from the crate to the schema | A Windows checkout without symbolic-link support gets a text file holding the path. |
| Read the schema at run time and skip when it is missing | A test that returns early without asserting proves nothing (`docs/testing-standard.md`, rule 4). |
| Keep the gate's build directory in the workspace `target/` to reuse compiled dependencies | Tried first. It passed a mutant; see Failure modes. |
| Unpack with a Rust `tar` and `flate2` dependency | Two new dependencies for `xtask` (`docs/rust-standard.md` rule 19.1) where the `tar` program does the job; a missing `tar` fails the step with a spawn error. |

_Table 1. Alternatives considered. The first four concern the schema test, the last two the gate._

## Failure modes

- **Stale build artifacts.** Cargo gives every packaged file the same fixed modification time. With a reused build directory, Cargo treated a changed test as already built, and the gate passed a mutant that adds an `include_str!` outside the crate. The gate therefore builds in a new directory on every run, which compiles the crate's dependencies each time: about 28 seconds on the author's machine.
- **Ambient Cargo settings.** Until `9d739797` the gate set only `CARGO_TARGET_DIR`. A build directory named by `CARGO_BUILD_BUILD_DIR`, or by `build.build-dir` in a Cargo configuration file above the scratch directory, was still shared between runs, and the same mutant passed. The gate now sets both variables. An ambient `CARGO_BUILD_TARGET_DIR` never fooled it, because `CARGO_TARGET_DIR` takes precedence.
- **Files around the scratch directory.** Until `9d739797` a path that climbs out of the unpacked crate ended in the directory holding the scratch directory, and a file planted there satisfied it. The unpack location now mirrors the crate's depth in the workspace. A path that climbs above the workspace root is still resolved against whatever surrounds the scratch directory; such a path reads outside the repository and is not the defect this gate exists for.
- **Cargo warning.** Cargo prints `warning: ignoring test repository_schema as tests/repository_schema.rs is not included in the published package` each time it packages this crate. That is the exclusion working.
- **Offline.** Both Cargo commands use `--offline`, so the step needs the dependencies in Cargo's cache. Preflight has already built the workspace by then.
- **One crate.** The gate covers `wesley-cli-canon` only. The other crates' tests read repository fixtures and would fail it; flyingrobots/wesley#1120 left them out as a separate decision.
- **Unused development dependency.** The packaged manifest still declares `jsonschema`, which only the excluded test uses, so the gate compiles it for nothing. flyingrobots/wesley#1136 tracks removing it.

## Tests added

The gate was added after the fix, so no commit in this branch's history has the gate red before the fix. Its red was shown by running it in throwaway detached worktrees; the full output is in the pull request comment for `642e0475`.

| Case | Tree | Result |
| --- | --- | --- |
| Gate on the unfixed code | `f52c9b4d` (the tree of `main` at `713a6cd0`) with this branch's `xtask/` changes applied | Exit 1: four `couldn't read` compile errors |
| Gate on the head | `642e0475` | Exit 0: 17 tests passed from the unpacked archive |
| Gate on a mutant | `642e0475` plus `include_str!("../../../schemas/wesley-cli-canon-v1.schema.json")` in `tests/canon_vectors.rs` | Exit 1: one `couldn't read` compile error |
| Same mutant, earlier gate with a reused build directory | Working tree before `9a4f18e2` | Exit 0: the mutant passed, which is why the build directory is now fresh |

_Table 2. Gate runs. The gate fails without the fix and on a reintroduced defect, and passes at the head._

Six unit tests in `xtask/src/packaged_tests.rs` cover the two pure decisions, how many tests passed and whether to refuse the run:

- `passed_tests_are_summed_over_every_target_and_the_documentation_examples` and `a_test_name_that_quotes_a_result_line_is_not_counted`: red at `a9899a76` against a stub returning zero, green at `9a4f18e2`.
- `a_run_in_which_no_test_passed_is_refused_and_names_the_crate`: red at `728a6f6e` against a stub that never refuses, green at `642e0475`.
- `a_failed_target_contributes_no_passed_tests`: passes against the stub; shown red, together with the quoted-line test, by a mutant counter that accepts any result line.
- `a_run_with_passed_tests_reports_their_number`: not shown red by any stub or mutant.
- `output_without_a_result_line_counts_no_tests`: not shown red by any stub or mutant.

Two integration tests in `xtask/tests/packaged_tests.rs` run the `xtask` binary's `packaged-tests` command on a stand-in workspace with no dependencies, whose packaged test is changed to read a workspace file outside the crate. Both were red at `a25df6f0` (the command exited 0) and are green at `9d739797`:

- `a_cargo_configuration_above_the_scratch_directory_does_not_carry_a_build_into_the_next_run`
- `a_file_beside_the_scratch_directory_does_not_stand_in_for_a_workspace_file`

The environment-variable form of the first cannot be made to fail on the stand-in: the variable also reaches `cargo package`, whose verification build rewrites the stand-in's library and forces a rebuild. It was shown on the real crate instead, with the variable naming one directory for a run on this branch and then a run on the mutant of Table 2:

| Variable | Gate before `9d739797`, on the mutant | Gate at `9d739797`, on the mutant |
| --- | --- | --- |
| `CARGO_BUILD_BUILD_DIR` | Exit 0: 17 tests passed (the reused build) | Exit 1: `couldn't read` |
| `CARGO_BUILD_TARGET_DIR` | Exit 1: `couldn't read` | Exit 1: `couldn't read` |

_Table 3. Ambient environment variables on the real crate. The run on this branch exited 0 in all four cases._

All of these are author-time observations. The acceptance command of flyingrobots/wesley#1120, run by hand, is recorded red at `f52c9b4d` and green at `36822211` in the first pull request comment.

## Format and API compatibility

No library code changes. The package of `wesley-cli-canon` gains two fixture files and loses none. `cargo xtask` gains the `packaged-tests` command, and `cargo xtask preflight` gains a step.

## Determinism implications

None for the compiler. The gate uses no network and a build directory it owns.

## Security implications

None. No workflow changes.

## Relation to #1114

flyingrobots/wesley#1114 (draft, for flyingrobots/wesley#1112) adds this crate to the published set. The two pull requests can merge in either order: a trial merge of its head `16c26867` into `36822211` was clean, its four `release_crates` tests passed on the merged tree, and its `cargo package` command succeeded there. At `642e0475`, `git merge-tree` reports a clean textual merge with the same head (not checked again at `9d739797`); the tests were not run again on that merged tree. No file overlaps except `CHANGELOG.md` and `crates/wesley-cli-canon/Cargo.toml`.

## Checklist

- [x] One purpose, and small enough to review rigorously
- [x] `cargo xtask preflight` passes
- [x] `cargo xtask legacy-preflight` passes, if Node tooling or the lockfile changed
- [x] No file over a limit in `docs/rust-standard.md` grew, and no ledger count rose
- [x] The page that describes changed behavior is updated, and `CHANGELOG.md` has an entry
- [x] No widened permissions or secrets in workflows
- [x] Follow-on work is filed as issues: flyingrobots/wesley#1136

Merged with a merge commit. No rebase, no squash.


