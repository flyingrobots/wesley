# Blind pass: wesley PR #1114 at eb3bc1be (case wesley-pr1114-r2-blind)

Role: fresh blind code pass, combined Holmes and Moriarty brief, run as one combined pass by one agent. Plain voice. Local IDs use the prefix `B-` (blind_pass): B-C-n claims, B-F-n findings, B-A-n attempts.

## Reading and execution basis

- Read: packet `packets/blind.md` (core, records, holmes, stateful-code-review, header); repository `AGENTS.md`, relevant parts of `docs/testing-standard.md` and `docs/rust-standard.md`; the full PR diff `4a9b8a91..eb3bc1be`; per-commit diffs of 95cd8b3c, 96ccff0c, 31cff2c0; `xtask/src/{release_crates.rs, release_crates/tests.rs, package_archives.rs, publish.rs, release_files.rs, release_manifests.rs (dependency reader), release_guard.rs (entry points), main.rs (dispatch), autotag.rs (version-source comment)}`; `.github/workflows/release-crates.yml`; the `release-check` step of `release-autotag.yml`; `.continuum/release.yml`; `RELEASE.md`; `README.md` (released-crates section); `docs/architecture.md`; `docs/README.md`; all crate manifests; `crates/wesley-cli-canon/{README.md, src/lib.rs head, tests include lines}`; the PR title and body (`gh pr view --json title,body,headRefOid,isDraft`). No PR comments, reviews, evidence branch, or other case directories were read.
- Not read: PR comments and reviews (excluded by brief); CI logs; `release-autotag.yml` beyond the release-check step; `docs/ci.md` beyond a grep.
- Prior knowledge: none of this repository or case.
- Execution controls: local macOS host (Darwin 25.6.0 aarch64), rustc/cargo 1.100.1 Homebrew, no sandbox beyond the scratch worktree; network available (cargo registry fetches; read-only crates.io API GETs with a generic User-Agent). Private `CARGO_TARGET_DIR=evidence/blind/target` (and `target-extract` for the tarball build). No credentials read or used. No `cargo publish` of any form (including `--dry-run`) was run. The head worktree was mutated only by the mutant patches below and reverted after each; `git status --short` was empty at the end, HEAD `eb3bc1bea1608368db1290c13c35f97c26ad247f`.

## Evidence manifest (all paths relative to `evidence/blind/`)

| ID | Item | Locator / identity |
| --- | --- | --- |
| EV-1 | `cargo test -p xtask` at head | `logs/xtask-test-head.{out,err,exit}`; exit 0; xtask bin 73 passed, incl. the 4 `release_crates::tests` |
| EV-2 | `cargo package -p wesley-ir -p wesley-cli-canon -p wesley-core --allow-dirty` (the exact `VERIFIED_PACKAGE_ARGS`) | `logs/verified-package.{out,err,exit}`; exit 0; all three packaged and verified |
| EV-3 | `cargo package --list -p wesley-cli-canon` | `logs/canon-list.{out,err}`; 16 entries, incl. `tests/canon_validation.rs`, `tests/canon_vectors.rs` |
| EV-4 | wesley-cli-canon tarball | `target/package/wesley-cli-canon-0.4.0-alpha.2.crate`, SHA-256 `e8ff8d3f83fdc877aa353e3b53478cc786d5ec8b7888be54b0d2be306afa3b2d` (`logs/canon-crate.sha256`) |
| EV-5 | `cargo test --offline` inside the extracted tarball | `logs/extract-test.{out,err,exit}`; exit 101; 4 `couldn't read` errors |
| EV-6 | `cargo test --doc --offline` inside the extracted tarball | `logs/extract-doctest.{out,err,exit}`; exit 101; `src/lib.rs - (line 8) ... FAILED` |
| EV-7 | `cargo doc --no-deps --offline` inside the extracted tarball | `logs/extract-doc.{out,err,exit}`; exit 0 |
| EV-8 | `cargo xtask package-crates --version 0.4.0-alpha.2` | `logs/package-crates.{out,err,exit}`; exit 0; lists all seven crates in order |
| EV-9 | `cargo xtask docs-check` | `logs/docs-check.{out,err,exit}`; exit 0 |
| EV-10 | crates.io API state, retrieved 2026-12-10T03:18Z | `logs/cratesio-state.txt`, `logs/cratesio-*.json` |
| EV-11 | Mutant generator and patches | `mutants/make_mutants.py`, `mutants/*.patch`, outputs `mutants/*.out/.err`, `mutants/summary.txt` |
| EV-12 | PR title/body snapshot | `logs/pr-body.txt` |
| EV-13 | LICENSE/NOTICE package comparison | `logs/license-files.txt` |
| — | Digests of logs and patches | `SHA256SUMS` |

Repository blobs cited at head (`repo:path@blob`): `RELEASE.md@36995d8d`, `xtask/src/release_crates.rs@c45a642c`, `xtask/src/release_crates/tests.rs@9e00cb05`, `xtask/src/release_manifests.rs@6a0afcab`, `xtask/src/package_archives.rs@bea10629`, `xtask/src/publish.rs@706fef17`, `xtask/src/release_guard.rs@efd06b59`, `.continuum/release.yml@632e0997`, `.github/workflows/release-crates.yml@136b4745`, `CHANGELOG.md@0de51f57`, `crates/wesley-cli-canon/src/lib.rs@fcaf7186`, `crates/wesley-cli-canon/tests/canon_vectors.rs@f66040f3`, `crates/wesley-cli-canon/tests/canon_validation.rs@eb079fa9`, `crates/wesley-cli-canon/README.md@8fc35990`, `docs/testing-standard.md@e16d84e4`, `docs/architecture.md@55c64ce2`, `README.md@2517bba1` (abbreviated object IDs; full IDs via `git rev-parse HEAD:<path>` in the head worktree).

## Claims

**B-C-1.** `PUBLISH_CRATES` lists seven crates in the order wesley-ir, wesley-cli-canon, wesley-core, wesley-emit-codec, wesley-emit-rust, wesley-emit-typescript, wesley-bin. SUPPORTED. Basis SOURCE, EXECUTED. `repo:xtask/src/release_crates.rs#L21-L57@c45a642c`; EV-8 prints that order. Limits: none material.

**B-C-2.** Every xtask release path that enumerates crates derives from `PUBLISH_CRATES` or `VERIFIED_PACKAGE_ARGS` (release-prep-guard, release-guard, package-crates, publish-crates, publish-alpha, release-check, release-artifacts, docs-check README check). SUPPORTED. SOURCE: `release_guard.rs#L28-L56`, `publish.rs`, `package_archives.rs`, `release_files.rs`, `release_manifests.rs`, `package_readme.rs`, `main.rs#L80-L96`; a grep for literal crate lists in `xtask/src` found only `release_crates.rs` and tests. Limits: grep-based enumeration of literals.

**B-C-3.** No release workflow, config or release doc in the tree still lists six crates. SUPPORTED with one historical exception. SOURCE: `git grep` of `wesley-emit-codec` outside `crates/` finds `.continuum/release.yml`, `release-crates.yml`, `RELEASE.md`, `docs/README.md`, `docs/architecture.md` (all seven), `README.md` (the 0.4.0-alpha.2 released-crates table, six; historically accurate for that release, not a release check) and `docs/rust-standard.md` (a dependency-direction diagram, not a publish list). `release-autotag.yml` calls `cargo xtask release-prep-guard`/`release-check` and holds no list.

**B-C-4.** The publish order respects every published crate's normal, build and dev dependencies at head. SUPPORTED. SOURCE (manifests: no sibling appears in a `[target.*]` table or under a `package =` rename) and EXECUTED (EV-1 `every_crate_is_published_after_its_manifest_dependencies` passes). wesley-cli-canon has no workspace dependencies and no workspace crate depends on it.

**B-C-5.** The publish workflow's crates.io visibility loop lists the same seven crates in the same order. SUPPORTED. SOURCE `release-crates.yml#L226`.

**B-C-6.** `.continuum/release.yml` lists the seven crates both as version sources and as crates.io packages, with wesley-core first among version sources (matching `xtask/src/autotag.rs#L114-L115`). SUPPORTED. SOURCE.

**B-C-7.** wesley-cli-canon packages, and its library builds from the packaged tarball, together with wesley-ir and wesley-core in the pre-upload verification. SUPPORTED. EXECUTED EV-2, EV-7. Limits: local toolchain 1.100.1 only; MSRV 1.88 build not attempted; no upload performed.

**B-C-8.** wesley-cli-canon's packaged tests and its crate-level doctest build from the packaged tarball. REFUTED. EXECUTED EV-5, EV-6. See B-F-4.

**B-C-9.** wesley-cli-canon package metadata is complete for crates.io (description, license, readme, repository, homepage, documentation, ≤5 keywords, categories). SUPPORTED. SOURCE manifest; EV-2 produced no metadata warnings. Limits: category slugs not checked against the live crates.io category list.

**B-C-10.** `RELEASE.md` describes what `release-check` packages and verifies. REFUTED. SOURCE: `RELEASE.md#L39` says `release-check` "packages and builds `wesley-ir` and `wesley-core` together"; `release_crates.rs#L4-L13` and `package_archives.rs#L7-L14` package wesley-cli-canon as well. See B-F-1.

**B-C-11.** `RELEASE.md#L68`: wesley-cli-canon and wesley-bin are not on crates.io yet; the other five are. SUPPORTED at 2026-12-10T03:18Z. EXECUTED (read-only GET) EV-10: 404 for wesley-cli-canon and wesley-bin, 200 for the other five. Limits: time-dependent; crates.io reserved-name policy not checked.

**B-C-12.** PR body: the membership test fails without the list change with "wesley-cli-canon is published". SUPPORTED as mutation calibration, not historical reproduction. EXECUTED: mutant `remove-cli-canon-entry` (EV-11) fails with exactly `wesley-cli-canon is published`.

**B-C-13.** PR body: the ordering test passed before and after. SUPPORTED by calibration for the head version of the test: with the cli-canon entry removed (equivalent to the base list), `every_crate_is_published_after_its_manifest_dependencies` passes (EV-11). The 95cd8b3c version of the test was not run historically.

**B-C-14.** PR body: the `.continuum` changes add the previously missing wesley-ir and keep wesley-core first. SUPPORTED. SOURCE base vs head diff and commit 96ccff0c.

**B-C-15.** PR body lists the tests added and the approach accurately for the head. REFUTED (incomplete and stale). SOURCE EV-12 vs commit 31cff2c0. See B-F-2.

**B-C-16.** The added tests contain no string search of documentation, workflow or source text. SUPPORTED. SOURCE `tests.rs@9e00cb05`: they inspect `PUBLISH_CRATES`/`VERIFIED_PACKAGE_ARGS` values and parse crate `Cargo.toml` files as TOML tables. Note: `docs/testing-standard.md` checklist item 5 also asks whether any assertion reads "configuration"; two tests read manifests (structurally). I treat this as within the AGENTS.md rule (no string search) but the front office may weigh it.

**B-C-17.** The added tests detect a wrong publish order, a dropped declared dependency edge, removal of cli-canon, a wrong cli-canon path, and omission of a dependency-free crate from `VERIFIED_PACKAGE_ARGS`. SUPPORTED. EXECUTED mutants B-A-1..B-A-6 all killed with messages naming the violated check.

**B-C-18.** The added tests guard the published set against an omitted publishable crate in general, and against sibling dependencies declared in target-specific tables or under a rename. REFUTED. EXECUTED B-A-7..B-A-10. See B-F-3, B-F-6.

## Findings

### B-F-1. RELEASE.md misstates what release-check packages

- Related: B-C-10; acceptance criterion "RELEASE.md and docs match the implemented behavior".
- Status CONFIRMED. Basis SOURCE.
- Evidence: `repo:RELEASE.md#L39@36995d8d` ("packages and builds `wesley-ir` and `wesley-core` together. Cargo verifies the core package against the packaged IR ... before either crate is available"); `repo:xtask/src/release_crates.rs#L4-L13@c45a642c` (`-p wesley-ir -p wesley-cli-canon -p wesley-core`); EV-2 shows all three verified. Commit 31cff2c0 added cli-canon to the args and edited RELEASE.md#L68 but not L39.
- Impact: a release operator reading RELEASE.md → does not know cli-canon is verified before upload (or, conversely, may believe it is unverified until the publish job) → wrong mental model of what the gauntlet covers. Contract violation (a).
- Severity LOW: one sentence, no wrong command.
- Prevalence: one sentence. Origin INTRODUCED (the behavior changed in this PR without the page). Intentionality NO (UNKNOWN basis; no stated intent). Disclosure UNDISCLOSED to release operators.
- Disposition REQUIRED_REPAIR (DOC, THIS_CHANGE). Suggested wording: "...and packages and builds `wesley-ir`, `wesley-cli-canon` and `wesley-core` together. Cargo verifies the core package against the packaged IR from a temporary registry before any of them is on crates.io."
- Decision relevance: an explicit acceptance criterion.
- Next check: re-read L39 after repair against `VERIFIED_PACKAGE_ARGS`.

### B-F-2. PR description is stale against the head

- Related: B-C-15; acceptance criterion "The PR description's claims are accurate, including its claims about RED/GREEN of the added tests".
- Status CONFIRMED. Basis SOURCE.
- Evidence: EV-12. "Tests added" names `xtask/src/release_crates/tests.rs (commit 95cd8b3c)` and two tests; at head the file has four tests, the 95cd8b3c ordering test `every_crate_is_published_after_its_dependencies` (which checked the hand-written `dependencies` field) was replaced in 31cff2c0 by `every_crate_is_published_after_its_manifest_dependencies`, and `declared_dependencies_match_the_manifests` and `every_crate_without_dependencies_is_verified_before_any_upload` are not mentioned, nor is their RED/GREEN status. "Approach" says only "Add wesley-cli-canon ... to the set ... and to each mirror"; it omits the `VERIFIED_PACKAGE_ARGS` change (a behavior change to `release-check`/`release-artifacts`), the docs.rs `documentation` key and the `docs/README.md` link. "Invariant affected" says the set is "defined once in `release_crates.rs`" — true for xtask, but `VERIFIED_PACKAGE_ARGS` is a second, independent list in the same file.
- Impact: reviewer/maintainer → judges the PR on two tests and an approach that no longer describe the head; the RED/GREEN record for the two newer tests is absent → criterion (a) violated.
- Severity LOW. Origin INTRODUCED. Intentionality NO (description predates 31cff2c0). Disclosure UNDISCLOSED to reviewers.
- Disposition REQUIRED_REPAIR (PR_BODY, THIS_CHANGE): list all four tests with what each guards and whether each was seen red (the mutant results in B-A-1..B-A-6 are calibration evidence the author may cite as such, not as historical RED), and add the `VERIFIED_PACKAGE_ARGS` change to Approach.
- Next check: compare the revised body with `git log 4a9b8a91..HEAD`.

### B-F-3. The new manifest reader in the tests misses target-specific and renamed sibling dependencies

- Related: B-C-18; contracts "publish order respects every published crate's dependencies", stateful-code-review "use the canonical reader".
- Status CONFIRMED. Basis SOURCE, EXECUTED.
- Evidence: `repo:xtask/src/release_crates/tests.rs#L14-L33@9e00cb05` reads only top-level `dependencies`/`build-dependencies`/`dev-dependencies` and matches by key. The repository's own reader `repo:xtask/src/release_manifests.rs` (`dependency_tables`, and `package` alias resolution in `check_dependency_hygiene`) covers `[target.<spec>.*]` tables and renamed packages. Mutants `ir-target-dep-on-canon` (patch SHA-256 `f113852f…d8b3`) and `ir-renamed-dep-on-canon` (rerun patch SHA-256 `5a8b6fa2…f942`) make wesley-ir depend on wesley-cli-canon, which is published after it; the full `cargo test -p xtask` passes for both (`mutants/*.full.out`). `release-manifest` hygiene would still require the `=X.Y.Z` pin, so nothing else in the suite objects.
- Impact (conditional; trigger is a future manifest edit, none present today): maintainer adds a sibling dependency in one of those forms → tests stay green, `PUBLISH_CRATES` order/`dependencies` stay wrong → in the publish job the dependent crate's upload fails after earlier crates of the version are already on crates.io (irreversible) and the immutable tag must be superseded by a new version. The pre-tag `release-artifacts` step packages ir/canon/core together locally and would not catch an ir→canon edge.
- Severity MODERATE (impact if triggered: partial irreversible publication and a burned version; bounded). Prevalence: zero occurrences in current manifests (SOURCE). Origin INTRODUCED (new test helper). Intentionality UNKNOWN. Disclosure UNDISCLOSED.
- Disposition FOLLOW_UP: no acceptance criterion is violated at this head (B-C-4 holds). Repair (TEST, FOLLOW_UP): derive dependencies from `cargo metadata --format-version 1 --no-deps` (each package's `dependencies[].name` is the real package name and includes target-specific entries), or reuse `release_manifests::dependency_tables` with `package` resolution. Acceptance check: both mutants above are killed.

### B-F-4. wesley-cli-canon ships tests and a doc example that do not build from its package

- Related: B-C-8; acceptance criterion "crates/wesley-cli-canon would package and publish cleanly (... packaged files, builds from the packaged tarball)"; audience crates.io consumers.
- Status CONFIRMED. Basis EXECUTED, SOURCE.
- Evidence: EV-3 (tests packaged); `canon_vectors.rs#L15-L17`, `canon_validation.rs#L9` and `src/lib.rs#L11` `include_str!("../../../test/fixtures/...")` / `../../../schemas/...`; EV-5 (`cargo test` in the extracted crate: 4 `couldn't read` errors, exit 101); EV-6 (doctest `src/lib.rs - (line 8) ... FAILED`, exit 101). Library build (EV-2) and `cargo doc` (EV-7) succeed.
- Impact: crates.io/docs.rs reader → the crate's only usage example on docs.rs loads a repository-relative fixture a consumer does not have; anyone running the package's tests (distribution packagers, crater-style runs) gets compile errors. Upload itself is unaffected.
- Severity LOW. Prevalence: the same out-of-package `include_str!` pattern already exists in packaged tests of wesley-core (SOURCE grep: `tests/operation_artifact.rs`, `ir_json_contract.rs`, `enum_directives.rs`), so this follows repository practice. Origin EXPOSED (pre-existing code, first exposed by publishing). Intentionality UNKNOWN. Disclosure UNDISCLOSED.
- Disposition FOLLOW_UP. Repair options (CODE, FOLLOW_UP): `exclude = ["tests/"]` (or `include = [...]`) in the cli-canon manifest; rewrite the crate-level example with an inline JSON literal or mark it `no_run` with a self-contained input. Acceptance check: `cargo test --offline` and `cargo test --doc` in the extracted tarball succeed (or tests are absent from `cargo package --list`).
- Decision relevance: arguably within "packaged files"; I judge the library-build reading of the criterion as satisfied and this as a follow-up. The front office may weigh it otherwise.

### B-F-5. wesley-cli-canon README points crates.io readers at files that are not in the package

- Related: audience crates.io consumers.
- Status CONFIRMED. Basis SOURCE.
- Evidence: `crates/wesley-cli-canon/README.md` names `schemas/wesley-cli-canon-v1.schema.json` and `test/fixtures/cli-canon/qw.canon.json` as code spans and cites "RFC 0001 §5" without a link; none is in the package (EV-3). `docs-check` passes because these are not links (EV-9).
- Impact: crates.io reader → looks for the schema in the crate and cannot find it. Minor.
- Severity LOW. Origin EXPOSED. Disposition FOLLOW_UP (DOC): use absolute GitHub links for the schema, fixture and RFC.

### B-F-6. No test ties the published set to the publishable workspace members

- Related: B-C-18; the defect class of #1112 (a publishable crate omitted).
- Status CONFIRMED (as a coverage gap). Basis SOURCE, EXECUTED.
- Evidence: `published_set_includes_the_standalone_cli_canon_crate` checks one name only. Mutant `remove-bin-entry` survives all four `release_crates` tests (`mutants/remove-bin-entry.out`); it is killed in the full suite only incidentally, because `release_manifests` tests look wesley-bin up by name (`mutants/remove-bin-entry.full.out`, 9 failures). No check compares `PUBLISH_CRATES` with workspace members whose `publish` is not `false`.
- Impact (conditional): a future eighth publishable crate left out of `PUBLISH_CRATES` → silently not released, as cli-canon was before this PR.
- Severity LOW. Prevalence: none at head (seven publishable members, one `publish = false` member wesley-wasm, all accounted for). Origin PRE_EXISTING (gap existed before; the PR closed the instance, not the class). Disposition FOLLOW_UP (TEST): a test over `cargo metadata --no-deps` asserting the set of packages with `publish != []` equals the `PUBLISH_CRATES` names. Shares a repair with B-F-3.

### B-F-7. `.continuum/release.yml` verify command lacks `--registry crates-io`

- Status CONFIRMED. Basis SOURCE.
- Evidence: `.continuum/release.yml@632e0997` `verify: cargo info {package}@{version}`; `RELEASE.md#L80` and the comment in `release-crates.yml#L227-L229` state that inside this checkout `cargo info` reports the workspace member without asking crates.io.
- Impact: whoever or whatever runs the Continuum verify command from the checkout → false confirmation of publication. The consumer of this field is UNKNOWN.
- Severity LOW. Origin PRE_EXISTING (unchanged line in a block the PR edited). Disposition FOLLOW_UP (repair type CODE, configuration file): `cargo info {package}@{version} --registry crates-io`.

## Attempts

All mutants: generator `mutants/make_mutants.py` run with `python3.12 -I` against the head worktree; patch captured with `git diff`; command `cargo test -p xtask --bin xtask release_crates` (cwd head worktree, private target); reverted with `git apply -R`. Oracle: the test named in the expected-red column fails with a message naming the violated contract. "Killed" below is my recording after reading the failure output.

| ID | Mutant (patch SHA-256 prefix) | Hypothesis / attacked contract | Outcome | Witness |
| --- | --- | --- | --- | --- |
| B-A-1 | `order-core-before-ir` (42d08511) | wrong publish order detected | KILLED: `wesley-core must be published after wesley-ir` | `mutants/order-core-before-ir.out` |
| B-A-2 | `drop-bin-emit-rust-edge` (02f93bb2) | dropped declared edge detected | KILLED: `wesley-bin dependencies differ from its Cargo.toml` | `.out` |
| B-A-3 | `remove-cli-canon-entry` (3e75c6d5) | cli-canon removed | KILLED: `wesley-cli-canon is published` | `.out` |
| B-A-4 | `canon-missing-from-verified-args` (9c8e2019) | cli-canon not pre-verified | KILLED: `wesley-cli-canon is not in the pre-upload package verification` | `.out` |
| B-A-5 | `ir-missing-from-verified-args` (81d3daaf) | wesley-ir not pre-verified | KILLED (same test) | `.out` |
| B-A-6 | `canon-wrong-path` (95e20119) | wrong crate path | KILLED: path assert_eq in membership test | `.out` |
| B-A-7 | `remove-bin-entry` (89f1dc94) | set completeness | SURVIVED release_crates tests; killed incidentally by 9 release_manifests tests in full suite → CONFIRMED_FINDING B-F-6 | `.out`, `.full.out` |
| B-A-8 | `canon-moved-last` (1b62d0b9) | control: valid alternative order | PASSED as expected (not a defect) | `.out` |
| B-A-9 | `ir-target-dep-on-canon` (f113852f) | target-table sibling edge escapes ordering test | SURVIVED full `cargo test -p xtask` → CONFIRMED_FINDING B-F-3 | `.out`, `.full.out` |
| B-A-10 | `ir-renamed-dep-on-canon` (rerun 5a8b6fa2) | renamed sibling edge escapes ordering test | SURVIVED full suite → CONFIRMED_FINDING B-F-3 | `.full.out` (rerun line in `summary.txt`) |
| B-A-11 | package + tarball build | cli-canon packages and builds from tarball | Library: NOT_REPRODUCED (packages and builds); tests/doctest: CONFIRMED_FINDING B-F-4 | EV-2, EV-5..EV-7 |
| B-A-12 | `cargo xtask package-crates`, `docs-check` | seven-crate file-set and README-link checks pass | NOT_REPRODUCED (both pass) | EV-8, EV-9 |
| B-A-13 | crates.io state | RELEASE.md token paragraph | NOT_REPRODUCED (claim holds) | EV-10 |
| B-A-14 | `publish-crates` dry-run / real publish order on registry | — | NOT_ATTEMPTED: runs `cargo publish --dry-run`; excluded by brief | — |

Errata (append-only, my own probes): the first full-suite run of `ir-renamed-dep-on-canon` is invalid. Its patch (`mutants/ir-renamed-dep-on-canon.patch.faulty-with-lock`, SHA-256 `e36eaf02…`) had captured a residual `Cargo.lock` hunk from the previous mutant, so the forward `git apply` failed and the suite ran on the unmutated tree. Its filtered first-loop run (applied directly by the generator) was on a real mutant tree. The valid full-suite result is the rerun with the regenerated Cargo.toml-only patch (`5a8b6fa2…`). The worktree was clean afterwards.

## Coverage matrix (stateful-code-review rows)

| Row | Status | Note |
| --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | PR does not change `wait_for_crate_version` or the workflow poll loop logic, only its crate list |
| Saved positive evidence | INAPPLICABLE | no receipts or caches changed |
| Identity/readiness decisions | EXERCISED (B-A-9, B-A-10) | the tests' manifest reader disagrees with the canonical reader in `release_manifests.rs`; B-F-3 |
| CLI and recovery commands | EXERCISED partially (B-A-12) | `package-crates` run; `publish-crates` not run (publish excluded); RELEASE.md commands read, not executed |
| Repository conventions | EXERCISED | AGENTS.md string-search rule checked (B-C-16); `cargo xtask preflight` NOT run (budget), so lint/format conformance of the head is not established by this pass |

## Limits

- No `cargo publish` of any kind; publication order on the real registry and the publish job's behavior are established by source reading only.
- Packaging verified on rustc 1.100.1 macOS only; not at MSRV 1.88 or on Linux.
- `cargo xtask preflight` and clippy were not run.
- RED/GREEN claims were checked by mutation calibration, not by historical checkout of 95cd8b3c^.
- Workflow YAML was read, not executed (actionlint not run).

## Next checks suggested

1. After repair of B-F-1/B-F-2, re-read RELEASE.md L39 and the PR body against the head.
2. If B-F-3/B-F-6 are taken up, run mutants B-A-7, B-A-9, B-A-10 against the new test.
3. Decide whether B-F-4 falls inside the "packaged files" criterion.
