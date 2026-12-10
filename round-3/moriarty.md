# MORIARTY — wesley-pr1130-r6 (initial inquiry, plain voice)

Role: Moriarty (failure conditions). Case wesley-pr1130-r6, series github:flyingrobots/wesley/pull/1130, round 3.
Target: flyingrobots/wesley#1130 at head `fe7807f09dfb15ae34a480688380563884142876`.
Base `origin/main` = merge base = `4a5d81b4fd49a9199438485771264d830443542e` (matches `evidence/case/source/merge-base.txt`).
Filed: 2026-12-10 (UTC, all runs between 08:31 and 08:43 UTC).

## 1. What I read, ran, did not read, and already knew

Read: this role packet; `evidence/case/source/pr-1130-body.md` (sha256 d07cfaaa…53d9), `issue-1120.json` (9f12047c…f992), `issue-1131.json` (b06ddbf1…1e00); the PR range `origin/main...HEAD` in my tree: `xtask/src/packaged_tests.rs` (blob ad763da5), `xtask/tests/packaged_tests.rs` (blob 5487ba73), `xtask/src/main.rs` and `xtask/src/preflight.rs` diffs, `crates/wesley-cli-canon/{Cargo.toml (blob 194bb19e), README.md, src/lib.rs, tests/*}`, `docs/ci.md` (blob be69fd08), `CHANGELOG.md` (blob 04450429); `.cargo/config.toml`, `rust-toolchain.toml`, `.github/workflows/rust-native.yml`; the baker-street `run_mutant.py`.

Not read (per instructions): `prior-round-2-case.md`, `pr-1130-case-comment-before-r3.md`, `pr-1130-author-comment-7579551381.md`, PR review comments, the evidence branch, other roles' directories, cases r1–r5. Not read for lack of need: issues #1136, #1142 (only as named in the PR body).

Prior knowledge: none of this repository beyond the packet.

## 2. Execution basis

- Host: macOS Darwin 25.6.0, `cargo 1.100.1 (3acc79c0c 2026-11-05) (Homebrew)`; repository pins toolchain 1.100.1. No sandbox; network available but every Cargo command used `--offline` or needed no fetch. Credentials not exposed to probes beyond the normal user environment.
- Tree: `<case>/tree-moriarty`, detached at head, clean before and after (`git status --porcelain --ignored` empty at end). No in-place source mutation was made; all deliberate faults ran through `run_mutant.py` fair copies.
- `CARGO_TARGET_DIR=<case>/moriarty/target` for every workspace build. Fair copies (`run_mutant.py`) are `git archive` exports with **no `.git`**, so `cargo package` there lists files by directory walk, not by Git; this is a difference from a real checkout (noted in limits).
- Disk: 212 GiB free before building, 203 GiB after.
- Evidence harness: `<case>/moriarty/run_logged.py` (sha256 76f4012e…ea25) runs one command and stores `command.json` (argv, cwd, extra env, exit, wall seconds), `stdout.txt`, `stderr.txt`. `repeat_a5.py` (a920c683…a89a1f) repeats A5.
- Cleanup: `cargo clean --manifest-path` on the tree (1.1 GiB), the manual unpack (541 MiB) and the build-dir probe. Retained: `<case>/moriarty/tmp-shared/shared-target` (stand-in archives, KiB-scale), `manual-unpack/` sources, mutant-run `scratch/` fair copies and `source.tar` files under `evidence/mutant-runs/`.

## 3. Attempts

All paths below are relative to `<case>/moriarty/`.

### M-A-1 Gate at head passes and reports the count (golden)
- Hypothesis: the gate might fail at head, or pass without running the doc example.
- Contract: #1131 Acceptance 1; docs/ci.md success line.
- Method: `cargo xtask packaged-tests` in the tree. Evidence `evidence/A1-gate-at-head/`.
- Outcome: NOT_REPRODUCED. Exit 0; result lines 0+12+4+1; last stdout line `xtask: packaged wesley-cli-canon-0.4.0-alpha.2: 17 tests passed from the unpacked archive`; Cargo's `ignoring test repository_schema` warning present. Cold wall time 125.4 s (includes building xtask and the package verify build cold).

### M-A-2 Archive identity under an ambient build directory
- Hypothesis: with `CARGO_BUILD_BUILD_DIR` set, `cargo package` might write the `.crate` under the build dir while the gate reads `<target_directory>/package/…` from `cargo metadata`, so a stale archive from an earlier run could be tested.
- Method: a one-file crate (`probe-builddir/`) packaged with `CARGO_TARGET_DIR=…/tgt CARGO_BUILD_BUILD_DIR=…/bld`. Evidence `evidence/A2-package-with-build-dir/`.
- Outcome: NOT_REPRODUCED. The final archive is at `tgt/package/probe-builddir-0.0.0.crate`; the build dir holds only `bld/package/tmp-crate/…`. On cargo 1.100.1 the gate's archive path agrees with where Cargo writes it.

### M-A-3 Integration suite at head (control for mutants)
- `cargo test -p xtask --test packaged_tests`. Evidence `evidence/A3-xtask-integration-at-head/`. 3 passed, 8.25 s.

### M-A-4 Mutant `canon-vectors-includes-repository-schema` (the #1131 acceptance mutant)
- Patch `evidence/mutants/canon-vectors-includes-repository-schema.diff` sha256 `1de7eda04b7ee6b710223a06e7cb6f0cdab065a1bef1baebfea5534edc211494`; record `.json` beside it; run dir `evidence/mutant-runs/canon-vectors-includes-repository-schema/`.
- Command `cargo xtask packaged-tests`. Outcome FAILED, exit 1, stderr: ``error: couldn't read `tests/../../../schemas/wesley-cli-canon-v1.schema.json` `` then ``xtask: `cargo test --locked --offline (in the unpacked …)` failed with exit code 101``; no tests-passed line. Matches expected_red: **KILLED**.

### M-A-5 Mutant `cli-canon-fix-reverted` (the #1120 defect restored, head xtask kept)
- Patch = `git diff --no-renames HEAD 4a5d81b4 -- crates/wesley-cli-canon test/fixtures/cli-canon`, sha256 `f594156dd3a9c4f71a55e368f2ffd3d8aad3056e1761ccf2ac581ed2cae4c20d`.
- Outcome FAILED, exit 1, four `couldn't read` errors (two `qw.canon.json`, `qw.canon.sha256`, the schema). **KILLED**. Independent reproduction of the PR body's Table 3 row 1 by a different method (patch on the head rather than xtask on main's tree).

### M-A-6 Mutant `cli-canon-doc-example-reads-repository-schema` (doc-example edge on the real crate)
- Adds `let _schema = include_str!("../../../schemas/wesley-cli-canon-v1.schema.json");` to the `src/lib.rs` doc example. sha256 `389c218f5d29d15dffce8da846593d499dbd069029e492930ba5898a9c819d00`.
- Outcome FAILED, exit 1: integration targets passed (0+12+4), rustdoc printed ``couldn't read `src/../../../schemas/…` `` on stdout, doc-test result `FAILED. 0 passed; 1 failed`, gate exited 1 with no count line. **KILLED**. This covers the #1131 doc-example edge on the real crate, which the PR covers only on a stand-in.

### M-A-7 Mutant `packaged-tests-drops-build-dir-env`
- Removes `.env("CARGO_BUILD_BUILD_DIR", &build)`. sha256 `c50ccd98ad11f9d0bef831ac73f7210041999eb8a715365601d27f1b52ea449e`. Command `cargo test -p xtask --test packaged_tests`.
- Outcome FAILED: `a_cargo_configuration_above_the_scratch_directory_does_not_carry_a_build_into_the_next_run` panicked at `xtask/tests/packaged_tests.rs:123` with `exit status: Some(0)` and `1 tests passed from the unpacked archive` on the second (mutated) run; other two passed. **KILLED**.

### M-A-8 Mutant `packaged-tests-unpacks-at-scratch-root`
- `unpack_into = scratch.path().to_path_buf()`. sha256 `75fb25e4fc4d69bb88c108187e1ceab3f9f56eb00c1c3dfd323b7b17623ff32a`.
- Outcome FAILED: `a_file_beside_the_scratch_directory_does_not_stand_in_for_a_workspace_file` panicked at line 123 (planted `outside.txt` satisfied the include). **KILLED**.

### M-A-9 Mutant `packaged-tests-drops-crate-depth`
- `unpack_into = scratch.path().join("workspace")` (keeps the empty `workspace/` layer, drops the `crates/` mirror). sha256 `50669166caddf70194dc28796508ea59714e89234aa327cb868e0c57fd3b4967`.
- Outcome PASSED (3 passed; only a `method parent_of is never used` warning, which preflight's Clippy `-D warnings` would reject as dead code, not as a test failure). **SURVIVED**, as predicted in the record.
- Reading: with this mutant a path that climbs to the workspace root resolves to the scratch directory itself, which holds only `target/` (the gate's fresh build) and `workspace/`. A false pass needs an include that names `target/…` or `workspace/…` at the workspace root. I judge the mutant near-equivalent for this repository (every crate is at depth 2), so the survival shows the depth mirror is not independently pinned by a test, not that the gate is weak. Recorded as observation O-2, no finding.

### M-A-10 Shared target directory among the integration tests' stand-ins (archive identity race)
- Hypothesis: a Cargo configuration above `TMPDIR` naming one `build.target-dir` (as a user-level `~/.cargo/config.toml` might) makes the three parallel integration tests package to one `…/package/wesley-cli-canon-0.0.0.crate`; one test could unpack another's archive and fail spuriously. The same mechanism would apply to two concurrent real gate runs sharing a target directory.
- Method: `tmp-shared/.cargo/config.toml` with `[build] target-dir = …/tmp-shared/shared-target`; ran the suite with `TMPDIR=<case>/moriarty/tmp-shared`, 11 times (`evidence/A5-shared-target-run1/`, `evidence/A5-shared-target-repeat/run00…run09/`). Confirmed the shared archive was used (`tmp-shared/shared-target/package/wesley-cli-canon-0.0.0.crate`).
- Outcome: NOT_REPRODUCED, 11/11 exit 0. Source reading explains it: `cargo package` holds the target-directory lock through tarball, rename and verify, and the gate opens the archive with `tar` immediately after; the window is the gap between one package's lock release and its `tar` open. The race remains possible in principle; nothing here shows it occurs. A race in either direction yields a spurious red in the tests; for two real worktrees sharing a target directory it could in principle test the other worktree's archive. Not raised as a finding.

### M-A-11 Scratch directory inside the workspace is refused
- `TMPDIR=<tree>/xtask cargo xtask packaged-tests`. Evidence `evidence/A8-tmpdir-inside-workspace/`.
- Outcome NOT_REPRODUCED (refusal works): exit 2, `the scratch directory …/tree-moriarty/xtask/.tmpOb8l5g is inside the workspace; set TMPDIR to a directory outside it`, followed by `Run `cargo xtask --help` for usage.` The temporary directory was removed (tree clean afterwards). Observation O-3.

### M-A-12 Issue #1120 acceptance by hand, independent of xtask
- `tar -xzf target/package/wesley-cli-canon-0.4.0-alpha.2.crate` (sha256 `14451e763973dc85be697e6ef3e4e5408844297d05ffdaa49b58da1e740ae11f`, verified to be the head's archive: no mutant line in `tests/canon_vectors.rs`) into `manual-unpack/`, a directory with no Cargo workspace above it, then `cargo test --locked --offline` there. Evidence `evidence/A11-manual-acceptance-1120/`.
- Outcome NOT_REPRODUCED (acceptance holds): exit 0, results 0+12+4+1.

### M-A-13 Fixture move leaves no dangling readers
- `git grep` for `qw.canon`, `cli-canon/qw`, `fixtures/cli-canon` and `cli-canon` across the tree at head. Only `test/fixtures/cli-canon/qw.graphql` remains in the old directory, read by `crates/wesley-bin/tests/cli/cli_canon.rs:51,247`; no script, bats suite, Node file or doc names the moved files' old paths. `git diff -M --summary` shows both fixtures as 100% renames. Workspace run `cargo test -p wesley-cli-canon --locked` (`evidence/A7-workspace-cli-canon-tests/`) runs `repository_schema` (1 passed) plus the 17. NOT_REPRODUCED.

### M-A-14 Package contents claim ("gains two fixture files and loses none")
- `cargo package --list -p wesley-cli-canon --offline --locked` at head vs `git ls-tree origin/main -- crates/wesley-cli-canon`: every file of main's crate is in the package; added are `tests/fixtures/qw.canon.json` and `.sha256` (plus Cargo-generated files). `tests/repository_schema.rs` is absent, as intended. Output captured in this session's transcript only (not saved to a file). NOT_REPRODUCED.

### M-A-15 Cost claim
- Warm run `/usr/bin/time -p cargo xtask packaged-tests`: wall 38.6 s (`evidence/A9-gate-warm-timing/`), on a host shared with three other concurrent roles. Same order as the PR's 26.0 s / 30.4 s; well within the 10-minute preflight budget. One sample, no variance claim.

### M-A-16 File limits
- `WESLEY_FILE_LIMITS_BASE=4a5d81b4… cargo xtask rust-file-limits`: exit 0 (`evidence/A10-rust-file-limits/`).

### Not attempted
- M-A-17 Full `cargo xtask preflight` (NOT_ATTEMPTED): budget and Node/pnpm setup in a fresh tree; other roles are positioned to run it.
- M-A-18 Windows `tar` resolution (NOT_ATTEMPTED): if a GNU `tar` were resolved instead of System32 `bsdtar`, `-C C:\…` would be read as a remote host and the gate would fail red (never a false pass). No Windows host; preflight does not run on Windows in CI.
- M-A-19 rustup toolchain selection for the unpacked crate (NOT_ATTEMPTED): the unpacked crate lies outside `rust-toolchain.toml`; under rustup the child `cargo` normally inherits `RUSTUP_TOOLCHAIN` from the proxied parent. This host uses Homebrew cargo, so not testable here.
- M-A-20 `--allow-dirty` with untracked crate files (source only): an untracked file in the crate directory is packaged locally, so a test that reads a fixture the author forgot to `git add` passes the local gate. A fresh CI checkout lacks the file and the workspace tests fail there too, so the defect is still caught; no finding.
- Unit-test mutants for `passed_test_count`/`require_tests_ran`: not run; the PR body reports its own.

## 4. Findings

### M-F-1 The gate cannot see a test leave the package (INFORMATIONAL)
- Related: #1131 Outcome ("A gate fails when the tests of `wesley-cli-canon` no longer build from its packaged crate"); docs/ci.md packaged-crate entry; `crates/wesley-cli-canon/Cargo.toml#L9-L10@194bb19e`; `xtask/src/packaged_tests.rs#L94-L95,L103-L111@ad763da5`.
- Status: CONFIRMED (SOURCE + EXECUTED: A1 shows the exclusion produces only a Cargo warning and the gate passes with the remaining 17).
- Mechanism: the gate counts only what runs from the archive and refuses only zero. It does not compare that set with the workspace set. This PR's own remedy for the schema test is `exclude = [...]`. A later contributor who meets a gate failure can make it pass the same way, and the test then runs only in the workspace. The only signal is Cargo's `ignoring test …` warning, which docs/ci.md describes as expected.
- Impact: trigger: a future `exclude` added to quiet the gate → contributor adding tests or `include_str!` reads / downstream packager → fewer tests run from the published crate with every gate green. No current adverse consequence. The exclusion is disclosed in docs/ci.md, the PR body and the manifest comment.
- Severity: INFORMATIONAL (no identified adverse consequence at the head). Prevalence: one excluded test today, by design. Origin: INTRODUCED (pattern). Intentionality: YES (stated). Disclosure: DISCLOSED to maintainers and contributors (docs/ci.md, PR body).
- Disposition (proposed): FOLLOW_UP or ACCEPTED. It is not REQUIRED_REPAIR. Decision relevance: none for this merge.
- Next check: none required. One option is to print, or assert against a recorded list, the package's test targets.

No other findings. Every attack on the gate's central claims failed: false pass on the acceptance mutant, on the restored defect, and on the doc example of the real crate; stale build; ambient build dir; files beside scratch; archive location under a build dir; scratch inside the workspace; and the #1120 acceptance by hand.

## 5. Observations (no finding)

- O-1 Mutation coverage of the gate's defences: of the three xtask mutants I ran, two were KILLED (build-dir env, scratch-root unpack) and one SURVIVED (crate depth). I did not re-run the PR-reported `require_success` mutant. All three product-side mutants were KILLED (acceptance mutant, defect restored, doc example).
- O-2 `packaged-tests-drops-crate-depth` SURVIVED. It is near-equivalent at this repository's layout (§3 M-A-9). The `crates/` depth mirror is not pinned by any test independently of the `workspace/` layer.
- O-3 The scratch-inside-workspace refusal is an `Error::Usage`, so it exits 2 and appends "Run `cargo xtask --help` for usage.", which is misleading for an environment condition. This follows the existing xtask convention (spawn failures are also `Usage`). Cosmetic.
- O-4 docs/ci.md says the gate fails "when no test ran". The code refuses when no test *passed*: a run whose tests are all `#[ignore]`d is refused too. The stricter behaviour is harmless. The wording is slightly loose.
- O-5 PR body "No library code changes": `src/lib.rs` changed, but only in a doc-comment example. True in substance.

## 6. Limits

- Fair copies have no `.git`, so their `cargo package` file selection is directory-based (no `.gitignore`, no `--allow-dirty` semantics). The killed product mutants depend only on files absent from both forms of package, so I judge the effect nil for those verdicts. It is a difference nonetheless.
- One toolchain (cargo 1.100.1, Homebrew, macOS). Linux CI behaviour is REPORTED by the PR, not reproduced here. The MSRV job (1.88) only `check`s, and build-dir semantics differ on older Cargo. I did not test that.
- A10 is 11 trials on one host. A negative result does not exclude the race.
- Stateful code review reference: the packet does not include it. The gate makes a pass/fail readiness decision and derives an artifact identity (the archive path), so it is arguably in scope. Setup limitation: I covered freshness (stale build, stale archive), identity (archive location, shared target) and ambient configuration informally. No coverage matrix is returned.
- Timing figures are single samples on a shared, loaded host.
