# MORIARTY: wesley-pr1114-r2 (initial inquiry, delta)

Role: Moriarty (falsification). Plain voice. Review basis DELTA_ANCESTOR from 96ccff0c03d7930917d3b3f90025a2e513154fbf to eb3bc1bea1608368db1290c13c35f97c26ad247f. Paths below are relative to `bs-wesley-1114-r2/evidence/moriarty/` unless stated.

## Basis

- Read: my packet; round 1 `CASE_FILE.md`; my round 1 `MORIARTY.md` and its mutant patches; the delta diff 96ccff0c..eb3bc1be (5 files); `xtask/src/release_crates.rs` @c45a642c, `xtask/src/release_crates/tests.rs` @9e00cb05, `xtask/src/release_manifests.rs` @6a0afcab (dependency hygiene, lines 1-200), `xtask/src/package_archives.rs` @bea10629 (lines 1-40), `xtask/src/publish.rs` @706fef17 (lines 1-110), `xtask/Cargo.toml`, root `Cargo.toml`, the cli-canon, ir and bin manifests, `RELEASE.md` @36995d8d lines 39 and 68, `.continuum/release.yml` @632e0997, `docs/README.md` @2a4448dc, release-crates.yml lines 90-110 and release-autotag.yml lines 120-140, commit message of 31cff2c0, GitHub issue #1120 (read-only `gh`).
- Not read: sibling round 2 reports, the blind pass, the round 2 PR body (not re-snapshotted; I did not see the exact "3 mutants killed" text).
- Prior knowledge: my own round 1 investigation of this PR.
- Execution: local macOS, no sandbox, network on. No credentials used or inspected; no `cargo publish` of any kind (not even `--dry-run`). Read-only crates.io API GETs with a generic User-Agent. Private target dirs: `target/` (tests, mutants) and `target-package/` (packaging). Mutants ran through `~/.agents/skills/baker-street/scripts/run_mutant.py` with `--repo tree-head` (read-only use) into `runs/<name>/`, timeout 900 s each. tree-moriarty was used for the baseline and the packaging runs; patches were generated there and reverted with `git apply -R`; `git status --short` was empty at the end. `~/git/wesley` was not touched.
- Toolchain: cargo 1.100.1 (Homebrew), aarch64 macOS.

## Attempts

### M-A-1. Baseline at head, locked and offline (does `toml` resolve?)

- Method (EXECUTED): in tree-moriarty, `CARGO_TARGET_DIR=target cargo test -p xtask --offline --locked`.
- Result: exit 0; 73 + 1 + 5 tests pass, including the four `release_crates::tests` (`baseline.*`, stdout sha256 a8fe008b…cb8a20).
- `toml = "1.2"` was already a normal dependency of xtask at base 4a9b8a91 (used by `release_manifests.rs`); `Cargo.lock` and `xtask/Cargo.toml` are unchanged in the delta (`git diff --quiet` on both). Outcome: NOT_REPRODUCED (no lock or resolution problem).

### M-A-2. Faulty probe: first mutant run (ARCHIVED, no conclusions drawn)

- Method: `run_mutant.py` with command `cargo test -p xtask --offline` and one shared `CARGO_TARGET_DIR` for all 14 mutants. Preserved in `runs-setup-git-test/` (with its records in `runs-setup-git-test/records/`).
- What went wrong, two separate setup faults:
  1. `node_retirement::tests::git_revision_exists_requires_commit_objects` fails in every fair copy (`git rev-parse HEAD^{tree}` exit 128), because the exported copy is not a checkout with that commit. It passes in tree-moriarty. Every run therefore reported FAILED, including the control.
  2. Stale test binary. The fair copies keep git-archive mtimes, so cargo judged the xtask test binary in the shared target dir fresh and reused the binary built for the previous mutant, including its compile-time `env!("CARGO_MANIFEST_DIR")`, which points at the previous mutant's copy. Evidence: `ir-gains-core-dev-dependency` (run right after `core-published-before-ir`) reported "wesley-core must be published after wesley-ir", the previous mutant's failure; `cli-canon-gains-undeclared-core-dependency` showed all four release tests "ok".
- Correction: rerun with `cargo clean -p xtask --offline && cargo test -p xtask --offline --bin xtask release` (M-A-3). Every rerun's stderr shows one "Removed" and one "Compiling xtask". This is the stale-build hazard the header warns about; anyone replaying mutants against this test must force an xtask rebuild per copy.

### M-A-3. Replay of round 1 mutants and new mutants against the new tests

- Method (EXECUTED): records `<name>.json` (base_head eb3bc1be, command above), patches in `mutants/`, results in `runs/<name>/result.json`, stdout/stderr beside them. Round 1 patches were copied byte for byte; their digests are unchanged (verified with `shasum -a 256`), and they apply to the new `release_crates.rs` with a 2-line offset (`runs/<name>/apply.stderr` empty).
- Oracle: each mutant's `expected_red` in its record. KILLED is recorded only where the failing assertion is the expected contract violation, not a setup failure. Control: `cli-canon-published-last` (valid topological order) must pass.

| Mutant | Patch sha256 | Outcome | Failing test and message | Verdict |
| --- | --- | --- | --- | --- |
| `core-before-ir-with-edge-dropped` (r1 survivor) | 257b9160…d98d | FAILED 101 | `declared_dependencies_match_the_manifests`: "wesley-core dependencies differ from its Cargo.toml"; ordering: "wesley-core must be published after wesley-ir" | KILLED |
| `cli-canon-gains-undeclared-core-dependency` (r1 survivor) | 55a89ef4…ae20e | FAILED 101 | declared: "wesley-cli-canon dependencies differ…"; ordering: "wesley-cli-canon must be published after wesley-core" | KILLED |
| `core-published-before-ir` (r1 killed) | fee9ff8e…c8814 | FAILED 101 | ordering: "wesley-core must be published after wesley-ir" (declared test passes, correctly) | KILLED |
| `cli-canon-removed-from-publish-set` (r1 killed) | 12654661…eff | FAILED 101 | `published_set_includes_the_standalone_cli_canon_crate`: "wesley-cli-canon is published" | KILLED |
| `cli-canon-published-last` (control) | 108cceae…7b30b | PASSED 0 | 30 passed | Correct |
| `cli-canon-gains-core-build-dependency` | 4f8e6590…a8290f | FAILED 101 | declared + ordering for wesley-cli-canon | KILLED |
| `cli-canon-gains-optional-core-dependency` | 09e4c18f…9088c | FAILED 101 | declared + ordering for wesley-cli-canon | KILLED |
| `cli-canon-gains-workspace-inherited-core-dependency` (adds `[workspace.dependencies] wesley-core` and `wesley-core = { workspace = true }`) | 527227b1…69d2 | FAILED 101 | declared + ordering for wesley-cli-canon | KILLED |
| `ir-gains-core-dev-dependency` | fd810696…01c0 | FAILED 101 | declared: "wesley-ir dependencies differ…"; ordering: "wesley-ir must be published after wesley-core" | KILLED |
| `cli-canon-removed-from-verified-package-args` | 9c8e2019…5dc2 | FAILED 101 | `every_crate_without_dependencies_is_verified_before_any_upload`: "wesley-cli-canon is not in the pre-upload package verification" | KILLED |
| `verified-package-args-misname-cli-canon` (`wesley_cli_canon`) | 501d9ccc…f8506 | FAILED 101 | same test, same message | KILLED |
| `cli-canon-gains-target-specific-core-dependency` (`[target.'cfg(unix)'.dependencies] wesley-core = { path, version = "=0.4.0-alpha.2" }`) | f0d90696…6421 | PASSED 0 | all 30 pass | SURVIVED |
| `cli-canon-gains-renamed-core-dependency` (`core_kernel = { package = "wesley-core", path, version = "=0.4.0-alpha.2" }`) | f47b2d8a…a5f7 | PASSED 0 | all 30 pass | SURVIVED |
| `verified-package-args-gain-no-verify` (appends `--no-verify`) | 6381b4c8…59d1 | PASSED 0 | all 30 pass | SURVIVED |

- Result: both round 1 survivors are now killed with meaningful assertion failures. The author's "3 mutants killed" is consistent with what I observe for the two round 1 survivors plus `cli-canon-removed-from-verified-package-args`, but I did not see which three the author ran. Three new survivors: CONFIRMED_FINDING M-F-1 (two) and M-F-3 (one).

### M-A-4. Does the new manifest reader miss real dependency forms?

- Method (SOURCE): `manifest_workspace_dependencies` in `tests.rs` reads only top-level `dependencies`, `build-dependencies` and `dev-dependencies`, and matches each table key against `PUBLISH_CRATES` names.
- It misses `[target.<cfg>.*dependencies]` tables and keys renamed through `package = "…"`. M-A-3 confirms both by execution.
- It handles `workspace = true` and `optional = true` (the key is still the crate name), and it handles dev- and build-dependencies.
- The repository already has a reader that covers both missed forms: `release_manifests.rs` `dependency_tables()` walks `[target.<spec>]` tables, and `check_dependency_hygiene` resolves `package =` aliases. The new test does not reuse it.
- `check_dependency_hygiene` accepts both survivor mutants, because the hidden sibling dependency is exactly pinned. Its target and alias handling only checks pins, not order.
- Prevalence at head: no sibling dependency uses a target table or a rename. `wesley-bin` has three target tables, but they hold `exacl`, `xattr` and `windows-permissions`.
- Outcome: CONFIRMED_FINDING (M-F-1).

### M-A-5. The real pre-upload command with the new argument list

- Method (EXECUTED): in tree-moriarty, `CARGO_TARGET_DIR=target-package cargo package -p wesley-ir -p wesley-cli-canon -p wesley-core --allow-dirty`. This is exactly `VERIFIED_PACKAGE_ARGS`, which `run_release_artifact_check` passes to cargo (`package_archives.rs` L13). It is reached by `release-check` (autotag, before the tag), `release-artifacts` (publish workflow gauntlet) and `publish-crates --execute` without `--skip-checks`.
- Result: exit 0 (`verified-package.*`). Cargo packaged and verified all three: cli-canon 16 files, ir 10 files, core 82 files.
- Crate digests: cli-canon e8ff8d3f…3b2d, ir 0e4cf687…b6, core 07038fc4…120d.
- `cargo xtask package-crates --version 0.4.0-alpha.2` also exits 0 (`package-crates.*`); it lists all seven crates.
- Limit: run at the current version 0.4.0-alpha.2, where wesley-ir and wesley-core already exist on crates.io. This does not exercise the bumped-version case, in which cargo must resolve core against the packaged IR from its temporary registry. I did not bump versions. `cargo xtask release-check` end to end (preflight, optimized build) was not run.
- Outcome: NOT_REPRODUCED (no failure).

### M-A-6. Is RELEASE.md consistent with the new verification set?

- Method (SOURCE): `RELEASE.md` L39 @36995d8d.
- L39 still says `release-check` "packages and builds `wesley-ir` and `wesley-core` together", and "The publish job packages the emitters and CLI against their released dependencies". The delta added `wesley-cli-canon` to `VERIFIED_PACKAGE_ARGS`, so release-check now packages three crates, and cli-canon falls under neither sentence.
- The delta edited RELEASE.md L68 only. Round 1 already named L39 (M-F-4 bullet 3; F-2's mechanism).
- Outcome: CONFIRMED_FINDING (M-F-2).

### M-A-7. RELEASE.md R-1 sentence accuracy

- Method: SOURCE (L68) and EXECUTED (crates.io `GET /api/v1/crates/<name>`, 2026-12-10 UTC).
- Results: wesley-ir 200, wesley-cli-canon 404, wesley-core 200, wesley-emit-codec 200, wesley-emit-rust 200, wesley-emit-typescript 200, wesley-bin 404.
- The new text says the next release creates wesley-cli-canon and wesley-bin and updates the other five, so its token needs both permissions; once every crate exists, update permission is enough. This matches the registry today and the publish-new/publish-update split.
- The text is time-bound: it says "the next release", so it goes stale once that release ships. That is INFORMATIONAL and not a finding.
- Outcome: NOT_REPRODUCED (accurate).

### M-A-8. `.continuum/release.yml` order and docs/README.md link

- Method: SOURCE.
- The continuum publish order is now ir, cli-canon, core, codec, rust, typescript, bin, the same as `PUBLISH_CRATES`. `version_sources` is untouched by the delta, so the `autotag.rs` "first in `.continuum/release.yml`" claim from round 1 still holds. The `verify: cargo info {package}@{version}` line still lacks `--registry crates-io` (pre-existing, unchanged).
- `docs/README.md` L17 now links `../crates/wesley-cli-canon/README.md`, a file that exists and is packaged.
- Outcome: NOT_REPRODUCED.

### M-A-9. F-3 status and tracking

- Method: SOURCE and `gh issue view 1120` (read-only).
- The delta does not touch `crates/wesley-cli-canon/`. The `include_str!` paths outside the crate remain: `src/lib.rs` L11 (doc example), `tests/canon_validation.rs` L9, `tests/canon_vectors.rs` L15-17.
- Issue #1120, "Make wesley-cli-canon tests build from its packaged crate", is OPEN (created 2026-12-10T03:10:45Z). It cites F-3, and its acceptance is the tarball `cargo test` including the doc example.
- I did not re-run the tarball tests; the source is unchanged, so round 1's EXECUTED result stands by inference.
- Outcome: unchanged and tracked.

## Findings

### M-F-1. The manifest reader in the ordering tests misses target-specific and renamed sibling dependencies

- Related: F-6 (round 1); acceptance criterion "publish order respects every published crate's dependencies"; the commit claim "check declared dependencies and publish order against the real manifests".
- Status: CONFIRMED. Basis: EXECUTED (M-A-3: `cli-canon-gains-target-specific-core-dependency` and `cli-canon-gains-renamed-core-dependency` pass all tests) and SOURCE (`repo:xtask/src/release_crates/tests.rs#L13-L33@9e00cb05eff11a9560e5ba369b146f4d174c1c16`; compare `repo:xtask/src/release_manifests.rs#L112-L163@6a0afcab6c63d572fb4e38da0cab1e171948d755`).
- Impact (the trigger is a hypothesis; the chain is INFERENCE):
  - Trigger: a future edit gives a published crate a sibling dependency under `[target.'cfg(…)'.dependencies]` or under an alias key with `package = "wesley-…"`, without updating the table and order.
  - What passes: the tests and `check_dependency_hygiene`. If the hidden dependency is inside the multi-package `VERIFIED_PACKAGE_ARGS` set (ir, cli-canon, core), cargo's temporary registry can satisfy it before the tag. That is inference; I did not test it at a bumped version.
  - Consequence: the publish job uploads the earlier crates and then fails at the dependent crate's dry-run after irreversible uploads, the same chain as F-6.
- Severity: LOW. Correct at head; this is a narrower residual gap in a guard than round 1's F-6.
- Prevalence: none at head (M-A-4).
- Origin: INTRODUCED (the reader is new in 31cff2c0). Intentionality: NO. Disclosure: UNDISCLOSED to maintainers.
- Suggested disposition: FOLLOW_UP.
- Next check: have the test reuse `release_manifests::dependency_tables` and the alias resolution, or `cargo metadata`, then re-run both survivors.

### M-F-2. RELEASE.md L39 still describes release-check as packaging only wesley-ir and wesley-core

- Related: acceptance criterion "RELEASE.md and docs match the implemented behavior"; round 1 F-2 (the code part is now fixed).
- Status: CONFIRMED. Basis: SOURCE (`repo:RELEASE.md#L39@36995d8d41a307ceb249b67cd1509b89dc382d98` against `repo:xtask/src/release_crates.rs#L4-L13@c45a642c39ed3fb9848b12362ee9f9e5f8b66f4b`) and EXECUTED (M-A-5 shows three crates packaged and verified).
- Impact:
  - Trigger: an operator or maintainer reads L39 to learn what is verified before the tag.
  - Consequence: they are told cli-canon is not verified pre-tag (and is not in "the emitters and CLI" either), the opposite of the implemented behavior. The likely wrong actions are small: needlessly hand-verifying cli-canon, or misjudging where a cli-canon package failure would surface.
- Severity: LOW.
- Origin: INTRODUCED (the delta changed the behavior that L39 describes). Intentionality: NO. Disclosure: UNDISCLOSED to maintainers.
- Suggested disposition: REQUIRED_REPAIR under acceptance criterion 5 (a recorded criterion is violated), mirroring round 1's F-5 ruling. The front office decides.
- Next check: reword L39 to say release-check packages and builds `wesley-ir`, `wesley-cli-canon` and `wesley-core` together.

### M-F-3. The "verified before any upload" test accepts a `--no-verify` package command

- Status: CONFIRMED. Basis: EXECUTED (`verified-package-args-gain-no-verify` survives).
- Impact: none identified for plausible edits. Adding `--no-verify` to a list named VERIFIED would be deliberate, and a reviewer would see it. The test checks membership only, not that cargo verifies.
- Severity: INFORMATIONAL. Origin: INTRODUCED (new test). Intentionality: NO. Disclosure: UNDISCLOSED to maintainers.
- Suggested disposition: ACCEPTED or FOLLOW_UP; this is not a defect in behavior.

## Status of prior findings at eb3bc1be

| Prior | Claim | Status at candidate | Basis |
| --- | --- | --- | --- |
| F-1 (RELEASE.md token text) | R-1 fixed | Fixed. L68 is accurate against crates.io today (M-A-7). The new wording is time-bound (INFORMATIONAL). | SOURCE, EXECUTED |
| F-2 (cli-canon not verified before upload) | Fixed | Code fixed and test-guarded (M-A-3 two kills; M-A-5 the real command passes). The doc half is not fixed: RELEASE.md L39 is stale (M-F-2). | EXECUTED, SOURCE |
| F-3 (packaged tests read outside files) | Unchanged, tracked | Unchanged; tracked in open issue #1120 (M-A-9) | SOURCE, gh |
| F-4 (.continuum order) | Fixed | Fixed; order matches xtask. The `--registry` remark is pre-existing and unchanged (M-A-8). | SOURCE |
| F-5 (docs/README.md link) | R-5 fixed | Fixed (M-A-8) | SOURCE |
| F-6 (ordering test checks only its own table) | Fixed, "3 mutants killed" | Substantially fixed: both round 1 survivors are KILLED with assertion failures, along with build, optional, workspace and dev-dependency forms. Residual gap: target-specific and renamed dependencies survive (M-F-1). | EXECUTED |

## Claims attacked that survived

- Both round 1 survivor mutants are now killed by the intended assertions, not by setup (M-A-3 rerun, with each run rebuilding xtask).
- Removing or misnaming cli-canon in `VERIFIED_PACKAGE_ARGS` is caught.
- The real three-package `cargo package … --allow-dirty` command and `cargo xtask package-crates` succeed at head.
- `toml` resolves for xtask under `--locked --offline`; Cargo.lock is unchanged.
- The continuum order, the docs/README link and the RELEASE.md token sentence are correct.

These hold only for the stated methods and conditions.

## Stateful review coverage

The delta does not change polling, saved evidence, skip decisions or recovery commands.
- Polling/retry: INAPPLICABLE to the delta.
- Saved evidence: INAPPLICABLE.
- Identity/switch/readiness: NOT_EXERCISED (unchanged skip-if-indexed logic).
- CLI/recovery commands: RELEASE.md recovery text inspected, unchanged apart from L68.
- Repository conventions: `cargo test -p xtask --locked --offline` is green at head. Preflight and clippy were not run.

## Limits and untried vectors

- No version-bumped trial, so the cargo temporary-registry behavior for the multi-package verification at a new version, and the inference in M-F-1, are not executed.
- `cargo xtask release-check` end to end, `release-artifacts` and `preflight` were not run.
- Mutants ran in fair copies without a sandbox; the commands were plain cargo test runs, reviewed before execution.
- The `node_retirement` git test fails in fair copies (it needs a real checkout); this is an environment artifact, not a product defect. The filtered command excludes it.
- The round 2 PR body was not read, so its exact claims were not checked word for word.
- The MSRV and the packaged-tarball tests were not re-run (the cli-canon source is unchanged).
