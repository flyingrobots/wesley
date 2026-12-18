# Moriarty Testimony — `wesley-pr1114-r3`

- **Case ID**: `wesley-pr1114-r3`
- **Review series**: `github:flyingrobots/wesley/pull/1114` (round 3)
- **Review basis**: `DELTA_ANCESTOR` from `eb3bc1bea1608368db1290c13c35f97c26ad247f` to `719c2893c00169b5b4dc242bb093c55391ed456f` (base and merge-base `182d671518c43c57ae33b53f9e1dbdbe3c8e921e`)
- **Voice**: `plain: true`

---

## Actual execution and isolation basis

- **Host and toolchain**: macOS (`darwin 25.6.0`), `rustc 1.100.1 (20ddd0171 2026-11-25) (Homebrew)`, `cargo 1.100.1 (3acc79c0c 2026-11-05) (Homebrew)`, `python3`, `ruby`, `actionlint`.
- **Subject checkout**: detached read-only worktree `$TMPDIR/…` at `719c2893c00169b5b4dc242bb093c55391ed456f`. Verified clean (`git status --short` empty) before and after all probes. No edits were made to `subject-wt` or the main repository.
- **Scratch and build isolation**: all probe scripts, logs, mutant fair copies, and Cargo build artifacts were written exclusively under `$TMPDIR/…` with `CARGO_TARGET_DIR=$TMPDIR/…`.
- **Mutant execution**: executed via `run_mutant.py` (git-archive fair copies from `719c2893c00169b5b4dc242bb093c55391ed456f`, explicit work-tree `git apply`, 120 s timeout per trial, `--locked --offline`).
- **Isolation limits**: local unsandboxed macOS execution (no container, no OS-level network namespace). All Cargo build, package, and mutant trials ran with `--locked --offline`; no crates.io credentials were supplied and no registry upload or GitHub write was attempted.
- **Cleanup**: `subject-wt` remains clean; scratch scripts, logs, and mutant outputs are retained under `$TMPDIR/…` for replay.
- **Setup limitation (stateful code review reference)**: touched files contain stateful polling and readiness/switch logic — `wait_for_crate_version_async`, `publish_decision`, and `crate_version_is_indexed` in `xtask/src/publish.rs` (pre-existing, not modified in PR #1114) and the 30-attempt crates.io visibility polling loop in `.github/workflows/release-crates.yml#L226-L240` (modified to include `wesley-cli-canon`). The assigned packet does not include `references/stateful-code-review.md`; this omission is reported as a setup limitation per `roles/moriarty.md`.

---

## Evidence manifest

### Inspected repository blobs at `719c2893c00169b5b4dc242bb093c55391ed456f`

- `repo:xtask/src/publish.rs@a47ba98cc870caa5d19cd51bda79100b426e517d`
- `repo:xtask/src/package_archives.rs@52abae4e22fa6cde8488c6c497a3ed2e92c22a57`
- `repo:xtask/src/release_crates.rs@c45a642c39ed3fb9848b12362ee9f9e5f8b66f4b`
- `repo:xtask/src/release_crates/tests.rs@e200e92f1adb68d79e20917d64985ee1d933bac2`
- `repo:.github/workflows/release-crates.yml@ab9925f0b5aad494b95b0ba5bad46a2fe96150cb`
- `repo:.continuum/release.yml@86b010a9d36365714b2ea21b58a0eeb96bc8c1f1`
- `repo:RELEASE.md@cfcb863be4bb8ea76eb9c50357ecd0abec34eb31`
- `repo:crates/wesley-cli-canon/Cargo.toml@7ba998d930660ef043c7e7d000d684131fe28b3e`
- `repo:docs/README.md@d26cc6b20ec48809fd8c5cd17761276fee6d0d4e`
- `repo:docs/architecture.md@bb5678917d508640aebe4200828f4112ea5d3787`
- `repo:CHANGELOG.md@f170cf38e09509769e2d62348ce625b173a2c46d`
- `repo:docs/rust-standard.md@506a626ba0dc0794a31dce3acf30c89d6fb27002`
- `repo:docs/testing-standard.md@7ebc2fc16113e0dcec61095d5f4fecace69b83f7`

### Saved probe scripts and logs under `moriarty/probes/`

| Path | Bytes | SHA-256 |
| --- | ---: | --- |
| `moriarty/probes/baseline-xtask.log` | 16109 | `1a22b15ad8a632dc3a0270f24c962c70b8ae8af9818fa4acc2d42f558ad5bedf` |
| `moriarty/probes/baseline-packaging.log` | 10364 | `610af2dbe3117228c2f3938a904d84d986cf66e22e0e35c234699847e051ee39` |
| `moriarty/probes/check-mirrors-and-contracts.py` | 7598 | `fc23d7a49dd27268bc87b6e2acee85d2961404e776cde0ae7934c3b43d59eebb` |
| `moriarty/probes/mirrors-and-contracts.log` | 4203 | `06af138117c3b0091f0596f841af01b0249a86d48bd6f4c4b8577d5ede3ad950` |
| `moriarty/probes/run-mutants.py` | 11993 | `cc333614f13d3a8d42fb3d4f36952beeeb6ed13b2c42ed73b30a2b5af4bb5f79` |
| `moriarty/probes/mutants-summary.log` | 4700 | `2cf71e50f50cd1ccd96799c2df6f01374f6ddb1a2de992261130ff2b1b0e17aa` |
| `moriarty/probes/mutants-summary.json` | 11239 | `03bfd84d293e43421f57cbd4e9be58b9ab1179e4471dd8c880af483d58a33676` |
| `moriarty/probes/run-oracle-probes-clean.py` | 7256 | `a02053431a0da667b3a48eb2c5990b994cee1a1583c165ceeebeb955c8c8bd50` |
| `moriarty/probes/oracle-probes-clean.log` | 1079 | `918f7f3e1d377b3b58aaf912671ab16efdbafdbb3809a7811a9bd98cbf32e6e4` |
| `moriarty/probes/oracle-probes-clean.json` | 2925 | `043f4ffc6568139dbddb2a8e9af5856c9af95623d6bc42b2d6a93a9b8944e6cb` |
| `moriarty/probes/publish-dryrun-and-yaml.log` | 430 | `c63e28acf547d982602f7ac84cb8d230e5d8ab79849a39d0b114117e3ef8a619` |
| `moriarty/probes/yaml-check.log` | 276 | `340bc2f226aefa041eae882b9e8f3298e3619db9340a09d21a7c94627eb4ca11` |
| `moriarty/probes/execute-guards.log` | 721 | `692b8834c9136de9c14bc41bc64d29f24979793a097a59854fad488167ad6113` |

---

## Attempts

### M-A-1: Baseline `xtask`, packaging, and packaged-tests execution at `719c2893c00169b5b4dc242bb093c55391ed456f`

- **Hypothesis**: The Round 2->3 changes or `origin/main` merges (`#1130`, `#1157`) break formatting, Clippy, `xtask` tests, file-limit checks, docs checks, package file-set checks, `packaged-tests`, or `VERIFIED_PACKAGE_ARGS` archive verification.
- **Attacked contract**: Acceptance criteria 1, 2, 3, and 5; `RELEASE.md#L39` claim about `cargo package` and temporary-registry verification.
- **Method / setup / inputs / oracle / control**: Executed from `$TMPDIR/…` with `CARGO_TARGET_DIR=$TMPDIR/…`:
  1. `cargo fmt --all -- --check` (exit 0)
  2. `cargo clippy -p xtask --all-targets --locked -- -D warnings` (exit 0)
  3. `cargo test -p xtask --locked` (exit 0: 83 unit tests + 1 `bench_ir` + 4 `packaged_tests` + 5 `rust_file_limits` passed)
  4. `cargo xtask rust-file-limits` (exit 0: 196 Rust source files checked)
  5. `cargo xtask docs-check` (exit 0)
  6. `cargo xtask package-crates --version 0.4.0-alpha.2` (exit 0: checked all 7 crates in `PUBLISH_CRATES`)
  7. `cargo xtask packaged-tests` (exit 0: unpacked `wesley-cli-canon-0.4.0-alpha.2.crate` outside the workspace and ran 17 passing tests including the doctest)
  8. `cargo package -p wesley-ir -p wesley-cli-canon -p wesley-core --allow-dirty --locked --offline` (exit 0; Cargo logged `Unpacking wesley-ir v0.4.0-alpha.2 (registry .../target/package/tmp-registry)` while verifying `wesley-core`)
- **Outcome**: `NOT_REPRODUCED`.
- **Finding IDs**: None.
- **Artifacts**: `moriarty/probes/baseline-xtask.log`, `moriarty/probes/baseline-packaging.log`.
- **Limits**: Local macOS Rust 1.100.1 only; did not run full `cargo xtask preflight` (which includes workspace tests, `lean-core-check`, and `docs-replay`), `legacy-preflight`, Linux/Windows CI, or MSRV checks.

### M-A-2: Calibration mutants against the new publish-sequence and artifact-check seam

- **Hypothesis**: The new/rewritten tests `every_crate_without_dependencies_is_verified_before_any_upload` and `pre_upload_verification_failure_prevents_any_publication` in `xtask/src/release_crates/tests.rs` are vacuous or fail to catch order inversions, swallowed verification errors, missing `wesley-cli-canon` in `VERIFIED_PACKAGE_ARGS`, or an inverted `PreUploadChecks` branch.
- **Attacked contract**: Acceptance criterion 2 (pre-upload verification runs before any upload, includes every dependency-free crate, and aborts publication on failure); `docs/testing-standard.md` Rule 4.
- **Method / setup / inputs / oracle / control**: Ran five named mutants through `run_mutant.py` at `base_head=719c2893c00169b5b4dc242bb093c55391ed456f` with command `["cargo", "test", "--locked", "--offline", "-p", "xtask", "--bin", "xtask", "release_crates::tests"]` and inspected `stdout.txt` against each mutant's `expected_red`. Baseline control (`M-A-1`) passed all 5 tests in `release_crates::tests`.

| Mutant name | Patch SHA-256 | Runner outcome / exit | Reviewer classification | Observed diagnostic |
| --- | --- | --- | --- | --- |
| `verify-after-publish` | `ab9493f41cc8c8cb0760db52178995b0f7ff25449d94e3f61dffd1bc72ec9e0d` | `FAILED` / 101 | **KILLED** | Both tests failed: `expected cargo package verification before first publish` and `no crate may publish after verification fails, got ["wesley-ir", "wesley-cli-canon", ...]` |
| `swallow-verify-error` | `062f9c828c7c0f3c2b8a0c4e829d7ef5ab30f02580a1a1d14388e1c4ee579ffb` | `FAILED` / 101 | **KILLED** | `pre_upload_verification_failure_prevents_any_publication`: `verification failure must abort publication: Ok(())` |
| `drop-cli-canon-from-verified-package-args` | `e00e8ab830359a70bf6ab4d725123e004ce099ce4f22da2c0aea8ccfa3cf9603` | `FAILED` / 101 | **KILLED** | `every_crate_without_dependencies_is_verified_before_any_upload`: `wesley-cli-canon was not packaged before the first publish: ["package", "-p", "wesley-ir", "-p", "wesley-core", "--allow-dirty"]` |
| `flip-pre-upload-checks-condition` | `fa11bef67acc62f4b3047d4f06912d97ed20d505326b6351884fce96eddd5f10` | `FAILED` / 101 | **KILLED** | Both tests failed: `expected cargo package verification before first publish` and `verification failure must abort publication: Ok(())` |
| `swallow-package-step-error-in-artifact-check` | `99c7fca8d7f38e7dec5cc2541beabeb027d518d861c36dace419c82da9af9ba3` | `FAILED` / 101 | **KILLED** | `pre_upload_verification_failure_prevents_any_publication`: `verification failure must abort publication: Ok(())` |

- **Outcome**: `NOT_REPRODUCED` (all five calibration faults were killed for the expected contract violation).
- **Finding IDs**: None.
- **Artifacts**: `moriarty/probes/run-mutants.py`, `moriarty/probes/mutants-summary.log`, `moriarty/probes/mutants-summary.json`, `moriarty/mutants/{verify-after-publish,swallow-verify-error,drop-cli-canon-from-verified-package-args,flip-pre-upload-checks-condition,swallow-package-step-error-in-artifact-check}/`.
- **Limits**: Confirms only these five fault injections against `execute_publish_sequence`, `run_release_artifact_check_with`, and `VERIFIED_PACKAGE_ARGS`; does not exercise `run_publish_crates` wiring (tested separately in `M-A-3`).

### M-A-3: Oracle-weakness mutants on `PreUploadChecks::Skip`, `run_publish_crates` wiring, and `execute_publish_sequence` loop/error handling

- **Hypothesis**: The new publish-sequence tests hardcode `PreUploadChecks::Run`, pass their own `verify` closure, and inspect only `first_publish`, leaving `PreUploadChecks::Skip`, `run_publish_crates`'s `options.skip_checks` mapping and `run_release_artifact_check()` call, `execute_publish_sequence`'s crate-loop completeness and publish-error propagation, and `run_release_artifact_check_with`'s earlier steps unguarded by any `xtask` test.
- **Attacked contract**: Test coverage of the new Round 2->3 seam (`xtask/src/publish.rs`, `xtask/src/package_archives.rs`, `xtask/src/release_crates/tests.rs`).
- **Method / setup / inputs / oracle / control**: Ran six named mutants via `run_mutant.py` at `base_head=719c2893c00169b5b4dc242bb093c55391ed456f` against all 82 non-`.git` unit tests of `xtask` (`cargo test --locked --offline -p xtask --bin xtask -- --skip node_retirement::tests::git_revision_exists_requires_commit_objects`; see Faulty-probe corrections below for the initial unfiltered run).

| Mutant name | Patch SHA-256 | Runner outcome / exit | Test result |
| --- | --- | --- | --- |
| `ignore-pre-upload-checks-skip-variant` | `6e7b43d5283bd2913a01205a2e5bea4a0dbaf10eed00aef5e6a2644adc12f3e5` | `PASSED` / 0 | **SURVIVED** (82 passed, 0 failed, 1 skipped) |
| `invert-skip-checks-mapping-in-run-publish-crates` | `e3cea1009fda0bb35b04cd671389c047f95da887b485cf0537794f2aa6f75b5e` | `PASSED` / 0 | **SURVIVED** (82 passed, 0 failed, 1 skipped) |
| `drop-artifact-check-call-from-run-publish-crates` | `85b1b4790547de84ef26e586fd86cb8fe64fa2da195edcc0d3fe6c3312291ff2` | `PASSED` / 0 | **SURVIVED** (82 passed, 0 failed, 1 skipped) |
| `publish-only-first-crate-in-sequence` | `ce6bee90a7ae4904a4bc9e9ca1cd07cc78fddb3749de7b258421b0afc38ec9f0` | `PASSED` / 0 | **SURVIVED** (82 passed, 0 failed, 1 skipped) |
| `swallow-publish-crate-error-in-sequence` | `bddc6fd21da7535bf71f5431b39ddabbcfac61651844c8b12e9bd0ce6d1562bb` | `PASSED` / 0 | **SURVIVED** (82 passed, 0 failed, 1 skipped) |
| `swallow-build-error-in-artifact-check` | `2a365b8fc11455b475476e637bda11eb1a877f655d8f8279c345b5caca3ef76f` | `PASSED` / 0 | **SURVIVED** (82 passed, 0 failed, 1 skipped) |

- **Outcome**: `CONFIRMED_FINDING`.
- **Finding IDs**: `M-F-1`.
- **Artifacts**: `moriarty/probes/run-oracle-probes-clean.py`, `moriarty/probes/oracle-probes-clean.log`, `moriarty/probes/oracle-probes-clean.json`, `moriarty/mutants-v2/*`.
- **Limits**: Confirms regression-oracle blind spots only; source inspection (`repo:xtask/src/publish.rs#L33-L93@a47ba98cc870caa5d19cd51bda79100b426e517d`, `repo:xtask/src/package_archives.rs#L11-L21@52abae4e22fa6cde8488c6c497a3ed2e92c22a57`) confirms all six behaviors are implemented correctly at head `719c2893c00169b5b4dc242bb093c55391ed456f`.

### M-A-4: Re-probe of Round 2 F-9 (`--no-verify` and `wesley-core` removal from `VERIFIED_PACKAGE_ARGS`)

- **Hypothesis**: Rewriting `every_crate_without_dependencies_is_verified_before_any_upload` in commit `75e6fb45` still allows `--no-verify` to be added to `VERIFIED_PACKAGE_ARGS` or `wesley-core` to be dropped from `VERIFIED_PACKAGE_ARGS` without failing the test.
- **Attacked contract**: `VERIFIED_PACKAGE_ARGS` verification scope (`xtask/src/release_crates/tests.rs#L69-L120`, Round 2 follow-up F-9, tracked in `#1122`).
- **Method / setup / inputs / oracle / control**: Ran two named mutants via `run_mutant.py` at `base_head=719c2893c00169b5b4dc242bb093c55391ed456f` with command `["cargo", "test", "--locked", "--offline", "-p", "xtask", "--bin", "xtask", "release_crates::tests"]`:
  - `add-no-verify-to-verified-package-args` (`cb046842300bf46951cbd366c90ffcc797930e692a0bc53af23218d4130943b8`): `PASSED` (exit 0, 5/5 passed).
  - `drop-wesley-core-from-verified-package-args` (`ce42675607547d8a287c07596eb3ac7f7b9a2462f100b7ae487aa1814ac2928b`): `PASSED` (exit 0, 5/5 passed).
- **Outcome**: `CONFIRMED_FINDING`.
- **Finding IDs**: `M-F-2`.
- **Artifacts**: `moriarty/probes/mutants-summary.log`, `moriarty/probes/mutants-summary.json`, `moriarty/mutants/{add-no-verify-to-verified-package-args,drop-wesley-core-from-verified-package-args}/`.
- **Limits**: Confirms Round 2 F-9 remains unclosed by the Round 3 rewrite; already tracked as follow-up `#1122`.

### M-A-5: Cross-mirror consistency, `cargo metadata` DAG/inventory, YAML parsing, and `actionlint`

- **Hypothesis**: One of the eight mirrored artifacts (`xtask/src/release_crates.rs`, `.github/workflows/release-crates.yml`, `.continuum/release.yml`, `RELEASE.md`, `docs/README.md`, `docs/architecture.md`, `crates/wesley-cli-canon/Cargo.toml`, `CHANGELOG.md`) still disagrees on the 7-crate set, order, sibling pins, `verify` registry flag, YAML syntax, or workflow validity.
- **Attacked contract**: Acceptance criteria 1, 2, 4, and 5.
- **Method / setup / inputs / oracle / control**: Ran `python3 moriarty/probes/check-mirrors-and-contracts.py` (uses `cargo metadata --format-version 1 --no-deps --locked` as an independent workspace oracle for publishable crates, versions, and all dependency kinds/targets), Ruby `YAML.safe_load` on `.continuum/release.yml` and `.github/workflows/release-crates.yml`, and `actionlint -shellcheck= -pyflakes= .github/workflows/release-crates.yml`.
- **Outcome**: `NOT_REPRODUCED`.
  - `cargo metadata` reports exactly 7 publishable workspace crates (`wesley-ir`, `wesley-cli-canon`, `wesley-core`, `wesley-emit-codec`, `wesley-emit-rust`, `wesley-emit-typescript`, `wesley-bin`) and 2 non-publishable crates (`wesley-wasm`, `xtask`). All 7 share version `0.4.0-alpha.2` matching `package.json`, all sibling dependencies pin `=0.4.0-alpha.2`, and every dependency precedes its dependent in `PUBLISH_CRATES`.
  - `xtask/src/release_crates.rs`, `.github/workflows/release-crates.yml` (`#L226`), `.continuum/release.yml` (`publish.registries[0].packages`), and `RELEASE.md` (`#L9`, `#L85`) list all 7 crates in the exact same order. `.continuum/release.yml` `version_sources` lists all 7 published crates with `wesley-core` first (matching `AUTOTAG_VERSION_SOURCE` in `xtask/src/autotag.rs#L115`) and includes `--registry crates-io` on `publish.registries[0].verify` (`#L115`).
  - `RELEASE.md` has zero remaining occurrences of `six`, and line 39 accurately names `wesley-ir`, `wesley-cli-canon` and `wesley-core` in one `cargo package` command and temporary-registry verification of `wesley-core` against packaged `wesley-ir`.
  - `docs/README.md` links all 7 crate READMEs (all files exist); `docs/architecture.md` states `seven publishable Rust crates` and lists all 7 in Table 1; `crates/wesley-cli-canon/Cargo.toml` sets `documentation = "https://docs.rs/wesley-cli-canon"` and `exclude = ["tests/repository_schema.rs"]`.
  - Both YAML files parse cleanly and `actionlint` exited 0.
- **Finding IDs**: None.
- **Artifacts**: `moriarty/probes/check-mirrors-and-contracts.py`, `moriarty/probes/mirrors-and-contracts.log`, `moriarty/probes/yaml-check.log`, `moriarty/probes/publish-dryrun-and-yaml.log`.
- **Limits**: Did not execute external Continuum CLI or live GitHub Actions workflow runs.

### M-A-6: `PreUploadChecks::Skip` reachability and `--execute` guard-rail probe

- **Hypothesis**: Passing `--execute` can accidentally trigger `PreUploadChecks::Skip`, or passing `--execute --skip-checks` bypasses release-authority / clean-worktree guards, or `.github/workflows/release-crates.yml`'s `--skip-checks` omits pre-upload artifact verification before publication.
- **Attacked contract**: Acceptance criterion 2; safe `--execute` gating in `xtask/src/publish.rs` and `.github/workflows/release-crates.yml`.
- **Method / setup / inputs / oracle / control**:
  1. Source trace of `repo:xtask/src/publish.rs#L30-L94,L258-L331@a47ba98cc870caa5d19cd51bda79100b426e517d`: `PublishOptions::default()` initializes `skip_checks: false`; only literal `--skip-checks` sets `skip_checks = true`. `options.skip_checks == false` maps to `PreUploadChecks::Run`; `options.skip_checks == true` maps to `PreUploadChecks::Skip`. `assert_github_actions_release_environment` and `assert_clean_worktree` execute unconditionally before `execute_publish_sequence`.
  2. Source trace of `repo:.github/workflows/release-crates.yml#L90-L106,L156-L221@ab9925f0b5aad494b95b0ba5bad46a2fe96150cb`: `publish-crates` passes `--tag "$GITHUB_REF_NAME" --execute --skip-checks` (`#L220`), which selects `PreUploadChecks::Skip`, only after `needs: release-gauntlet` (which runs `release-guard`, `cargo test --workspace --all-features`, `cargo xtask release-artifacts`, and `cargo xtask package-crates`) and `publish-crates`'s own `release-guard` (`#L164`).
  3. Live CLI execution of compiled `xtask` binary against `subject-wt` with scrubbed/controlled env (`execute-guards.log`):
     - `publish-crates --tag v0.4.0-alpha.2 --execute` (no `GITHUB_ACTIONS`): exited 1 (`xtask: release authority failed`).
     - `publish-crates --tag v0.4.0-alpha.2 --execute --skip-checks` (no `GITHUB_ACTIONS`): exited 1 (`xtask: release authority failed`).
     - `publish-crates --version 0.4.0-alpha.2 --execute` (with `GITHUB_ACTIONS=true GITHUB_REF_TYPE=tag GITHUB_REF_NAME=v0.4.0-alpha.2`, no `--tag`): exited 1 (`real crates.io publish requires --tag vX.Y.Z`).
- **Outcome**: `NOT_REPRODUCED`.
- **Finding IDs**: None.
- **Artifacts**: `moriarty/probes/execute-guards.log`, `moriarty/probes/mirrors-and-contracts.log`.
- **Limits**: Did not execute the live `--execute` upload branch inside GitHub Actions or against crates.io. Note also (pre-existing, outside PR #1114 delta) that `crate_version_is_indexed` in `repo:xtask/src/publish.rs#L247-L256@a47ba98cc870caa5d19cd51bda79100b426e517d` invokes `cargo info <crate>@<version>` from `env::temp_dir()` without `--registry crates-io`, relying on `temp_dir()` not residing inside a Cargo workspace and default registry being `crates-io`.

### M-A-7: Standards compliance check (`docs/rust-standard.md`, `docs/testing-standard.md`) on delta code and PR body

- **Hypothesis**: The Round 2->3 delta introduces violations of `docs/rust-standard.md` (including §6.2 no boolean parameters) or `docs/testing-standard.md` (Rule 4 calibration reporting) or leaves false claims in the PR body.
- **Attacked contract**: Acceptance criteria 3, 4, and 5; `docs/rust-standard.md#L125,L159,L407@506a626ba0dc0794a31dce3acf30c89d6fb27002`; `docs/testing-standard.md#L118@7ebc2fc16113e0dcec61095d5f4fecace69b83f7`.
- **Method / setup / inputs / oracle / control**: Source inspection of all delta commits (`16c26867`, `75e6fb45`, `2cd7375d`), `pr-1114-body.md`, and regex scan of boolean-parameter functions in `check-mirrors-and-contracts.py`.
- **Outcome**: `CONFIRMED_FINDING`.
  - New functions `execute_publish_sequence` and `run_release_artifact_check_with` comply with `docs/rust-standard.md` §6.2/§8.4 (commit `2cd7375d` replaced `skip_checks: bool` with `PreUploadChecks`).
  - All factual claims in `pr-1114-body.md` about changed files, test names, merged commits (`5171404c`, `73c19d2b`, `719c2893`), and behavior match head `719c2893c00169b5b4dc242bb093c55391ed456f`.
  - Two minor compliance gaps were identified:
    1. `pr-1114-body.md#L55-L60` records Rule 4 calibration mutants only for the manifest-ordering tests and omits calibration records for the two new/rewritten publish-sequence tests (`M-F-3`).
    2. Touched function `run_publish_crates` (`repo:xtask/src/publish.rs#L21-L26@a47ba98cc870caa5d19cd51bda79100b426e517d`) retains its pre-existing `allow_dependency_skips: bool` parameter (and three untouched helpers in `publish.rs` retain `bool` parameters; `M-F-4`).
- **Finding IDs**: `M-F-3`, `M-F-4`.
- **Artifacts**: `moriarty/probes/mirrors-and-contracts.log`, `evidence/case/pr-1114-body.md`, `evidence/case/delta-since-r2.patch`.
- **Limits**: Source and static regex inspection of `xtask/src/{publish,package_archives,release_crates}.rs` and `pr-1114-body.md`; did not audit unrelated files from `origin/main` merges.

### M-A-8: Offline `cargo publish --dry-run` probe for `wesley-cli-canon`

- **Hypothesis**: `cargo publish --dry-run --allow-dirty --locked --offline -p wesley-cli-canon` can verify publish-time metadata offline.
- **Attacked contract**: `wesley-cli-canon` crates.io publishability.
- **Method / setup / inputs / oracle / control**: Ran `cargo publish --dry-run --allow-dirty --locked --offline -p wesley-cli-canon` from `subject-wt` with `CARGO_TARGET_DIR=$TMPDIR/…`.
- **Outcome**: `BLOCKED` (exited 101: `error: attempting to make an HTTP request, but --offline was specified`).
- **Finding IDs**: None.
- **Artifacts**: `moriarty/probes/publish-dryrun-and-yaml.log`.
- **Limits**: Cargo's `publish --dry-run` contacts the registry index even with `--dry-run`; offline packaging verification was completed in `M-A-1` via `cargo package -p wesley-ir -p wesley-cli-canon -p wesley-core --allow-dirty --locked --offline` and `cargo xtask packaged-tests`.

---

## Findings

### M-F-1

- **Related claims/contracts**: New publish-sequence seam and tests introduced in commits `75e6fb45` and `2cd7375d` (`xtask/src/publish.rs`, `xtask/src/package_archives.rs`, `xtask/src/release_crates/tests.rs`); `pr-1114-body.md#L27,L51-L52`.
- **Status**: `CONFIRMED`.
- **Basis**: `EXECUTED`, `SOURCE`.
- **Evidence**: `moriarty/probes/oracle-probes-clean.json` (`043f4ffc6568139dbddb2a8e9af5856c9af95623d6bc42b2d6a93a9b8944e6cb`); `repo:xtask/src/publish.rs#L33-L93@a47ba98cc870caa5d19cd51bda79100b426e517d`; `repo:xtask/src/release_crates/tests.rs#L69-L151@e200e92f1adb68d79e20917d64985ee1d933bac2`. Six surviving mutants in `M-A-3` (`ignore-pre-upload-checks-skip-variant`, `invert-skip-checks-mapping-in-run-publish-crates`, `drop-artifact-check-call-from-run-publish-crates`, `publish-only-first-crate-in-sequence`, `swallow-publish-crate-error-in-sequence`, `swallow-build-error-in-artifact-check`) all passed 82/82 non-git `xtask` unit tests.
- **Impact**: Trigger: a future refactor of `xtask/src/publish.rs` or `xtask/src/package_archives.rs` that breaks `PreUploadChecks::Skip`, inverts `options.skip_checks` in `run_publish_crates`, drops `run_release_artifact_check()` from `run_publish_crates`, truncates the `PUBLISH_CRATES` publish loop, swallows a per-crate publish error, or swallows a release-binary build failure -> Affected audience/state: contributor running `cargo test -p xtask` and later release operator running `publish-crates --execute` -> Consequence: regression slips past `xtask` unit tests undetected. At head `719c2893c00169b5b4dc242bb093c55391ed456f`, production code implements all six paths correctly.
- **Severity / rationale**: `LOW`. No runtime defect exists at head; this is a bounded regression-test blind spot on newly extracted helper boundaries.
- **Prevalence**: 100% reproducible on the 6 targeted mutation paths; zero active trigger at head.
- **Origin**: `INTRODUCED` (new seam and tests added in Round 2->3 commits `75e6fb45` and `2cd7375d`).
- **Intentionality**: `UNKNOWN` (tests were explicitly scoped to verify pre-upload packaging order and package-step abort on `PreUploadChecks::Run`).
- **Disclosure**: `UNDISCLOSED` to maintainers/contributors in `pr-1114-body.md`.
- **Disposition**: `FOLLOW_UP` (does not violate any acceptance criterion at head; no named audience takes a wrong action at head).
- **Decision relevance**: Does not block merge of PR #1114; production behavior at head meets acceptance criterion 2, and all five direct calibration faults on the stated test claims are killed (`M-A-2`).
- **Next check**: If addressed in follow-up (e.g., alongside `#1122`), add unit tests for `PreUploadChecks::Skip`, `PublishOptions::parse` / `pre_upload_checks` mapping, full 7-crate ordered emission and fail-fast publish error propagation in `execute_publish_sequence`, and early-step failure in `run_release_artifact_check_with`.

### M-F-2

- **Related claims/contracts**: `xtask/src/release_crates/tests.rs#L69-L120` (`every_crate_without_dependencies_is_verified_before_any_upload`); Round 2 follow-up F-9 (tracked in `#1122`).
- **Status**: `CONFIRMED`.
- **Basis**: `EXECUTED`, `SOURCE`.
- **Evidence**: `moriarty/probes/mutants-summary.json` (`03bfd84d293e43421f57cbd4e9be58b9ab1179e4471dd8c880af483d58a33676`), mutants `add-no-verify-to-verified-package-args` (`cb046842300b...`) and `drop-wesley-core-from-verified-package-args` (`ce4267560754...`), both `PASSED` (exit 0, 5/5 `release_crates::tests` passed); `repo:xtask/src/release_crates/tests.rs#L106-L119@e200e92f1adb68d79e20917d64985ee1d933bac2`.
- **Impact**: Trigger: a future edit adds `--no-verify` (or `--list`) to `VERIFIED_PACKAGE_ARGS` or removes `-p wesley-core` from `VERIFIED_PACKAGE_ARGS` -> Affected audience/state: contributor running `cargo test -p xtask` -> Consequence: `every_crate_without_dependencies_is_verified_before_any_upload` stays green despite weakened pre-upload archive verification. At head, `VERIFIED_PACKAGE_ARGS` contains `wesley-ir`, `wesley-cli-canon`, `wesley-core` and does not pass `--no-verify`.
- **Severity / rationale**: `LOW`. Regression blind spot only; current `VERIFIED_PACKAGE_ARGS` is valid and verified in `M-A-1`.
- **Prevalence**: 100% reproducible on both mutants; zero active trigger at head.
- **Origin**: `INTRODUCED` (Round 2 `31cff2c0`, preserved across Round 3 rewrite `75e6fb45`).
- **Intentionality**: `YES` (Round 2 F-9 was explicitly deferred to follow-up issue `#1122`, linked in `pr-1114-body.md#L5`).
- **Disclosure**: `DISCLOSED` to maintainers via `#1122` reference in `pr-1114-body.md#L5`.
- **Disposition**: `FOLLOW_UP` (already tracked in `#1122`).
- **Decision relevance**: Does not block merge; Round 2 already classified F-9 as follow-up and tracked it in `#1122`.
- **Next check**: Close in `#1122` by asserting the exact `VERIFIED_PACKAGE_ARGS` flags (forbidding `--no-verify`/`--list` and checking `wesley-core` inclusion).

### M-F-3

- **Related claims/contracts**: `docs/testing-standard.md` Rule 4 (`repo:docs/testing-standard.md#L118@7ebc2fc16113e0dcec61095d5f4fecace69b83f7`: "Every new or materially changed load-bearing assertion is demonstrated red at authoring time, and the pull request says how"); `evidence/case/pr-1114-body.md#L51-L60`.
- **Status**: `CONFIRMED`.
- **Basis**: `SOURCE`, `EXECUTED` (calibration verified independently in `M-A-2`).
- **Evidence**: `evidence/case/pr-1114-body.md#L55-L60` lists calibration mutants only for `declared_dependencies_match_the_manifests` and `every_crate_is_published_after_its_manifest_dependencies`, and records no red/calibration evidence for `every_crate_without_dependencies_is_verified_before_any_upload` or `pre_upload_verification_failure_prevents_any_publication`.
- **Impact**: Trigger: maintainer auditing PR #1114's Rule 4 compliance from the PR description alone -> Affected audience/state: repository maintainer -> Consequence: cannot tell from the PR body alone how the two publish-sequence tests were calibrated red. However, `M-A-2` independently demonstrated that all five expected calibration faults kill those two tests with exact diagnostic messages, so the tests themselves are not vacuous.
- **Severity / rationale**: `LOW`. Process/documentation omission in the PR body; the underlying assertions were independently proven non-vacuous in `M-A-2`.
- **Prevalence**: Applies to the two Round 3 publish-sequence tests in `pr-1114-body.md`.
- **Origin**: `INTRODUCED` (Round 3 PR body update after commit `75e6fb45`).
- **Intentionality**: `UNKNOWN`.
- **Disclosure**: `UNDISCLOSED` in `pr-1114-body.md`.
- **Disposition**: `FOLLOW_UP` (no functional defect, no wrong action forced at merge; the PR body's existing claims are all accurate).
- **Decision relevance**: Advisory/process gap; front office determines whether acceptance criterion 3 requires appending the calibration record to `pr-1114-body.md` or whether `M-A-2` suffices.
- **Next check**: Optionally note the publish-sequence calibration results in `pr-1114-body.md`.

### M-F-4

- **Related claims/contracts**: `docs/rust-standard.md` §6.2 ("Boolean parameters: none"), §8.4 ("No boolean parameters in public functions"), and compliance ratchet rule 3 (`repo:docs/rust-standard.md#L125,L159,L407@506a626ba0dc0794a31dce3acf30c89d6fb27002`); `xtask/src/publish.rs`.
- **Status**: `CONFIRMED`.
- **Basis**: `SOURCE`, `EXECUTED` (`check-mirrors-and-contracts.py`).
- **Evidence**: `moriarty/probes/mirrors-and-contracts.log` reports `boolean-parameter functions in xtask/src/publish.rs: ['run_publish_crates', 'run_publish_crates_dry_run', 'publish_decision', 'run_publish_dry_run_for_crate']`. `run_publish_crates` (`repo:xtask/src/publish.rs#L21-L26@a47ba98cc870caa5d19cd51bda79100b426e517d`) was modified in its body during Round 3 (`75e6fb45`, `2cd7375d`) while keeping its pre-existing `pub(super)` signature parameter `allow_dependency_skips: bool` (and internal call `run_publish_dry_run_for_crate(publish_crate.name, false)?` at `#L59`).
- **Impact**: Trigger: contributor calling `run_publish_crates(..., true/false)` or `run_publish_dry_run_for_crate(..., false)` -> Affected audience/state: `xtask` maintainers -> Consequence: call-site boolean literal meaning is not self-documenting. No behavioral bug exists at head; commit `2cd7375d` already removed the only *newly introduced* boolean parameter (`execute_publish_sequence`).
- **Severity / rationale**: `LOW`. Pre-existing crate-private (`pub(super)` / private) API readability debt; does not break §8.4 (not `pub`), does not increase ledger counts, and ratchet rule 3 explicitly lists `expect`, `unwrap`, `as`, and unchecked indexing.
- **Prevalence**: 4 pre-existing non-`pub` functions in `xtask/src/publish.rs` (1 touched in body only).
- **Origin**: `PRE_EXISTING` (present on base `182d671518c43c57ae33b53f9e1dbdbe3c8e921e`).
- **Intentionality**: `YES` (PR #1114 scoped its refactor in `2cd7375d` to the newly introduced `execute_publish_sequence` parameter without widening the PR to pre-existing signatures).
- **Disclosure**: `UNDISCLOSED` in `pr-1114-body.md`.
- **Disposition**: `FOLLOW_UP` (pre-existing debt outside PR #1114's functional scope).
- **Decision relevance**: Does not block merge; the newly added function `execute_publish_sequence` uses `PreUploadChecks::{Run, Skip}` and complies with §6.2.
- **Next check**: Replace pre-existing `bool` parameters in `xtask/src/publish.rs` with typed enums in a dedicated `xtask` cleanup follow-up.

---

## Faulty-probe corrections

- **Affected runs**: Initial oracle-probe execution in `moriarty/probes/run-mutants.py` for four mutants (`ignore-pre-upload-checks-skip-variant`, `invert-skip-checks-mapping-in-run-publish-crates`, `swallow-publish-crate-error-in-sequence`, `publish-only-first-crate-in-sequence`) saved under `moriarty/mutants/*` and summarized in `moriarty/probes/mutants-summary.json`.
- **What went wrong**: Those four trials invoked `cargo test --locked --offline -p xtask --bin xtask` inside `run_mutant.py`'s git-archive fair copy, which contains no `.git` directory. All four exited 101 solely because `node_retirement::tests::git_revision_exists_requires_commit_objects` runs `git rev-parse HEAD^{tree}` (exit 128), while all 82 other unit tests (including all `release_crates::tests` and `publish::tests`) passed.
- **Correction**: Treated those four `FAILED` runner outcomes as setup artifacts (not KILLED), preserved their original outputs unaltered under `moriarty/mutants/`, and re-ran all six oracle probes in `moriarty/probes/run-oracle-probes-clean.py` (outputs under `moriarty/mutants-v2/`, identical patch SHA-256s) with `-- --skip node_retirement::tests::git_revision_exists_requires_commit_objects`. Every re-run exited 0 with `82 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out`, confirming survival (`M-A-3`).

---

## Limits and untried vectors

- **Full `cargo xtask preflight` and `legacy-preflight`**: Not executed in this Moriarty pass (focused on delta `xtask`, packaging, `packaged-tests`, mirrors, YAML/actionlint, and mutants).
- **Live crates.io registry checks and publication**: Out of scope by case header; offline `cargo publish --dry-run` was `BLOCKED` (`M-A-8`), and live `crates.io` existence of `wesley-cli-canon` / `wesley-bin` (referenced in `RELEASE.md#L68`) was not re-queried over the network in Round 3.
- **Cross-platform and MSRV builds**: Linux/Windows CI and Rust 1.88/1.85 MSRV builds were not executed locally on this macOS Rust 1.100.1 host.
- **External Continuum CLI**: Not installed or executed; `.continuum/release.yml` was verified by YAML parsing and structural/order inspection only.
- **Stateful polling/retry review**: `references/stateful-code-review.md` was omitted from the role packet (recorded above as a setup limitation); `wait_for_crate_version_async` and the workflow visibility retry loop were not evaluated against that matrix.
