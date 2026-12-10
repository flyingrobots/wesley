# HOLMES — wesley-pr1114-r1 (focused, initial inquiry, plain voice)

Target: flyingrobots/wesley#1114 at head `96ccff0c03d7930917d3b3f90025a2e513154fbf`, base `4a9b8a91c79142d504bec45305dccf5e326c4072`.
Reviewer: Holmes, fresh subagent context. No prior exposure to this PR. Did not read sibling evidence or packets.

## Reading and execution basis

Read: the Holmes packet; the PR body snapshot (`evidence/front_office/pr-body.md`); the full base...head diff; at head: `xtask/src/{release_crates.rs, release_crates/tests.rs, package_archives.rs, release_files.rs, release_manifests.rs, publish.rs, package_readme.rs, release_guard.rs (entrypoints), preflight.rs (run), docs_check.rs (run), main.rs (command table), autotag.rs (version-source lines)}`, `.github/workflows/release-crates.yml` (whole), `.continuum/release.yml` (whole), `RELEASE.md` (changed sections), `README.md` (Released crates), `docs/architecture.md`, `docs/README.md` line 17, `docs/rust-standard.md` §5.2, `docs/getting-started.md` doctor listing, `CHANGELOG.md` head, `crates/wesley-cli-canon/{Cargo.toml, README.md, src/lib.rs header}`; commits `da6d213a` and `96ccff0c` individually. Repository-wide `git grep` for crate lists and counts (`six`, `seven`, crate-name sequences) across `.github`, `scripts`, `docs`, root Markdown/YAML/TOML/JSON, `xtask/src`.

Ran (EXECUTED), all in my own detached worktree `evidence/holmes/wt` at `96ccff0c` (created with `git worktree add --detach` from the main checkout; tree-head, tree-base and the main checkout were not modified). Toolchain: rustc 1.100.1 (20ddd0171 2026-11-25) Homebrew, cargo 1.100.1, macOS aarch64. No sandbox beyond the worktree; network available; no credentials used; `cargo publish` never run. Worktree file edits for mutations were reverted with `git checkout -- xtask/src/release_crates.rs`; final `git status --short` empty.

| Artifact (under `evidence/holmes/`) | Command (cwd `wt` unless stated) | Exit | SHA-256 |
| --- | --- | --- | --- |
| `xtask-release-crates-head.log` | `cargo test -p xtask --bin xtask release_crates` | 0 (2 passed) | 286fe576… |
| `xtask-test-head.log` (tail only) | `cargo test -p xtask release_` piped to tail (exit is the pipe's; result lines show 28 passed, 0 failed) | n/a | 90792ca9… |
| `base-list-with-new-tests.log` | base `release_crates.rs` + `mod tests;` with head tests, same test command | 101 (membership FAILED with `wesley-cli-canon is published`; ordering ok) | c1963536… |
| `mutant-remove-canon.log` | head with the canon entry deleted | 101 (membership FAILED) | 19f14bd3… |
| `mutant-core-before-ir.log` | head with `wesley-ir` moved after `wesley-core` | 101 (ordering FAILED: `wesley-core must be published after wesley-ir`) | d24f3a91… |
| `workspace-sibling-deps.txt` | `cargo metadata --no-deps --offline` filtered to workspace-sibling deps (all kinds) | 0 | bd2b58b5… |
| `package-list-cli-canon.txt` | `cargo package --offline --allow-dirty --list -p wesley-cli-canon` | 0 | 467f792c… |
| `package-verify-cli-canon.log` | `cargo package -p wesley-cli-canon` (verify build from tarball) | 0, no warnings | f8909ab5… |
| `packaged-tests-build.log` | extracted `.crate` into `extract/`, `cargo test --no-run` there | 101 | bf9b3c45… |
| `packaged-doctest.log` | same dir, `cargo test --doc` | 101 | d4232123… |
| `packaged-doc.log` | same dir, `cargo doc --no-deps` | 0 | 1f39b72d… |
| `xtask-package-crates.log` | `cargo xtask package-crates --version 0.4.0-alpha.2` | 0 (lists 7 crates) | 8ffc8abb… |
| `xtask-docs-check.log` | `cargo xtask docs-check` (includes published README link check) | 0 | 736d5160… |

Also ran (EXECUTED, output in transcript only, not saved): `cargo info <crate> --registry crates-io` for wesley-cli-canon (not found), wesley-bin (not found), wesley-ir (0.4.0-alpha.2), wesley-core (0.4.0-alpha.2). Retrieved 2026-12-09.

Not run: `cargo xtask preflight`, `release-check`, `release-prep-guard` (needs GitHub issue lookups), `cargo publish --dry-run`, the GitHub workflows, any external Continuum tool. Prior knowledge: none of this repository beyond what is cited.

## Claims

**H-C-1.** `PUBLISH_CRATES` at head lists seven crates in the order wesley-ir, wesley-cli-canon, wesley-core, wesley-emit-codec, wesley-emit-rust, wesley-emit-typescript, wesley-bin.
Source: PR / acceptance criterion 1. Assessment: SUPPORTED. Basis: SOURCE, EXECUTED. Evidence: repo:xtask/src/release_crates.rs#L19-L55@96ccff0c; `xtask-package-crates.log` prints that order. Limits: none material.

**H-C-2.** That order respects every published crate's real dependencies, including dev- and build-dependencies, and the declared `dependencies` fields equal the real sibling dependencies.
Source: acceptance criterion 3. Assessment: SUPPORTED. Basis: EXECUTED, SOURCE. Evidence: `workspace-sibling-deps.txt` (cargo metadata, all dependency kinds): cli-canon has none; core→ir; codec→core; rust/ts→core,codec; bin→core,rust,ts; none are dev/build. These equal the declared lists in release_crates.rs. Limits: target-specific deps are included in cargo metadata output; none exist among siblings.

**H-C-3.** Every in-repo consumer of the publish set reads `PUBLISH_CRATES` and so covers seven crates: `release-prep-guard` (manifest versions, required files, package file sets), `release-guard` (manifest versions, required files), `package-crates`, `publish-crates` plan/dry-run/execute loops, and `docs-check` published-README link check.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED (package-crates, docs-check). Evidence: `git grep PUBLISH_CRATES` hits only release_files.rs:41, package_archives.rs:18, release_manifests.rs:16/24, publish.rs:40/71/79, package_readme.rs:11; release_guard.rs:28-48. No other hardcoded crate list in xtask/src except `wesley-bin` main.rs special case (package_archives.rs:65) and lean_core (wesley-core only).

**H-C-4.** No release check, workflow, or release doc still lists or counts six crates.
Assessment: SUPPORTED for workflows, xtask, `.continuum/release.yml`, RELEASE.md and docs/architecture.md. Basis: SOURCE. Evidence: `git grep -i '\bsix\b'` outside CHANGELOG returns only README.md:57, which describes the already-published 0.4.0-alpha.2 release (six crates was true for that release). release-crates.yml:226 visibility loop lists seven. release-autotag.yml and scripts/ contain no crate list. Limits: docs/README.md:17 lists six crate READMEs without a count (H-F-5).

**H-C-5.** The release workflow publishes wesley-cli-canon.
Assessment: SUPPORTED. Basis: SOURCE. Evidence: release-crates.yml:220 runs `cargo xtask publish-crates --tag … --execute --skip-checks`, which iterates PUBLISH_CRATES (publish.rs:40-55); :226 verifies visibility for seven. Limits: workflow not executed.

**H-C-6.** wesley-cli-canon packages and builds from its tarball.
Assessment: SUPPORTED. Basis: EXECUTED. Evidence: `package-verify-cli-canon.log` exit 0, no warnings; `package-list-cli-canon.txt` includes Cargo.toml, README.md, src/lib.rs and all src modules. Limits: local toolchain 1.100.1 with network; `cargo publish --dry-run` not run; crates.io-side checks (name availability beyond index lookup, token scope) not exercised.

**H-C-7.** wesley-cli-canon's crates.io metadata is complete and its version matches the lockstep version.
Assessment: SUPPORTED. Basis: SOURCE. Evidence: repo:crates/wesley-cli-canon/Cargo.toml (description, license Apache-2.0, readme, repository, homepage, documentation, 5 keywords, categories `compilers`, `encoding`; version 0.4.0-alpha.2 equal to the other six). No sibling dependency, so no pins needed; no `publish = false`.

**H-C-8.** The packaged wesley-cli-canon is self-contained for tests and doc examples.
Assessment: REFUTED. Basis: EXECUTED, SOURCE. Evidence: `packaged-tests-build.log` (`couldn't read tests/../../../test/fixtures/cli-canon/qw.canon.json`, `…qw.canon.sha256`, `…schemas/wesley-cli-canon-v1.schema.json`); `packaged-doctest.log` (src/lib.rs line 8 example FAILED, same include_str). `cargo doc` succeeds (`packaged-doc.log`), so docs.rs builds are not affected. See H-F-3.

**H-C-9.** PR: "The membership test … failed before the list change with 'wesley-cli-canon is published' and passes after."
Assessment: SUPPORTED. Basis: EXECUTED. Evidence: `base-list-with-new-tests.log` (base list + new tests: panicked at tests.rs:8:10 `wesley-cli-canon is published`); `xtask-release-crates-head.log` passes. Limits: this reproduces with the base list, not the author's historical run.

**H-C-10.** PR: "The ordering test … passed before and after."
Assessment: SUPPORTED. Basis: EXECUTED. Evidence: `base-list-with-new-tests.log` (ordering ok), head log ok. Mutation calibration: `mutant-core-before-ir.log` shows it fails when core precedes ir, so it detects order inversions against the declared lists.

**H-C-11.** The added tests are behavioral, not string-search tests.
Assessment: SUPPORTED. Basis: SOURCE. Evidence: repo:xtask/src/release_crates/tests.rs@96ccff0c assert over the `PUBLISH_CRATES` data the release commands iterate; no file text is searched. Limits: the ordering test checks only the declared `dependencies` field; nothing ties that field to Cargo.toml (H-F-6). Neither test checks the workflow loop, `.continuum/release.yml`, or RELEASE.md mirrors.

**H-C-12.** PR: "`.continuum/release.yml` … keeps `wesley-core` first as `xtask/src/autotag.rs` documents."
Assessment: SUPPORTED. Basis: SOURCE. Evidence: repo:xtask/src/autotag.rs#L114-L115 (`/// The primary version source, first in .continuum/release.yml.` / `"crates/wesley-core/Cargo.toml"`); .continuum/release.yml#L17-L23 has wesley-core first. autotag.rs uses the constant and does not read the YAML.

**H-C-13.** PR: the other continuum fix "adds `wesley-ir`, which was already missing."
Assessment: SUPPORTED. Basis: SOURCE. Evidence: base→head diff adds wesley-ir to both `version_sources` and `publish.registries[0].packages`; base had neither.

**H-C-14.** `.continuum/release.yml` publish package list is in the same order as the canonical set.
Assessment: REFUTED (membership agrees; order differs). Basis: SOURCE. Evidence: .continuum/release.yml#L107-L114 lists wesley-cli-canon before wesley-ir; release_crates.rs, the workflow and RELEASE.md put wesley-ir first. Commit da6d213a message says it added wesley-ir "in dependency order". Both orders are topologically valid because cli-canon has no dependencies. No in-repo code reads this list (grep). See H-F-4.

**H-C-15.** PR: "A crate missing README.md, Cargo.toml or src/lib.rs in its package fails release-prep-guard."
Assessment: SUPPORTED. Basis: SOURCE. Evidence: release_guard.rs:35 `check_package_file_sets()`; package_archives.rs:16-31, 63-71 (src/main.rs only for wesley-bin).

**H-C-16.** RELEASE.md's statement of crates.io token requirements is correct for the next release.
Assessment: REFUTED. Basis: SOURCE, EXECUTED (registry lookup). Evidence: RELEASE.md#L68@96ccff0c: "The first run that publishes `wesley-ir` needs a token authorized to create `wesley-ir` and update the other crates. Subsequent releases need update permission for all seven crates." crates.io lookup: wesley-ir is already published (0.4.0-alpha.2); wesley-cli-canon and wesley-bin are not on crates.io, so the next release must create them. See H-F-1.

**H-C-17.** CHANGELOG entry: "the release workflow, `cargo xtask` release checks, `.continuum/release.yml` and `RELEASE.md` now cover seven crates."
Assessment: SUPPORTED. Basis: SOURCE. Evidence: H-C-3, H-C-5, .continuum lists seven in both sections, RELEASE.md updated in four places. Entry is under `## [Unreleased]` / `### Added`.

**H-C-18.** docs/architecture.md says seven publishable crates and lists cli-canon as in release.
Assessment: SUPPORTED. Basis: SOURCE. Evidence: docs/architecture.md#L3, #L37. Limits: the per-crate subsections (L48-L97) have no wesley-cli-canon entry; not a contradiction.

**H-C-19.** PR: wesley-cli-canon has "no workspace dependencies".
Assessment: SUPPORTED. Basis: EXECUTED. Evidence: `workspace-sibling-deps.txt`. Also no other workspace crate depends on it.

## Findings

**H-F-1. RELEASE.md credential paragraph is wrong for the release this PR prepares.**
Related: H-C-16; acceptance "RELEASE.md and docs match the implemented behavior". Status: CONFIRMED. Basis: SOURCE, EXECUTED (crates.io index lookup).
Evidence: RELEASE.md#L68@96ccff0c; `cargo info wesley-cli-canon --registry crates-io` → not found; `wesley-bin` → not found; `wesley-ir` → 0.4.0-alpha.2.
Impact: release operator follows RELEASE.md and supplies a token with update-only scope for existing crates → publish job (publish.rs:40-55) publishes wesley-ir (if not yet visible), then crates.io refuses the new crate wesley-cli-canon → release halts with a partial, irreversible publication until the credential is corrected and the job re-run (RELEASE.md documents the re-run).
Severity: LOW. Recoverable by re-run; the paragraph's re-run instruction bounds the damage, but a partial crates.io state is visible to consumers meanwhile.
Prevalence: every first release after this merge. Origin: INTRODUCED for wesley-cli-canon (the PR edited this paragraph from "six" to "seven" and left "create `wesley-ir`"); the wesley-bin part is PRE_EXISTING. Intentionality: NO (no stated intent). Disclosure: UNDISCLOSED to release operators.
Disposition: REQUIRED_REPAIR (violates the RELEASE.md acceptance criterion; names an audience who would act wrongly). Decision relevance: acceptance criterion 5.
Next check: front office confirms the crates.io scope model (publish-new vs publish-update) and wording; proposed text names wesley-cli-canon (and wesley-bin) as crates the next run must create.

**H-F-2. wesley-cli-canon's tarball is first verified after wesley-ir may already be published; RELEASE.md does not say where it is verified.**
Related: H-C-6, RELEASE.md#L39. Status: CONFIRMED (as a process gap; no present failure). Basis: SOURCE, INFERENCE.
Evidence: `VERIFIED_PACKAGE_ARGS` (release_crates.rs#L4-L11) packages only wesley-ir and wesley-core in `release-check`/`release-artifacts`; release-gauntlet runs `package-crates`, which is `--list` only (package_archives.rs:33-41); the first tarball build of cli-canon is `cargo publish --dry-run -p wesley-cli-canon` inside the execute loop (publish.rs:52), after wesley-ir's upload. RELEASE.md#L39 says "The publish job packages the emitters and CLI against their released dependencies" and omits cli-canon.
Impact: a future packaging break in cli-canon (e.g. a new include of a file outside the crate in src/) → release-gauntlet passes → publish job uploads wesley-ir, then fails at cli-canon → partial release. Today the tarball builds (H-C-6), so the trigger is hypothetical.
Severity: LOW. Prevalence: none observed. Origin: INTRODUCED (placement after wesley-ir and absence from the verified set). Intentionality: UNKNOWN. Disclosure: UNDISCLOSED.
Disposition: FOLLOW_UP. Decision relevance: does not block; publishability is established by execution today.
Next check: whether adding `-p wesley-cli-canon` to `VERIFIED_PACKAGE_ARGS` (no sibling deps, so it verifies standalone) or placing it first is preferred; update RELEASE.md#L39 either way.

**H-F-3. Packaged wesley-cli-canon tests and crate-level doc example reference files outside the package.**
Related: H-C-8. Status: CONFIRMED. Basis: EXECUTED, SOURCE.
Evidence: tests/canon_validation.rs:9, tests/canon_vectors.rs:15-17, src/lib.rs:11 use `include_str!("../../../test/…")` / `"../../../schemas/…"`; `packaged-tests-build.log`, `packaged-doctest.log` fail; `packaged-doc.log` passes. README.md names repo paths `schemas/wesley-cli-canon-v1.schema.json` and `test/fixtures/cli-canon/qw.canon.json` that are not in the package (plain text, not links, so `docs-check` passes).
Impact: a crates.io consumer or downstream packager runs `cargo test` on the published crate → compile failure of tests and doctest; README readers on crates.io see paths that do not exist there. Publishing and docs.rs are not affected.
Severity: LOW. Prevalence: same pattern already ships in wesley-core tests and wesley-emit-codec/emit-rust/emit-typescript unit tests (git grep), so consistent with project practice. Origin: EXPOSED (existing code becomes published by this PR). Intentionality: UNKNOWN. Disclosure: UNDISCLOSED.
Disposition: FOLLOW_UP (or ACCEPTED as project convention, user's call). Decision relevance: does not block "would package and publish cleanly".

**H-F-4. `.continuum/release.yml` mirror differs in order and its verify command lacks `--registry crates-io`.**
Related: H-C-14; acceptance criterion 2. Status: CONFIRMED. Basis: SOURCE.
Evidence: .continuum/release.yml#L107-L115: cli-canon before wesley-ir; `verify: cargo info {package}@{version}` without `--registry crates-io`, which release-crates.yml:228-230 itself says reports the workspace member and exits 0 inside this checkout. Commit da6d213a message claims "in dependency order"; PR body says the set is "mirrored".
Impact: if an external Continuum tool publishes or verifies from this file → order is still topologically valid; verification would pass falsely from a checkout. No in-repo consumer found, so the consequence is UNKNOWN for external tooling.
Severity: LOW. Origin: order INTRODUCED; verify line PRE_EXISTING. Intentionality: NO for order (commit message says dependency order was intended). Disclosure: UNDISCLOSED.
Disposition: FOLLOW_UP. Decision relevance: membership agrees everywhere; does not block publication through the workflow.

**H-F-5. docs/README.md crate list omits wesley-cli-canon.**
Related: acceptance criterion 2/5. Status: CONFIRMED. Basis: SOURCE.
Evidence: repo:docs/README.md#L17@96ccff0c lists ir, core, bin, emit-codec, emit-rust, emit-typescript READMEs ("Library users can go directly to …"). No count is stated.
Impact: a library user on the docs index → does not find the newly published crate's README. Severity: LOW. Origin: PRE_EXISTING omission made relevant by this PR (EXPOSED). Disclosure: UNDISCLOSED.
Disposition: FOLLOW_UP. Decision relevance: does not affect publication; a doc-completeness gap only.

**H-F-6. The ordering test trusts the hand-written `dependencies` field.**
Related: H-C-11. Status: CONFIRMED (test limit). Basis: SOURCE, EXECUTED.
Evidence: tests.rs#L13-L27 reads only `publish_crate.dependencies`; no xtask check compares that field to Cargo.toml (release_manifests.rs checks pins of siblings found in Cargo.toml but not that each is declared or ordered). Today the declared lists equal reality (`workspace-sibling-deps.txt`).
Impact: if cli-canon (or any crate) gains a sibling dependency without updating `dependencies` → ordering test passes → publish order could put a crate before its dependency → that crate's dry-run fails in the publish job after earlier uploads. Note `run_publish_crates_dry_run` also uses only the declared list.
Severity: INFORMATIONAL for this PR (no adverse state at head). Origin: PRE_EXISTING design, test INTRODUCED. Disposition: FOLLOW_UP (optional: derive or cross-check dependencies from `cargo metadata`). Decision relevance: none at head; PR body correctly says the test "guards future edits", which overstates its reach slightly.

## Unexamined or limited coverage

- Full `cargo xtask preflight` / `release-check` / `release-prep-guard` not run; PR checklist items are all unchecked in the PR body.
- `cargo publish --dry-run -p wesley-cli-canon` not run (tarball verify via `cargo package` was).
- GitHub workflows not executed; external Continuum tooling (if any reads `.continuum/release.yml`) not located.
- crates.io name reservation, ownership, and token scopes not verified beyond the index lookup.
- docs/rust-standard.md "All seven members" (L384) and "Seven members inherit" (L392) refer to workspace members (nine exist), not the publish set; not examined further as out of scope.

## Next checks

1. Repair RELEASE.md#L68 (H-F-1) and RELEASE.md#L39 wording (H-F-2).
2. Decide whether to add wesley-cli-canon to `VERIFIED_PACKAGE_ARGS` so its tarball is verified in release-gauntlet before any upload.
3. Optional: align `.continuum/release.yml` package order with release_crates.rs and add `--registry crates-io` to its verify line.
