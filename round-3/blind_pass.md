# Blind pass: wesley-pr1130-r6-blind

This is one combined pass that covers the Holmes and Moriarty briefs. It was written in plain voice.

## Header

- Case: wesley-pr1130-r6-blind. Phase: fresh blind code pass (Holmes and Moriarty, combined). Tier: standard.
- Target: flyingrobots/wesley#1130 at head `fe7807f09dfb15ae34a480688380563884142876`. Merge base `4a5d81b4fd49a9199438485771264d830443542e` (from evidence/case/source/merge-base.txt).
- Reviewer basis: FRESH_AGENT. I had no prior exposure to this pull request, its body or comments, or earlier rounds.
- Date: 2026-12-10, local time on the host (macOS, Darwin 25.6.0).
- Execution: local and unsandboxed, with the network available but not used (`--offline` and `--locked` throughout). Cargo 1.100.1 is the Homebrew build with no rustup; `rust-toolchain.toml` pins 1.100.1, so the versions match. `CARGO_TARGET_DIR` was `blind_pass/target`. Deliberate faults ran through `run_mutant.py` fair copies under `blind_pass/evidence/mutants/`. I made no in-place mutation of the tree (`git status` was clean at start).

## What I read

- Packets: all of blind-holmes.md, plus the Moriarty role section of blind-moriarty.md.
- Issue bodies: evidence/case/source/issue-1120.json and issue-1131.json.
- Repository rules: AGENTS.md (in the context I was given), docs/testing-standard.md in full, and docs/rust-standard.md sections 5 to 28 and its ledger.
- The full diff `merge-base...HEAD` for the crate, CHANGELOG.md, docs/ci.md, xtask/src/main.rs and xtask/src/preflight.rs.
- These files in full: xtask/src/packaged_tests.rs, xtask/tests/packaged_tests.rs and xtask/src/package_archives.rs.
- The workflow `.github/workflows/rust-native.yml` (first 100 lines), plus a grep of the workflows for test and xtask invocations.
- Searches across the repository for consumers of the moved fixture.

## Claims

| ID | Proposition | Assessment | Basis | Evidence |
| --- | --- | --- | --- | --- |
| B-C-1 | (#1120 Acceptance) `cargo package -p wesley-cli-canon` followed by `cargo test` inside the unpacked archive passes. | SUPPORTED | EXECUTED | evidence/gate-run-head.txt: 12+4 integration tests, 0 unit tests and 1 doc test passed in the unpacked archive. |
| B-C-2 | (#1120 Test plan, edge case) The documentation example compiles and passes from the package. | SUPPORTED | EXECUTED | `src/lib.rs - (line 8) ... ok` in the unpacked run. |
| B-C-3 | (#1120 known failure mode) The fixtures do not drift between copies. | SUPPORTED | SOURCE | The fixture was renamed, not copied: the diff shows a rename with 0 changed lines. `git grep qw.canon` finds no remaining reference to `test/fixtures/cli-canon/qw.canon.*`. |
| B-C-4 | The package holds `tests/fixtures/qw.canon.json` and `.sha256`, and does not hold `tests/repository_schema.rs` (README and CHANGELOG claims). | SUPPORTED | EXECUTED | Output of `cargo package --list` in gate-run-head.txt. |
| B-C-5 | The schema test still runs in the workspace. | SUPPORTED | SOURCE, INFERENCE | `tests/repository_schema.rs` is a workspace test target, and `cargo test --workspace` covers it. The preflight result is in B-C-14. |
| B-C-6 | (#1131 Acceptance 1) The gate passes at head and names the number of tests that ran. | SUPPORTED | EXECUTED | `xtask: packaged wesley-cli-canon-0.4.0-alpha.2: 17 tests passed from the unpacked archive`. |
| B-C-7 | (#1131 Acceptance 2) The specified `include_str!("../../../schemas/wesley-cli-canon-v1.schema.json")` mutant in `canon_vectors.rs` makes the gate fail with Cargo's `couldn't read` error. | SUPPORTED (KILLED) | EXECUTED | Mutant `test-reads-repository-schema`: outcome FAILED, exit 1. Its stderr reads `error: couldn't read \`tests/../../../schemas/wesley-cli-canon-v1.schema.json\``. |
| B-C-8 | (#1131 Test plan, edge case) A documentation example that includes a file outside the crate fails the gate. | SUPPORTED (KILLED) | EXECUTED | Mutant `doc-example-reads-repository-schema`: the doctest FAILED with `couldn't read \`src/../../../schemas/...\``, and the gate exited 1 after 16 other tests had passed. No success line was printed. |
| B-C-9 | (#1131 known failure mode) The scratch directory is refused when it lies inside the workspace. | SUPPORTED for source; untested | SOURCE | `require_outside_workspace` canonicalizes both paths before comparing them. No test sets TMPDIR inside the workspace (see B-F-3). |
| B-C-10 | (docs/ci.md, CHANGELOG) The run's build directory is fresh, and an ambient target or build directory, set by the environment or by a Cargo configuration file, is not used. | SUPPORTED | SOURCE, EXECUTED | The code sets both `CARGO_TARGET_DIR` and `CARGO_BUILD_BUILD_DIR` to `<scratch>/target`. Mutant `gate-keeps-ambient-build-dir`, which drops the build-dir override, is killed by `a_cargo_configuration_above_..._next_run`: the second run reused the stale build and passed. The environment-variable route is not tested, and the test comment admits this. It holds by Cargo's precedence rules, where an environment variable beats a configuration file. |
| B-C-11 | (docs/ci.md, CHANGELOG) A file beside the scratch directory cannot stand in for a workspace file. | SUPPORTED | EXECUTED | Mutant `gate-unpacks-at-scratch-root` is killed by `a_file_beside_the_scratch_directory_...`: the mutated gate printed `1 tests passed`, and the test went red. |
| B-C-12 | The gate fails on a nonzero `cargo test` exit even when some tests passed. | SUPPORTED | EXECUTED | Mutant `gate-ignores-cargo-test-exit` is killed by `a_documentation_example_..._after_other_tests_passed`. |
| B-C-13 | The gate refuses a run in which no test passed. | SUPPORTED | SOURCE, EXECUTED (unit tests) | `require_tests_ran` and its unit tests in packaged_tests.rs. |
| B-C-14 | `cargo xtask preflight` passes at head, within the 10-minute budget of testing-standard rule 9. | see Preflight below | EXECUTED | |
| B-C-15 | (#1131 Acceptance 3) The gate's added time is measured and stated in the pull request. | UNRESOLVED | NONE | I may not read the pull request body. My own measurement on this host: about 75 s added (10 s for the package verify build, then 63 s to build the unpacked crate's dependencies from scratch, then about 1 s of tests). Building the xtask binary from a cold target took a further 37 s, which preflight pays anyway. |
| B-C-16 | (docs/ci.md) The `.crate` is found under the metadata `target_directory` even when a build directory is configured. | SUPPORTED | EXECUTED | With `CARGO_BUILD_BUILD_DIR` set, `cargo package` still wrote the `.crate` to `<target-dir>/package` (gate-run-head.txt, build-dir probe). |

## Attempts

| ID | Hypothesis | Method | Outcome |
| --- | --- | --- | --- |
| B-A-1 | The gate does not detect a test-target `include_str!` that leaves the crate (the #1131 acceptance mutant). | `run_mutant.py`, `test-reads-repository-schema` | NOT_REPRODUCED. The mutant was KILLED, failing as expected for the right reason. |
| B-A-2 | The gate does not detect a doc example that reads outside the crate. | `run_mutant.py`, `doc-example-reads-repository-schema` | NOT_REPRODUCED. KILLED. |
| B-A-3 | The integration tests cannot see a reused ambient build directory. | `run_mutant.py`, `gate-keeps-ambient-build-dir`, run against the xtask tests | NOT_REPRODUCED. KILLED, and the failure confirms the claim about modification times and stale builds. |
| B-A-4 | The integration tests cannot see a shallow unpack that lets a planted file stand in. | `run_mutant.py`, `gate-unpacks-at-scratch-root` | NOT_REPRODUCED. KILLED. |
| B-A-5 | The integration tests cannot see the gate trusting the count over the exit status. | `run_mutant.py`, `gate-ignores-cargo-test-exit` | NOT_REPRODUCED. KILLED. |
| B-A-6 | A configured build directory moves the `.crate`, so the gate reads a stale archive. | `cargo package --no-verify` with `CARGO_BUILD_BUILD_DIR` set | NOT_REPRODUCED. The `.crate` stays in the target directory. |
| B-A-7 | A fixture consumer outside the crate still reads the old path. | `git grep` | NOT_REPRODUCED. |
| B-A-8 | Ambient colored output (`CARGO_TERM_COLOR=always`) breaks the `test result: ok.` count. | see Color probe below | see below |

Every mutant record (`mutant-*.json`), patch, and `result.json` with its stdout and stderr is under `blind_pass/` and `blind_pass/evidence/mutants/`. Each result was compared with its `expected_red` before I recorded it as KILLED. The control was the unmutated head: the gate passed with 17 tests, and the xtask tests passed 3 of 3 in 3.52 s.

## Findings

### B-F-1: the packaged crate keeps the `jsonschema` dev-dependency, which only the excluded test uses

- Status: CONFIRMED. Basis: SOURCE and EXECUTED.
- Evidence: `crates/wesley-cli-canon/Cargo.toml` lines 23-25. `jsonschema` is referenced only from `tests/repository_schema.rs`, and that file is excluded from the package. The unpacked build compiled `jsonschema`, `referencing`, `fancy-regex`, `regex`, `fluent-uri`, `email_address` and others (gate-run-head.txt).
- Impact: every preflight and every downstream `cargo test` from the `.crate` pays compile time for a dependency that no packaged target uses. The cost was not isolated. It is a share of the 63 s cold build.
- Severity: LOW. Prevalence: every run. Origin: INTRODUCED, because the exclusion made the dependency dead in the package. Intentionality: UNKNOWN. Disclosure: UNDISCLOSED in docs/ci.md and CHANGELOG.
- Disposition: FOLLOW_UP. It violates no recorded contract and blocks no essential use.

### B-F-2: the xtask integration tests depend on `tar` and `cargo` on PATH without checking that they are present

- Status: CONFIRMED. Basis: SOURCE.
- Evidence: `xtask/tests/packaged_tests.rs` runs the xtask binary, which spawns `tar` and `cargo`. Testing-standard rule 8 says there must be "no dependence on a tool the harness did not verify is present".
- Impact: if `tar` is missing, the tests fail with a spawn error, which is a false alarm. They cannot pass falsely, because the refusal assertions require `couldn't read` together with `outside.txt`, and the success assertion requires exit 0 and `: 1 tests passed`.
- Severity: LOW. Origin: INTRODUCED. Disposition: FOLLOW_UP. This is a literal contract gap with no false-confidence path, and the gate documents its `tar` requirement.

### B-F-3: the refusal of a scratch directory inside the workspace has no test

- Status: CONFIRMED (missing coverage). Basis: SOURCE.
- Evidence: `require_outside_workspace` in packaged_tests.rs lines 173-186. No test in `xtask/tests/packaged_tests.rs` or in the unit tests sets TMPDIR inside the workspace. #1131 lists this as a known failure mode.
- Impact: a regression that dropped the check would let the unpacked crate be resolved as a workspace member, or fail confusingly. Testing-standard rule 4 asks that new load-bearing assertions be shown able to fail. Here there is no assertion at all, only the code path.
- Severity: LOW. Origin: INTRODUCED. Disposition: FOLLOW_UP.

### Not raised

- Rust-standard 9.2 and 9.4: `Error::Usage(format!(..{source}))` is used for spawn, tempdir and metadata failures. This follows the existing xtask convention (package_archives.rs does the same), so I recorded no finding.
- Approach note: #1131 suggested reusing `package_archives.rs`. The gate runs its own `cargo package` instead. The issue's Approach is guidance, not an acceptance criterion.
- Rustup: outside the repository, the unpacked run would pick its toolchain from `RUSTUP_TOOLCHAIN`, which rustup sets for proxied children. I could not check this, because there is no rustup on this host.

## Color probe (B-A-8)

I ran the already-built xtask binary with `CARGO_TERM_COLOR=always`. Cargo's own lines were colored, but the libtest and rustdoc `test result: ok.` lines were plain, and the gate reported `17 tests passed`. Outcome: NOT_REPRODUCED, under these conditions only.

## Preflight (B-C-14)

I ran `cargo xtask preflight` at head, in tree-blind, with the shared target directory warm from the earlier runs. It exited 0 in `real 271.36` (user 337.49, sys 62.84). The run included clippy, the workspace tests (among them `repository_schema` at transcript line 480, the six packaged_tests unit tests, and the `xtask/tests/packaged_tests.rs` target), lean-core-check, packaged-tests (17 tests), the CLI smoke run and docs-replay. The time is within the 10-minute budget of rule 9 on this host, which is a single warm-cache measurement. The transcript is the harness output file `$TMPDIR/…`. It was not copied, because the shell rules forbid redirection; key lines are quoted here. Assessment: SUPPORTED for this host and cache state.

## Summary for the front office

At head, the change meets the executable acceptance criteria of #1120 and #1131: the gate passes, it names the count, and the specified mutant is killed with `couldn't read`. Each of the three behaviors claimed for the integration tests was shown able to fail, by a mutant killed for the right reason. Preflight passes. The three findings are all LOW, with disposition FOLLOW_UP. The criteria that depend on the pull request body (the stated added time, and the Definition of Done evidence) were not examined.

## Limits

- I did not read the pull request body, so I could not check Acceptance 3 of #1131 (the time stated in the pull request) or either Definition of Done (the evidence shown in the pull request).
- I could not test hosted CI (Linux, rustup, cold cache) or Windows.
- I ran at most one full preflight on this host. My timing figures are single runs, with no distribution.
- I did not exercise the environment-variable form of the build-directory override.
