# HOLMES — case wesley-pr1114-r2 (round 2, delta)

Role: Holmes, initial inquiry (delta), plain voice. Finding-aware: I read the round 1 case file (decision CHANGES_REQUIRED, F-1..F-6, path to READY R-1/F-1 and R-5/F-5). I did not read sibling round 2 reports or the blind pass.

## Reading and execution basis

- Review basis: DELTA_ANCESTOR 96ccff0c03d7930917d3b3f90025a2e513154fbf -> eb3bc1bea1608368db1290c13c35f97c26ad247f. Delta touches `.continuum/release.yml`, `RELEASE.md`, `docs/README.md`, `xtask/src/release_crates.rs`, `xtask/src/release_crates/tests.rs` (5 files, +67/-10). No change to `Cargo.lock`, `xtask/Cargo.toml`, workflows or `crates/`.
- Read (SOURCE, at eb3bc1be): the delta; `xtask/src/release_crates.rs` (blob c45a642c), its tests (9e00cb05), callers `xtask/src/package_archives.rs` (bea10629), `xtask/src/publish.rs` (706fef17), `xtask/src/main.rs` dispatch; `.github/workflows/release-crates.yml` (136b4745) gauntlet and publish jobs; `.continuum/release.yml` (632e0997); `RELEASE.md` (36995d8d); `docs/README.md` (2a4448dc); all `crates/*/Cargo.toml`; `CHANGELOG.md` line 11; commit messages of 31cff2c0 and eb3bc1be.
- Remote reads (read-only): crates.io API for the seven crates (retrieved 2026-12-10T03:18:06Z, `cratesio/`); `gh pr view 1114` (head eb3bc1be, updated 2026-12-10T03:12:36Z, `pr-1114.json`); `gh issue view 1120`.
- Executed (in my scratch worktree `wt/` detached at eb3bc1be, private `CARGO_TARGET_DIR` under this directory; no publish, no network writes):
  - `cargo test -p xtask release_crates` -> exit 0, 4 passed (`xtask-tests-head.log`, sha256 976c27bb...).
  - `cargo test -p xtask` -> exit 0, 73+1+5 passed (`xtask-all.log`, sha256 9be5eca9...). `cargo fmt --check -p xtask` exit 0; `cargo clippy -p xtask --all-targets -- -D warnings` exit 0.
  - `cargo package -p wesley-ir -p wesley-cli-canon -p wesley-core --allow-dirty` (the exact VERIFIED_PACKAGE_ARGS) -> exit 0; packaged and verified all three, core compiled against the packaged wesley-ir (`cargo-package-verified.log`, sha256 84bb1d93...).
  - Ten mutant trials with `run_mutant.py` (records `*.json`, patches `mutants/`, results `runs/`). Five reuse round 1 patch bytes and names (SHA-256 identical to round 1 `patches.sha256`); five are new, prefixed `r2-`.
- Probe erratum (H-E-1): my first mutant pass (`runs-faulty-shared-target/`) shared one target dir across fair copies. Cargo reused the previous trial's test binary for manifest-only patches, so those trials ran stale code that read another copy's manifests (`env!("CARGO_MANIFEST_DIR")` baked in). Those results are faulty and archived, not evidence. The second pass touches `xtask/src/release_crates.rs` and its tests before each build to force recompilation; its outputs show each patch's own failure message. Only the second pass is cited below.
- Already knew: the round 1 case file contents. Not inspected: workflow execution, real `cargo publish`, token scopes on the actual secret, external Continuum tooling.

## Claims

H-C-1. R-1: RELEASE.md line 68 states that wesley-cli-canon and wesley-bin are not on crates.io and the other five are.
- Source: author, RELEASE.md#L68@36995d8d. Assessment: SUPPORTED. Basis: EXECUTED (crates.io API).
- Evidence: `cratesio/summary.txt` (sha256 69f2dc23...): wesley-ir 200, wesley-core 200, wesley-emit-codec 200, wesley-emit-rust 200, wesley-emit-typescript 200 (all max 0.4.0-alpha.2); wesley-cli-canon 404; wesley-bin 404.
- Limits: true at retrieval time; the sentence says "The next release", which goes stale after that release (see H-F-4).

H-C-2. R-1: "updates the other five, so its token needs both permissions" is correct.
- Assessment: SUPPORTED. Basis: INFERENCE from H-C-1 plus the publish loop (`publish.rs` L40-55: every not-yet-indexed crate is uploaded with one token) and crates.io's separate new-crate and update scopes. Round 1 F-1 evidence (run 47142408031 attempt 1, 403 when wesley-ir was new) shows a create-less token fails at creation.
- Limits: crates.io scope names were not re-verified against crates.io documentation in this case; a token restricted by crate-name patterns would also need patterns covering the two new names, which the text does not mention (not material: the paragraph says "allowed to publish new crates").

H-C-3. R-1 resolves F-1: the stale clause ("The first run that publishes wesley-ir needs ... Subsequent releases need update permission for all seven") is removed.
- Assessment: SUPPORTED. Basis: SOURCE (delta hunk on RELEASE.md L68).

H-C-4. R-5: docs/README.md line 17 now links the wesley-cli-canon README and the link resolves.
- Assessment: SUPPORTED. Basis: SOURCE (delta; `crates/wesley-cli-canon/README.md` exists at head). Seven crate links, in publish order.

H-C-5. F-2 repair: wesley-cli-canon is now in VERIFIED_PACKAGE_ARGS and the multi-package command still works.
- Assessment: SUPPORTED. Basis: SOURCE + EXECUTED. `cargo package -p wesley-ir -p wesley-cli-canon -p wesley-core --allow-dirty` exit 0, three crates packaged and verified (log above).

H-C-6. The pre-upload verification actually runs before any upload in the release path.
- Assessment: SUPPORTED. Basis: SOURCE. The publish job calls `publish-crates --execute --skip-checks` (release-crates.yml L220), which skips `run_release_artifact_check`; but it `needs: release-gauntlet`, whose "Release check" step runs `cargo xtask release-artifacts` (L98-99) -> `run_release_artifact_check` -> `cargo VERIFIED_PACKAGE_ARGS` (package_archives.rs L7-13). Without `--skip-checks`, `publish.rs` L33-38 runs it before the loop.
- Limits: workflow not executed.

H-C-7. Test `every_crate_without_dependencies_is_verified_before_any_upload` detects removal of wesley-cli-canon from VERIFIED_PACKAGE_ARGS.
- Assessment: SUPPORTED. Basis: EXECUTED. Mutant `r2-cli-canon-dropped-from-verified-package-args` (patch sha256 9c8e2019...): FAILED, "wesley-cli-canon is not in the pre-upload package verification" (KILLED; matches expected_red). This also stands in for the RED at 96ccff0c, where the args lacked cli-canon (equivalent content; not a historical replay).

H-C-8. That test's filter (crates whose declared dependencies are empty) covers the whole pre-upload contract.
- Assessment: REFUTED in part. Basis: EXECUTED + SOURCE. Mutant `r2-core-dropped-from-verified-package-args` (dd2e4bb6...) PASSED: removing wesley-core from the verification goes unnoticed, while RELEASE.md L39 says release-check verifies the core package against the packaged IR before either is on crates.io. The test's name states its narrower scope honestly. See H-F-2.

H-C-9. F-4: `.continuum/release.yml` crates.io packages now list wesley-ir, wesley-cli-canon, wesley-core, ... in the xtask order.
- Assessment: SUPPORTED. Basis: SOURCE (L108-114 match `PUBLISH_CRATES`, RELEASE.md L9 and the workflow loop L226). The pre-existing missing `--registry crates-io` on `verify: cargo info {package}@{version}` is unchanged.

H-C-10. F-6: `toml` is a resolved xtask dependency and the tests read the real manifests.
- Assessment: SUPPORTED. Basis: SOURCE + EXECUTED. `toml = "1.2"` was already in `xtask/Cargo.toml` at 96ccff0c; no lockfile change; tests compile and pass. Manifests are located via `env!("CARGO_MANIFEST_DIR")/../<path>/Cargo.toml`.

H-C-11. F-6: `declared_dependencies_match_the_manifests` kills a dropped edge, an added undeclared manifest dependency, and a wrong order.
- Assessment: SUPPORTED for the forms in its tables; REFUTED for target-specific and renamed dependencies. Basis: EXECUTED.
  - `r2-emit-rust-drops-codec-edge` (39f328be...): FAILED, "wesley-emit-rust dependencies differ from its Cargo.toml" (KILLED).
  - `core-before-ir-with-edge-dropped` (round 1 survivor, 257b9160...): FAILED by both tests (KILLED; survived in round 1).
  - `cli-canon-gains-undeclared-core-dependency` (round 1 survivor, 55a89ef4...): FAILED by both tests (KILLED; survived in round 1).
  - `core-published-before-ir` (fee9ff8e...): FAILED by the order test (KILLED).
  - `cli-canon-removed-from-publish-set` (12654661...): FAILED by the membership test (KILLED).
  - Control `cli-canon-published-last` (108cceae...): PASSED, correct (no contract violation).
  - `r2-cli-canon-gains-target-core-dependency` (2b467ba4..., `[target.'cfg(unix)'.dependencies] wesley-core`): PASSED (survived).
  - `r2-cli-canon-gains-renamed-core-dependency` (6ae758c6..., `kernel = { package = "wesley-core", ... }`): PASSED (survived).
- Reasoning: `manifest_workspace_dependencies` scans only top-level `dependencies`, `build-dependencies`, `dev-dependencies` and matches on the key, not a `package =` rename; `[target.*.*dependencies]` tables are not read. See H-F-1.

H-C-12. Counting dev-dependencies toward publish order is correct.
- Assessment: SUPPORTED as conservative. Basis: INFERENCE. A versioned dev-dependency stays in the published manifest and must resolve on crates.io, so ordering after it is right. A path-only dev-dependency is stripped by cargo on publish; counting it would over-constrain and could demand an impossible order for a dev-dependency cycle. No published crate has a workspace dev-dependency today (SOURCE: manifests), so there is no present effect. INFORMATIONAL, no finding.

H-C-13. F-3 is tracked as flyingrobots/wesley#1120 and not fixed in this PR.
- Assessment: SUPPORTED. Basis: SOURCE + REPORTED (gh). Issue #1120 is OPEN, labelled `triage:bad-code`, scope cli-canon `include_str!` paths, acceptance "`cargo test` inside the unpacked tarball passes". The delta touches nothing under `crates/`.

H-C-14. CHANGELOG line 11 still matches.
- Assessment: SUPPORTED. Basis: SOURCE. "release workflow, cargo xtask release checks, .continuum/release.yml and RELEASE.md now cover seven crates" holds at head.

H-C-15. RELEASE.md L39 describes what release-check verifies.
- Assessment: REFUTED (stale). Basis: SOURCE. L39 says release-check "packages and builds `wesley-ir` and `wesley-core` together", untouched by the delta; it now also packages and builds wesley-cli-canon. See H-F-3.

H-C-16. The PR description matches the head.
- Assessment: REFUTED in part. Basis: REPORTED (gh) + SOURCE. The body (unchanged since round 1 in substance) lists tests "added in commit 95cd8b3c": the membership test and "The ordering test asserts every crate comes after its dependencies. It passed before and after". At head that test is renamed and reads the manifests, and two tests exist that the body does not mention (`declared_dependencies_match_the_manifests`, `every_crate_without_dependencies_is_verified_before_any_upload`), with no RED/GREEN statement. The body does not mention the VERIFIED_PACKAGE_ARGS change, the RELEASE.md token rewrite, docs/README.md, or #1120. The commit message of 31cff2c0 describes the delta accurately. See H-F-5.

## Prior findings at the candidate

| Round 1 | Status at eb3bc1be | Basis |
| --- | --- | --- |
| F-1 RELEASE.md token text (MODERATE, REQUIRED_REPAIR) | RESOLVED. Stale clause removed; new text matches crates.io state (H-C-1..H-C-3). Residual time-relative wording: H-F-4 (INFORMATIONAL). | SOURCE, EXECUTED |
| F-2 cli-canon not verified before upload (LOW, FOLLOW_UP) | RESOLVED for cli-canon (H-C-5..H-C-7). RELEASE.md L39 not updated to say so (H-F-3); test filter misses wesley-core removal (H-F-2). | SOURCE, EXECUTED |
| F-3 packaged tests/doctest fail (LOW, FOLLOW_UP) | OPEN, unchanged, tracked as #1120 (H-C-13). | SOURCE, REPORTED |
| F-4 continuum order (LOW, FOLLOW_UP) | RESOLVED for order (H-C-9). The pre-existing `--registry` flag part remains open, out of delta. | SOURCE |
| F-5 docs/README.md omits cli-canon (LOW, REQUIRED_REPAIR) | RESOLVED (H-C-4). | SOURCE |
| F-6 ordering test checks only its own table (LOW, FOLLOW_UP) | PARTIALLY RESOLVED. Both round 1 survivors are now killed; target-specific and renamed dependencies survive (H-F-1). | EXECUTED |

## New findings

H-F-1. Manifest dependency scan misses target-specific and renamed dependencies.
- Related: H-C-11, round 1 F-6. Status: CONFIRMED. Basis: EXECUTED + SOURCE (tests.rs L14-34@9e00cb05; runs `r2-cli-canon-gains-target-core-dependency`, `r2-cli-canon-gains-renamed-core-dependency`, both PASSED).
- Impact: trigger: a published crate gains a workspace dependency under `[target.'cfg(..)'.dependencies]` or under a renamed key -> declared table and publish order are not checked against it -> order error found only at publish time, possibly after earlier irreversible uploads.
- Severity: LOW (no such dependency exists today; wesley-bin has target tables but only for external crates). Prevalence: none today. Origin: INTRODUCED (new test's scope). Intentionality: UNKNOWN. Disclosure: UNDISCLOSED (PR body). Disposition: FOLLOW_UP. Decision relevance: publish order is correct today (all PUBLISH_CRATES orders verified against real manifests); does not defeat criterion 3.
- Next check / repair sketch: also walk `target.*.{dependencies,build-dependencies,dev-dependencies}` and match `package = "<name>"` values; or read `cargo metadata` resolve; add the two mutants as regressions.

H-F-2. Pre-upload verification test does not cover wesley-core.
- Related: H-C-8, RELEASE.md L39. Status: CONFIRMED. Basis: EXECUTED (`r2-core-dropped-from-verified-package-args` PASSED).
- Impact: trigger: wesley-core removed from VERIFIED_PACKAGE_ARGS -> core is first packaged in the publish loop after wesley-ir and cli-canon uploads -> a core packaging failure stops the release half-published. Same class as round 1 F-2.
- Severity: LOW. Prevalence: none today (core is in the list). Origin: INTRODUCED (test scope). Intentionality: YES for the narrower scope (the test name says "without dependencies"). Disclosure: N/A. Disposition: FOLLOW_UP. Decision relevance: the current args are correct; not a criterion failure.
- Next check: widen the filter to every crate whose dependencies are all in VERIFIED_PACKAGE_ARGS, or assert the exact expected set.

H-F-3. RELEASE.md L39 still says release-check packages only wesley-ir and wesley-core.
- Related: H-C-15, acceptance criterion 5 ("RELEASE.md and docs match the implemented behavior"). Status: CONFIRMED. Basis: SOURCE (RELEASE.md#L39@36995d8d vs release_crates.rs L4-13@c45a642c).
- Impact: trigger: an operator or reviewer reads L39 -> believes wesley-cli-canon is first packaged during the publish job (as round 1 F-2 described) -> may run extra manual checks or misjudge where a cli-canon packaging failure would surface; violates recorded criterion 5.
- Severity: LOW. Prevalence: the one paragraph. Origin: EXPOSED (the delta changed the behavior L39 describes without updating it). Intentionality: NO. Disclosure: UNDISCLOSED. Disposition: REQUIRED_REPAIR under the adverse-consequence rule (a), criterion 5; the front office may weigh it against the scope of a LOW doc drift. Decision relevance: criterion 5.
- Repair sketch (DOC): "...and packages and builds `wesley-ir`, `wesley-cli-canon` and `wesley-core` together. Cargo verifies the core package against the packaged IR from a temporary registry before any of them is available on crates.io."

H-F-4. RELEASE.md L68 is phrased relative to "the next release".
- Related: H-C-1. Status: CONFIRMED. Basis: SOURCE + INFERENCE.
- Impact: after the next release publishes both new crates, the sentence "The next release creates wesley-cli-canon and wesley-bin, which are not on crates.io yet" becomes false until edited. The general rule in the surrounding sentences stays right, so an operator would not take a harmful action. Severity: INFORMATIONAL. Origin: INTRODUCED. Disposition: ACCEPTED (no adverse consequence; the release PR or the next doc pass can drop the sentence). Decision relevance: none.

H-F-5. PR description is stale relative to the round 2 commits.
- Related: H-C-16, acceptance criterion 7 ("The PR description's claims are accurate, including its claims about RED/GREEN of the added tests"). Status: CONFIRMED. Basis: REPORTED (gh PR body at headRefOid eb3bc1be, `pr-1114.json` sha256 2d1867eb...) + SOURCE.
- Impact: trigger: a maintainer reviews or merges from the PR body -> sees two tests and one RED/GREEN account, not the four tests at head, the manifest-reading change, the VERIFIED_PACKAGE_ARGS change, or the RELEASE.md/docs edits -> reviews less than what merges. The body's description of "the ordering test" (passes before and after, compares to its dependencies) no longer describes the test that exists.
- Severity: LOW. Origin: INTRODUCED (round 2 commits). Intentionality: NO. Disclosure: N/A. Disposition: REQUIRED_REPAIR (PR_BODY) under rule (a), criterion 7. Decision relevance: criterion 7.
- Repair sketch: update "Tests added" with the four tests and their RED/GREEN status (the verification test is red without cli-canon in the args; the manifest tests killed the round 1 survivors), mention the VERIFIED_PACKAGE_ARGS, RELEASE.md, docs/README.md and continuum edits, and link #1120 for F-3.

## Attempts summary

| ID | Hypothesis | Outcome |
| --- | --- | --- |
| H-A-1 | VERIFIED_PACKAGE_ARGS with cli-canon fails to package | NOT_REPRODUCED (exit 0) |
| H-A-2 | New tests miss removal of cli-canon from verification | NOT_REPRODUCED (killed) |
| H-A-3 | Tests miss removal of core from verification | CONFIRMED_FINDING (H-F-2) |
| H-A-4 | Manifest tests miss dropped edge / undeclared dep / wrong order | NOT_REPRODUCED (all killed) |
| H-A-5 | Manifest tests miss target-specific / renamed deps | CONFIRMED_FINDING (H-F-1) |
| H-A-6 | First mutant pass with shared target dir | ARCHIVED as faulty probe (H-E-1) |

Coverage matrix rows (stateful-code-review): polling/retry INAPPLICABLE (delta does not touch the publish wait loop); saved positive evidence INAPPLICABLE; identity/readiness decisions INAPPLICABLE; CLI/recovery commands NOT_EXERCISED (no change to commands; RELEASE.md recovery text read only); repository conventions EXERCISED (fmt, clippy -D warnings, full xtask tests pass; tests are behavioral, no string search).

## Coverage limits

- Workflow not executed; the release-gauntlet -> publish-crates ordering is established from source only.
- crates.io token-scope semantics taken from round 1 evidence and general knowledge, not re-verified.
- Mutants run under `run_mutant.py`; a fair copy is not a sandbox (cargo had network access).
- Retained resources: worktree `evidence/holmes/wt` (registered in ~/git/wesley as a detached worktree; remove with `git worktree remove`), target dirs `target` (1.4G) and `mut-target` (973M), `runs*` (about 200M).

## Errata

H-E-1 (this report, before any claim was written): first mutant pass invalid due to stale test binaries in a shared target dir; superseded by the second pass. Faulty outputs kept in `runs-faulty-shared-target/`.
