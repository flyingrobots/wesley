# SHA-lock HOLMES — Evidence Inquiry (`wesley-pr1114-r3`)

- **Case ID:** `wesley-pr1114-r3`
- **Role:** `holmes` (Initial inquiry, `plain: true`)
- **Review series / round:** `github:flyingrobots/wesley/pull/1114`, round 3 (`DELTA_ANCESTOR` from `eb3bc1bea1608368db1290c13c35f97c26ad247f` to `719c2893c00169b5b4dc242bb093c55391ed456f`)
- **Sealed basis:** `flyingrobots/wesley`, base/merge-base `182d671518c43c57ae33b53f9e1dbdbe3c8e921e`, head `719c2893c00169b5b4dc242bb093c55391ed456f`, dirty inputs `NONE`
- **Timestamp:** `2026-12-17T21:05:00-08:00`
- **Author overlap / separation:** Fresh subagent context; read-only inspection of detached `subject-wt`; zero access to sibling Round 3 reports.

---

## Reading and Execution Basis

### Sources inspected (SOURCE)

- Role packet: `$TMPDIR/…`
- Sealed case artifacts: `pr-1114-body.md`, `pr-1114.json`, `prior-round-2-case.md`, `delta-since-r2.patch`, `full-pr-diff.patch`
- Repository files at `719c2893c00169b5b4dc242bb093c55391ed456f`:
  - `xtask/src/release_crates.rs`, `xtask/src/release_crates/tests.rs`, `xtask/src/package_archives.rs`, `xtask/src/publish.rs`, `xtask/src/release_manifests.rs`, `xtask/src/release_guard.rs`, `xtask/src/packaged_tests.rs`, `xtask/src/rust_file_limits.rs`, `xtask/src/preflight.rs`, `xtask/src/main.rs`, `xtask/rust-file-limits.toml`
  - `.github/workflows/release-crates.yml`, `.continuum/release.yml`, `RELEASE.md`, `docs/README.md`, `docs/architecture.md`, `crates/wesley-cli-canon/Cargo.toml`, `CHANGELOG.md`, `README.md`, `Cargo.toml`
  - Binding standards: `docs/rust-standard.md`, `docs/testing-standard.md`
- Git history in `subject-wt` (`git log --first-parent`, `git diff --stat`, `git show --stat`)
- Read-only GitHub queries via `gh`: issues `#1120`, `#1122`; PRs `#1114` (status checks), `#1130`, `#1157`

### Commands executed (EXECUTED)

All Cargo/xtask commands ran in `$TMPDIR/…` with `CARGO_TARGET_DIR=$TMPDIR/…` on macOS with `rustc 1.100.1 (20ddd0171 2026-11-25) (Homebrew)` and `cargo 1.100.1 (3acc79c0c 2026-11-05) (Homebrew)`. Isolation: unsandboxed local macOS execution; network access available for crates.io index updates (`06-cargo-package-verified-args.log`, `11-crates-io-check.log`) and GitHub read-only API queries; `subject-wt` was verified clean (`git status --short` empty) before our runs and after completion (a transient `.tmp*` directory created by a concurrent sibling test run appeared briefly during `10` and was cleaned up by its own `TempDir`). No edits were made to `subject-wt` or any repository checkout.

---

## Evidence Manifest

| ID | Saved path | SHA-256 | Notes |
| --- | --- | --- | --- |
| E-1 | `$TMPDIR/…` | `b06707a2ca3345efb644f4fbd397382e86387b396c0f1741ce5755990ba4dd5f` | Sealed Round 2 → Round 3 author commits (`16c26867`, `75e6fb45`, `2cd7375d`) |
| E-2 | `$TMPDIR/…` | `5c6e3519671601f0bbe0fcf5d1342313bc7190e8846ebdd3c7d041f4fef80cf8` | Sealed full PR diff (`182d6715..719c2893`, 11 files, +255/-37) |
| E-3 | `$TMPDIR/…` | `1b4680ebd619a8a033cae6961f66bfe693fa62e206162578a2e9dfbfe66ee9dc` | Sealed PR #1114 body snapshot |
| E-4 | `$TMPDIR/…` | `f11133a4d983d84ec36ac5f6efae5c13c0f057c58b889501df24be1ea7cfa859` | Sealed PR #1114 metadata snapshot |
| E-5 | `$TMPDIR/…` | `6e0af55ac05e16f618fff930e61a0805357feb19ed6f88972cd370f275b15c47` | Sealed Round 2 public report |
| E-6 | `$TMPDIR/…` | `80974ab82ab84e799b70b2664a0f6867ffcb2cff4024e481aefb03cca143e482` | `cargo fmt --all -- --check` → exit 0 |
| E-7 | `$TMPDIR/…` | `97952a72525c765b3d47b3c184dc05e2c98c7c210af721a8652a6cdacbbdf8fb` | `cargo clippy --locked -p xtask --all-targets -- -D warnings` → exit 0 |
| E-8 | `$TMPDIR/…` | `73619a6553a590b3c209b6cbd1a5cb6d8059397638a0029b105fef34e06e4e94` | `cargo test --locked -p xtask` → exit 0 (83 unit + 1 + 4 + 5 = 93 passed) |
| E-9 | `$TMPDIR/…` | `59997ce274940f45d5c4a0b966ea5425fdc03872b50eab148a68e6cada77230f` | `cargo xtask rust-file-limits` → exit 0 (196 Rust files checked) |
| E-10 | `$TMPDIR/…` | `5a3030c70b6e66a2f7595d6817cc613b23c9206d8ee581da545dc863fb0ef827` | `cargo xtask packaged-tests` → exit 0 (17 tests passed from unpacked archive) |
| E-11 | `$TMPDIR/…` | `0336402d61dac63b5d2bbca7bbef7a514a53581bb13ffaa012afee8faa5c984f` | `cargo package --locked -p wesley-ir -p wesley-cli-canon -p wesley-core --allow-dirty` → exit 0 |
| E-12 | `$TMPDIR/…` | `90fd34487487f92301f6af6f29fd99534c08d1f54cd467e826374811e4fbf8f` | `cargo xtask package-crates --version 0.4.0-alpha.2` → exit 0 (all 7 crates) |
| E-13 | `$TMPDIR/…` | `17138bd9b29a97043ff516bb27ea76571132f3b5a1d54855865e62309bf921a2` | `cargo xtask docs-check` → exit 0 |
| E-14 | `$TMPDIR/…` | `120d2fdba2722baa4d43ed527fde676037ccc365f62bfc4c55e184f84fdb903d` | `cargo metadata --no-deps --offline --format-version 1` audit → exit 0 |
| E-15 | `$TMPDIR/…` | `13292bec59d022ca00ba4a4543eada89aef3bd604c035d4c0116384ea5c7291f` | `cargo info <crate> --registry crates-io` from `/tmp` |
| E-16 | `$TMPDIR/…` | N/A (meta-receipt) | Toolchain versions, clean `git status`, and SHA-256 index |

---

## Claims

### H-C-1 — Round 2 required repair F-7 (`RELEASE.md` line 39)
- **Proposition:** `RELEASE.md` line 39 at `719c2893c00169b5b4dc242bb093c55391ed456f` accurately describes `release-check` as packaging and building `wesley-ir`, `wesley-cli-canon`, and `wesley-core` in one `cargo package` command and verifying `wesley-core` against packaged `wesley-ir` from a temporary registry before the new `wesley-ir` version is on crates.io.
- **Asserting source:** Round 2 repair R-6 (`E-5`), commit `16c26867` (`E-1`), `RELEASE.md`.
- **Assessment:** `SUPPORTED`
- **Basis:** `SOURCE`, `EXECUTED`
- **Evidence:**
  - `repo:RELEASE.md#L39-L39@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `repo:xtask/src/release_crates.rs#L4-L13@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `repo:xtask/src/main.rs#L98-L101@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `E-11` (`06-cargo-package-verified-args.log` lines 30–31: `Verifying wesley-core v0.4.0-alpha.2 ... Unpacking wesley-ir v0.4.0-alpha.2 (registry .../package/tmp-registry)`)
- **Reasoning:** `release-check` runs `preflight::run()?` then `run_release_artifact_check()`, which builds `--release --bin wesley`, runs `--help`, and invokes `cargo` with `VERIFIED_PACKAGE_ARGS` (`package -p wesley-ir -p wesley-cli-canon -p wesley-core --allow-dirty`). Executing that command verifies all three archives and unpacks `wesley-ir` from `tmp-registry` while verifying `wesley-core`.
- **Limits:** `release-check` itself was not run end to end; `run_release_artifact_check` was traced by source and its `cargo package` step was executed directly.

### H-C-2 — Round 2 required repair F-8 (PR #1114 description accuracy)
- **Proposition:** The PR #1114 description (`E-3`) accurately describes head `719c2893c00169b5b4dc242bb093c55391ed456f`, covering every changed file, the three `origin/main` merges (`5171404c`, `73c19d2b`, `719c2893`), linked issues (`#1112`, `#1120`/`#1130`, `#1122`), failure modes, and all five tests in `xtask/src/release_crates/tests.rs`.
- **Asserting source:** PR #1114 author (`E-3`), Round 2 repair R-7 (`E-5`).
- **Assessment:** `SUPPORTED`
- **Basis:** `SOURCE`, `EXECUTED`
- **Evidence:**
  - `E-2` (`full-pr-diff.patch`: 11 files, matching every bullet in `E-3` lines 25–35)
  - `E-3` (`pr-1114-body.md` lines 1–85)
  - `repo:xtask/src/release_crates/tests.rs#L1-L151@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `repo:xtask/src/release_guard.rs#L28-L38@719c2893c00169b5b4dc242bb093c55391ed456f` (`run_release_prep_guard` calls `check_package_file_sets()`)
  - First-parent git log confirming merge commits `5171404c`, `73c19d2b` (carrying `#1130`), and `719c2893` (carrying `#1157`).
- **Reasoning:** Every file in `git diff --stat 182d6715..719c2893` is accurately summarized in the Approach section; all five unit test names and their assertions match `xtask/src/release_crates/tests.rs`; the failure modes match `check_package_file_sets` and `execute_publish_sequence`.
- **Limits:** Two PR-body items are tracked separately: `cargo xtask preflight` checklist item (`H-C-13`) and missing red/mutant calibration notes for tests 4 and 5 (`H-F-1`). The three author-reported mutants (`E-3` lines 55–60) remain `REPORTED`.

### H-C-3 — Round 2 follow-up F-3 (`wesley-cli-canon` packaged tests via `#1130`)
- **Proposition:** Round 2 follow-up F-3 (`#1120`) is resolved on this branch via merged PR `#1130` (`cb575caa`, merged via `73c19d2b`), and `wesley-cli-canon` tests and its documentation example pass from the unpacked `.crate` archive outside the workspace.
- **Asserting source:** PR #1114 body (`E-3` line 5).
- **Assessment:** `SUPPORTED`
- **Basis:** `SOURCE`, `EXECUTED`
- **Evidence:**
  - GitHub API (`gh issue view 1120` → `CLOSED`; `gh pr view 1130` → `MERGED`, merge commit `cb575caaefb2059d49cd65176478aec4c5228de6`, ancestor of `719c2893` via `73c19d2b`)
  - `repo:crates/wesley-cli-canon/Cargo.toml#L9-L10@719c2893c00169b5b4dc242bb093c55391ed456f` (`exclude = ["tests/repository_schema.rs"]`)
  - `repo:xtask/src/packaged_tests.rs#L13-L111@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `E-10` (`05-xtask-packaged-tests.log`: `xtask: packaged wesley-cli-canon-0.4.0-alpha.2: 17 tests passed from the unpacked archive`: 12 `canon_validation` + 4 `canon_vectors` + 1 doctest)
- **Reasoning:** `cargo xtask packaged-tests` packages `wesley-cli-canon`, unpacks the archive into a fresh temporary directory outside the workspace with isolated `CARGO_TARGET_DIR` and `CARGO_BUILD_BUILD_DIR`, and executes `cargo test --locked --offline`. All 17 tests passed.
- **Limits:** Tested on macOS / Rust 1.100.1 only.

### H-C-4 — Round 2 follow-up F-4 (`.continuum/release.yml` `--registry crates-io`)
- **Proposition:** `.continuum/release.yml` now passes `--registry crates-io` in its crates.io verify command, matching `RELEASE.md` and `.github/workflows/release-crates.yml`.
- **Asserting source:** Commit `16c26867` (`E-1`), PR #1114 body (`E-3` line 29).
- **Assessment:** `SUPPORTED`
- **Basis:** `SOURCE`
- **Evidence:**
  - `repo:.continuum/release.yml#L115-L115@719c2893c00169b5b4dc242bb093c55391ed456f` (`verify: cargo info {package}@{version} --registry crates-io`)
  - `repo:RELEASE.md#L86-L86@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `repo:.github/workflows/release-crates.yml#L231-L231@719c2893c00169b5b4dc242bb093c55391ed456f`
- **Reasoning:** All three locations now pass `--registry crates-io` to `cargo info`.
- **Limits:** External Continuum CLI is excluded from scope and was not executed.

### H-C-5 — Round 2 follow-ups F-6, F-9, and F-10 tracked in `#1122`
- **Proposition:** Open GitHub issue `flyingrobots/wesley#1122` tracks Round 2 follow-up findings F-6, F-9, and F-10.
- **Asserting source:** PR #1114 body (`E-3` line 5).
- **Assessment:** `SUPPORTED`
- **Basis:** `EXECUTED` (read-only `gh issue view 1122`), `SOURCE`
- **Evidence:**
  - `gh issue view 1122 --repo flyingrobots/wesley`: `state: OPEN`, title `"Harden the release-set tests against manifest drift"`, with three explicit acceptance checkboxes naming `(F-6)`, `(F-9)`, and `(F-10)`.
- **Reasoning:** Each deferred Round 2 finding has a concrete, matching acceptance item in `#1122`.
- **Limits:** Issue state was checked read-only at review time.

### H-C-6 — Seven-crate mirror consistency across all eight repository locations
- **Proposition:** All eight mirrors (`xtask/src/release_crates.rs`, `.github/workflows/release-crates.yml`, `.continuum/release.yml`, `RELEASE.md`, `docs/README.md`, `docs/architecture.md`, `crates/wesley-cli-canon/Cargo.toml`, `CHANGELOG.md`) consistently include `wesley-cli-canon` in the 7-crate published set, and no release-machinery or current-architecture doc still reports 6 crates.
- **Asserting source:** Acceptance criterion 1; PR #1114 body (`E-3`).
- **Assessment:** `SUPPORTED`
- **Basis:** `SOURCE`, `EXECUTED`
- **Evidence:**
  - `repo:xtask/src/release_crates.rs#L21-L57@719c2893c00169b5b4dc242bb093c55391ed456f` (7 crates in order: `wesley-ir`, `wesley-cli-canon`, `wesley-core`, `wesley-emit-codec`, `wesley-emit-rust`, `wesley-emit-typescript`, `wesley-bin`)
  - `repo:.github/workflows/release-crates.yml#L226-L226@719c2893c00169b5b4dc242bb093c55391ed456f` (identical 7-crate order)
  - `repo:.continuum/release.yml#L17-L65@719c2893c00169b5b4dc242bb093c55391ed456f` (7 published `version_sources` with `wesley-core` first + `package.json` `published: false`) and `repo:.continuum/release.yml#L106-L115@719c2893c00169b5b4dc242bb093c55391ed456f` (identical 7-crate publish order)
  - `repo:RELEASE.md#L9-L9@719c2893c00169b5b4dc242bb093c55391ed456f`, `#L39`, `#L66`, `#L68`, `#L85`, `#L94` (7 crates throughout, identical order; zero occurrences of `\bsix\b`)
  - `repo:docs/README.md#L18-L18@719c2893c00169b5b4dc242bb093c55391ed456f` (links all 7 crate READMEs, including `../crates/wesley-cli-canon/README.md`)
  - `repo:docs/architecture.md#L3-L3@719c2893c00169b5b4dc242bb093c55391ed456f` and `#L34-L42` (7 publishable crates + table row for `wesley-cli-canon`)
  - `repo:crates/wesley-cli-canon/Cargo.toml#L13-L13@719c2893c00169b5b4dc242bb093c55391ed456f` (`documentation = "https://docs.rs/wesley-cli-canon"`, matching all 6 sibling manifests; version remains `0.4.0-alpha.2`)
  - `repo:CHANGELOG.md#L17-L17@719c2893c00169b5b4dc242bb093c55391ed456f` (Unreleased `### Added` entry citing `#1112`)
  - `E-13` (`08-xtask-docs-check.log`: all relative Markdown links resolve)
- **Reasoning:** Direct inspection of every mirror plus a repository-wide grep for `wesley-emit-codec` and `\bsix\b` found no missed release mirror. `README.md#L57` still says "six crates" specifically when describing the already-published `0.4.0-alpha.2` prerelease, which is historically accurate until the next release PR bumps versions. Note: `docs/architecture.md` has `###` subsections for the other six crates and a table row (no `###` subsection) for `wesley-cli-canon`, which matches the PR body's description and is not a factual error.
- **Limits:** None within repository tree.

### H-C-7 — `RELEASE.md` line 68 crates.io token guidance accuracy
- **Proposition:** On crates.io at the time of this review, `wesley-cli-canon` and `wesley-bin` do not exist and the other five crates (`wesley-ir`, `wesley-core`, `wesley-emit-codec`, `wesley-emit-rust`, `wesley-emit-typescript`) exist, making `RELEASE.md` line 68 accurate for the next release.
- **Asserting source:** `RELEASE.md` line 68; PR #1114 body (`E-3` line 30).
- **Assessment:** `SUPPORTED`
- **Basis:** `EXECUTED`
- **Evidence:**
  - `repo:RELEASE.md#L68-L68@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `E-15` (`11-crates-io-check.log`: `wesley-cli-canon` and `wesley-bin` returned `NOT_FOUND (exit=101)`; the other five returned `EXISTS (0.4.0-alpha.2)` when queried from `/tmp` with `--registry crates-io`)
- **Reasoning:** Direct registry lookup outside the checkout confirms the exact split stated in `RELEASE.md` line 68.
- **Limits:** Mutable external registry state; valid as of `2026-12-17T21:02-08:00`.

### H-C-8 — Workspace publishable membership, dependency order, and sibling pins
- **Proposition:** `PUBLISH_CRATES` matches the exact set of publishable Cargo workspace members (7 crates; `wesley-wasm` and `xtask` declare `publish = []`), every crate appears strictly after every workspace dependency in its real manifest (across all dependency kinds, target tables, and renames), and every crate's version and sibling pin matches `0.4.0-alpha.2` / `=0.4.0-alpha.2` with required package files present.
- **Asserting source:** Acceptance criterion 2; `xtask/src/release_crates.rs`.
- **Assessment:** `SUPPORTED`
- **Basis:** `SOURCE`, `EXECUTED`
- **Evidence:**
  - `E-14` (`09-cargo-metadata-audit.log`: `cargo metadata --no-deps --offline --format-version 1` confirms 7 publishable + 2 unpublished members, exact dependency graph, zero target-specific or renamed workspace edges, topological order holds)
  - `E-12` (`07-xtask-package-crates.log`: `cargo xtask package-crates --version 0.4.0-alpha.2` exited 0 across all 7 crates)
- **Reasoning:** `cargo metadata` resolves every dependency table independently of the TOML parser in `xtask/src/release_crates/tests.rs` and confirms zero discrepancy today.
- **Limits:** Guarding future `[target.*]` / renamed edges and new workspace members remains deferred to `#1122` (F-6, F-10).

### H-C-9 — Pre-upload `cargo package` verification of all zero-dependency crates
- **Proposition:** `VERIFIED_PACKAGE_ARGS` includes every zero-dependency publishable crate (`wesley-ir`, `wesley-cli-canon`) plus `wesley-core`, and `cargo package --locked -p wesley-ir -p wesley-cli-canon -p wesley-core --allow-dirty` succeeds for all three crates.
- **Asserting source:** Acceptance criterion 2; `xtask/src/release_crates.rs`.
- **Assessment:** `SUPPORTED`
- **Basis:** `SOURCE`, `EXECUTED`
- **Evidence:**
  - `repo:xtask/src/release_crates.rs#L4-L13@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `E-11` (`06-cargo-package-verified-args.log`: packaged and verified `wesley-cli-canon` [18 files], `wesley-ir` [12 files], and `wesley-core` [93 files], exit 0)
- **Reasoning:** Both zero-dependency crates (`wesley-ir`, `wesley-cli-canon`) and `wesley-core` package and compile cleanly from their packaged sources.
- **Limits:** Tested on macOS / Rust 1.100.1; Linux and MSRV packaging not executed locally (note MSRV check passed in GitHub Actions on `719c2893`).

### H-C-10 — Pre-upload verification control flow and abort-on-failure contract
- **Proposition:** `execute_publish_sequence` executes `verify` before iterating `PUBLISH_CRATES` when given `PreUploadChecks::Run`, aborts before publishing any crate if `verify` returns `Err`, and `run_publish_crates` passes `PreUploadChecks::Run` (running `release_guard` when tagged + `run_release_artifact_check()`) unless `--skip-checks` is supplied; in CI (`release-crates.yml`), `release-gauntlet` runs `cargo xtask release-artifacts` before `publish-crates` runs with `--skip-checks`.
- **Asserting source:** Acceptance criterion 2; commits `75e6fb45` and `2cd7375d` (`E-1`).
- **Assessment:** `SUPPORTED`
- **Basis:** `SOURCE`, `EXECUTED`
- **Evidence:**
  - `repo:xtask/src/package_archives.rs#L7-L21@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `repo:xtask/src/publish.rs#L30-L94@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `repo:.github/workflows/release-crates.yml#L90-L106@719c2893c00169b5b4dc242bb093c55391ed456f` and `#L217-L221`
  - `E-8` (`03-cargo-test-xtask.log`: `every_crate_without_dependencies_is_verified_before_any_upload` and `pre_upload_verification_failure_prevents_any_publication` both passed)
- **Reasoning:** `run_release_artifact_check` delegates directly to `run_release_artifact_check_with(run_command)`, and `run_publish_crates` delegates directly to `execute_publish_sequence`. When `checks == PreUploadChecks::Run`, `verify()?` short-circuits via `?` before the `for publish_crate in PUBLISH_CRATES` loop begins.
- **Limits:** `PreUploadChecks::Skip` has no dedicated unit test (verified by source inspection only); live `cargo publish` is excluded from scope.

### H-C-11 — Compliance of new/changed Rust code with `docs/rust-standard.md`
- **Proposition:** All new Rust items in PR #1114 (`PreUploadChecks`, `execute_publish_sequence`, `run_release_artifact_check_with`, and `xtask/src/release_crates/tests.rs`) comply with `docs/rust-standard.md` (including §6.1 file limits, §6.2 function limits and no boolean parameters, §8.4, §9.1, §10.2–10.3, §25) and pass formatting, Clippy, unit/integration tests, and `rust-file-limits`.
- **Asserting source:** Acceptance criterion 3; commit `2cd7375d` (`E-1`).
- **Assessment:** `SUPPORTED`
- **Basis:** `SOURCE`, `EXECUTED`
- **Evidence:**
  - `repo:xtask/src/package_archives.rs#L1-L78@719c2893c00169b5b4dc242bb093c55391ed456f` (78 lines; `run_release_artifact_check_with`: 1 param, no bool, ~10 logical lines, nesting 0, no panic/unwrap/as/indexing)
  - `repo:xtask/src/publish.rs#L1-L370@719c2893c00169b5b4dc242bb093c55391ed456f` (370 lines; `PreUploadChecks` enum; `execute_publish_sequence`: 3 params, no bool, ~16 logical lines, nesting 1, no panic/unwrap/as/indexing; `run_publish_crates`: 48 physical lines)
  - `repo:xtask/src/release_crates.rs#L1-L60@719c2893c00169b5b4dc242bb093c55391ed456f` (60 lines)
  - `repo:xtask/src/release_crates/tests.rs#L1-L151@719c2893c00169b5b4dc242bb093c55391ed456f` (151 lines; longest function 53 physical lines ≤ 60; test-only `expect`/`panic!`/slicing permitted under §9.1 and §10.3)
  - `E-6` (`01-cargo-fmt.log` → exit 0)
  - `E-7` (`02-cargo-clippy-xtask.log` → exit 0)
  - `E-8` (`03-cargo-test-xtask.log` → exit 0, 93 passed)
  - `E-9` (`04-xtask-rust-file-limits.log` → exit 0, 196 files checked; `xtask/rust-file-limits.toml` has 0 allowances)
- **Reasoning:** Commit `2cd7375d` eliminated the only boolean parameter introduced in `75e6fb45` by replacing `skip_checks: bool` with `PreUploadChecks::{Run, Skip}`. All touched files are well below the 500-line ceiling and pass all workspace lints under `-D warnings`.
- **Limits:** Pre-existing boolean parameters on untouched signatures in `xtask/src/publish.rs` are recorded separately in `H-F-2`.

### H-C-12 — Compliance of new tests with `docs/testing-standard.md`
- **Proposition:** All five tests in `xtask/src/release_crates/tests.rs` test real code/manifest data (never searching docs, workflow YAML, or source text), have descriptive behavioral names, assert whole error variants (`Error::CommandFailed { code: 101, .. }`), are deterministic/hermetic, and meet `docs/testing-standard.md`.
- **Asserting source:** Acceptance criterion 3; PR #1114 body (`E-3`).
- **Assessment:** `SUPPORTED` (with bounded omission recorded in `H-F-1`)
- **Basis:** `SOURCE`, `EXECUTED`
- **Evidence:**
  - `repo:xtask/src/release_crates/tests.rs#L1-L151@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `E-8` (`03-cargo-test-xtask.log`: all 5 tests ran in the 0.03s unit test binary and passed)
- **Reasoning:** Tests 1–3 read `PUBLISH_CRATES` and parse real `Cargo.toml` manifests via `toml::Table`; tests 4–5 execute `execute_publish_sequence` and `run_release_artifact_check_with` with deterministic in-memory closures and check concrete outputs (`package_step.1`, `Error::CommandFailed { code: 101, .. }`, `published.is_empty()`). However, PR #1114's body omits red/mutant calibration records for tests 4 and 5 (Rule 4) and test 4's filter loop does not explicitly assert a nonzero witness count (Rule 2, mitigated by test 1 asserting `wesley-cli-canon` has empty dependencies). See `H-F-1`.
- **Limits:** Holmes did not execute mutation runs against tests 4 and 5.

### H-C-13 — PR checklist claim `cargo xtask preflight passes` at `719c2893`
- **Proposition:** `cargo xtask preflight` passes at head `719c2893c00169b5b4dc242bb093c55391ed456f`.
- **Asserting source:** PR #1114 checklist (`E-3` line 77).
- **Assessment:** `UNRESOLVED` (within Holmes's local execution scope)
- **Basis:** `REPORTED`, `EXECUTED` (partial)
- **Evidence:**
  - `E-3` line 77 (`- [x] cargo xtask preflight passes`)
  - Local partial execution: `E-6` (`fmt`), `E-7` (`xtask` clippy), `E-8` (`xtask` tests), `E-9` (`rust-file-limits`), `E-10` (`packaged-tests`), `E-13` (`docs-check`) all exited 0.
  - Read-only `gh pr view 1114 --json headRefOid,statusCheckRollup` at `719c2893`: `Minimum supported Rust`, `Windows artifact replacement`, `Parser fuzz smoke`, `Repository hygiene preflight`, `Analyze (javascript-typescript)`, and `dependency-review` completed `SUCCESS`; `Rust product preflight` and `Analyze (rust)` were still `IN_PROGRESS`.
- **Reasoning:** Full `cargo xtask preflight` (`xtask/src/preflight.rs`) also runs `check_manifest_lints`, workspace-wide `cargo clippy --workspace --all-targets`, workspace-wide `cargo test --workspace`, `lean-core-check`, and `docs-replay`. Those extra steps were not executed locally in this focused inquiry, and the CI `Rust product preflight` job had not yet completed at query time.
- **Limits:** Front office should verify `Rust product preflight` completes `SUCCESS` on `719c2893c00169b5b4dc242bb093c55391ed456f` before merge.

---

## Findings

No `CRITICAL`, `HIGH`, `MODERATE`, or `REQUIRED_REPAIR` findings were identified. Two `LOW` `FOLLOW_UP` observations are recorded below.

### H-F-1 — PR body omits Rule 4 calibration records for the two publish-sequence tests (`75e6fb45`), and `PreUploadChecks::Skip` is untested
- **Related claims / contracts:** `H-C-2`, `H-C-10`, `H-C-12`; `docs/testing-standard.md` Rule 4 (calibration recorded in PR) and Rule 2 (witness count on harvested loop).
- **Status:** `CONFIRMED`
- **Basis:** `SOURCE`
- **Evidence:**
  - `E-3` (`pr-1114-body.md` lines 47–61: records red evidence for test 1 and three mutants for tests 2–3, but no red/mutant calibration for tests 4–5 added/rewritten in `75e6fb45`)
  - `repo:xtask/src/release_crates/tests.rs#L68-L151@719c2893c00169b5b4dc242bb093c55391ed456f` (`PreUploadChecks::Skip` is never passed in any test; lines 106–119 iterate `PUBLISH_CRATES.iter().filter(|c| c.dependencies.is_empty())` without an explicit `assert!(checked > 0)` witness count, though test 1 guarantees `wesley-cli-canon` has empty dependencies)
- **Impact:** Trigger: future refactor of `execute_publish_sequence` or reviewer auditing Rule 4 calibration in PR #1114 → Affected audience/state: maintainer reviewing PR #1114 or contributor changing `PreUploadChecks::Skip` → Consequence: reviewer relies on source inspection rather than a recorded author mutant for tests 4–5, and a regression making `PreUploadChecks::Skip` still invoke `verify()` would not be caught by unit tests (in CI `--skip-checks` would redundantly re-run checks rather than skip a safety gate).
- **Severity / rationale:** `LOW` — source inspection shows tests 4 and 5 are non-vacuous and guard the intended pre-upload verification and abort-on-failure behavior; no runtime defect or wrong operator action is introduced.
- **Prevalence:** Bounded to the two publish-sequence tests in `xtask/src/release_crates/tests.rs`.
- **Origin:** `INTRODUCED` (commit `75e6fb45`, updated in `2cd7375d`).
- **Intentionality:** `NO` (omission when updating PR body after adding the Codex P1 fix).
- **Disclosure:** `UNDISCLOSED` to PR reviewers in `E-3`.
- **Disposition:** `FOLLOW_UP` (candidate to fold into `#1122` when hardening `xtask/src/release_crates/tests.rs`, or accept via explicit basis).
- **Decision relevance:** Does not prevent scoped `READY`; no integrity/compatibility loss and no named audience takes a wrong action.
- **Next check:** Optional mutation calibration of tests 4–5 (e.g., removing `wesley-cli-canon` from `VERIFIED_PACKAGE_ARGS` and swallowing `verify()?` error) or adding a `PreUploadChecks::Skip` test under `#1122`.

### H-F-2 — Pre-existing boolean parameters in `xtask/src/publish.rs`
- **Related claims / contracts:** `H-C-11`; `docs/rust-standard.md` §6.2 ("Boolean parameters: none") and compliance ratchet rule 3.
- **Status:** `CONFIRMED`
- **Basis:** `SOURCE`
- **Evidence:**
  - `repo:xtask/src/publish.rs#L21-L26@719c2893c00169b5b4dc242bb093c55391ed456f` (`pub(super) fn run_publish_crates(..., allow_dependency_skips: bool)`)
  - `repo:xtask/src/publish.rs#L184-L193@719c2893c00169b5b4dc242bb093c55391ed456f` (`fn run_publish_dry_run_for_crate(crate_name: &str, allow_dirty: bool)`)
  - `repo:xtask/src/publish.rs#L144-L150@719c2893c00169b5b4dc242bb093c55391ed456f` (`fn publish_decision(crate_version_is_indexed: bool)`)
- **Impact:** Trigger: internal caller invoking `run_publish_crates` or `run_publish_dry_run_for_crate` → Affected audience/state: `xtask` contributors → Consequence: minor readability debt at internal call sites (`run_publish_dry_run_for_crate(publish_crate.name, false)`).
- **Severity / rationale:** `LOW` — crate-private helpers only (`§8.4` and `§25` emphasize public boolean parameters); PR #1114 introduced zero boolean parameters and explicitly converted its new `execute_publish_sequence` parameter to `PreUploadChecks` in `2cd7375d`.
- **Prevalence:** 3 pre-existing internal functions in `xtask/src/publish.rs`.
- **Origin:** `PRE_EXISTING` (untouched signatures; `run_publish_crates` body was refactored around `execute_publish_sequence`).
- **Intentionality:** `UNKNOWN`.
- **Disclosure:** `UNDISCLOSED` (outside PR #1114 scope).
- **Disposition:** `FOLLOW_UP` (separate `xtask` cleanup if desired).
- **Decision relevance:** Does not prevent scoped `READY`.
- **Next check:** None required for PR #1114.

---

## Coverage Limits and Suggested Next Checks

- **Not executed locally by Holmes:** full `cargo xtask preflight` (specifically workspace-wide clippy/test, `lean-core-check`, `docs-replay`), `cargo xtask release-check`, `cargo publish --dry-run`, live crates.io upload, Linux/MSRV local packaging, and external Continuum tooling.
- **Suggested next checks:**
  1. Confirm GitHub Actions `Rust product preflight` and `Analyze (rust)` on `719c2893c00169b5b4dc242bb093c55391ed456f` finish `SUCCESS` before merge.
  2. (Optional) Fold `PreUploadChecks::Skip` and explicit witness-count / calibration checks for `release_crates/tests.rs` into `#1122`.
