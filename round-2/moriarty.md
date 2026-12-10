# MORIARTY: falsification testimony, case wesley-pr1130-r4

Role: Moriarty (falsification), initial inquiry, fresh context, plain voice.
Target: flyingrobots/wesley#1130 at head `9d739797cc3ad0f8ab603abc8055494f3a407575`, base `713a6cd0eee2cf7679d3d77de7baad80008f1822`.
Written 2026-12-09 (PST).

## What I read, ran and already knew

- Read: my packet; `source/pr-1130-body.md`, `source/issue-1131.json`, `source/pr-1130-checks.txt`, the `diff --git` index of `source/pr-1130.diff`; in my tree at the head: `xtask/src/packaged_tests.rs`, `xtask/tests/packaged_tests.rs`, `xtask/src/preflight.rs`, `xtask/src/main.rs` (lines 30-190), `crates/wesley-cli-canon/Cargo.toml`, `crates/wesley-cli-canon/src/lib.rs` (lines 1-25), `rust-toolchain.toml`, `.cargo/config.toml`, the relevant lines of `docs/ci.md`, `CHANGELOG.md` and the crate README, `docs/testing-standard.md` rules 4-9, and part of `.github/workflows/rust-native.yml`.
- Not read: the PR's comments on GitHub, other roles' directories, `docs/rust-standard.md` beyond what was needed (no Rust-standard attack was made), issues 1120 and 1136 beyond the header.
- Remote read: the hosted "Rust Product - Native CLI" run 48493700851 at the head (job log, read-only with `gh`).
- Prior knowledge: general Cargo/libtest behaviour (benches are not built by plain `cargo test`; Ctrl-C ends a Rust process without running destructors). I checked each of these by execution below rather than relying on it.

## Execution and isolation basis

- Host: macOS Darwin 25.6.0, no sandbox, network available. `cargo 1.100.1 (3acc79c0c 2026-11-05) (Homebrew)`; `rust-toolchain.toml` pins 1.100.1.
- Tree: `~/.local/state/baker-street/cases/wesley-pr1130-r4/tree-moriarty`, detached at the head. Mutations were made in place one at a time, each saved as a patch in `moriarty/evidence/` and reverted with `git checkout -- <path>`. Final `git -C <tree> status --short --untracked-files=all` printed nothing: **the tree is clean**.
- `CARGO_TARGET_DIR=~/.local/state/baker-street/cases/wesley-pr1130-r4/moriarty/target` for every build. Real-crate gate runs used a dedicated `TMPDIR` under `moriarty/tmp/<label>` so leftover scratch could be inspected. Stand-in workspaces live in `moriarty/fixtures/` (no ancestor Cargo workspace).
- Disk before building: 112 GiB available on the temp volume.
- Budget used: 7 real-crate gate invocations (one aborted by an external event, one probe faulty, see below), 11 stand-in gate invocations (no dependencies; about a second each), 7 runs of the xtask unit and integration tests. No full local preflight.
- **Environment event (E-1).** At about 23:37 PST, while my run `gate-real-issue-mutant` was compiling, `~/.cargo/registry/cache` and `~/.cargo/registry/src` were deleted and recreated by a process outside my control (their directory mtimes became 23:37; the cache then held 168 and later 181 crates). That run failed with `could not parse/generate dep info ... jsonschema-....d: No such file or directory`, and the next (`gate-real-issue-mutant-2`) failed in `cargo package` with `failed to download typenum v1.20.0 ... --offline was specified`. Both are setup failures, not product results. I repopulated the shared cache with `cargo fetch --locked` in my tree and reran (`gate-real-issue-mutant-3`). Logs retained as evidence of the failed setup.

## Scripts (all in `moriarty/evidence/`)

| Script | Purpose |
| --- | --- |
| `xtask-tests.sh <label>` | `cargo test -p xtask --locked -- packaged_tests a_cargo_configuration a_file_beside --test-threads=1` in my tree (the six unit tests and the two integration tests); log `xtask-tests-<label>.log` |
| `run-gate-real.sh <label>` | `cargo xtask packaged-tests` in my tree on the real crate, fresh `TMPDIR`; log `gate-real-<label>.log`, lists TMPDIR afterwards |
| `make-standin.sh <dir> <variant>` | stand-in workspace shaped like the integration tests' (`crates/wesley-cli-canon`, no dependencies, `outside.txt` in the workspace), variants `control`, `bench`, `example`, `feature`, `runtime`, `doc` |
| `run-gate-standin.sh <dir> <label>` | the built `moriarty/target/debug/xtask packaged-tests` in a stand-in; log `gate-standin-<label>.log` |
| `run-gate-standin-tmp-inside.sh <dir> <label>` | same with `TMPDIR` inside the stand-in workspace |
| `bench-from-archive.sh` | unpacks the bench stand-in's `.crate` at the gate's mirrored depth and runs `cargo bench --no-run --locked --offline`, as a consumer would |
| `interrupt-gate-real.sh` | starts the real gate, waits for its scratch build, sends SIGINT to the process group (as Ctrl-C does), lists TMPDIR |

## Mutants

| Name | Patch (moriarty/evidence/) | SHA-256 | Expected red |
| --- | --- | --- | --- |
| `canon-vectors-reads-repository-schema` | `canon-vectors-reads-repository-schema.patch` | `7c96f1fb4e9627d7905cf3b452c6476108b1c6bb438abfd372dec8b299a2cf09` | gate exits non-zero with Cargo's `couldn't read` (issue #1131 acceptance 2) |
| `doc-example-reads-repository-schema` | `doc-example-reads-repository-schema.patch` | `6cacd31fabf9875c6d5e250ce4e9d601952997e96cbfd8d30d8afc3609299001` | gate exits non-zero with `couldn't read` from the doctest (issue #1131 test plan edge) |
| `packaged-tests-ignores-cargo-test-exit-status` | `packaged-tests-ignores-cargo-test-exit-status.patch` | `2db96ab7fce2c3624581a387e52fa617a043cd7fe18b02911cd96c2895c61244` | some xtask test fails |
| `packaged-tests-never-refuses-scratch-in-workspace` | `packaged-tests-never-refuses-scratch-in-workspace.patch` | `e430bf714b9dc5b38ddf861b13c82efaa48d9ea07859bffaded71eb1a04083c6` | some xtask test fails |
| `packaged-tests-unpacks-at-scratch-root` | `packaged-tests-unpacks-at-scratch-root.patch` | `509697fba46308a5cfe73308030e238af717a3284a67e3ad6fcc52d27915ae12` | `a_file_beside_the_scratch_directory_does_not_stand_in_for_a_workspace_file` fails |
| `packaged-tests-sets-only-target-dir` | `packaged-tests-sets-only-target-dir.patch` | `f758c7a5d5732599a99ca69dfdc1a0579387e96ceecd039dcbf2c851205545b5` | `a_cargo_configuration_above_the_scratch_directory_does_not_carry_a_build_into_the_next_run` fails |
| `packaged-tests-sets-only-build-dir` | `packaged-tests-sets-only-build-dir.patch` | `1edce2453c980befbd067f5766287a8c9ade74096cafab9ded0f7ef8a4180efb` | (probe for redundancy; no red expected if equivalent) |

Mutants were applied in place in my tree, not through `scripts/run_mutant.py`; the trials are recorded in the attempts below.

## Attempts

### M-A-1 Golden: the gate at the head on the real crate

- Hypothesis: the gate passes at the head and its count matches libtest's output.
- Method: `bash moriarty/evidence/run-gate-real.sh head`. Oracle: exit 0; the reported count equals the sum of the `test result: ok. N passed` lines in the same transcript.
- Result: exit 0, 63 s wall (17.1 s of it the cold `cargo package` verification build, 37.4 s the fresh test build). Result lines 0 + 12 + 4 + 1 = 17; gate printed `17 tests passed from the unpacked archive`. TMPDIR empty afterwards.
- Outcome: NOT_REPRODUCED (no defect). Artifact: `evidence/gate-real-head.log`.

### M-A-2 Issue mutant on the real crate (#1131 acceptance 2)

- Method: mutant `canon-vectors-reads-repository-schema`; `run-gate-real.sh issue-mutant`, `issue-mutant-2`, `issue-mutant-3`.
- Result: the first two runs failed for the setup reason E-1 (not diagnostic). `issue-mutant-3`: exit 1 in 40 s, `error: couldn't read 'tests/../../../schemas/wesley-cli-canon-v1.schema.json'`, `could not compile wesley-cli-canon (test "canon_vectors")`. TMPDIR empty afterwards. Mutant KILLED.
- Outcome: NOT_REPRODUCED. Artifacts: `gate-real-issue-mutant.log`, `gate-real-issue-mutant-2.log` (failed setup), `gate-real-issue-mutant-3.log`.

### M-A-3 Documentation-example mutant on the real crate (#1131 test-plan edge)

- Method: mutant `doc-example-reads-repository-schema` (a second `include_str!` in the `src/lib.rs` example); `run-gate-real.sh doc-mutant`.
- Result: exit 1 in 28 s. The doctest failed with `couldn't read 'src/../../../schemas/wesley-cli-canon-v1.schema.json'`; note that the transcript has three `test result: ok.` lines summing to 16 *before* the doctest's `FAILED` line, so the gate's correct verdict here rests entirely on the `cargo test` exit status. Mutant KILLED.
- Outcome: NOT_REPRODUCED. Artifact: `gate-real-doc-mutant.log`. Bears on M-F-2.

### M-A-4 A bench target that reads outside the crate

- Hypothesis: `cargo test` without `--benches`/`--all-targets` does not compile bench targets, so the gate passes a packaged bench that cannot compile from the archive.
- Method: stand-in `fixtures/bench` (`[[bench]] name = "b", harness = false`, `benches/b.rs` with `include_str!("../../../outside.txt")`). `run-gate-standin.sh bench bench`. Control: `bench-from-archive.sh` unpacks the same `.crate` at the gate's mirrored depth and runs `cargo bench --no-run --locked --offline`. Control 2: `fixtures/control` passes.
- Result: gate **exit 0**, `1 tests passed from the unpacked archive`; the transcript shows no bench compiled. Control: exit 101, `error: couldn't read 'benches/../../../outside.txt'`, `could not compile wesley-cli-canon (bench "b")`.
- Outcome: CONFIRMED_FINDING → M-F-1. Artifacts: `gate-standin-bench.log`, `bench-from-archive.log`, `gate-standin-control.log`.
- Limit: the real crate has no benches, examples or features today; this is a stand-in demonstration of the gate's mechanism.

### M-A-5 An example target that reads outside the crate

- Method: stand-in `fixtures/example`, `examples/e.rs` with the same `include_str!`; `run-gate-standin.sh example example`.
- Result: exit 1, `couldn't read 'examples/../../../outside.txt'`, `could not compile ... (example "e")`. Examples are covered.
- Outcome: NOT_REPRODUCED. Artifact: `gate-standin-example.log`.

### M-A-6 A read behind a non-default feature

- Method: stand-in `fixtures/feature`, `[features] extra = []`, `#[cfg(feature = "extra")] const _: &str = include_str!(...)` in a test.
- Result: exit 0. The gate tests default features only.
- Outcome: CONFIRMED_FINDING (informational) → M-F-6. Artifact: `gate-standin-feature.log`.

### M-A-7 A target failing at run time after a passing target

- Method: stand-in `fixtures/runtime`, `tests/zz_runtime.rs` reads `../../outside.txt` at run time and unwraps.
- Result: exit 1; `test result: ok. 1 passed` precedes `test result: FAILED. 0 passed; 1 failed`; gate reports `cargo test ... failed with exit code 101`.
- Outcome: NOT_REPRODUCED. Artifact: `gate-standin-runtime.log`.

### M-A-8 Calibrate the suite: drop the exit-status check

- Method: mutant `packaged-tests-ignores-cargo-test-exit-status` (`require_success(&label, &output)?;` → `let _ = require_success(&label, &output);`). `xtask-tests.sh mu1-ignores-exit-status` (log shows `Compiling xtask`, so the mutant ran). Then the mutant binary on stand-in `fixtures/doc` (documentation example reading `../../../outside.txt`, plus the passing integration test): `run-gate-standin.sh doc doc-with-mu1`. Control: the head binary (rebuilt, `xtask-tests-head-rebuild.log`) on the same fixture: `run-gate-standin.sh doc doc-at-head`.
- Result: all 6 unit tests and both integration tests **pass** with the mutant (exit 0): mutant SURVIVED. The mutant gate on the doc fixture: **exit 0**, `1 tests passed from the unpacked archive`, despite `error: couldn't read 'src/../../../outside.txt'` and `test result: FAILED` in its own transcript. Head binary on the same fixture: exit 1.
- Why it survives: both integration tests use a compile error in an integration-test target. A compile error leaves no result line, so the zero-tests refusal fails the run anyway, and the replayed stderr still contains `couldn't read` and `outside.txt`, which is all the assertion checks.
- Outcome: CONFIRMED_FINDING → M-F-2. Artifacts: `xtask-tests-mu1-ignores-exit-status.log`, `gate-standin-doc-with-mu1.log`, `gate-standin-doc-at-head.log`.

### M-A-9 Calibrate the suite: never refuse scratch inside the workspace

- Method: mutant `packaged-tests-never-refuses-scratch-in-workspace` (`&& false` on the refusal condition). `xtask-tests.sh mu2-never-refuses`. Consequence probe: the mutant binary with `TMPDIR` inside a stand-in workspace (`run-gate-standin-tmp-inside.sh inside-mu2 tmp-inside-with-mu2`). Control: the head binary on a fresh copy (`... inside-head tmp-inside-at-head`).
- Result: all eight tests pass with the mutant: SURVIVED. Mutant binary with TMPDIR inside: exit 1, Cargo's own `current package believes it's in a workspace when it's not` (fails closed, no false pass). Head: exit 2, `the scratch directory ... is inside the workspace; set TMPDIR to a directory outside it`. Both left the inner TMPDIR empty. The head refuses only after `cargo package` has run.
- Outcome: CONFIRMED_FINDING (low) → M-F-4. Artifacts: `xtask-tests-mu2-never-refuses.log`, `gate-standin-tmp-inside-with-mu2.log`, `gate-standin-tmp-inside-at-head.log`.

### M-A-10 Calibrate the suite: unpack at the scratch root (pre-`9d739797` layout)

- Method: mutant `packaged-tests-unpacks-at-scratch-root`; `xtask-tests.sh mu3-unpacks-at-scratch-root`.
- Result: exit 101; `a_file_beside_the_scratch_directory_does_not_stand_in_for_a_workspace_file ... FAILED` with `expected a failure to read outside.txt from the unpacked archive`; others pass. KILLED by the test that names this defect.
- Outcome: NOT_REPRODUCED. Artifact: `xtask-tests-mu3-unpacks-at-scratch-root.log`.

### M-A-11 Calibrate the suite: set only `CARGO_TARGET_DIR`

- Method: mutant `packaged-tests-sets-only-target-dir`; `xtask-tests.sh mu4-sets-only-target-dir`.
- Result: exit 101; `a_cargo_configuration_above_the_scratch_directory_does_not_carry_a_build_into_the_next_run ... FAILED`, same expectation message. KILLED by the test that names this defect.
- Outcome: NOT_REPRODUCED. Artifact: `xtask-tests-mu4-sets-only-target-dir.log`.

### M-A-12 Calibrate the suite: set only `CARGO_BUILD_BUILD_DIR`

- Method: mutant `packaged-tests-sets-only-build-dir`; `xtask-tests.sh mu5-sets-only-build-dir`.
- Result: exit 0, all pass: SURVIVED. By inference from Cargo's build-dir design, fingerprints and intermediate artifacts live in the build directory, so a fresh build directory alone forces a rebuild; the target directory then only receives uplifted artifacts. I treat this as an equivalent mutant for the false-pass property (testing-standard rule 4: "Equivalent mutants are a tax, not a finding"). The code comment at `xtask/src/packaged_tests.rs#L77-L81` says either directory "would otherwise be shared"; for the target directory that sharing is harmless to the verdict. No finding.
- Outcome: NOT_REPRODUCED. Artifact: `xtask-tests-mu5-sets-only-build-dir.log`.

### M-A-13 Ambient `CARGO_TERM_QUIET=true` against the counter

- Hypothesis: quiet mode makes Cargo pass `--quiet` to libtest, whose terse output might break the line-prefix counter (false zero, so a false failure).
- Method: `env CARGO_TERM_QUIET=true bash run-gate-standin.sh quiet quiet-control`.
- Result: exit 0, count 1; libtest prints `.` on its own line and then `test result: ok. 1 passed; ...` at the start of the next line.
- Outcome: NOT_REPRODUCED. Artifact: `gate-standin-quiet-control.log`.

### M-A-14 Interrupt leaves scratch on disk

- Method: `interrupt-gate-real.sh`. The first attempt (`gate-real-interrupt.log`, TMPDIR `tmp/interrupt`) was a **faulty probe**: it waited for `Compiling` in the log, but the gate captures `cargo test` output until it exits, so the trigger never fired and the run completed (exit 0, 17 tests, TMPDIR empty). It is archived, not evidence of a leak or its absence. The second attempt waits for `<TMPDIR>/.tmp*/target/debug`, waits 15 s more, then sends SIGINT to the process group.
- Result: exit 130. Before and after the interrupt TMPDIR held `.tmpx4nIYx`, 371128 KiB (about 362 MiB). The scratch was not removed.
- Outcome: CONFIRMED_FINDING → M-F-3. Artifacts: `gate-real-interrupt-2.log`; the leaked directory remains at `moriarty/tmp/interrupt-2/.tmpx4nIYx` (not deleted, per the no-delete rule).
- Limit: size measured 15 s into a roughly 40 s build; a later interrupt leaves more. SIGKILL was not tried; it would behave the same.

### M-A-15 Preflight wiring

- Method: SOURCE: `xtask/src/preflight.rs#L27-L30` calls `packaged_tests::run()?` after `lean_core::run()?` and before the CLI smoke run; `main.rs#L78` routes `preflight` and `strict-preflight` there; `rust-native.yml#L70` runs `cargo xtask preflight` on `ubuntu-latest`. Remote read: job 148970625907 of run 48493700851 (head `9d739797...`, success) prints the step's four `xtask:` lines and `xtask: packaged wesley-cli-canon-0.4.0-alpha.2: 17 tests passed from the unpacked archive`, and both integration tests `... ok` inside `cargo test --workspace`. The step took about 30.4 s in the hosted job.
- Outcome: NOT_REPRODUCED. Artifact: `evidence/ci-preflight-excerpt.txt`.
- Not attempted: a full local `cargo xtask preflight` (the hosted run at the exact head was stronger evidence for the same question, and this saved the budget).

### M-A-16 Concurrent runs sharing one target directory

- Hypothesis: the gate reads the archive from `<target_directory>/package/<name>-<version>.crate` after `cargo package` exits. Two worktrees that share a `CARGO_TARGET_DIR` and run the gate at the same time write that same path. One run could unpack the other's archive, and pass on the other tree's contents.
- Outcome: NOT_ATTEMPTED (depends on timing; not reproduced). Recorded as M-F-5 (HYPOTHESIS).

### Timing observations (issue #1131 acceptance 3)

Real-crate gate wall times on this machine: 63 s (cold, including a 17 s package verification build), 40 s, 28 s on later failing runs; hosted CI 30.4 s. The PR states "about 28 seconds on the author's machine". The order of magnitude agrees; none approaches the 10-minute preflight budget.

## Findings

### M-F-1 The gate does not compile bench targets, but the PR claims it proves every packaged target

- Related claims: PR body, "Invariant affected": "Every file that a packaged target of `wesley-cli-canon` reads at compile time is inside the package, and preflight proves it by running the tests from the archive." The brief's claim list names benches. `docs/ci.md#L97` and `CHANGELOG.md#L23` say only tests and the documentation example, which is accurate.
- Status: CONFIRMED. Basis: EXECUTED (stand-in, M-A-4) and SOURCE (`xtask/src/packaged_tests.rs#L85-L90` runs plain `cargo test`).
- Impact: a contributor adds a bench (for example a criterion bench with `harness = false`) that uses `include_str!` on a repository file → preflight and the hosted job stay green → the published crate's `cargo bench`, or `cargo test --all-targets`, fails to compile for a downstream consumer or packager. That is the class of defect #1120 fixed, in a target the gate skips.
- Severity: LOW. A bounded impairment of a secondary use (benchmarks from the archive); the crate has no benches today.
- Prevalence: none today (no `benches/`, no `[[bench]]`).
- Origin: INTRODUCED (the claim and the gate's scope). Intentionality: UNKNOWN; the PR does not mention benches. Disclosure: UNDISCLOSED in the PR body; the maintained docs scope it correctly.
- Disposition: REQUIRED_REPAIR, on rule (a): the acceptance criterion that PR-body claims are true of the head. The minimal repair is to narrow the invariant's wording to tests and documentation examples, or to extend the gate (for example by also building benches) so the claim holds. Repair choice belongs to the repair phase.
- Next check: none needed to confirm. If the gate is extended, rerun M-A-4.

### M-F-2 No test detects loss of the gate's exit-status check, which alone catches documentation-example defects

- Related contracts: issue #1131 Test plan, "Edges: ... a documentation example that includes a file outside the crate"; `docs/testing-standard.md` rule 4 (load-bearing code shown able to fail). Claims: the integration tests "detect the defects they name". They do (M-A-10, M-A-11), but nothing guards this path.
- Status: CONFIRMED. Basis: EXECUTED (M-A-8 mutant survival and consequence; M-A-3 shows the real crate's doc-example failure arrives after 16 passed tests).
- Impact: a later change weakens or drops the `require_success` call at `xtask/src/packaged_tests.rs#L92` (for example while reworking output capture) → every xtask test stays green → the gate passes a documentation example, or any later target, that cannot compile from the archive, and reports "N tests passed". The audiences are contributors and the maintainer, who read a green preflight. The documentation example is one of the two places #1120 actually broke.
- Severity: MODERATE. Today's gate behaves correctly (M-A-3, M-A-7). The defect is a missing guard, and it leaves a silent false-pass path for the defect class the gate exists to catch.
- Prevalence: latent; requires a future regression.
- Origin: INTRODUCED. Intentionality: NO stated intent. Disclosure: partly disclosed. The PR body lists which unit tests were never shown red but does not say that no test covers the documentation-example edge or a non-compile failure. Its Table 2 shows only the integration-test mutant.
- Disposition: REQUIRED_REPAIR (TEST) proposed, on rule (a), the #1131 Test plan edge. The front office may instead judge FOLLOW_UP. A stand-in documentation example that reads `../../../outside.txt`, asserted to fail, kills the mutant (shown: head exit 1, mutant exit 0).
- Next check: calibrate any new test against `packaged-tests-ignores-cargo-test-exit-status` (SHA-256 above).

### M-F-3 An interrupted run leaves its scratch build in TMPDIR

- Related claims: the brief's claim that the gate cannot leak or accumulate scratch. The PR does not claim this explicitly. `tempfile::TempDir` removes the directory on drop, which covers success and `?` error returns (observed: TMPDIR empty after every completed run, passing or failing).
- Status: CONFIRMED. Basis: EXECUTED (M-A-14).
- Impact: a contributor presses Ctrl-C during `cargo xtask preflight` while this step builds → at least about 362 MiB stays in `$TMPDIR` per interruption → disk use accumulates until the OS cleans the temp directory. The run also prints nothing while it builds, because output is captured until exit, which invites the interruption.
- Severity: LOW.
- Prevalence: on every interrupt during the step's roughly 30-60 s window.
- Origin: INTRODUCED. Intentionality: UNKNOWN. Disclosure: UNDISCLOSED.
- Disposition: FOLLOW_UP.
- Next check: none.

### M-F-4 The scratch-inside-workspace refusal has no test

- Related contracts: issue #1131 Test plan, known failure mode "the scratch directory landing inside the workspace"; PR body, "refuses a scratch directory inside the workspace".
- Status: CONFIRMED. Basis: EXECUTED (M-A-9).
- Impact: removing the refusal leaves every test green. On this workspace, whose members are listed explicitly, Cargo then fails closed with its own error (observed), so there is no false pass, only a worse message. No adverse consequence to the verdict was found.
- Severity: LOW.
- Origin: INTRODUCED. Intentionality: UNKNOWN. Disclosure: UNDISCLOSED.
- Disposition: FOLLOW_UP.

### M-F-5 Concurrent gate runs sharing a target directory may unpack each other's archive

- Status: HYPOTHESIS. Basis: SOURCE (`xtask/src/packaged_tests.rs#L35-L49`: package into the shared `target_directory`, then read it back by a fixed name) and INFERENCE. Not executed.
- Conditional impact: two worktrees with one ambient `CARGO_TARGET_DIR` run preflight at the same moment → run A unpacks B's archive → A's verdict describes B's tree (a false pass is possible if B is clean and A is not, or a spurious `tar` failure).
- Severity: LOW (requires a shared target directory and overlapping timing). Prevalence: UNKNOWN.
- Origin: INTRODUCED. Disclosure: UNDISCLOSED.
- Disposition: INVESTIGATE (not decision-critical).
- Next check: run two gates concurrently from two trees with one `CARGO_TARGET_DIR`, one tree carrying the issue mutant.

### M-F-6 Only default features are tested

- Status: CONFIRMED. Basis: EXECUTED (M-A-6).
- Impact: none today, because `wesley-cli-canon` declares no features. If features are added, a feature-gated read outside the crate passes the gate.
- Severity: INFORMATIONAL. Disposition: ACCEPTED (no present consequence); worth noting alongside M-F-1 if the gate's target set is revisited.

## Claims that held under attack

- The gate fails on the issue mutant with `couldn't read` (M-A-2) and on a documentation-example read (M-A-3). It passes at the head with a count of 17 that equals libtest's result lines (M-A-1).
- Examples and run-time failures in later targets fail the gate (M-A-5, M-A-7).
- The two integration tests detect the two defects they name (M-A-10, M-A-11).
- Quiet terminal settings do not break counting (M-A-13).
- Completed runs, passing or failing, leave no scratch (M-A-1, M-A-2, M-A-3).
- Preflight runs the step, locally by source and in the hosted job at the head (M-A-15).

## Not attempted, or limits

- Full local `cargo xtask preflight`: not run. Hosted evidence used instead.
- Ambient `CARGO_BUILD_BUILD_DIR` or `CARGO_BUILD_TARGET_DIR` on the real crate (the PR's Table 3): not rerun. The config-file form is covered by the integration test, which killed M-A-11.
- Concurrency (M-F-5), SIGKILL, a missing `tar`, non-UTF-8 paths, Windows: not attempted.
- Paths climbing above the workspace root resolve into whatever surrounds the scratch directory. The PR discloses this, and I did not attack it further.
- I did not use `scripts/run_mutant.py`; mutants ran in place in my tree. The xtask test filter selects the six unit tests and the two integration tests only; the rest of the xtask suite was not run under the mutants.
- `docs/rust-standard.md` compliance was not examined.
- The external deletion of the Cargo registry cache (E-1) invalidated two runs. I reran after `cargo fetch --locked`. Any other role's runs around 23:37 PST may have been affected the same way.
