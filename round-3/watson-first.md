# Watson — First Deposition (`wesley-pr1114-r3`)

- **Case ID:** `wesley-pr1114-r3`
- **Role / Phase:** Watson — First Deposition (`Initial inquiry`, frozen upon return)
- **Target:** GitHub PR `flyingrobots/wesley#1114` at head `719c2893c00169b5b4dc242bb093c55391ed456f` (base / merge-base `182d671518c43c57ae33b53f9e1dbdbe3c8e921e`)
- **Review basis:** `DELTA_ANCESTOR` from Round 2 head `eb3bc1bea1608368db1290c13c35f97c26ad247f` to `719c2893c00169b5b4dc242bb093c55391ed456f`
- **Plain voice:** `true`
- **Prior exposure:** None beyond the supplied role packet (`packets/watson.md`) and the sealed Round 3 case artifacts, including the Round 2 summary (`evidence/case/prior-round-2-case.md`). No probes were run and no repairs are prescribed.

## Audience

1. Repository maintainer deciding the merge.
2. Release operator running `cargo xtask release-prep-guard`, `release-check`, and `publish-crates`.
3. Contributor updating workspace publishable crates or `xtask` release tests.
4. Library user reading `docs/README.md`, `docs/architecture.md`, or crates.io docs links.

## Available material

Read-only `SOURCE` inspection of:

- Case artifacts:
  - `packets/watson.md`
  - `evidence/case/pr-1114-body.md`
  - `evidence/case/pr-1114.json`
  - `evidence/case/full-pr-diff.patch`
  - `evidence/case/delta-since-r2.patch`
  - `evidence/case/prior-round-2-case.md`
- Sealed subject worktree at `719c2893c00169b5b4dc242bb093c55391ed456f`:
  - `repo:RELEASE.md#L1-L118@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `repo:.continuum/release.yml#L1-L130@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `repo:.github/workflows/release-crates.yml#L1-L251@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `repo:CHANGELOG.md#L1-L80@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `repo:docs/README.md#L1-L18@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `repo:docs/architecture.md#L1-L122@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `repo:docs/rust-standard.md#L123-L125@719c2893c00169b5b4dc242bb093c55391ed456f`, `#L340-L410`
  - `repo:crates/wesley-cli-canon/Cargo.toml#L1-L29@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `repo:crates/wesley-cli-canon/README.md#L1-L21@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `repo:crates/wesley-cli-canon/src/lib.rs#L1-L43@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `repo:crates/wesley-ir/Cargo.toml#L1-L20@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `repo:crates/wesley-bin/Cargo.toml#L1-L43@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `repo:xtask/src/main.rs#L1-L120@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `repo:xtask/src/preflight.rs#L1-L72@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `repo:xtask/src/release_crates.rs#L1-L60@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `repo:xtask/src/release_crates/tests.rs#L1-L151@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `repo:xtask/src/package_archives.rs#L1-L79@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `repo:xtask/src/publish.rs#L1-L370@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `repo:xtask/src/release_guard.rs#L1-L276@719c2893c00169b5b4dc242bb093c55391ed456f`
  - `repo:xtask/src/release_manifests.rs#L1-L212@719c2893c00169b5b4dc242bb093c55391ed456f`

Not inspected / not executed:
- No shell, `git`, `cargo`, or `xtask` commands were run.
- Live GitHub issues/PRs (`#1112`, `#1120`, `#1122`, `#1130`, `#1131`, `#1157`), live CI check outcomes after the `pr-1114.json` snapshot, live crates.io index state, and external Continuum tooling were not queried.

## Round 2 repair check (`F-7` and `F-8`)

- **Round 2 `F-7` (`RELEASE.md` line 39): Addressed cleanly from a reader perspective.**
  `repo:RELEASE.md#L39@719c2893c00169b5b4dc242bb093c55391ed456f` now states that `release-check` "packages and builds `wesley-ir`, `wesley-cli-canon` and `wesley-core` in one `cargo package` command. Cargo verifies the core package against the packaged IR from a temporary registry before the new `wesley-ir` version is on crates.io." This matches `VERIFIED_PACKAGE_ARGS` (`repo:xtask/src/release_crates.rs#L4-L13@719c2893c00169b5b4dc242bb093c55391ed456f`) and `run_release_artifact_check_with` (`repo:xtask/src/package_archives.rs#L11-L21@719c2893c00169b5b4dc242bb093c55391ed456f`). A release operator is no longer left thinking `wesley-cli-canon` is omitted from pre-upload verification.
- **Round 2 `F-8` (PR description): Addressed cleanly from a reader perspective.**
  `evidence/case/pr-1114-body.md` now matches head `719c2893c00169b5b4dc242bb093c55391ed456f`. It lists every file changed in `evidence/case/full-pr-diff.patch`, accurately describes the `run_release_artifact_check_with` / `execute_publish_sequence` / `PreUploadChecks::{Run, Skip}` refactor (including the `docs/rust-standard.md` §6.2 reference), accurately names all five unit tests in `repo:xtask/src/release_crates/tests.rs#L1-L151@719c2893c00169b5b4dc242bb093c55391ed456f` and what each checks, clearly distinguishes the test observed red before the list change from the manifest tests checked by mutants, notes the `.continuum/release.yml` `--registry crates-io` fix, notes the `origin/main` merges, and points follow-up findings `F-6`, `F-9`, and `F-10` to `#1122`.

## Per-perspective answers

### 1. Repository maintainer deciding the merge

- **Can I tell from this?** Yes. The PR description (`evidence/case/pr-1114-body.md`) aligns with the full diff (`evidence/case/full-pr-diff.patch`) and the Round 3 delta (`evidence/case/delta-since-r2.patch`). Scope boundaries are explicit: this PR prepares the seven-crate release set (`Refs flyingrobots/wesley#1112`), does not bump versions, tag, or publish, and leaves the release and install-line switch to a subsequent PR. Follow-on work from Round 2 (`F-6`, `F-9`, `F-10`) is explicitly linked to `#1122`, and `#1120` is noted as already resolved via `#1130` from `origin/main`.
- **Do I need to change anything?** Not in the documents or PR description based on reading alone. Before pressing merge, the maintainer must still wait for the in-progress CI checks recorded in `evidence/case/pr-1114.json` (and rely on the execution/code review roles to verify the runtime checklist claims such as `cargo xtask preflight` and mutant behavior).

### 2. Release operator running `cargo xtask release-prep-guard`, `release-check`, and `publish-crates`

- **Can I tell from this?** Yes. I can follow `RELEASE.md`, `.continuum/release.yml`, and `.github/workflows/release-crates.yml` without contradiction and know what to do at each step:
  - What is released: seven crates in one consistent order across `repo:RELEASE.md#L8@719c2893c00169b5b4dc242bb093c55391ed456f`, `repo:RELEASE.md#L85@719c2893c00169b5b4dc242bb093c55391ed456f`, `repo:.continuum/release.yml#L108-L114@719c2893c00169b5b4dc242bb093c55391ed456f`, `repo:.github/workflows/release-crates.yml#L226@719c2893c00169b5b4dc242bb093c55391ed456f`, and `repo:xtask/src/release_crates.rs#L21-L57@719c2893c00169b5b4dc242bb093c55391ed456f`.
  - Preparation checks: `repo:RELEASE.md#L39@719c2893c00169b5b4dc242bb093c55391ed456f` accurately describes both `release-prep-guard` (all seven crates' required package files) and `release-check` (full preflight, optimized CLI build/run, and one `cargo package` command for `wesley-ir`, `wesley-cli-canon`, and `wesley-core`).
  - Registry credential: `repo:RELEASE.md#L68@719c2893c00169b5b4dc242bb093c55391ed456f` clearly states that the next release creates `wesley-cli-canon` and `wesley-bin` while updating the other five, so `CARGO_REGISTRY_TOKEN` must allow both publishing new crates and updating existing ones; later releases need update permission only.
  - Post-publish verification: `repo:RELEASE.md#L80-L95@719c2893c00169b5b4dc242bb093c55391ed456f`, `repo:.continuum/release.yml#L115@719c2893c00169b5b4dc242bb093c55391ed456f`, and `repo:.github/workflows/release-crates.yml#L226-L231@719c2893c00169b5b4dc242bb093c55391ed456f` all use `cargo info ... --registry crates-io` over the same seven crates.
- **Do I need to change anything?** Yes, at the next release (as `RELEASE.md` instructs): bump `crates/wesley-cli-canon/Cargo.toml` alongside the other six crates and `package.json`, ensure `CARGO_REGISTRY_TOKEN` has both new-crate and update permissions for that release, and verify all seven crates on crates.io afterward. No ambiguity remains in the procedure.

### 3. Contributor updating workspace publishable crates or `xtask` release tests

- **Can I tell from this?** Yes, with one already-tracked caveat in a test helper comment.
  - `repo:xtask/src/release_crates.rs#L1-L60@719c2893c00169b5b4dc242bb093c55391ed456f` cleanly centralizes `PUBLISH_CRATES` and `VERIFIED_PACKAGE_ARGS`.
  - `repo:xtask/src/publish.rs#L30-L94@719c2893c00169b5b4dc242bb093c55391ed456f` and `repo:xtask/src/package_archives.rs#L7-L21@719c2893c00169b5b4dc242bb093c55391ed456f` expose `PreUploadChecks::{Run, Skip}`, `execute_publish_sequence`, and `run_release_artifact_check_with` in a readable, boolean-free seam matching `docs/rust-standard.md` §6.2.
  - `repo:xtask/src/release_crates/tests.rs#L69-L151@719c2893c00169b5b4dc242bb093c55391ed456f` clearly shows how the pre-upload verification tests wire `run_release_artifact_check_with` into `execute_publish_sequence(PreUploadChecks::Run, ...)` without invoking live `cargo`.
  - Caveat (already tracked in Round 2 `F-6` / `#1122`): the doc comment on `manifest_workspace_dependencies` (`repo:xtask/src/release_crates/tests.rs#L13-L33@719c2893c00169b5b4dc242bb093c55391ed456f`) says "in all dependency tables", whereas the implementation inspects only top-level `dependencies`, `build-dependencies`, and `dev-dependencies` by key name (not `[target.<spec>].*` tables or `package = "..."` aliases, unlike `repo:xtask/src/release_manifests.rs#L127-L162@719c2893c00169b5b4dc242bb093c55391ed456f`). A contributor reading only the comment could overestimate coverage if they later introduce a target-specific or renamed sibling dependency; reading the 15-line function body immediately shows what it checks, and `#1122` already tracks this follow-up.
- **Do I need to change anything?** Not for this PR. Contributors adding a future publishable crate still have to update all five mirrors manually (already tracked as Round 2 `F-10` in `#1122`), and the PR description (`evidence/case/pr-1114-body.md#L22`) explicitly names those mirrors.

### 4. Library user reading `docs/README.md`, `docs/architecture.md`, or crates.io docs links

- **Can I tell from this?** Yes.
  - `repo:docs/README.md#L18@719c2893c00169b5b4dc242bb093c55391ed456f` links directly to `crates/wesley-cli-canon/README.md`, which describes the `wesley.cli.canon/v1` wire keys, schema location, and `qw` digest vector without claiming the crate is already published.
  - `repo:docs/architecture.md#L3@719c2893c00169b5b4dc242bb093c55391ed456f` and `#L37` identify `wesley-cli-canon` as one of seven publishable crates (`In release: yes`) owning the CLI Canon v1 wire model, validator, and fingerprint.
  - `repo:crates/wesley-cli-canon/Cargo.toml#L13@719c2893c00169b5b4dc242bb093c55391ed456f` sets `documentation = "https://docs.rs/wesley-cli-canon"`, matching sibling manifests (`repo:crates/wesley-ir/Cargo.toml#L10@719c2893c00169b5b4dc242bb093c55391ed456f`, `repo:crates/wesley-bin/Cargo.toml#L11@719c2893c00169b5b4dc242bb093c55391ed456f`).
  - Nothing in `CHANGELOG.md` (`repo:CHANGELOG.md#L14-L16@719c2893c00169b5b4dc242bb093c55391ed456f`, under `## [Unreleased]`), `RELEASE.md`, or `docs/` misleads a user into believing `wesley-cli-canon` is already live on crates.io or docs.rs today.
- **Do I need to change anything?** No. A library user can locate the crate's README and understand its role; they will only be able to resolve `https://docs.rs/wesley-cli-canon` and add the crate from crates.io after the separate release PR publishes it.

## Structured claims (`W-C-n`)

### `W-C-1`
- **Proposition:** `RELEASE.md` line 39 at `719c2893c00169b5b4dc242bb093c55391ed456f` accurately describes the `release-prep-guard` and `release-check` behavior for `wesley-cli-canon` and gives release operators unambiguous guidance (Round 2 `F-7`).
- **Asserting source:** `evidence/case/pr-1114-body.md#L30` and `repo:RELEASE.md#L39@719c2893c00169b5b4dc242bb093c55391ed456f`.
- **Assessment:** `SUPPORTED`
- **Basis:** `SOURCE`
- **Evidence:** `repo:RELEASE.md#L39@719c2893c00169b5b4dc242bb093c55391ed456f`, `repo:xtask/src/main.rs#L98-L101@719c2893c00169b5b4dc242bb093c55391ed456f`, `repo:xtask/src/package_archives.rs#L7-L38@719c2893c00169b5b4dc242bb093c55391ed456f`, `repo:xtask/src/release_crates.rs#L4-L13@719c2893c00169b5b4dc242bb093c55391ed456f`, `repo:xtask/src/release_guard.rs#L28-L38@719c2893c00169b5b4dc242bb093c55391ed456f`.
- **Reasoning:** Line 39 matches the implemented command sequence (`preflight::run()`, `--release --bin wesley` build and `--help`, and one `cargo package` invocation for `wesley-ir`, `wesley-cli-canon`, and `wesley-core`) and clarifies that the temporary registry verifies `wesley-core` before the new `wesley-ir` version is on crates.io.
- **Limits:** `SOURCE` inspection only; runtime behavior of `cargo package` and `release-check` was not executed here.

### `W-C-2`
- **Proposition:** The PR #1114 description (`evidence/case/pr-1114-body.md`) accurately describes head `719c2893c00169b5b4dc242bb093c55391ed456f` for all diffed files, test names, test assertions, and scope boundaries (Round 2 `F-8`).
- **Asserting source:** `evidence/case/pr-1114-body.md#L1-L85`.
- **Assessment:** `SUPPORTED` (for file changes, symbol/test names, assertions, and scope framing; execution and external tracker claims remain `UNRESOLVED` by `SOURCE` alone—see `W-C-5`).
- **Basis:** `SOURCE`
- **Evidence:** `evidence/case/pr-1114-body.md`, `evidence/case/full-pr-diff.patch`, `evidence/case/delta-since-r2.patch`, `repo:xtask/src/release_crates/tests.rs#L1-L151@719c2893c00169b5b4dc242bb093c55391ed456f`, `repo:xtask/src/publish.rs#L30-L94@719c2893c00169b5b4dc242bb093c55391ed456f`, `repo:docs/rust-standard.md#L125@719c2893c00169b5b4dc242bb093c55391ed456f`.
- **Reasoning:** Every file in `full-pr-diff.patch` and every test function in `xtask/src/release_crates/tests.rs` matches the PR body's description, and the body separates the historically red test from the mutation-checked manifest tests.
- **Limits:** Does not verify runtime claims (`cargo xtask preflight` passing, historical mutant runs) or external issue/PR state.

### `W-C-3`
- **Proposition:** Every release-set mirror in the repository lists the same seven crates in identical publish order, and `.continuum/release.yml` matches `RELEASE.md` and `.github/workflows/release-crates.yml` on `--registry crates-io` verification.
- **Asserting source:** `evidence/case/pr-1114-body.md#L22-L31`.
- **Assessment:** `SUPPORTED`
- **Basis:** `SOURCE`
- **Evidence:** `repo:xtask/src/release_crates.rs#L21-L57@719c2893c00169b5b4dc242bb093c55391ed456f`, `repo:.github/workflows/release-crates.yml#L226-L231@719c2893c00169b5b4dc242bb093c55391ed456f`, `repo:.continuum/release.yml#L17-L59@719c2893c00169b5b4dc242bb093c55391ed456f`, `repo:.continuum/release.yml#L105-L115@719c2893c00169b5b4dc242bb093c55391ed456f`, `repo:RELEASE.md#L8@719c2893c00169b5b4dc242bb093c55391ed456f`, `repo:RELEASE.md#L85-L86@719c2893c00169b5b4dc242bb093c55391ed456f`, `repo:docs/architecture.md#L34-L42@719c2893c00169b5b4dc242bb093c55391ed456f`.
- **Reasoning:** All five ordered listings name `wesley-ir`, `wesley-cli-canon`, `wesley-core`, `wesley-emit-codec`, `wesley-emit-rust`, `wesley-emit-typescript`, `wesley-bin`. `.continuum/release.yml#L115` now passes `--registry crates-io`, resolving Round 2 `F-4`. `version_sources` includes all seven manifests with `wesley-core` kept first.
- **Limits:** `SOURCE` inspection of the touched mirrors only; external Continuum CLI parsing of `.continuum/release.yml` is out of scope.

### `W-C-4`
- **Proposition:** None of the changed documentation or manifest fields confuse prepared/unreleased status with already-published crates.io availability.
- **Asserting source:** Reader assessment across maintainer, operator, and library-user perspectives.
- **Assessment:** `SUPPORTED`
- **Basis:** `SOURCE`
- **Evidence:** `repo:CHANGELOG.md#L7-L16@719c2893c00169b5b4dc242bb093c55391ed456f`, `repo:RELEASE.md#L68@719c2893c00169b5b4dc242bb093c55391ed456f`, `repo:docs/architecture.md#L3@719c2893c00169b5b4dc242bb093c55391ed456f`, `repo:crates/wesley-cli-canon/README.md#L1-L21@719c2893c00169b5b4dc242bb093c55391ed456f`, `evidence/case/pr-1114-body.md#L5`, `#L39`.
- **Reasoning:** `CHANGELOG.md` is under `## [Unreleased]`; `RELEASE.md` explicitly states that `wesley-cli-canon` and `wesley-bin` are not on crates.io yet; `docs/architecture.md` describes "publishable" crates; and the PR body states that version bumping, tagging, and publishing occur in a separate PR.
- **Limits:** Live crates.io presence/absence was not queried in this deposition.

### `W-C-5`
- **Proposition:** Runtime checklist claims and external tracker/history references in `pr-1114-body.md` (`cargo xtask preflight` passing, author mutant runs, intermediate merge SHAs `5171404c`/`73c19d2b`, and GitHub issue/PR cross-references `#1112`, `#1120`, `#1122`, `#1130`, `#1157`) hold at `719c2893c00169b5b4dc242bb093c55391ed456f`.
- **Asserting source:** `evidence/case/pr-1114-body.md#L5`, `#L35`, `#L55-L61`, `#L77`.
- **Assessment:** `UNRESOLVED`
- **Basis:** `REPORTED`, `SOURCE`
- **Evidence:** `evidence/case/pr-1114-body.md`, `evidence/case/pr-1114.json` (CI checks still `IN_PROGRESS` at snapshot time except `dependency-review`: `SUCCESS`), `repo:CHANGELOG.md#L31@719c2893c00169b5b4dc242bb093c55391ed456f` (which cites `(#1131)` for `cargo xtask packaged-tests`, whereas `pr-1114-body.md#L5` and `#L35` cite `#1130` for the merged PR).
- **Reasoning:** First Deposition runs no probes and makes no network queries, so execution and external-tracker claims remain `REPORTED` until verified by Holmes, Moriarty, or live CI.
- **Limits:** Expected boundary of Watson First Deposition.

## Cited observations (no new adverse findings)

No new consequential ambiguity, misleading reassurance, missing operator guidance, or wrong-action defect was identified across the four audiences (`W-F-*`: zero new findings). Three non-blocking reader observations are recorded for completeness:

1. **Test helper doc comment scope (contributor; already tracked as Round 2 `F-6` in `#1122`):** `repo:xtask/src/release_crates/tests.rs#L13@719c2893c00169b5b4dc242bb093c55391ed456f` describes `manifest_workspace_dependencies` as scanning "all dependency tables", while lines 22-30 inspect only top-level `dependencies`, `build-dependencies`, and `dev-dependencies` by key name (excluding `[target.<spec>].*` tables and `package = "..."` aliases). Because no current manifest uses those forms and `F-6` is already filed in `#1122`, this introduces no new merge-blocking reader confusion.
2. **Workflow `--skip-checks` vs. `PreUploadChecks::Run` (operator / contributor):** `repo:.github/workflows/release-crates.yml#L220@719c2893c00169b5b4dc242bb093c55391ed456f` runs `publish-crates --execute --skip-checks` (`PreUploadChecks::Skip`) because `release-gauntlet` already ran `cargo xtask release-artifacts` (`#L99`) and `publish-crates` already ran `cargo xtask release-guard` (`#L164`). The PR body accurately names both `PreUploadChecks::{Run, Skip}` and states that the unit tests exercise `PreUploadChecks::Run`, so no contradiction exists.
3. **Architecture narrative symmetry (library user; informational):** `repo:docs/architecture.md#L37@719c2893c00169b5b4dc242bb093c55391ed456f` adds `wesley-cli-canon` to Table 1, while `#L48-L102` has prose subsections for the other six crates and no `### wesley-cli-canon` subsection. Because `repo:docs/README.md#L18@719c2893c00169b5b4dc242bb093c55391ed456f` links directly to `crates/wesley-cli-canon/README.md` and `wesley-cli-canon` is standalone outside the SDL pipeline in Figure 1, a library user is not directed to any wrong action.

## Limits

- Simulated reader assessment based solely on read-only `SOURCE` inspection of the sealed Round 3 packet and worktree at `719c2893c00169b5b4dc242bb093c55391ed456f`.
- No probes, builds, tests, git history queries, or network lookups were executed, and no repairs are prescribed.
- Verification of runtime execution claims (`cargo xtask preflight`, `release-check`, tests, and mutants) and live CI / GitHub / crates.io state lies outside this deposition.
