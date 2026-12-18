# Fresh Blind Code Pass (Combined Holmes + Moriarty)

- **Case ID:** `wesley-pr1114-r3-blind`
- **Phase:** Fresh blind code pass (combined Holmes + Moriarty, `plain: true`)
- **Timestamp:** `2026-12-18T05:07:03Z`
- **Target:** GitHub PR `flyingrobots/wesley#1114` (`release: add wesley-cli-canon to the published crate set`)
- **Sealed basis:**
  - Repository: `flyingrobots/wesley`
  - Base / merge-base: `182d671518c43c57ae33b53f9e1dbdbe3c8e921e`
  - Head: `719c2893c00169b5b4dc242bb093c55391ed456f`
  - Dirty/untracked inputs: `NONE` (verified clean detached worktree before and after all checks)
- **Separation:** Fresh subagent with zero exposure to prior review rounds, prior findings, or sibling testimony. Only the two role packets, the PR body snapshot, the PR diff, and the pinned worktree were inspected.
- **Note on scope and role boundary:** This document returns combined Holmes (`BP-C-n`, `BP-F-n`) and Moriarty (`BP-A-n`, `BP-F-n`) testimony only. It does not issue an Agency decision, Repair Menu, probe-graduation decision, or self-appointed decision check.

---

## 1. Execution, Isolation, and Reading Basis

### Execution and isolation controls

- **Host / toolchain:** Local macOS host, `rustc 1.100.1 (2026-11-25)`, `cargo 1.100.1 (2026-11-05)`, `actionlint` available, `python3 3.9.6`.
- **Network policy:** Unsandboxed local host; offline Cargo runs explicitly set `--offline` and/or `CARGO_NET_OFFLINE=true`. No crates.io uploads, git mutations, or GitHub writes were performed.
- **Filesystem isolation:** The subject worktree `$TMPDIR/…` was never modified (`git status --short` empty before and after). All build artifacts were redirected via `CARGO_TARGET_DIR=$TMPDIR/…`. All mutation probes (`BP-A-2`, `BP-A-3`) ran against clean `git archive 719c2893c00169b5b4dc242bb093c55391ed456f` exports under `$TMPDIR/…`.
- **Weakness / limit:** Scratch directories and `CARGO_TARGET_DIR` provide filesystem separation from the subject worktree, not OS-level sandboxing. External live crates.io lookup/publish, version bumping/tagging, and the external Continuum CLI are excluded by case scope.

### Sources inspected

- Role packets:
  - `$TMPDIR/…`
  - `$TMPDIR/…`
- Case artifacts:
  - `$TMPDIR/…` (6,416 bytes, SHA-256 `1b4680ebd619a8a033cae6961f66bfe693fa62e206162578a2e9dfbfe66ee9dc`)
  - `$TMPDIR/…` (23,050 bytes, SHA-256 `5c6e3519671601f0bbe0fcf5d1342313bc7190e8846ebdd3c7d041f4fef80cf8`)
- Changed files at `719c2893c00169b5b4dc242bb093c55391ed456f`:
  - `repo:.continuum/release.yml@86b010a9d36365714b2ea21b58a0eeb96bc8c1f1`
  - `repo:.github/workflows/release-crates.yml@ab9925f0b5aad494b95b0ba5bad46a2fe96150cb`
  - `repo:CHANGELOG.md@f170cf38e09509769e2d62348ce625b173a2c46d`
  - `repo:RELEASE.md@cfcb863be4bb8ea76eb9c50357ecd0abec34eb31`
  - `repo:crates/wesley-cli-canon/Cargo.toml@7ba998d930660ef043c7e7d000d684131fe28b3e`
  - `repo:docs/README.md@d26cc6b20ec48809fd8c5cd17761276fee6d0d4e`
  - `repo:docs/architecture.md@bb5678917d508640aebe4200828f4112ea5d3787`
  - `repo:xtask/src/package_archives.rs@52abae4e22fa6cde8488c6c497a3ed2e92c22a57`
  - `repo:xtask/src/publish.rs@a47ba98cc870caa5d19cd51bda79100b426e517d`
  - `repo:xtask/src/release_crates.rs@c45a642c39ed3fb9848b12362ee9f9e5f8b66f4b`
  - `repo:xtask/src/release_crates/tests.rs@e200e92f1adb68d79e20917d64985ee1d933bac2`
- Repository standards, callers, sibling manifests, and workflows at `719c2893c00169b5b4dc242bb093c55391ed456f`:
  - `Agents.md`, `docs/rust-standard.md`, `docs/testing-standard.md`, `docs/ci.md`, `README.md`
  - `Cargo.toml` (`6a1e714c3972a345a02d67ada3ab4a3a8fd0dbc`), `package.json` (`6492bb70e79c15fde11f6e7eca0f19330705b397`), and all workspace member `Cargo.toml` files (`wesley-ir`, `wesley-cli-canon`, `wesley-core`, `wesley-emit-codec`, `wesley-emit-rust`, `wesley-emit-typescript`, `wesley-bin`, `wesley-wasm`, `xtask`)
  - `crates/wesley-cli-canon/README.md` (`15da0c441cbe3270348721d5f8a8f988cdc8d288`)
  - `xtask/src/{main.rs,preflight.rs,release_guard.rs,release_manifests.rs,release_manifests/tests.rs,release_files.rs,package_readme.rs,packaged_tests.rs,autotag.rs,docs_check.rs}`
  - `.github/workflows/{release-autotag.yml,rust-native.yml}`

### Independent baseline checks executed (all exited 0 unless noted)

Artifacts preserved under `$TMPDIR/…` and `$TMPDIR/…`:

| Check | Command | Exit | Key observed output |
| --- | --- | --- | --- |
| Formatting | `cargo fmt --all --check` | `0` | Clean |
| `xtask` test suite | `cargo test --locked -p xtask` | `0` | 83 unit tests (including all 5 `release_crates::tests`), 1 `bench_ir`, 4 `packaged_tests`, 5 `rust_file_limits` integration tests passed |
| `xtask` Clippy | `cargo clippy --locked -p xtask --all-targets -- -D warnings` | `0` | Zero warnings |
| `wesley-cli-canon` tests/lint/doc | `cargo test --locked -p wesley-cli-canon`, `cargo clippy --locked -p wesley-cli-canon --all-targets -- -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps -p wesley-cli-canon` | `0` | 12 validation + 4 vector + 1 repository-schema + 1 doctest passed; zero Clippy/rustdoc warnings |
| File limits | `cargo xtask rust-file-limits` | `0` | All files within limits |
| Docs check | `cargo xtask docs-check` | `0` | Relative links, packaged README links (all 7 crates), forbidden literals, and node retirement ledger passed |
| Packaged tests | `cargo xtask packaged-tests` | `0` | `packaged wesley-cli-canon-0.4.0-alpha.2: 17 tests passed from the unpacked archive` (12 validation + 4 vector + 1 doctest) |
| Package file sets | `cargo xtask package-crates --version 0.4.0-alpha.2` | `0` | Verified manifest versions, sibling pins, and `cargo package --list` for all 7 crates including `wesley-cli-canon` |
| Multi-crate package verify | `cargo package -p wesley-ir -p wesley-cli-canon -p wesley-core --allow-dirty --locked --offline` | `0` | Packaged and compiled all 3 crates in one command; verified `wesley-core` against `wesley-ir` in `tmp-registry` |
| Release artifacts (offline) | `CARGO_NET_OFFLINE=true cargo xtask release-artifacts` | `0` | Built `--release --bin wesley`, ran `--help`, and executed `VERIFIED_PACKAGE_ARGS` successfully |
| Workflow lint | `actionlint -shellcheck= -pyflakes= .github/workflows/release-crates.yml` | `0` | Zero diagnostics |
| Publish authority guard | `cargo xtask publish-crates --version 0.4.0-alpha.2 --execute` | `1` (expected) | Refused outside GitHub Actions / non-tag ref / missing `--tag` before any publish step |

Note: `cargo publish --dry-run --allow-dirty --offline --locked -p wesley-cli-canon` exited `101` with `attempting to make an HTTP request, but --offline was specified`, which is expected Cargo behavior when `--offline` is forced for `cargo publish`.

---

## 2. Claims Assessment (`BP-C-n`)

### `BP-C-1`
- **Proposition:** `wesley-cli-canon` is added to `PUBLISH_CRATES` after `wesley-ir` at path `crates/wesley-cli-canon` with empty dependencies, bringing the published set to all seven publishable workspace crates.
- **Asserting source:** PR body (`pr-1114-body.md#L12`, `#L26`); `xtask/src/release_crates.rs`.
- **Assessment:** `SUPPORTED`
- **Basis:** `SOURCE`, `EXECUTED` (`BP-A-1`, `cargo test --locked -p xtask`)
- **Evidence:** `repo:xtask/src/release_crates.rs#L21-L57@c45a642c39ed3fb9848b12362ee9f9e5f8b66f4b`; `repo:Cargo.toml#L1-L12@6a1e714c3972a345a02d67ada3ab4a3a8fd0dbc`; `BP-A-1` output (`workspace_publishable_count: 7`, `xtask_matches_workspace_set: true`, non-publishable members `wesley-wasm` and `xtask` both set `publish = false`).
- **Reasoning:** `cargo metadata --no-deps --locked` confirms the workspace has exactly 7 publishable crates and 2 non-publishable crates, and `PUBLISH_CRATES` matches that set with `wesley-cli-canon` at index 1 (after `wesley-ir`), `path = "crates/wesley-cli-canon"`, `dependencies = &[]`.
- **Limits:** Applies to head `719c2893c00169b5b4dc242bb093c55391ed456f`.

### `BP-C-2`
- **Proposition:** All eight release-set mirrors (`xtask/src/release_crates.rs`, `.github/workflows/release-crates.yml`, `.continuum/release.yml`, `RELEASE.md`, `docs/README.md`, `docs/architecture.md`, `crates/wesley-cli-canon/Cargo.toml`, and `CHANGELOG.md`) consistently include `wesley-cli-canon` and agree on the seven-crate set and order where ordered.
- **Asserting source:** PR body (`pr-1114-body.md#L22-L34`); acceptance criterion 1.
- **Assessment:** `SUPPORTED`
- **Basis:** `SOURCE`, `EXECUTED` (`BP-A-1`, `cargo xtask docs-check`, `actionlint`)
- **Evidence:**
  - `repo:xtask/src/release_crates.rs#L21-L57@c45a642c39ed3fb9848b12362ee9f9e5f8b66f4b`
  - `repo:.github/workflows/release-crates.yml#L226-L231@ab9925f0b5aad494b95b0ba5bad46a2fe96150cb`
  - `repo:.continuum/release.yml#L18-L65@86b010a9d36365714b2ea21b58a0eeb96bc8c1f1` and `#L105-L115`
  - `repo:RELEASE.md#L9@cfcb863be4bb8ea76eb9c50357ecd0abec34eb31`, `#L39`, `#L66-L68`, `#L85`, `#L94`
  - `repo:docs/README.md#L18@d26cc6b20ec48809fd8c5cd17761276fee6d0d4e`
  - `repo:docs/architecture.md#L3@bb5678917d508640aebe4200828f4112ea5d3787`, `#L34-L42`
  - `repo:crates/wesley-cli-canon/Cargo.toml#L1-L15@7ba998d930660ef043c7e7d000d684131fe28b3e`
  - `repo:CHANGELOG.md#L17@f170cf38e09509769e2d62348ce625b173a2c46d`
  - `BP-A-1` output (`bp_a1_mirrors.out.json`).
- **Reasoning:** Every ordered list matches `["wesley-ir", "wesley-cli-canon", "wesley-core", "wesley-emit-codec", "wesley-emit-rust", "wesley-emit-typescript", "wesley-bin"]` element-for-element. `.continuum/release.yml` keeps `crates/wesley-core/Cargo.toml` first in `version_sources` (matching `AUTOTAG_VERSION_SOURCE` in `repo:xtask/src/autotag.rs#L114@d03f2c0f51b8949806d46d34eab4bf90f8ebc858`), includes all 7 published crates plus `package.json` (`published: false`), and sets `verify: cargo info {package}@{version} --registry crates-io`. `crates/wesley-cli-canon/Cargo.toml` sets `documentation = "https://docs.rs/wesley-cli-canon"` and leaves version at `"0.4.0-alpha.2"` matching all 6 siblings and `package.json`. Root `README.md#L57-L66` intentionally remains at six crates because it describes the already-published `0.4.0-alpha.2` prerelease.
- **Limits:** `docs/architecture.md` omits a `### wesley-cli-canon` prose subsection below Table 1 (recorded as `BP-F-3`, `INFORMATIONAL`). External Continuum CLI schema validation was not run (excluded by scope).

### `BP-C-3`
- **Proposition:** Every crate in `PUBLISH_CRATES` publishes after all of its real manifest workspace dependencies, and `PUBLISH_CRATES` declared dependencies match the workspace dependencies in every crate's `Cargo.toml`.
- **Asserting source:** PR body (`pr-1114-body.md#L22`, `#L49-L50`); acceptance criterion 2.
- **Assessment:** `SUPPORTED`
- **Basis:** `SOURCE`, `EXECUTED` (`BP-A-1`, `cargo test --locked -p xtask`)
- **Evidence:** `BP-A-1` used `cargo metadata --format-version 1 --no-deps --locked` across all 7 publishable crates (`topo_errors: []`, `dep_mismatches: []`, `pin_issues: []`); `xtask/src/release_crates/tests.rs` passed `declared_dependencies_match_the_manifests` and `every_crate_is_published_after_its_manifest_dependencies`.
- **Reasoning:** For the actual manifests at `719c2893c00169b5b4dc242bb093c55391ed456f`, the workspace dependency DAG has exact edges `wesley-core -> wesley-ir`, `wesley-emit-codec -> wesley-core`, `wesley-emit-rust -> {wesley-core, wesley-emit-codec}`, `wesley-emit-typescript -> {wesley-core, wesley-emit-codec}`, `wesley-bin -> {wesley-core, wesley-emit-rust, wesley-emit-typescript}`, and zero workspace deps for `wesley-ir` and `wesley-cli-canon`. `PUBLISH_CRATES` is a valid topological order and every sibling pin is `=0.4.0-alpha.2`.
- **Limits:** While true of the current manifests, the new test helper `manifest_workspace_dependencies` in `xtask/src/release_crates/tests.rs` misses `[target.<spec>.*]` and renamed `package = "..."` workspace dependencies (see `BP-C-6`, `BP-A-2`, `BP-F-1`).

### `BP-C-4`
- **Proposition:** `VERIFIED_PACKAGE_ARGS` packages and verifies `wesley-ir`, `wesley-cli-canon`, and `wesley-core` in a single `cargo package` command (covering every dependency-free crate and verifying `wesley-core` against packaged `wesley-ir` via Cargo's temporary registry), and `cargo xtask release-artifacts` executes that command successfully.
- **Asserting source:** PR body (`pr-1114-body.md#L26`, `#L30`); `RELEASE.md#L39`; acceptance criterion 2.
- **Assessment:** `SUPPORTED`
- **Basis:** `SOURCE`, `EXECUTED` (`verified_package`, `BP-A-4a`)
- **Evidence:** `repo:xtask/src/release_crates.rs#L4-L13@c45a642c39ed3fb9848b12362ee9f9e5f8b66f4b`; `repo:xtask/src/package_archives.rs#L7-L21@52abae4e22fa6cde8488c6c497a3ed2e92c22a57`; `verified_package.stderr` (exited `0`, printed `Unpacking wesley-ir v0.4.0-alpha.2 (registry .../target/package/tmp-registry)` and verified `wesley-cli-canon`, `wesley-ir`, and `wesley-core`); `BP-A-4a` (`CARGO_NET_OFFLINE=true cargo xtask release-artifacts`, exited `0`).
- **Reasoning:** Both standalone `cargo package` and `cargo xtask release-artifacts` build and verify all three archives offline from the pinned checkout. Cargo emits an expected warning that excluded `tests/repository_schema.rs` is ignored during packaging (documented in `docs/ci.md#L97`).
- **Limits:** Verified offline against the local dependency cache; live crates.io upload is excluded.

### `BP-C-5`
- **Proposition:** Pre-upload verification runs before any crate upload and aborts publication with zero crates published if verification fails, both in `execute_publish_sequence(PreUploadChecks::Run, ...)` and in the GitHub Actions release workflow.
- **Asserting source:** PR body (`pr-1114-body.md#L22`, `#L27`, `#L42`, `#L51-L52`); acceptance criterion 2.
- **Assessment:** `SUPPORTED`
- **Basis:** `SOURCE`, `EXECUTED` (`cargo test --locked -p xtask`, `BP-A-3`)
- **Evidence:**
  - `repo:xtask/src/publish.rs#L33-L63@a47ba98cc870caa5d19cd51bda79100b426e517d` and `#L78-L94`
  - `repo:.github/workflows/release-crates.yml#L98-L106@ab9925f0b5aad494b95b0ba5bad46a2fe96150cb` and `#L220`
  - `BP-A-3` controls `ctrl_publish_before_verify` and `ctrl_swallow_verify_err` both failed `release_crates::tests`.
- **Reasoning:** When `publish-crates --execute` runs without `--skip-checks`, `pre_upload_checks` is `PreUploadChecks::Run`, so `execute_publish_sequence` evaluates `verify()?` (running `release_guard` when tagged and `run_release_artifact_check()`) before entering `for publish_crate in PUBLISH_CRATES`; any `Err` returns immediately before the loop starts. When `.github/workflows/release-crates.yml` passes `--skip-checks` in `publish-crates`, the job requires `needs: release-gauntlet`, which runs `release-guard`, `cargo test`, `cargo xtask release-artifacts`, and `cargo xtask package-crates` before `publish-crates` can start.
- **Limits:** The unit tests do not cover the `options.skip_checks -> PreUploadChecks` wiring or `run_release_artifact_check()` closure inside `run_publish_crates` itself, nor `--no-verify` inside `VERIFIED_PACKAGE_ARGS` (see `BP-C-7`, `BP-A-3`, `BP-F-2`).

### `BP-C-6`
- **Proposition:** `manifest_workspace_dependencies` in `xtask/src/release_crates/tests.rs` checks "Workspace dependencies named in the crate's real manifest, in all dependency tables."
- **Asserting source:** `repo:xtask/src/release_crates/tests.rs#L13@e200e92f1adb68d79e20917d64985ee1d933bac2`; PR body (`pr-1114-body.md#L49`).
- **Assessment:** `REFUTED`
- **Basis:** `SOURCE`, `EXECUTED` (`BP-A-2`)
- **Evidence:** `repo:xtask/src/release_crates/tests.rs#L13-L33@e200e92f1adb68d79e20917d64985ee1d933bac2` vs `repo:xtask/src/release_manifests.rs#L127-L163@6a0afcab6c63d572fb4e38da0cab1e171948d755`; `BP-A-2` (`mut_target_dep` exit 0, `mut_renamed_dep` exit 0, `mut_aliased_external` exit 101).
- **Reasoning:** The helper reads only top-level `["dependencies", "build-dependencies", "dev-dependencies"]` table keys, omitting `[target.<spec>.*]` dependency tables and failing to resolve `package = "..."` renames. On mutated fair copies, both a target-specific workspace dependency and a renamed workspace dependency that inverted publish order passed all 5 `release_crates::tests`, while an external `serde` dependency aliased as `wesley-cli-canon` caused false-positive failures.
- **Limits:** Does not affect correctness on the current 7 manifests at `719c2893c00169b5b4dc242bb093c55391ed456f`, none of which use target-specific or renamed workspace dependencies (`BP-A-1`). Recorded as `BP-F-1`.

### `BP-C-7`
- **Proposition:** The extracted helpers and unit tests in `xtask/src/release_crates/tests.rs` exercise the real pre-upload verification and publish-sequence control flow without live `cargo` uploads.
- **Asserting source:** PR body (`pr-1114-body.md#L27`, `#L51-L52`).
- **Assessment:** `SUPPORTED` (with explicit boundary limit)
- **Basis:** `SOURCE`, `EXECUTED` (`BP-A-3`)
- **Evidence:** `repo:xtask/src/release_crates/tests.rs#L69-L151@e200e92f1adb68d79e20917d64985ee1d933bac2`; `BP-A-3` (`ctrl_drop_cli_canon_from_vpa`, `ctrl_publish_before_verify`, `ctrl_swallow_verify_err` all killed; `mut_vpa_add_no_verify`, `mut_invert_skip_checks`, `mut_drop_artifact_check_in_run_publish_crates` all survived).
- **Reasoning:** The tests genuinely execute `execute_publish_sequence` and `run_release_artifact_check_with` (not mocks of those functions) and catch dropped zero-dep crates in `VERIFIED_PACKAGE_ARGS`, reordered publish-before-verify, and swallowed verification errors. They do not exercise the `run_publish_crates` glue (`options.skip_checks` mapping and closure calling `run_release_artifact_check()`) or reject `--no-verify` in `VERIFIED_PACKAGE_ARGS`.
- **Limits:** Boundary gap recorded as `BP-F-2`.

### `BP-C-8`
- **Proposition:** All new and changed code complies with `Agents.md`, `docs/rust-standard.md`, and `docs/testing-standard.md`, and no file over a `docs/rust-standard.md` limit grew.
- **Asserting source:** PR body (`pr-1114-body.md#L79`, `#L80`); acceptance criterion 3.
- **Assessment:** `SUPPORTED` (with minor test-standard caveats noted in `BP-F-1`, `BP-F-2`)
- **Basis:** `SOURCE`, `EXECUTED` (`fmt`, `xtask_clippy`, `xtask_test`, `rust_file_limits`, `BP-A-5`)
- **Evidence:**
  - `cargo fmt --all --check`, `cargo clippy --locked -p xtask --all-targets -- -D warnings`, `cargo xtask rust-file-limits` all exited `0`.
  - Nonblank/non-comment line counts (`BP-A-5`): `release_crates.rs` (~54), `release_crates/tests.rs` (~142), `package_archives.rs` (~69), `publish.rs` (~333; below the 500 absolute maximum, inside the 300–500 review band).
  - `execute_publish_sequence` uses `PreUploadChecks::{Run, Skip}` instead of a boolean parameter (`docs/rust-standard.md` §6.2, §8.4).
  - No `unwrap`, `expect`, `panic!`, `as`, or unchecked indexing in any new/changed production lines (`docs/rust-standard.md` §9.1, §10.2, §10.3).
  - `tests.rs` checks real TOML manifests and executes `xtask` functions; no test searches Markdown, workflow YAML, or Rust source text (`Agents.md`, `docs/testing-standard.md` Rule 1/18).
  - PR declares `Behavior change`, names `Refs flyingrobots/wesley#1112` with remaining work, updates docs and `CHANGELOG.md`, and records red/mutant calibration.
- **Limits:** `run_publish_crates` retains a pre-existing `pub(super)` boolean parameter `allow_dependency_skips: bool` (untouched signature). Universal loops in `release_crates/tests.rs` do not explicitly assert a nonzero witness count (though `published_set_includes_the_standalone_cli_canon_crate` ensures at least one zero-dependency crate exists), and `manifest_workspace_dependencies` has nesting depth 4 in a test helper. Full `cargo xtask preflight` and `cargo xtask legacy-preflight` were not run in this focused pass (see Coverage Limits).

### `BP-C-9`
- **Proposition:** `RELEASE.md` line 68 accurately states that the next release creates `wesley-cli-canon` and `wesley-bin` on crates.io and updates the other five crates.
- **Asserting source:** `repo:RELEASE.md#L68@cfcb863be4bb8ea76eb9c50357ecd0abec34eb31`; PR body (`pr-1114-body.md#L30`).
- **Assessment:** `SUPPORTED` (from repository evidence; live crates.io not queried)
- **Basis:** `SOURCE`
- **Evidence:** `repo:README.md#L57-L66` documents that `v0.4.0-alpha.2` published `wesley-ir`, `wesley-core`, `wesley-emit-codec`, `wesley-emit-rust`, `wesley-emit-typescript`, and `wesley-cli` (subsequently renamed to `wesley-bin` on `main`, `CHANGELOG.md#L44`), while `wesley-cli-canon` is newly added to the release set in this PR.
- **Limits:** Live crates.io registry state was not queried (excluded by scope); statement relies on repository release history.

---

## 3. Adversarial Probes (`BP-A-n`)

### `BP-A-1` — Independent Mirror, Manifest, and Dependency Topology Cross-Check
- **Hypothesis:** One or more of the 8 release mirrors, workspace publishable members, sibling exact pins, `documentation` URLs, or dependency-order invariants disagrees with `PUBLISH_CRATES` at `719c2893c00169b5b4dc242bb093c55391ed456f`.
- **Attacked contract:** Acceptance criteria 1 and 2 (mirror consistency, exact version pins, topological publish order, zero-dependency verification).
- **Method / setup / inputs / oracle / control:**
  - Script: `$TMPDIR/…`
  - Command: `python3 $TMPDIR/…` in `$TMPDIR/…`
  - Oracle: Independent ground truth from `cargo metadata --format-version 1 --no-deps --locked` (which resolves Cargo's full dependency graph including `[target.*]` and renamed packages) compared against regex-parsed mirrors in `release_crates.rs`, `release-crates.yml`, `.continuum/release.yml`, `RELEASE.md`, `docs/architecture.md`, `docs/README.md`, and `package.json`.
  - Note: First run failed setup (`ModuleNotFoundError: No module named 'tomllib'` on Python 3.9.6); rewritten to use `cargo metadata` JSON directly (stricter oracle).
- **Outcome:** `NOT_REPRODUCED` (no mirror, pin, metadata, or topology discrepancy found; noted `docs/architecture.md` has no `### wesley-cli-canon` subsection -> `BP-F-3`).
- **Finding IDs:** `BP-F-3` (`INFORMATIONAL`)
- **Artifacts:** `$TMPDIR/…`, `$TMPDIR/…`
- **Limits:** Checks static workspace state at `719c2893c00169b5b4dc242bb093c55391ed456f`; does not invoke external Continuum CLI or live crates.io.

### `BP-A-2` — Manifest Dependency Parser Mutation Probe (`[target.*]` and Renamed Dependencies)
- **Hypothesis:** `manifest_workspace_dependencies` in `xtask/src/release_crates/tests.rs` fails to detect `[target.<spec>.*]` workspace dependencies and `package = "..."` renamed workspace dependencies, and misclassifies aliased external dependencies that reuse a sibling crate's name.
- **Attacked contract:** `declared_dependencies_match_the_manifests` and `every_crate_is_published_after_its_manifest_dependencies` (`xtask/src/release_crates/tests.rs#L13-L64`).
- **Method / setup / inputs / oracle / control:**
  - Exported fair copy via `git archive 719c2893c00169b5b4dc242bb093c55391ed456f` to `$TMPDIR/…`, with `CARGO_TARGET_DIR=$TMPDIR/…` and `CARGO_NET_OFFLINE=true`.
  - Command per case: `cargo test --offline -p xtask --bin xtask release_crates::tests`.
  - Note on corrected setup (`probe-a2` -> `probe-a2-v2`): Initial run used `--lib` (failed setup: `xtask` is a bin crate) and added `wesley-emit-rust` to `wesley-ir` (failed setup: Cargo dependency cycle). Both setup failures were discarded and corrected in `probe-a2-v2` using `--bin xtask` and acyclic `wesley-ir -> wesley-cli-canon` (where `wesley-ir` is at index 0 and `wesley-cli-canon` is at index 1 in `PUBLISH_CRATES`, creating a valid Cargo DAG with a real publish-order inversion).
  - Cases & observed results:
    1. `baseline`: exit `0` (5 passed, 0 failed).
    2. `ctrl_drop_ir_edge` (known-bad control: drop `"wesley-ir"` from `wesley-core.dependencies` in `release_crates.rs`): exit `101`, `declared_dependencies_match_the_manifests` FAILED (proves harness compiles and runs the mutated tree).
    3. `mut_target_dep` (append `[target.'cfg(unix)'.dependencies]\nwesley-cli-canon = { path = "../wesley-cli-canon", version = "=0.4.0-alpha.2" }` to `crates/wesley-ir/Cargo.toml`): **exit `0`** (5 passed, 0 failed — missed both undeclared dep and ordering inversion).
    4. `mut_renamed_dep` (add `canon = { package = "wesley-cli-canon", path = "../wesley-cli-canon", version = "=0.4.0-alpha.2" }` under `[dependencies]` in `crates/wesley-ir/Cargo.toml`): **exit `0`** (5 passed, 0 failed — missed both undeclared dep and ordering inversion).
    5. `mut_aliased_external` (add `wesley-cli-canon = { package = "serde", version = "1.0" }` under `[dependencies]` in `crates/wesley-ir/Cargo.toml`): **exit `101`** (both `declared_dependencies_match_the_manifests` and `every_crate_is_published_after_its_manifest_dependencies` FAILED falsely on an external crate).
- **Outcome:** `CONFIRMED_FINDING`
- **Finding IDs:** `BP-F-1`
- **Artifacts:** `$TMPDIR/…`
- **Limits:** Synthetic mutations; no current crate in the repository triggers this bug today.

### `BP-A-3` — Pre-Upload Verification & Publish-Sequence Mutation Probe
- **Hypothesis:** `xtask` unit tests catch direct regressions in `VERIFIED_PACKAGE_ARGS` crate membership and `execute_publish_sequence` ordering/error propagation, but do not catch `--no-verify` in `VERIFIED_PACKAGE_ARGS` or broken `run_publish_crates` wiring (`options.skip_checks` inversion or dropped `run_release_artifact_check()`).
- **Attacked contract:** Acceptance criterion 2 (`every_crate_without_dependencies_is_verified_before_any_upload`, `pre_upload_verification_failure_prevents_any_publication`, `xtask/src/publish.rs#L33-L94`).
- **Method / setup / inputs / oracle / control:**
  - Exported fair copy via `git archive 719c2893c00169b5b4dc242bb093c55391ed456f` to `$TMPDIR/…`, `CARGO_TARGET_DIR=$TMPDIR/…`, `CARGO_NET_OFFLINE=true`.
  - Command per case: `cargo test --offline --locked -p xtask --bin xtask`. (Note: in a `git archive` tree without `.git`, the unrelated test `node_retirement::tests::git_revision_exists_requires_commit_objects` always fails; evaluation inspects the exact failing test names across the other 82 tests, including all 5 `release_crates::tests` and both `publish::tests`.)
  - Cases & observed results (excluding the unrelated `.git`-dependent test):
    1. `ctrl_drop_cli_canon_from_vpa`: KILLED by `release_crates::tests::every_crate_without_dependencies_is_verified_before_any_upload`.
    2. `ctrl_publish_before_verify`: KILLED by `every_crate_without_dependencies_is_verified_before_any_upload` AND `pre_upload_verification_failure_prevents_any_publication`.
    3. `ctrl_swallow_verify_err`: KILLED by `pre_upload_verification_failure_prevents_any_publication`.
    4. `mut_vpa_add_no_verify` (append `"--no-verify"` to `VERIFIED_PACKAGE_ARGS`): **SURVIVED** (82/82 non-git tests passed).
    5. `mut_invert_skip_checks` (swap `PreUploadChecks::Skip` and `PreUploadChecks::Run` in `run_publish_crates`): **SURVIVED** (82/82 non-git tests passed).
    6. `mut_drop_artifact_check_in_run_publish_crates` (replace `run_release_artifact_check()` with `Ok(())` in `run_publish_crates`): **SURVIVED** (82/82 non-git tests passed; would trigger unused-import warning under Clippy if `run_release_artifact_check` becomes unused).
- **Outcome:** `CONFIRMED_FINDING`
- **Finding IDs:** `BP-F-2`
- **Artifacts:** `$TMPDIR/…`
- **Limits:** Synthetic mutations; production code at `719c2893c00169b5b4dc242bb093c55391ed456f` is wired correctly.

### `BP-A-4` — End-to-End Offline `release-artifacts` and Publish Authority Guard Execution
- **Hypothesis:** `cargo xtask release-artifacts` fails when packaging `wesley-cli-canon` alongside `wesley-ir` and `wesley-core`, or `cargo xtask publish-crates --execute` attempts to run pre-upload/publish actions outside GitHub Actions.
- **Attacked contract:** `xtask/src/package_archives.rs::run_release_artifact_check`, `xtask/src/publish.rs::run_publish_crates`.
- **Method / setup / inputs / oracle / control:**
  - `BP-A-4a`: `CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=$TMPDIR/… cargo xtask release-artifacts` in `$TMPDIR/…`.
  - `BP-A-4b`: `CARGO_NET_OFFLINE=true CARGO_TARGET_DIR=$TMPDIR/… cargo xtask publish-crates --version 0.4.0-alpha.2 --execute` in `$TMPDIR/…`.
- **Outcome:** `NOT_REPRODUCED` (both safeguards held).
  - `BP-A-4a`: exit `0`; built release `wesley`, ran `--help`, packaged and verified `wesley-cli-canon`, `wesley-ir`, and `wesley-core` in one `cargo package` invocation.
  - `BP-A-4b`: exit `1`; failed immediately in `release authority` with all three expected refusal reasons (`GITHUB_ACTIONS`, `GITHUB_REF_TYPE`, `--tag`).
- **Finding IDs:** None.
- **Artifacts:** `$TMPDIR/…`
- **Limits:** Does not execute real `cargo publish` against crates.io.

---

## 4. Findings (`BP-F-n`)

### `BP-F-1` — `manifest_workspace_dependencies` misses `[target.<spec>.*]` and renamed (`package = "..."`) dependencies, and misclassifies aliased external crates
- **Related claims / contracts:** `BP-C-3`, `BP-C-6`; `xtask/src/release_crates/tests.rs` vs `xtask/src/release_manifests.rs`.
- **Status:** `CONFIRMED`
- **Basis:** `SOURCE`, `EXECUTED` (`BP-A-2`)
- **Evidence:**
  - `repo:xtask/src/release_crates/tests.rs#L13-L33@e200e92f1adb68d79e20917d64985ee1d933bac2` iterates only top-level `["dependencies", "build-dependencies", "dev-dependencies"]` and matches `dependencies.keys()`.
  - Compare `repo:xtask/src/release_manifests.rs#L127-L163@6a0afcab6c63d572fb4e38da0cab1e171948d755`, which walks `[target.<spec>.*]` tables via `dependency_tables()` and resolves `dependency.get("package").and_then(toml::Value::as_str).unwrap_or(dependency_name)`.
  - `BP-A-2` confirmed false negatives on `mut_target_dep` and `mut_renamed_dep` (exit `0`) and a false positive on `mut_aliased_external` (exit `101`).
- **Impact:** Trigger: a future PR adds a `[target.<spec>.*]` or renamed workspace dependency (or aliases an external crate to a sibling name) in a published crate's `Cargo.toml` → Affected audience/state: contributor / `xtask` unit test suite and `PUBLISH_CRATES` → Consequence: `declared_dependencies_match_the_manifests` and `every_crate_is_published_after_its_manifest_dependencies` silently pass on an out-of-order or undeclared workspace dependency (or fail falsely on an aliased external crate). Not triggered by any manifest at `719c2893c00169b5b4dc242bb093c55391ed456f` (`BP-A-1`).
- **Severity / rationale:** `LOW` — bounded regression-guard blind spot in a new unit test helper; no current workspace crate has target-specific or renamed workspace dependencies, and `cargo publish` itself enforces dependency existence on crates.io if a real inversion reached publish time.
- **Prevalence:** 0 of 7 current published crates affected today (`BP-A-1`).
- **Origin:** `INTRODUCED`
- **Intentionality:** `NO` (doc comment at line 13 states "in all dependency tables").
- **Disclosure:** `UNDISCLOSED` to contributors and maintainers.
- **Disposition:** `FOLLOW_UP` (does not violate any acceptance criterion for head `719c2893c00169b5b4dc242bb093c55391ed456f`; reusing `release_manifests::dependency_tables` + `package` alias resolution would close the gap cleanly).
- **Decision relevance:** Does not prevent scoped merge for #1112; current manifests and `PUBLISH_CRATES` order are independently verified via `cargo metadata` (`BP-A-1`).
- **Next check:** If repaired, extract or share `dependency_tables` and package-name resolution from `xtask/src/release_manifests.rs` and add unit tests with synthetic manifest fixtures covering `[target.*]`, `package = "..."` renames, and aliased external crates.

### `BP-F-2` — Pre-upload verification tests do not cover `run_publish_crates` wiring (`options.skip_checks`, `run_release_artifact_check()`) or disabling flags in `VERIFIED_PACKAGE_ARGS`
- **Related claims / contracts:** `BP-C-5`, `BP-C-7`; `xtask/src/publish.rs`, `xtask/src/release_crates/tests.rs`.
- **Status:** `CONFIRMED`
- **Basis:** `SOURCE`, `EXECUTED` (`BP-A-3`)
- **Evidence:**
  - `repo:xtask/src/release_crates/tests.rs#L69-L151@e200e92f1adb68d79e20917d64985ee1d933bac2` calls `execute_publish_sequence(PreUploadChecks::Run, || run_release_artifact_check_with(...), ...)` directly and checks only `args.first() == Some("package")` and `-p <crate>` pairs.
  - `repo:xtask/src/publish.rs#L33-L46@a47ba98cc870caa5d19cd51bda79100b426e517d` maps `options.skip_checks` to `PreUploadChecks` and constructs the production verify closure.
  - `BP-A-3` confirmed `mut_vpa_add_no_verify`, `mut_invert_skip_checks`, and `mut_drop_artifact_check_in_run_publish_crates` all pass all 82 non-git `xtask` unit tests.
- **Impact:** Trigger: a future edit adds `--no-verify` / `--list` to `VERIFIED_PACKAGE_ARGS`, inverts `options.skip_checks`, or drops `run_release_artifact_check()` from `run_publish_crates` → Affected audience/state: contributor / release operator → Consequence: `cargo test -p xtask` stays green even though pre-upload verification is weakened or skipped in `publish-crates --execute` (note `.github/workflows/release-crates.yml` separately runs `cargo xtask release-artifacts` in `release-gauntlet` before `publish-crates`). Not triggered at `719c2893c00169b5b4dc242bb093c55391ed456f`.
- **Severity / rationale:** `LOW` — test-coverage boundary gap only; production code at `719c2893c00169b5b4dc242bb093c55391ed456f` is verified correct by source inspection and `BP-A-4a`.
- **Prevalence:** Latent test-oracle gap; 0 production defects at `719c2893c00169b5b4dc242bb093c55391ed456f`.
- **Origin:** `INTRODUCED`
- **Intentionality:** `UNKNOWN` (PR body accurately notes the helper extraction was scoped to avoid live `cargo` uploads).
- **Disclosure:** `UNDISCLOSED` to contributors.
- **Disposition:** `FOLLOW_UP` (production behavior meets acceptance criterion 2; no adverse defect exists in the shipped logic at `719c2893c00169b5b4dc242bb093c55391ed456f`).
- **Decision relevance:** Does not prevent scoped merge for #1112.
- **Next check:** Assert `!package_step.1.iter().any(|a| a == "--no-verify" || a == "--list")`, add an explicit nonzero witness count assertion in the zero-dependency loop (`docs/testing-standard.md` Rule 2), and test `PreUploadChecks::Skip` / `PublishOptions::pre_upload_checks()`.

### `BP-F-3` — `docs/architecture.md` omits a `### wesley-cli-canon` prose subsection below Table 1
- **Related claims / contracts:** `BP-C-2`; `docs/architecture.md`.
- **Status:** `CONFIRMED`
- **Basis:** `SOURCE` (`BP-A-1`)
- **Evidence:** `repo:docs/architecture.md#L34-L101@bb5678917d508640aebe4200828f4112ea5d3787` lists `wesley-cli-canon` in Table 1 alongside the other six crates, then provides `###` subsections for `wesley-ir`, `wesley-core`, `wesley-emit-codec`, `wesley-emit-rust and wesley-emit-typescript`, and `wesley-bin`, with no subsection for `wesley-cli-canon`.
- **Impact:** Trigger: a reader inspects `docs/architecture.md` expecting per-crate subsections for every Table 1 row → Affected audience/state: library user or contributor → Consequence: finds only the Table 1 summary and must follow `docs/README.md` to `crates/wesley-cli-canon/README.md`. No false claim is made; PR body specifically describes the edit as "link and table row for `wesley-cli-canon`, seven-crate count".
- **Severity / rationale:** `INFORMATIONAL` — structural documentation asymmetry with no identified adverse consequence or contract violation.
- **Prevalence:** 1 of 7 published crates in `docs/architecture.md`.
- **Origin:** `EXPOSED`
- **Intentionality:** `YES` (matches PR body scope).
- **Disclosure:** `DISCLOSED` in PR body (`pr-1114-body.md#L31`).
- **Disposition:** `FOLLOW_UP` (cannot be `REQUIRED_REPAIR` per `INFORMATIONAL` rule).
- **Decision relevance:** Does not prevent merge.
- **Next check:** Optional brief `### wesley-cli-canon` subsection in a follow-up docs edit.

---

## 5. Coverage Limits and Unexamined Contracts

1. **Full `cargo xtask preflight` and `cargo xtask legacy-preflight`:** This focused pass executed `cargo fmt --all --check`, `cargo test --locked -p xtask`, `cargo clippy --locked -p xtask --all-targets -- -D warnings`, `cargo test/clippy/doc` on `wesley-cli-canon`, `cargo xtask rust-file-limits`, `cargo xtask docs-check`, `cargo xtask packaged-tests`, `cargo xtask package-crates --version 0.4.0-alpha.2`, `CARGO_NET_OFFLINE=true cargo xtask release-artifacts`, and `actionlint` on `.github/workflows/release-crates.yml`. It did NOT run the full workspace `cargo test --workspace`, `lean-core-check`, `docs-replay`, `prettier --check`, `markdownlint-cli2`, or Bats suites (relying on CI for workspace-wide and Node hygiene checks).
2. **YAML parsing of `.continuum/release.yml`:** Python's `PyYAML` was not installed on the host and `node_modules` is absent in the clean detached worktree, so `.continuum/release.yml` was checked by source inspection and structured regex extraction (`BP-A-1`) rather than a full YAML parser or external Continuum CLI.
3. **Excluded live/external actions:** Live `crates.io` registry queries/uploads (`cargo info --registry crates-io`, `cargo publish`), version bumping/tagging (`release-autotag.yml`), and external Continuum CLI execution are out of scope per the case header.
4. **Workspace-wide `rust-standard.md` ledger prose:** `docs/rust-standard.md#L384-L392` still refers historically to "seven members" (adoption-era workspace member count before `wesley-cli-canon` and `wesley-wasm` brought workspace members to 9); pre-existing and out of scope for PR #1114.
