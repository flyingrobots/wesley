# Watson repairs and probe triage, round 2 (recall), case wesley-pr1114-r2

Plain voice. No probes run, repo not modified. All repairs and probe destinations below are PROPOSED; none is implemented or validated by me.
The first deposition (WATSON_FIRST.md) is unchanged. Its W2-F-1 maps to adjudicated F-7.

## Declarations

- Read for recall: WATSON_FIRST.md (mine); HOLMES.md, MORIARTY.md, BLIND_PASS.md (round 2); the round 1 PR body snapshot (`bs-wesley-1114/evidence/front_office/pr-body.md`; the round 2 path named in the header does not exist, and the header says the body was not re-snapshotted); release_crates.rs, package_archives.rs and RELEASE.md line 39 at head from my first pass.
- Prior exposure: I wrote the first deposition in this context; this recall is a continuation of it.
- Basis for wording checks: SOURCE (release_crates.rs at head). I did not run anything. Mutant results are REPORTED from Holmes, Moriarty and the blind pass.

## Repair Menu (ordered by decision necessity, then yield per effort)

### W-R-1 (maps to R-6): rewrite RELEASE.md line 39 coverage sentence. Finding F-7.

- Type: DOC. Disposition: REQUIRED_REPAIR. Scope: THIS_CHANGE. Validation: PROPOSED (wording checked against source only).
- Reader and wrong action: the maintainer cutting the release reads line 39 to learn what `release-check` proves before the irreversible upload. It names two crates, but `VERIFIED_PACKAGE_ARGS` packages three. The reader can conclude that `wesley-cli-canon` is not checked before the first upload and add a manual check, or trust a page that no longer matches the code.
- Violated criterion: acceptance criterion 5 (RELEASE.md and docs match the implemented behavior). Severity LOW. It meets the adverse-consequence rule through the criterion violation (a), not through harm.
- Concrete edit: in RELEASE.md line 39 (section 1, step 4), replace this text

  > `release-check` runs the full preflight, builds the optimized CLI and runs it, and packages and builds `wesley-ir` and `wesley-core` together. Cargo verifies the core package against the packaged IR from a temporary registry before either crate is available on crates.io. The publish job packages the emitters and CLI against their released dependencies.

  with

  > `release-check` runs the full preflight, builds the optimized CLI and runs it, and packages and builds `wesley-ir`, `wesley-cli-canon` and `wesley-core` in one `cargo package` command. Cargo verifies the core package against the packaged IR from a temporary registry before `wesley-ir` is available on crates.io. `wesley-cli-canon` depends on no other Wesley crate, so it is packaged and built on its own in the same command. The publish job packages the emitters and CLI against their released dependencies.

- Fact check of the replacement against `xtask/src/release_crates.rs` at eb3bc1be:
  - `VERIFIED_PACKAGE_ARGS` is `package -p wesley-ir -p wesley-cli-canon -p wesley-core --allow-dirty`: one cargo command, three crates. Holds.
  - `PUBLISH_CRATES` gives `wesley-cli-canon` an empty `dependencies` list. Holds (the manifest test also compares it to Cargo.toml).
  - "before `wesley-ir` is available": the original said "before either crate"; with cli-canon added, "either" is ambiguous, so the replacement names the one crate that core depends on. The temporary-registry mechanism itself is carried over from the existing sentence; I did not re-check it independently.
  - The sentence does not say that `--no-verify` is absent or that the build step is guaranteed; it says "packages and builds", as before. Note F-9: no test pins the absence of `--no-verify`, so the word "builds" rests on the args as written.
  - The last sentence is unchanged: the publish job's per-crate dry run in `publish.rs` covers the remaining crates (and again each crate before its own upload).
- Dependencies: none. Acceptance check: a reader of line 39 can name all three crates and see why cli-canon needs no registry staging; `grep` for "ir` and `wesley-core` together" finds nothing.
- Effort: minutes. Limits: if the author prefers to avoid the mechanism sentence, a shorter text is fine so long as it names three crates.

### W-R-2 (maps to R-7): bring the PR body up to the head. Finding F-8.

- Type: PR_BODY. Disposition: REQUIRED_REPAIR. Scope: THIS_CHANGE. Validation: PROPOSED.
- Reader and wrong action: the maintainer deciding on the merge, and later readers of the merge commit. The body lists two tests from commit 95cd8b3c, says the ordering test "passed before and after", and gives one RED account. At head there are four tests, the ordering test was renamed and now reads manifests, and the body omits the `VERIFIED_PACKAGE_ARGS` change, the RELEASE.md token rewrite, the `docs/README.md` link and issue #1120. The maintainer would merge on a description that does not match the diff and would not know the token wording or docs changed.
- Violated criterion: acceptance criterion 7 (PR description claims accurate, including RED/GREEN of the added tests and the `.continuum/release.yml` changes). The `.continuum` account is also stale: the body says `wesley-core` stays first; the delta moved the order to ir, cli-canon, core.
- Concrete edit, replacing the Approach and Tests added sections (the Problem section's "six crates" is true of the base and can stay):

  Approach:

  > Add `wesley-cli-canon` (no workspace dependencies) to the set in dependency order and to each mirror: `xtask/src/release_crates.rs`, the publish workflow loop, `.continuum/release.yml`, `RELEASE.md`, `docs/architecture.md` and `docs/README.md`. Add it to `VERIFIED_PACKAGE_ARGS` so `release-check` packages and builds it before the first upload, rather than at its own dry run inside the publish loop. Rewrite the `RELEASE.md` token paragraph: the next release creates `wesley-cli-canon` and `wesley-bin`, which are not on crates.io, so the token needs permission to create crates as well as update them. No version bump, tag or publish.

  Tests added (all in `xtask/src/release_crates/tests.rs`):

  > - `published_set_includes_the_standalone_cli_canon_crate` (commit `95cd8b3c`): asserts `wesley-cli-canon` is in the set. It failed before the list change with "wesley-cli-canon is published".
  > - `declared_dependencies_match_the_manifests`: compares each crate's declared dependencies in `PUBLISH_CRATES` with the workspace crates named in its real `Cargo.toml` (`dependencies`, `build-dependencies`, `dev-dependencies`).
  > - `every_crate_is_published_after_its_manifest_dependencies` (renamed from `every_crate_is_published_after_its_dependencies`): asserts each crate comes after the workspace crates its manifest names. It passed before this change because the old list was in order; it guards future edits.
  > - `every_crate_without_dependencies_is_verified_before_any_upload`: asserts each dependency-free crate is in `VERIFIED_PACKAGE_ARGS`. It fails if `wesley-cli-canon` is removed from the args.
  >
  > [Author fills in from its own runs] Mutation checks: state which deliberate breakages were run and that each failed on the intended assertion (for example: remove cli-canon from the set, from the args, core before ir, a dropped manifest edge, an undeclared cli-canon dependency on core). Label these as calibration, not as history: the new tests did not exist on the unfixed code, so the body should not claim they were seen red there.
  >
  > Known gaps, not covered by these tests: dependencies declared in `[target.*]` tables or under a `package =` rename are not read; removing `wesley-core` from the verified args, or adding `--no-verify`, is not detected; nothing compares the set with the workspace's publishable members. See the follow-ups below.

  `.continuum/release.yml` paragraph:

  > The `.continuum/release.yml` changes are configuration with no test: `da6d213a` adds `wesley-ir`, which was missing, `96ccff0c` keeps `wesley-core` the primary version source, and `31cff2c0` lists the packages in the same order as `xtask` (ir, cli-canon, core, emit-codec, emit-rust, emit-typescript, bin).

  Follow-ups paragraph:

  > Packaged `wesley-cli-canon` tests and doctest need files outside the crate (#1120).

- Fact check of new claims: the four test names and their behaviors are read from `tests.rs` at 9e00cb05 (SOURCE); the `.continuum` order matches `release.yml` at head. The statement that the old ordering test passed before is carried from round 1 (RL-2). The mutation list is the author's to confirm; I do not assert which three the author ran (Moriarty also did not see it).
- Dependencies: W-R-1 and the final head, so the body names the commits actually in the PR. If more commits land, rewrite last. Effort: ~15 minutes. Acceptance check: every test and file in the diff appears in the body; no sentence says a test was red on code where it did not exist.

### W-R-3: link #1120 and the README out-of-package paths. Finding F-3.

- Type: DOC / PR_BODY. Disposition: FOLLOW_UP. Scope: FOLLOW_UP. PROPOSED.
- Edit: the packaged `cargo test` and doctest of `wesley-cli-canon` need `../../../test` and `../../../schemas`; the crate README names paths not in the package. Resolve under #1120 either by packaging the fixtures or by pointing the README at the repository URL. Mention #1120 in the body (done in W-R-2).
- Reader: a downstream packager running `cargo test` on the registry source; a crates.io reader of the README following those paths. Does not affect publish (RL-4). Effort: hours (depends on whether fixtures move).

### W-R-4: add `--registry crates-io` to the `.continuum/release.yml` verify line. Finding F-4 residue.

- Type: CI/config. Disposition: FOLLOW_UP. Pre-existing. PROPOSED.
- Edit: `verify: cargo info --registry crates-io {package}@{version}` to match RELEASE.md Listing 4.1 (inside this repository `cargo info` can report the local crate). No in-repo reader of the file, so impact is on an external tool. Effort: minutes.

### W-R-5: make the manifest reader in the tests see `[target.*]` tables and renamed dependencies. Finding F-6 residue (MODERATE conditional).

- Type: TEST. Disposition: FOLLOW_UP. Scope: FOLLOW_UP. PROPOSED.
- Edit: reuse `release_manifests::dependency_tables` and its `package` alias resolution, or read `cargo metadata --no-deps` (each package's `dependencies[].name` is the real package name and includes target-specific entries). Share the change with W-R-7.
- Conditional impact: a future dependency on an earlier-published sibling that is declared under `[target.*]` or renamed would let a wrong order pass these tests and fail at publish after earlier uploads. Prevalence: none today. Acceptance check: mutants `cli-canon-gains-target-specific-core-dependency`, `cli-canon-gains-renamed-core-dependency`, `ir-target-dep-on-canon`, `ir-renamed-dep-on-canon` are killed. Effort: hours.

### W-R-6: strengthen the verified-args test. Finding F-9.

- Type: TEST. Disposition: FOLLOW_UP. PROPOSED.
- Edit: assert that `wesley-core` is in the args as well (the filter covers only dependency-free crates), and that `--no-verify` is absent. Acceptance check: mutants `r2-core-dropped-from-verified-package-args` and `verified-package-args-gain-no-verify` are killed. Effort: minutes. Note: the test name says "without dependencies"; W-R-1's wording about core being verified rests on the args, not on this test, until this lands.

### W-R-7: tie `PUBLISH_CRATES` to the workspace's publishable members. Finding F-10.

- Type: TEST. Disposition: FOLLOW_UP. Pre-existing. PROPOSED.
- Edit: a test over `cargo metadata --no-deps` asserting that packages with publishing not disabled equal the `PUBLISH_CRATES` names (`wesley-wasm` has `publish = false`). Acceptance check: mutant `remove-bin-entry` is killed by the `release_crates` tests themselves. Shares its metadata reader with W-R-5. Effort: hours.

### Not a repair: "next release" wording (Holmes H-F-4, my W2-F-2)

INFORMATIONAL, no adverse consequence, so not listed as a repair. The following sentence states the general rule.

### Contributor-facing gap (my first deposition, UNKNOWN)

A contributor adding a crate is not told in one place which files list the set (PUBLISH_CRATES, VERIFIED_PACKAGE_ARGS if dependency-free, the workflow loop at release-crates.yml line 226, `.continuum/release.yml`, RELEASE.md lines 8, 39 and Listing 4.1, docs/README.md, docs/architecture.md). The new tests catch two of these. I did not search for an existing contributor guide, so I record this as an unexamined contract, not a finding.

## Probe Triage

Mutant sources: Moriarty M-A-3 (EXECUTED by Moriarty), Holmes (EXECUTED by Holmes), blind pass (EXECUTED by blind). I report them as REPORTED. Patch digests are the prefixes those reports give.

| ID | Probe | Outcome (reported) | Disposition | Rationale and destination |
| --- | --- | --- | --- | --- |
| W-P-1 | `cli-canon-removed-from-verified-package-args` (9c8e2019; Holmes `r2-...`, blind `canon-missing-from-verified-args` same digest) | KILLED by `every_crate_without_dependencies_is_verified_before_any_upload`, expected message | ARCHIVE | The maintained test already expresses the contract; the mutant is calibration. Three witnesses with one patch digest are one experiment replayed, not independent evidence. |
| W-P-2 | `verified-package-args-misname-cli-canon` (501d9ccc) | KILLED, same test | ARCHIVE | Same test, same message. |
| W-P-3 | `core-before-ir-with-edge-dropped` (257b9160) and `cli-canon-gains-undeclared-core-dependency` (55a89ef4), the round 1 survivors | KILLED by the manifest tests | ARCHIVE | They validate the repair of F-6; the tests exist now. Retain the patches as the calibration record for W-R-5. |
| W-P-4 | `core-published-before-ir`, `cli-canon-removed-from-publish-set`, build/optional/workspace-inherited/dev-dependency variants, `ir-gains-core-dev-dependency`, `r2-emit-rust-drops-codec-edge`, blind B-A-1..B-A-3, B-A-6 | KILLED, each on the intended assertion | ARCHIVE | Calibration only. |
| W-P-5 | `cli-canon-published-last` (108cceae) control, valid topological order | PASSED 30 tests, as it should | ARCHIVE | Shows the ordering test does not reject a valid order, so the manifest-based oracle is not simply "cli-canon first". |
| W-P-6 | `cli-canon-gains-target-specific-core-dependency` (f0d90696; Holmes 2b467ba4; blind `ir-target-dep-on-canon` f113852f) | SURVIVED | MINIMIZE_THEN_PROMOTE | Promote as a regression with W-R-5; the minimal form is a manifest with a `[target.'cfg(unix)'.dependencies]` sibling and the expectation that the declared table includes it. Note the oracle: the correct result is a failure naming the crate, not a pass. Not validated until it is seen to fail on the old reader and pass on the repaired one. |
| W-P-7 | `cli-canon-gains-renamed-core-dependency` (f47b2d8a; Holmes 6ae758c6; blind `ir-renamed-dep-on-canon` 5a8b6fa2) | SURVIVED | MINIMIZE_THEN_PROMOTE | Same destination and oracle as W-P-6, with `package =`. |
| W-P-8 | `verified-package-args-gain-no-verify` (6381b4c8) | SURVIVED | MINIMIZE_THEN_PROMOTE | Promote with W-R-6 as an args assertion. |
| W-P-9 | `r2-core-dropped-from-verified-package-args` (dd2e4bb6) | SURVIVED | MINIMIZE_THEN_PROMOTE | Promote with W-R-6. Note it is an honest limit of the test as named, but it matters for the sentence in W-R-1. |
| W-P-10 | `remove-bin-entry` (89f1dc94) | SURVIVED the four `release_crates` tests; killed incidentally by nine `release_manifests` tests in the full suite | MINIMIZE_THEN_PROMOTE | Promote with W-R-7; the destination is a set-completeness test. Because the full suite already catches this one mutant, severity of the gap is low. |
| W-P-11 | Moriarty's first mutant run (`runs-setup-git-test/`: shared target dir, stale test binary, `git_revision_exists...` failing in exported copies) | Every run FAILED including the control | ARCHIVE (faulty probe) | Archived with its correction (M-A-2, rerun M-A-3 with `cargo clean -p xtask` per copy). It cannot support any finding. The hazard is worth keeping with the mutant records: replaying these against the manifest tests needs a forced xtask rebuild per copy, because `CARGO_MANIFEST_DIR` is compiled in. |
| W-P-12 | Packaging, tarball build and crates.io lookups (Holmes, Moriarty, blind) | Package builds; packaged tests and doctest fail from the tarball; token facts as of 2026-12-09 | ARCHIVE; packaged-tests part RETAIN_IN_SPECIALIZED_SUITE only if #1120 chooses to make packaged tests pass | Evidence for F-3 and for the token paragraph. The crates.io lookups are time-bound. |

Every survivor above has an expected failure that follows from the contract (order must respect the manifest; args must keep verification on and include the crates the text says), not from the current implementation. Calibration statuses are PROPOSED; none has been run against a repaired test.

## Limits

- No execution by me. I did not re-run any mutant, did not read the full Holmes/Moriarty/blind logs, and rely on their reported outcomes.
- The PR body used is the round 1 snapshot; the live body may differ. W-R-2's text is a proposal for the author to adjust, and its mutation-check line is deliberately left for the author to fill.
- The temporary-registry sentence in W-R-1 is retained from the original text and not independently confirmed.
