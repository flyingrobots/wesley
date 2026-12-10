# MORIARTY: wesley-pr1114-r1 (initial inquiry)

Role: Moriarty (falsification). Plain voice. Head 96ccff0c03d7930917d3b3f90025a2e513154fbf, base 4a9b8a91c79142d504bec45305dccf5e326c4072. All paths below under `evidence/moriarty/` are relative to the case directory `bs-wesley-1114/`.

## Basis

- Read: my packet; the PR body snapshot; the full base...head diff; `xtask/src/{release_crates.rs, release_crates/tests.rs, publish.rs, package_archives.rs, release_manifests.rs, release_manifests/tests.rs (part), release_files.rs, package_readme.rs, autotag.rs (lines 95-135)}`; `.continuum/release.yml`; `.github/workflows/release-crates.yml`; grep of `.github/workflows/release-autotag.yml`; all crate `Cargo.toml` files and the workspace `Cargo.toml`; `RELEASE.md`; relevant parts of `README.md`, `docs/README.md`, `docs/architecture.md` and `docs/rust-standard.md`; `crates/wesley-cli-canon/{README.md, src/lib.rs header}` and its test `include_str!` lines.
- Not read: sibling reports or packets; `scripts/run_mutant.py`. I did not find it quickly; a `find /` search was started and then stopped. Mutants were applied directly in tree-moriarty, which the packet allows.
- Prior knowledge: none of this repository.
- Execution: local macOS, no sandbox, network on. Cargo fetched crates; I made read-only crates.io API GETs with a generic User-Agent. No credentials were used or inspected. No `cargo publish` was run. `CARGO_TARGET_DIR` was scratch (`moriarty-target`, `moriarty-unpack-target`). The tree-moriarty worktree is clean at the end: each mutant was reverted with `git apply -R` and Cargo.lock was restored from a copy; `git status --short` was empty afterwards. Unpacked tarballs remain in scratch (`moriarty-unpack/`, `moriarty-unpack-ir/`).
- Toolchain: cargo 1.100.1 (Homebrew), aarch64 macOS.

Object IDs at head: `xtask/src/release_crates.rs` a00bb9a8ec03a126b7683ec9877db4497da8ba59; `xtask/src/release_crates/tests.rs` 53212430e302d9c77f0bc9175778316c3ca9c60a; `RELEASE.md` 817fa11f747b4b3a57ee9dfd1c30e5f4580301a8; `crates/wesley-cli-canon/src/lib.rs` fcaf7186343aa3de63ccc342d6a2774a7bcc4d4b; `.continuum/release.yml` e55dfc8885f2bb8364d67b651a5684194d9f906b; `xtask/src/autotag.rs` d03f2c0f51b8949806d46d34eab4bf90f8ebc858; `.github/workflows/release-crates.yml` 136b4745af075e53fdeff56c8f3b474292afb161; `xtask/src/package_archives.rs` bea106290ce7114ff08a37ed242e1a32917513b6; `xtask/src/release_manifests.rs` 6a0afcab6c63d572fb4e38da0cab1e171948d755.

## Attempts

### M-A-1. Search for any place that still lists or checks six crates

- Hypothesis: some place that lists or checks the published crates was not updated.
- Method (SOURCE): `git grep` for `PUBLISH_CRATES`, hardcoded crate names in xtask, scripts, workflows and JS tooling, files that name both `wesley-ir` and `wesley-emit-rust`, and the words "six"/"seven".
- Result: NOT_REPRODUCED for the release machinery.
  - All xtask consumers iterate `PUBLISH_CRATES`, so they pick up the new crate automatically: `publish.rs` (publish loop, plan, dry run), `package_archives.rs::check_package_file_sets` (package-crates), `release_manifests.rs` (version and pin checks), `release_files.rs` (release-prep files) and `package_readme.rs`.
  - `release-crates.yml` hardcodes one list, in its visibility loop (line 226), and it now has seven names. The workflow's publish step calls `cargo xtask publish-crates --execute`.
  - `release-autotag.yml` lists no crates.
  - `.continuum/release.yml` has seven names. No code in the repository reads this file. The only reference is the comment at `autotag.rs` line 114.
  - `RELEASE.md` and `docs/architecture.md` now say seven.
- Leftovers outside the release machinery (minor, see M-F-4):
  - `docs/README.md` line 17 links each library crate's README but not `wesley-cli-canon`.
  - `README.md` lines 57-66 says "all six crates" about the 0.4.0-alpha.2 release. That is true of that past release; it will need updating when the next release ships.
  - The dependency diagram in `docs/rust-standard.md` line 110 already omitted `wesley-ir` before this PR. It is a layering diagram, not a release list.
- Limits: this was a text search. Generated or externally hosted tooling, such as a separate Continuum tool that might read `.continuum/release.yml`, was not examined.

### M-A-2. Do the tests catch a wrong publish order? (mutation calibration)

- Hypothesis: the ordering test passes even when the publish order is wrong.
- Method (EXECUTED): I generated patches with `mutants/make_patches.py`; their digests are in `mutants/patches.sha256`. For each mutant I applied the patch in tree-moriarty, ran `cargo test -p xtask`, and reverted. The baseline at head exits 0 (71 + 1 + 5 tests); see `mutants/baseline.*`.

| Mutant | Patch sha256 | Expected | Outcome |
| --- | --- | --- | --- |
| `cli-canon-removed-from-publish-set` | 12654661…a30b | membership test fails | exit 101. `published_set_includes_the_standalone_cli_canon_crate` panicked with "wesley-cli-canon is published". KILLED |
| `core-published-before-ir` | fee9ff8e…c8814 | ordering test fails | exit 101. "wesley-core must be published after wesley-ir". KILLED |
| `core-before-ir-with-edge-dropped` | 257b9160…d98d | an order-checking test should fail | exit 0, all tests pass. SURVIVED |
| `cli-canon-gains-undeclared-core-dependency` (adds an exactly pinned path dependency on wesley-core to cli-canon's Cargo.toml; the table is unchanged) | 55a89ef4…ae20e | an order-checking test should fail | exit 0, all tests pass. SURVIVED |
| `cli-canon-published-last` (control: a valid topological order) | 108cceae…7b30b | pass | exit 0. Correct |

- Result: CONFIRMED_FINDING (M-F-1).
  - The ordering test checks the list only against the hand-written `dependencies` field, never against the Cargo manifests.
  - `check_dependency_hygiene` accepts the hidden sibling dependency because it is exactly pinned.
  - Nothing in xtask reads the real dependency graph: no `cargo metadata`, no comparison with the manifests.
- Calibration: the M1 failure message matches the RED message the PR body quotes. This is mutation calibration, not a reproduction of the author's historical run. The commits do not contain the RED state either: 95cd8b3c adds the list entry and the tests in one commit.

### M-A-3. Does the hand-written table match the real dependencies today?

- Method (EXECUTED): ran `cargo metadata --no-deps --offline` (`metadata.json`) and extracted the dependencies between workspace crates, of every kind (`workspace-internal-deps.txt`).
- Result: NOT_REPRODUCED. For all seven crates, the table's `dependencies` equal the real workspace dependencies, and no dev- or build-dependency points at a sibling. `wesley-cli-canon` has no workspace dependencies. The order ir, cli-canon, core, codec, rust, typescript, bin is a valid topological order.
- Limits: true at head only. See M-F-1 for future drift.

### M-A-4. Does wesley-cli-canon package, and does the packaged crate build and test?

- `cargo package -p wesley-cli-canon --list` exits 0 (`package-list.*`). The package has 16 entries: README.md, Cargo.toml, src/*.rs and tests/*.rs. There is no license file, and the other crates ship none either except wesley-bin's `schemas/LICENSE`. `license = "Apache-2.0"` is set.
- `cargo package -p wesley-cli-canon` with verification exits 0 (`package-verify.*`). The crate builds from the tarball. The crate file's sha256 is in `crate.sha256`.
- Unpacked tarball, `cargo test` (`tarball-test.*`): exit 101. Neither integration test target compiles:

  ```
  error: couldn't read `tests/../../../test/fixtures/cli-canon/qw.canon.json`
  error: couldn't read `tests/../../../schemas/wesley-cli-canon-v1.schema.json`
  ```

- `cargo test --doc` (`tarball-doctest.*`): exit 101. The crate-level doc example at `src/lib.rs` line 11 does `include_str!("../../../test/fixtures/cli-canon/qw.canon.json")`.
- `cargo test --lib`: exit 0 (no unit tests). `cargo doc --no-deps` from the tarball: exit 0, so docs.rs rendering is not blocked.
- Control: the unpacked `wesley-ir` tarball passes `cargo test` with exit 0 (`control-ir-tarball-test.*`).
- Comparison (SOURCE): `wesley-core`, `wesley-emit-codec`, `wesley-emit-rust`, `wesley-emit-typescript` and `wesley-bin` also `include_str!` files from `../../../test/fixtures` in tests or `cfg(test)` modules, so packaged-test breakage is existing practice. `wesley-cli-canon` is the only crate whose public doc example (`//!`) does it.
- Result: CONFIRMED_FINDING (M-F-3) for packaged tests and the doctest. NOT_REPRODUCED for the build and publish path: `cargo publish` verifies with a build only.

### M-A-5. Is `.continuum/release.yml` correct, and is the autotag.rs claim true?

- Method (SOURCE): read the file, `git show` of da6d213a and 96ccff0c, and `autotag.rs` lines 113-115.
- Results:
  - The claim is true. `autotag.rs` line 114 says "The primary version source, first in `.continuum/release.yml`", and `AUTOTAG_VERSION_SOURCE` = `crates/wesley-core/Cargo.toml`. 96ccff0c restores wesley-core as the first `version_sources` entry.
  - The comment is the only coupling: autotag uses the constant and does not parse the YAML.
  - No code reads `.continuum/release.yml`, so its ordering has no effect on the release.
  - Its `publish.registries[0].packages` order is cli-canon, ir, core, … but xtask and RELEASE.md use ir, cli-canon, core. Both are valid topological orders, but da6d213a's message says "in dependency order", and the two lists differ.
  - Its `verify: cargo info {package}@{version}` lacks `--registry crates-io`. RELEASE.md itself says that form reports the workspace member, not the registry, when run inside the checkout. That predates this PR (INFORMATIONAL).

### M-A-6. First-publish concerns on crates.io

- Method (EXECUTED, read-only): queried `https://crates.io/api/v1/crates/<name>` and `/categories/<slug>` at 2026-12-10T02:53Z (`cratesio-*.json`).
- Name: `wesley-cli-canon` returns 404 (does not exist), so there is no squatting conflict today. `wesley-bin` also returns 404. `wesley-ir` and `wesley-core` exist.
- Metadata: the categories `compilers` and `encoding` both return 200. The keywords are 5 (at the limit), each 20 characters or fewer and ASCII starting with a letter. The description is about 95 characters.
- Pins: all seven crates are at `0.4.0-alpha.2`; sibling pins are `=0.4.0-alpha.2`; cli-canon has no siblings.
- Result: NOT_REPRODUCED for metadata and name. CONFIRMED_FINDING for the RELEASE.md credential guidance (M-F-2).
- Limits: the name could be claimed by someone else between now and the release. I did not inspect the token's scopes (forbidden).

### M-A-7. Does the pre-tag gate cover wesley-cli-canon's verified package?

- Method (SOURCE): read `package_archives.rs` and `publish.rs`.
- Before the tag, `VERIFIED_PACKAGE_ARGS` verifies only `-p wesley-ir -p wesley-core`, and `package-crates` only lists files. cli-canon has no sibling dependencies, so it could be verified before the tag. The first verified build of cli-canon happens inside the publish job (`cargo publish --dry-run -p wesley-cli-canon`), after `wesley-ir` has already uploaded.
- Today it verifies cleanly (M-A-4), so there is no present failure. Recorded as part of M-F-1's follow-up context, not as a separate defect.

## Findings

### M-F-1. The ordering test checks the list against its own table, not against Cargo's real dependencies

- Related: acceptance criterion "publish order respects every published crate's dependencies"; the PR body's claim "The ordering test asserts every crate comes after its dependencies".
- Status: CONFIRMED. Basis: EXECUTED (M-A-2), SOURCE (`xtask/src/release_crates/tests.rs` L13-27 @53212430, `release_crates.rs` @a00bb9a8).
- Impact:
  - Trigger: a future edit adds a sibling dependency to a crate's Cargo.toml without updating the `dependencies` table, or drops an edge from the table while reordering.
  - Who is affected: the release operator.
  - Consequence: the tests and the pre-tag gate pass. The publish job then fails partway, after earlier crates are irreversibly uploaded at a tag that cannot change, so a new version is needed.
- Severity: LOW. The order is correct today (M-A-3). The defect is a gap in what the guard checks.
- Prevalence: none at head. Origin: INTRODUCED (the test is new; the table design predates it). Intentionality: NO. The PR body discloses that the test "guards future edits", but does not say it guards only the table.
- Disclosure: UNDISCLOSED to the maintainer.
- Disposition: FOLLOW_UP.
- Next check: derive each crate's sibling dependencies from `cargo metadata` (or parse the manifests, as `release_manifests.rs` already does) and assert they equal the table. Re-run both surviving mutants, which should then be killed.

### M-F-2. RELEASE.md's crates.io token guidance is wrong for the next release

- Related: acceptance criterion "RELEASE.md and docs match the implemented behavior".
- Status: CONFIRMED. Basis: SOURCE (`RELEASE.md` L68 @817fa11f) plus EXECUTED (crates.io 404 for `wesley-cli-canon`, M-A-6).
- Text: "The first run that publishes `wesley-ir` needs a token authorized to create `wesley-ir` and update the other crates. Subsequent releases need update permission for all seven crates." `wesley-ir` already exists, and `wesley-cli-canon` (and, already before this PR, `wesley-bin`) do not.
- Impact:
  - Trigger: the operator provisions or keeps a token scoped to `publish-update` only, or to existing crate names.
  - Who is affected: whoever cuts the next release.
  - Consequence: the publish job uploads `wesley-ir`, then crates.io rejects creating `wesley-cli-canon`, and the job stops with the release half-published. Recovery is documented: fix the credential and re-run, which skips crates already indexed.
- Severity: MODERATE (a bounded, recoverable failure of the release run).
- Origin: INTRODUCED in part. The PR edited this sentence to "seven" and made it newly false for cli-canon. The `wesley-bin` part predates it. Intentionality: NO. Disclosure: UNDISCLOSED.
- Disposition: REQUIRED_REPAIR, because a named audience would act wrongly.
- Next check: replace the sentence with guidance that a release introducing a crate not yet on crates.io (currently `wesley-cli-canon` and `wesley-bin`) needs a token allowed to publish new crates.

### M-F-3. wesley-cli-canon's packaged tests and its public doc example read files outside the package

- Related: acceptance criterion "wesley-cli-canon would package and publish cleanly", and crates.io consumers.
- Status: CONFIRMED. Basis: EXECUTED (M-A-4: tarball `cargo test` and `cargo test --doc` exit 101; the `wesley-ir` control passes) and SOURCE (`crates/wesley-cli-canon/src/lib.rs` L11 @fcaf7186; `tests/canon_vectors.rs` L15-17; `tests/canon_validation.rs` L9).
- Impact:
  - Trigger: someone runs the crate's tests from the crates.io source (distribution packagers, crater, `cargo test` in the registry copy), or a user copies the README-level doc example.
  - Consequence: compile errors, and the docs.rs example points at a repository path users do not have.
- Not affected: publishing. The verified package build passes, and `cargo doc` from the tarball passes.
- Severity: LOW. Prevalence: the test part matches five of the other six crates. The doctest part is unique to cli-canon.
- Origin: EXPOSED (the code predates this PR; the PR makes it public). Intentionality: NO. Disclosure: UNDISCLOSED.
- Disposition: FOLLOW_UP. Options: embed a small inline example in the doc comment (or mark it `no_run` with inline JSON), and either add the fixtures to the package via `include` or accept the existing practice for tests.

### M-F-4. Smaller mismatches in docs and config

- Status: CONFIRMED. Basis: SOURCE. Severity: INFORMATIONAL/LOW. Disposition: FOLLOW_UP.
  - `docs/README.md` L17 lists every published library's README except `wesley-cli-canon`.
  - `.continuum/release.yml` lists the publish packages in a different (still valid) order from xtask and RELEASE.md, although commit da6d213a says "in dependency order".
  - `RELEASE.md` L39 describes which packages `release-check` verifies (ir and core) and says "the publish job packages the emitters and CLI", which leaves cli-canon unmentioned. Adding `-p wesley-cli-canon` to `VERIFIED_PACKAGE_ARGS` would verify it before the tag at little cost (M-A-7).
  - `crates/wesley-cli-canon/README.md` names `schemas/...` and `test/fixtures/...` paths, which are not in the package. These are code spans, not links, so `package_readme` does not catch them.

## Claims attacked that survived

- The published list in xtask, the workflow, RELEASE.md and `.continuum/release.yml` names all seven crates, and every xtask release check iterates the single list (SOURCE, M-A-1).
- The order at head respects all real workspace dependencies, including dev- and build-dependencies (EXECUTED, M-A-3).
- `wesley-cli-canon` packages and builds from its tarball (EXECUTED, M-A-4).
- The crates.io name is free, and the keywords and categories are valid (EXECUTED, M-A-6).
- The `autotag.rs` "first in `.continuum/release.yml`" claim holds at head (SOURCE, M-A-5).
- Removing cli-canon from the list, or swapping core ahead of ir with the table intact, is caught by the new tests (EXECUTED, M-A-2).

These negative results hold only for the methods and conditions stated.

## Stateful review coverage

The release publish loop has polling (`wait_for_crate_version`) and skip decisions based on what is already indexed, but this PR changes neither. Polling/retry: NOT_EXERCISED, because the PR does not change it. Saved evidence: INAPPLICABLE. Identity/switch/readiness: NOT_EXERCISED (the skip-if-indexed logic is unchanged). CLI/recovery commands: the RELEASE.md recovery guidance was inspected (M-F-2). Repository conventions: `cargo test -p xtask` ran green at head; `cargo xtask preflight` was not run.

## Limits and untried vectors

- Not run: `cargo xtask preflight`, `release-prep-guard`, `package-crates` or `release-check` end to end. Holmes or Watson may run these.
- No timing analysis of whether seven sequential publishes, each polling up to 300 s, plus a second release-guard fit the publish job's 30-minute timeout.
- I did not use `run_mutant.py`; mutants were applied directly in the scratch worktree, so a fair-copy isolation record is absent.
- I did not test an MSRV build (`rust-version` 1.88) of the packaged cli-canon.
- I did not inspect any external Continuum tooling that might consume `.continuum/release.yml`.
