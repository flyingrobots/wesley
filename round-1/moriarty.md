# Moriarty: falsification testimony

Case `wesley-pr1130-r1`, round 1, pull request flyingrobots/wesley#1130 at sealed head `368222116b7b24a063089b1fa5df9f7753a4cd73`, base `713a6cd0eee2cf7679d3d77de7baad80008f1822`. Phase: initial inquiry, falsification. This is testimony only: it gives no case decision, no repair menu and no probe-graduation decision.

Paths are relative to the case directory or to the repository root. Evidence files are under `evidence/moriarty/`; `COMMANDS.md` there lists every command with its transcript and exit status.

## Execution and isolation basis

- **Reviewer basis.** Fresh agent context. I was told nothing about anyone's view of the change. I did not read other investigators' directories, `reports/`, or the author's notes and trial directories.
- **What I read.** My role packet and the binding rules; `AGENTS.md`, `docs/rust-standard.md` and `docs/testing-standard.md` in full at the sealed head; `.github/pull_request_template.md`; the six source snapshots in `evidence/source/` (diff, pull request body and metadata, issues #1120 and #1131, the author's evidence comment); `xtask/src/package_archives.rs`, `package_readme.rs`, `preflight.rs`; the `release_crates.rs` of draft #1114 at `16c26867a032aa818b51ebda9988d26258ad2c03`; the mutant runner's source before using it.
- **Host.** Local macOS (Darwin 25.6.0), no sandbox, network available. `cargo 1.100.1 (3acc79c0c 2026-11-05) (Homebrew)` and `rustc 1.100.1 (20ddd0171 2026-11-25) (Homebrew)`, which is the version `rust-toolchain.toml` pins. No other toolchain was available (no `rustup`).
- **Network.** Cargo reached crates.io for the index and downloads. Nothing was uploaded; the one `cargo publish` carried `--dry-run` and printed `aborting upload due to dry run`.
- **Worktrees.** `tree-moriarty` (sealed head) was used for builds with `CARGO_TARGET_DIR` set into scratch; `git status --porcelain` was empty before and after every probe there. I created two detached worktrees that remain: `tree-moriarty-base` (base, clean) and `tree-moriarty-merge1114` (sealed head plus an uncommitted, never committed `git merge --no-commit --no-ff` of #1114's head; its index holds that merge). No branch was created or changed, nothing was committed or pushed, and the owner's checkout was used only as the Git object store.
- **Mutants.** Run with the packet's `run_mutant.py` under python3.12, each in a fair copy exported with `git archive` under `scratch/moriarty/mutants/`. No worktree was edited. The fair copy is not a sandbox; the commands were `cargo test` and one packaging script of mine.
- **Limits enforced.** None on CPU or memory. One cargo job set at a time. Timeouts: 900 s per mutant trial, 600 s per probe script.
- **Bulky output.** Target directories, `.crate` files and unpacked archives are in `scratch/moriarty/` and are retained. Nothing was deleted.
- **Stateful code review reference.** Not needed: the nine changed paths contain no polling, retries, saved evidence, identity or readiness decisions, or recovery commands. No setup limitation to report.
- **Prior knowledge.** None about this change beyond the packet.

## Ranking of vectors

Ranked by how much a counterexample would change the merge decision:

1. The acceptance command does not pass at the sealed head, or the red run at the base is not the claimed failure (M-A-1).
2. The fix holds today but nothing keeps it true, against the binding rule that a bug fix ships a test (M-A-2).
3. The workspace no longer runs the same tests, or the moved schema test is no longer live (M-A-3, M-A-4).
4. Draft #1114's release tooling rejects the new package shape (M-A-5).
5. Gates and the publish path at the head (M-A-6).
6. Side effects of the exclusion on the packaged crate (M-A-7).
7. Another reader of the moved fixtures breaks (M-A-8).

## Attempts

### M-A-1: the acceptance command at the head, with the base as control

- **Hypothesis.** `cargo test` in the unpacked `wesley-cli-canon` archive still fails at the sealed head under some ordinary invocation (the issue's unlocked form, `--locked --offline`, `--doc`, `--release`, `--all-targets --all-features`), or the archive lints dirty.
- **Attacked contract.** Issue #1120 Acceptance and Outcome; the pull request's claims "18 files", "12 + 4 integration tests and 1 documentation example pass", "gains two fixture files and loses no file it had".
- **Method.** `scripts/probe_package.sh`: in a clean detached worktree, `cargo package -p wesley-cli-canon` (the issue's form) and again with `--locked`; unpack the `.crate` into `scratch/moriarty/<label>/unpack/`, which has no `Cargo.toml` in any ancestor; run six cargo commands there. Oracle: exit status and the test result lines. Control: the same script at the base, which must fail with Cargo's `couldn't read` errors.
- **Outcome.** NOT_REPRODUCED. EXECUTED.
  - Head: both package commands exit 0 with `Packaged 18 files`. The archive listing matches the author's listing line for line. `cargo test` exit 0: 12 + 4 tests and 1 documentation example pass. `cargo test --locked --offline`, `cargo test --doc`, `cargo test --release --locked --offline`, `cargo test --all-targets --all-features --locked --offline` and `cargo clippy --all-targets --locked --offline -- -D warnings` all exit 0. The worktree stayed clean.
  - Base control: package exit 0; `cargo test` exit 101 with four `couldn't read` errors (three in `canon_vectors`, one in `canon_validation`); `cargo test --doc` exit 101 with the same error on `src/lib.rs`. This reproduces the author's red run at the base tree. I ran it at `713a6cd0`, not at the empty commit `f52c9b4d` the author names; `git rev-parse` gives both commits the tree `6df66e184834b22e6f4e5645087f5abb7e3c2621`.
  - `diff -r` of the two unpacked archives: seven files differ (`.cargo_vcs_info.json`, `Cargo.toml`, `Cargo.toml.orig`, `README.md`, `src/lib.rs`, two test files) and `tests/fixtures` exists only at the head. No file present at the base is absent at the head. The two packaged fixtures are byte-identical (`cmp`) to the base's `test/fixtures/cli-canon/qw.canon.json` and `qw.canon.sha256`.
- **Artifacts.** `transcripts/A1-head-package.txt`, `transcripts/A1-base-package.txt`, `scripts/probe_package.sh`. Head archive SHA-256 `ecf95075c289b3a70a2691cff0b7f6474d51b7c4278048d6c074d1cdd1cc2c90` (25,752 bytes); base archive `962a9d9d1fdba436e219d1e7b0dfe99e88d4e616d6795762890c7250c2e4b7ee` (25,265 bytes).
- **Limits.** One host, one toolchain (1.100.1). The `--offline` runs followed an online run in the same directory, so they show the packaged `Cargo.lock` resolves offline from a warm cache, not a cold one. The declared `rust-version` 1.88 was not exercised on the archive. No Linux or Windows run.

### M-A-2: reintroduce the defect and see whether any workspace gate notices

- **Hypothesis.** After this change, a packaged test target can again read a file outside the crate directory and every gate the repository runs stays green.
- **Attacked contract.** The pull request's stated invariant ("Every file that a packaged target of `wesley-cli-canon` reads at compile time is inside the package"); `docs/testing-standard.md` rule 12 and rule 3, Table 3.1; the pull request template's checked box "Bug fix: adds a test that was observed red on the unfixed code".
- **Method.** Mutant `packaged-test-includes-repository-schema` (patch SHA-256 `6c265a14b63177d7923b8e3a3ac7a822fd9c0255a5bcc501d3907a84c8b958b3`): one added line in `crates/wesley-cli-canon/tests/canon_vectors.rs`, `const _ESCAPES_THE_CRATE: &str = include_str!("../../../schemas/wesley-cli-canon-v1.schema.json");`. This is the mutant issue #1131 names. Two trials on the same patch:
  - `escape-workspace`: `cargo test -p wesley-cli-canon --locked` in the fair copy. This is the part of `cargo test --workspace` (the preflight's test step, `xtask/src/preflight.rs`) that touches this crate.
  - `escape-archive` (probe check, known-bad control): package the mutated crate, unpack outside the workspace, `cargo test --locked --offline`.
- **Outcome.** CONFIRMED_FINDING (M-F-1). EXECUTED.
  - `escape-workspace`: recorded outcome PASSED, exit 0, 12 + 4 + 1 tests and the documentation example pass. The mutant survives. It was the first build in its target directory (`Finished ... in 8.60s`), so the mutated source is what ran.
  - `escape-archive`: recorded outcome FAILED, exit 101, with `error: couldn't read 'tests/../../../schemas/wesley-cli-canon-v1.schema.json'` at `tests/canon_vectors.rs:19:34`. That matches the record's `expected_red`, so the manual acceptance command does detect the violation and the mutant is a real violation, not an equivalent one. The fair copy has no Git metadata, so this archive has 17 files (no `.cargo_vcs_info.json`) and was packaged with `--allow-dirty --no-verify`.
- **Artifacts.** `mutants/packaged-test-includes-repository-schema.patch`, `mutants/escape-workspace.json`, `mutants/escape-archive.json`, `mutants/results/escape-workspace/`, `mutants/results/escape-archive/`, `scripts/archive_test_in_copy.sh`.
- **Limits.** I ran the crate's test step, not the whole `cargo xtask preflight`, and no CI job. That no other preflight step packages and tests this crate is from SOURCE: `xtask/src/preflight.rs` runs fmt, file limits, manifest lints, clippy, docs-check, `cargo test --workspace`, lean-core, `--help` and docs replay; `cargo package` appears only in `package_archives.rs`, which lists files or verifies the build and never runs tests from an archive. The pull request body says the same.

### M-A-3: the workspace runs the same tests as before

- **Hypothesis.** A test was lost, renamed or duplicated in the move, or the moved test's body changed.
- **Attacked contract.** "In the workspace, `cargo test -p wesley-cli-canon` runs the same 17 tests and 1 documentation example as before (12 + 4 + 1 moved)"; "moves unchanged".
- **Method.** `scripts/probe_workspace_lists.sh`: `cargo test -p wesley-cli-canon --locked -- --list` and a full run at the base and at the head, each with its own target directory; `diff` of the sorted names. Separately (`scripts/probe_head_gates.sh`) an `awk` extraction of `qw_canon_fixture_validates_against_draft_2020_12_schema` from the base's `canon_vectors.rs` and the head's `repository_schema.rs`, compared with `diff`.
- **Outcome.** NOT_REPRODUCED. EXECUTED. Both revisions list 18 names (17 tests and the documentation example) and the sorted lists are identical. Base: 12 + 5 + doc 1, exit 0. Head: 12 + 4 + 1 + doc 1, exit 0. The 15-line test function is textually identical in both files.
- **Artifacts.** `transcripts/A3-workspace-lists.txt`, `transcripts/A6-head-gates.txt`.
- **Limits.** Only this crate's tests were run. `cargo test --workspace` was not run by me.

### M-A-4: the moved tests still read what they claim to read

- **Hypothesis.** After the move, the schema test no longer depends on `schemas/wesley-cli-canon-v1.schema.json`, or the golden test no longer depends on the moved digest file, so either could pass vacuously.
- **Attacked contract.** "It still runs in the workspace"; the golden oracle named in `canon_vectors.rs`.
- **Method.** Two mutants, each `cargo test -p wesley-cli-canon --locked` in a fair copy:
  - `schema-demands-absent-property` (patch SHA-256 `9169e821d35a338d7b12e3f3a92d707794ad2c584892e9e23bb04fedec23855d`): adds `"moriartyAbsent"` to the schema's top-level `required` list.
  - `moved-digest-fixture-altered` (patch SHA-256 `dccd719ead35196e1015fc0e525ac4d39ee4fb2c85f82fb47f3cdfa94fcb902a`): changes the last hex digit of `crates/wesley-cli-canon/tests/fixtures/qw.canon.sha256`.
- **Outcome.** NOT_REPRODUCED for the hypothesis; both safeguards held. EXECUTED.
  - Schema mutant, valid trial (`schema-rerun`): FAILED, exit 101; `qw_canon_fixture_validates_against_draft_2020_12_schema` panics at `tests/repository_schema.rs:23:5` with `qw.canon.json failed schema validation: ["\"moriartyAbsent\" is a required property"]`. This matches `expected_red`: KILLED.
  - Digest mutant: FAILED, exit 101; `qw_canon_fixture_decodes_canonicalizes_and_matches_golden_sha256` fails on `assert_eq` with left `...5c`, right `...5d`. This matches `expected_red`: KILLED.
- **Artifacts.** `mutants/schema.json`, `mutants/digest.json`, the two patches, `mutants/results/schema-rerun/`, `mutants/results/digest/`, and the invalid first trial in `mutants/results/schema/` (see Faulty-probe corrections).
- **Limits.** Mutation calibration at the sealed head, not historical reproduction. One mutation per assertion.

### M-A-5: interaction with draft #1114

- **Hypothesis.** Once #1114 adds this crate to the published set, its release checks reject the package: a merge conflict in `Cargo.toml` or `CHANGELOG.md`, the README link check (`xtask/src/package_readme.rs` resolves local README links against Cargo's file list), the required-file check, or the three-crate `cargo package` verification.
- **Attacked contract.** The pull request's "Relation to #1114" paragraph.
- **Method.** `scripts/probe_merge_1114.sh`: new detached worktree at the sealed head, `git merge --no-commit --no-ff 16c26867a032aa818b51ebda9988d26258ad2c03`, then `cargo test -p xtask --locked release_crates`, `cargo xtask docs-check`, `cargo package -p wesley-ir -p wesley-cli-canon -p wesley-core --allow-dirty`, `cargo package --offline --allow-dirty --list -p wesley-cli-canon`, and the acceptance run on the merged tree's archive.
- **Outcome.** NOT_REPRODUCED. EXECUTED. The merge was automatic (`CHANGELOG.md` and `crates/wesley-cli-canon/Cargo.toml` auto-merged; #1114 adds one `documentation` line next to the `exclude` line). Four `release_crates` tests pass. `docs-check` exits 0. The three-crate package command exits 0 with `Packaged 18 files` for this crate. The file list is the same 18 paths. `cargo test --locked --offline` in the merged tree's unpacked archive: 12 + 4 + 1 documentation example, exit 0.
- **Source note.** The README's schema reference is an `https://` link, which `package_readme.rs` skips; a relative link to `../../schemas/...` would have failed that check once the crate is in `PUBLISH_CRATES`. `cargo_package_file_list` reads Cargo's stdout and exit status only, so the new `ignoring test` warning on stderr does not affect it. This supports the body's statement that the release commands read only the exit status, for the two functions I read.
- **Artifacts.** `transcripts/A5-merge-1114.txt`; the merged state is retained uncommitted in `tree-moriarty-merge1114`.
- **Limits.** #1114 is a draft and its head can move; this is its head at `16c26867`. `cargo xtask release-prep-guard` and the publish workflow were not run. Merge order the other way round was not tried (the resulting tree would be the same).

### M-A-6: gates and the publish path at the head

- **Hypothesis.** A gate the change touches fails locally at the sealed head, or the publish path rejects the excluded test target.
- **Method.** `scripts/probe_head_gates.sh` in `tree-moriarty`: `cargo fmt --check`, `cargo xtask rust-file-limits`, `cargo xtask docs-check`, `cargo clippy -p wesley-cli-canon --all-targets --locked -- -D warnings`, `cargo publish --dry-run -p wesley-cli-canon --locked`.
- **Outcome.** NOT_REPRODUCED. EXECUTED. All five exit 0. `rust-file-limits` reports `checked 181 Rust source files`. The dry run packages 18 files, verifies, and stops with `warning: aborting upload due to dry run`.
- **Artifacts.** `transcripts/A6-head-gates.txt`.
- **Limits.** The full `cargo xtask preflight` and `legacy-preflight` were not run in this case. The pull request's "`cargo xtask preflight` passes" and the nine green GitHub checks remain REPORTED. None of those checks builds tests from an archive, so they say nothing about the acceptance property either way.

### M-A-7: what the exclusion leaves behind in the packaged crate

- **Hypothesis.** Excluding the only test that uses `jsonschema` leaves the packaged crate with a dev-dependency none of its targets use, and that has a cost to whoever runs the packaged tests.
- **Method.** `grep` for `jsonschema` in the unpacked archive's `src/` and `tests/`; in the unpacked archive, `cargo tree --offline --locked --prefix none` with and without `--prune jsonschema`, deduplicated and compared with `comm`.
- **Outcome.** CONFIRMED_FINDING (M-F-2). EXECUTED and SOURCE. No packaged source file names `jsonschema`. The packaged `Cargo.toml` still declares `[dev-dependencies.jsonschema]`. The dependency tree for the packaged crate's test build has 86 distinct packages; 38 remain when `jsonschema` is pruned. 48 packages, `jsonschema 0.64.0` and 47 others, are resolved and compiled by `cargo test` in the archive only for the excluded test.
- **Artifacts.** `transcripts/A7-unused-dev-dependency.txt`, `transcripts/A6-head-gates.txt`.
- **Limits.** Package counts, not build time; no timing was measured. At the base the packaged `canon_vectors.rs` did use `jsonschema`, though it did not compile there.

### M-A-8: other readers of the moved fixtures and of the schema

- **Hypothesis.** Something outside the crate still reads `test/fixtures/cli-canon/qw.canon.json` or `qw.canon.sha256`, by name or by walking a directory.
- **Method.** SOURCE. `git grep -n -I -e 'qw\.canon' -e 'fixtures/cli-canon'` at the base and at the head; `git grep` for `canon_vectors`, `canon_validation`, `repository_schema`, `wesley-cli-canon` outside the crate; `git grep` for `read_dir`, `readdirSync`, `walkdir`, `glob(` under `crates`, `xtask`, `scripts`, `test`, and a read of each walker's root. Also `.gitattributes`, `.prettierignore`, `meta/fixtures.json`.
- **Outcome.** NOT_REPRODUCED. SOURCE.
  - At the base the only readers of the two moved files are the crate's own `src/lib.rs`, two test files and its README. `crates/wesley-bin/tests/cli/cli_canon.rs` reads `test/fixtures/cli-canon/qw.graphql`, which stays.
  - At the head no reference to the old path remains outside `CHANGELOG.md`.
  - The directory walkers in `wesley-core` tests read `test/fixtures/ir-parity`, `schemas/`, and `.graphql` files under `test/fixtures`; none of them covered the two moved files.
  - `.gitattributes` is `* text=auto eol=lf` for the whole tree, so the move does not change line-ending treatment.
  - No workflow, script or document names the crate's test targets, so no filter skips the new `repository_schema` target.
  - The `CHANGELOG.md` entry is at line 73, under `### Fixed` (line 68) of `## [Unreleased]`, as the body says.
- **Limits.** String and walker search only. Dynamically built paths would not be found this way.

## Findings

### M-F-1: the fix ships with no automated test, against rule 12, and the defect can return with every gate green

- **Related claims and contracts.** `docs/testing-standard.md` rule 12 ("Every bug fix ships with a test observed red on the unfixed code ... 'Too trivial', 'hard to test', and 'the patch is obvious' are not exemptions"), rule 3 Table 3.1 ("Bug fix: Adds a test, observed red first (rule 12)"), rule 19 ("Before trusting a green check, find out what it looked at"); the template box the pull request checks, "Bug fix: adds a test that was observed red on the unfixed code"; issue #1120 Definition of Done and Test plan; the pull request's invariant.
- **Status.** CONFIRMED, as to the facts: no test was added, and the mutant survives the workspace gate. Whether the hand-run acceptance command satisfies rule 12 for this change is a question of reading the rule against the issue, which I leave to adjudication.
- **Basis.** SOURCE and EXECUTED.
- **Evidence.**
  - SOURCE: the diff adds no assertion; it moves one test unchanged (M-A-3). The body's "Kind of change" section checks the bug-fix box and then says "it adds no automated test", and "Tests added: None". `repo:docs/testing-standard.md#L198-L204@368222116b7b24a063089b1fa5df9f7753a4cd73` and `#L100-L109`.
  - EXECUTED: M-A-2. Mutant `packaged-test-includes-repository-schema` passes `cargo test -p wesley-cli-canon --locked` (exit 0) and fails only in the hand-run archive test (exit 101, `couldn't read`). `mutants/results/escape-workspace/result.json`, `mutants/results/escape-archive/stderr.txt`.
  - EXECUTED: the red and green of the acceptance command themselves do reproduce (M-A-1), so the hand-run evidence the pull request offers is accurate for these two revisions.
- **Impact.** Trigger: a later change gives a packaged target of `wesley-cli-canon` (a test, or the documentation example) a compile-time read outside the crate directory, for example a new `include_str!` of a repository fixture, or moves a fixture back out. → Affected: the contributor and the maintainer see a green preflight and green CI; the release operator packages and publishes without a failing step, because Cargo's package verification builds the library only; a downstream consumer or packager who runs `cargo test` from the archive gets compile errors. → Consequence: the defect of issue #1120 returns in a published version, unnoticed until someone outside runs the packaged tests. The trigger is a hypothesis about future changes; the consequence, given the trigger, is demonstrated.
- **Severity.** LOW by impact if triggered: per issue #1120's own "Safe intermediate state", publishing and docs.rs are unaffected and only `cargo test` from the archive fails. Separately from impact, it is a departure from a binding rule that the acceptance criteria list, and from the literal text of the checked template box.
- **Prevalence.** UNKNOWN. Six crates in this repository read repository fixtures from tests by the issue's count, which shows the pattern is habitual here; I did not measure how often such paths are added.
- **Origin.** The missing gate is PRE_EXISTING (nothing built packaged tests before either). The choice to close a bug fix without an automated test is INTRODUCED by this pull request.
- **Intentionality.** YES. The body states it and gives the reason by pointing to #1131.
- **Disclosure.** DISCLOSED to the maintainer in the pull request body ("Kind of change", "Failure modes", "Tests added") and the author's comment, and tracked in flyingrobots/wesley#1131. UNDISCLOSED to a contributor reading the crate: `canon_vectors.rs` says its tests "also build from the packaged crate" but nothing in the tree says no gate checks that. The `CHANGELOG.md` entry does not mention it.
- **Disposition.** For the front office to adjudicate. If rule 12 is read as satisfied by the issue's own test plan ("Golden: the acceptance command") and Definition of Done ("the acceptance command run in the PR evidence"), this is FOLLOW_UP, already filed as #1131. If rule 12 is read as written, it is a violation of a recorded contract and meets condition (a) of the adverse-consequence rule.
- **Decision relevance.** Bears on the acceptance criterion "Repository binding rules ... and the pull request template's own declarations". It does not bear on the issue's Acceptance or Outcome lines, which M-A-1 found met.
- **Next check.** Read rule 12 and the template declaration against issue #1120's test plan and decide which governs. Check that #1131's acceptance mutant is the one run here (it is the same line in the same file).

### M-F-2: the packaged crate keeps a dev-dependency that none of its targets use

- **Related claims and contracts.** "Format and API compatibility: None ... The package gains two fixture files and loses no file it had"; `docs/rust-standard.md` rule 19.1 (every dependency adds compile cost and supply-chain risk); the "Failure modes" list in the body.
- **Status.** CONFIRMED.
- **Basis.** EXECUTED and SOURCE (M-A-7).
- **Evidence.** `transcripts/A7-unused-dev-dependency.txt`: 86 distinct packages in the packaged crate's tree, 38 with `jsonschema` pruned; the 48 removed packages are listed there. No file under the unpacked archive's `src/` or `tests/` names `jsonschema`. The only user, `tests/repository_schema.rs`, is excluded by `repo:crates/wesley-cli-canon/Cargo.toml#L9-L10@368222116b7b24a063089b1fa5df9f7753a4cd73`.
- **Impact.** Trigger: anyone runs `cargo test` (or any dev build) from the published archive. → Affected: downstream consumer or packager. → Consequence: Cargo downloads and compiles `jsonschema` and 47 packages reachable only through it, for a test that is not in the archive; a distribution packager who runs the crate's tests has to supply those packages. Tests still pass (M-A-1). Library consumers are unaffected, because dev-dependencies are not part of a dependent's build.
- **Severity.** LOW. Extra build work and dependency surface for packaged test runs; no failure.
- **Prevalence.** Every test build from the archive.
- **Origin.** INTRODUCED. At the base the packaged `canon_vectors.rs` used `jsonschema`.
- **Intentionality.** UNKNOWN. The body does not mention it. Cargo has no per-target dev-dependencies, so this follows from keeping the schema test as an excluded target of the same package.
- **Disclosure.** UNDISCLOSED in the pull request body, README and `CHANGELOG.md`. Issue #1131 mentions in passing that the unpacked build "compiles `jsonschema` and `proptest` again".
- **Disposition.** For the front office; it fails conditions (a) to (c) of the adverse-consequence rule as far as I can see, which makes it FOLLOW_UP or ACCEPTED by default.
- **Decision relevance.** Does not prevent the scoped decision: no acceptance criterion requires a minimal dev-dependency set. It qualifies the body's "Failure modes" list, which names the lost schema test and the warning but not this.
- **Next check.** None needed for the decision.

## Faulty-probe corrections

1. **Schema mutant, first trial invalid (stale build output).** In `scripts/run_mutants.sh` all four trials shared one `CARGO_TARGET_DIR`. The `schema-demands-absent-property` trial there recorded PASSED in 0.58 s with `Finished ... in 0.06s` and the same `repository_schema-6a90979e57d90ef9` binary as the previous trial: Cargo reused the test binary built from another fair copy, so the mutated schema was never compiled in. I drew no conclusion from it. Rerun with a target directory of its own (`scripts/rerun_schema_mutant.sh`): built in 9.56 s and FAILED as expected (M-A-4). The invalid result is kept in `mutants/results/schema/`; the valid one is `mutants/results/schema-rerun/`. Effect on the other trials: `escape-workspace` was the first build in that directory (8.60 s, fresh); `escape-archive` builds in its own target directory under the unpack directory; `digest` failed on the altered byte, so the mutated file was read. After this I gave the base and head workspace probes separate target directories.
2. **Mutant generation, first attempt failed setup.** The first inline attempt ran under zsh, where a function-local variable named `path` replaced `PATH`; `cp`, `diff` and `python3.12` were not found, the patches came out empty, and four record files were written against them. Nothing was run with them. They are kept in `failed-setup/` with a note, with absolute paths replaced. `scripts/make_mutants.sh` is the working generator.
3. **A sub-measurement that returned nothing.** In `transcripts/A6-head-gates.txt` the line "distinct packages under jsonschema: 0" comes from `cargo tree -p jsonschema`, which does not select a non-member package; it is not evidence of anything. The measurement used for M-F-2 is the pruned comparison in `transcripts/A7-unused-dev-dependency.txt`.

## Limits and untried vectors

- **Toolchain and platform.** Everything ran on macOS with cargo and rustc 1.100.1. NOT_ATTEMPTED: `cargo test` from the archive on the declared `rust-version` 1.88 (no second toolchain on this host); Linux; Windows. A Cargo older than the one that normalizes test targets into the packaged manifest was not tried for packaging; the repository pins its toolchain, so that path is the release operator's only by choice.
- **Whole-repository gates.** NOT_ATTEMPTED in this case: `cargo xtask preflight`, `cargo xtask legacy-preflight`, `cargo test --workspace`, the release-profile test run, the MSRV check, `cargo deny`, `cargo audit`. The author's and GitHub's results for these are REPORTED. I ran only the parts listed in M-A-6 and this crate's tests.
- **Registry.** No publication, by rule. The archive crates.io would serve was approximated by the local `.crate` from `cargo package` and `cargo publish --dry-run`. docs.rs was not exercised; the documentation example compiled and passed from the archive under `cargo test --doc`.
- **Cold offline build.** The `--offline` runs used a warm registry cache.
- **The author's red revision.** I ran the control at the base `713a6cd0`, not at `f52c9b4d`; the two commits have the same tree.
- **README link.** The README now links `https://github.com/flyingrobots/wesley/blob/main/schemas/wesley-cli-canon-v1.schema.json`. The file exists at that path in the sealed tree and at the base. I did not fetch the URL, and a link to `main` from a published README will not follow the schema if it later moves; not probed further.
- **Pre-existing README figure.** "Canonical bytes: 2,433 bytes" is unchanged by this pull request and I did not verify it. The README's fingerprint equals the content of `tests/fixtures/qw.canon.sha256`.
- **Draft #1114.** Tested at `16c26867` only; `release-prep-guard` and the publish workflow were not run.
- **Out of scope by the header.** The five other crates whose tests read repository fixtures; library behaviour of `wesley-cli-canon`.
- **Negative results.** Each NOT_REPRODUCED above applies to the stated method, revisions, host and toolchain only.

## Retained resources

- Worktrees: `tree-moriarty-base` (clean, detached at the base) and `tree-moriarty-merge1114` (detached at the sealed head with an uncommitted trial merge in its index). Neither was removed.
- Scratch: `scratch/moriarty/` holds target directories, `.crate` files, unpacked archives and the mutant fair copies.
