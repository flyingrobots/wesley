# Watson first deposition, round 2 (delta), case wesley-pr1114-r2

Phase: initial inquiry (delta). Plain voice. No probes run (no cargo). No repairs prescribed.
Target: flyingrobots/wesley PR #1114 at eb3bc1bea1608368db1290c13c35f97c26ad247f, delta from 96ccff0c03d7930917d3b3f90025a2e513154fbf.

## Declarations

- Read: the packet; the round 1 CASE_FILE.md (I read it, for orientation, as permitted); `git diff 96ccff0c..eb3bc1be` in tree-head; RELEASE.md in full; xtask/src/release_crates.rs, package_archives.rs and the start of publish.rs; .continuum/release.yml lines 95-125; crates/wesley-cli-canon/Cargo.toml; docs/README.md line 17; a grep for stale wording ("two archives", "six", "seven", etc.).
- Not read: sibling round 2 reports, the blind pass, round 1 Watson files (only the case file's summary of them).
- Ran: git diff, cat, grep. No cargo, no network. Nothing modified.
- Prior exposure: none of the round 1 deposition text; I know its findings only through the case file.
- Basis for all observations below: SOURCE (reading bytes), plus INFERENCE where stated.

## Audience

Maintainer who cuts the release (follows RELEASE.md); contributor adding a crate to the published set; docs reader looking for library crates.

## Delta summary

Round 2 changes six commits' worth into five files: `.continuum/release.yml` (order), `RELEASE.md` (line 68 token paragraph), `docs/README.md` (link), `xtask/src/release_crates.rs` (wesley-cli-canon added to `VERIFIED_PACKAGE_ARGS`, doc comment edited), `xtask/src/release_crates/tests.rs` (tests now derive dependencies from manifests; new pre-upload verification test).

## Per-repair check from the reader's view

### R-1: RELEASE.md line 68 token wording

New text: "A crate's first publication creates it on crates.io, so that run needs a token allowed to publish new crates. The next release creates `wesley-cli-canon` and `wesley-bin`, which are not on crates.io yet, and updates the other five, so its token needs both permissions. Once every crate exists, a release needs update permission only."

As the release operator I can tell what to provision: a token that can create and update. I know which two crates are new and that the other five are updates. The old stale clause (only the first `wesley-ir` run needs create) is gone. Count check: 2 new + 5 updated = 7, consistent with the seven-crate list at line 8. Two caveats for the reader:
- The statement that `wesley-cli-canon` and `wesley-bin` "are not on crates.io yet" is a point-in-time claim. I cannot verify it from the tree (round 1 recorded 404 lookups on 2026-12-09). After that release, the sentence "the next release creates ..." goes stale unless someone edits it; "Once every crate exists" covers the later state, so the paragraph reads correctly afterward apart from the word "next". INFORMATIONAL.
- The paragraph does not say that a refused creation after earlier crates are uploaded leaves a partial publish. It does say "If crates.io rejects an upload, correct the credential and re-run the failed job ... the job skips versions already visible", which tells the operator the recovery. I could follow that.

Verdict from reader's view: the R-1 wording is clear and I would take the right action (provision a create-and-update token).

### R-5: docs/README.md link

Line 17 now lists IR types, CLI Canon, compiler kernel, CLI, codec planner, Rust emitter, TypeScript emitter: seven links, one per published crate. The new link `../crates/wesley-cli-canon/README.md` points to a file that exists at head (I read its first lines after drafting: heading `wesley-cli-canon`). The list order puts CLI Canon second, which matches release order and reads fine.

### RELEASE.md line 39 (what release-check covers)

Line 39 still says `release-check` "packages and builds `wesley-ir` and `wesley-core` together. Cargo verifies the core package against the packaged IR from a temporary registry before either crate is available on crates.io. The publish job packages the emitters and CLI against their released dependencies."

The commit that added `wesley-cli-canon` to `VERIFIED_PACKAGE_ARGS` did not touch this line (the RELEASE.md diff in the delta is line 68 only). `run_release_artifact_check` runs `cargo` with `VERIFIED_PACKAGE_ARGS`, and `release-check` uses it (per the line itself, and package_archives.rs line 13). `VERIFIED_PACKAGE_ARGS` now packages three crates in one command: `wesley-ir`, `wesley-cli-canon`, `wesley-core`. So the documentation says two crates, the code verifies three. As a maintainer reading line 39 I would conclude that cli-canon is not verified before upload and that the "emitters and CLI" are the only ones packaged by the publish job, so `wesley-cli-canon` appears in neither place. That is the exact gap round 1 F-2 described, and the code changed to close it but the sentence did not follow. This is a stale claim (W2-F-1, below).

A secondary imprecision in the same sentence: "Cargo verifies the core package against the packaged IR from a temporary registry" remains true for core and ir; `wesley-cli-canon` has no workspace dependencies (empty `dependencies` in PUBLISH_CRATES), so it does not need that mechanism, and the sentence gives the reader no way to know how cli-canon is checked. That is part of the same finding.

### .continuum/release.yml package order

Now: wesley-ir, wesley-cli-canon, wesley-core, wesley-emit-codec, wesley-emit-rust, wesley-emit-typescript, wesley-bin. This matches `PUBLISH_CRATES` in xtask, the list in RELEASE.md line 8, the `for crate in` loop in RELEASE.md Listing 4.1, and the loop in release-crates.yml line 226 (same seven names in the same order). I see no disagreement among the five places. The verify line `cargo info {package}@{version}` is unchanged (round 1 F-4 flag point; not part of this delta).

## Stale claim and count sweep

- "two archives": the doc comment on `VERIFIED_PACKAGE_ARGS` was changed from "these two archives" to "these archives". No other "two archives" remained in the tree by my grep (grep restricted to common doc/source types; some greps returned a shell glob error on one include pattern but a second pass without include globs returned results).
- "six": remaining hits are README.md line 57 ("publishes all six crates below"), describing the already-published 0.4.0-alpha.2; round 1 ruled it historical. I did not find other "six crates" or "six published" in the tree outside CHANGELOG.
- "seven": RELEASE.md lines 8, 39, 66 (publishes the seven crates), 68 area, and 4.1 confirmation line agree.
- RELEASE.md line 39 "wesley-ir and wesley-core together": stale (see above).
- The module doc line "Published crates in dependency order." is still accurate.
- The test name `every_crate_without_dependencies_is_verified_before_any_upload` states the rule it enforces: crates with no workspace dependencies must appear in the pre-upload package args. This is a code comment/test-name consistency point only; it matches `VERIFIED_PACKAGE_ARGS` having ir and cli-canon (the two dependency-free crates) plus core.

## Findings

### W2-F-1 (candidate), RELEASE.md line 39 says release-check packages two crates; code now packages three

- Status: CONFIRMED by source reading. Basis: SOURCE.
- Impact: trigger: maintainer reads line 39 to learn what is verified before upload -> believes `wesley-cli-canon` is not covered before the first irreversible upload (it is, per code) or that the publish job covers it (it does not mention it) -> may add an unnecessary manual check, or, more likely, trusts a document that no longer matches the implemented behavior. Acceptance criterion 5 ("RELEASE.md and docs match the implemented behavior") is not met for this sentence. Severity: LOW (the doc understates the safety; the wrong action is not harmful). This is a documentation-accuracy point rather than a publish risk.
- Origin: INTRODUCED by this PR (the PR added cli-canon to the verified args; the delta changed the code but not the sentence).
- Disclosure: UNKNOWN (I did not re-read the PR body; round 1 snapshot not refreshed).
- Disposition suggestion: this is a judgment for the front office; I note only that criterion 5 names RELEASE.md.

### W2-F-2 (informational), "next release" wording in the token paragraph

- Status: CONFIRMED. Basis: SOURCE. Severity: INFORMATIONAL. Point-in-time phrase "The next release creates ... which are not on crates.io yet" will be wrong after that release; the following sentence ("Once every crate exists...") makes the general rule clear. No wrong action I can identify. Included for completeness.

## Per-perspective answers

- Maintainer following RELEASE.md: Section 1 step 4 line (line 39) misdescribes release-check coverage (two crates named, three verified). Section 3 token paragraph (R-1) is now clear and I know what to do. Sections 2, 3, 4 and Listing 4.1 agree on seven crates in one order. I can cut the release; I could be misled about what is verified before upload by line 39.
- Contributor adding a crate: PUBLISH_CRATES, VERIFIED_PACKAGE_ARGS, the tests, .continuum/release.yml, the workflow loop, RELEASE.md and docs/README.md each list crates, and nothing in the tree (that I read) tells a contributor the full list of places. The new tests (`declared_dependencies_match_the_manifests`, ordering from manifests, `every_crate_without_dependencies_is_verified_before_any_upload`) will fail with messages naming the crate and the problem, which helps: a contributor who adds a dependency-free crate gets "X is not in the pre-upload package verification", and one who gets the dependency table wrong gets "X dependencies differ from its Cargo.toml". They do not tell the contributor about the docs, workflow loop, RELEASE.md list or continuum file. I cannot tell from the documents I read whether a contributor guide for adding a crate exists elsewhere (I did not search for one). UNKNOWN.
- docs reader: docs/README.md now lists all seven crates. I can find CLI Canon.
- crates.io consumer of wesley-cli-canon: Cargo.toml has description, license, readme, repository, homepage, documentation, keywords, categories. I read nothing here that would confuse a consumer. I did not inspect the packaged tarball.

## Checks not made / limits

- No cargo, so the claims that tests pass and that cli-canon verifies in the pre-upload args are read from source, not executed.
- I did not open the cli-canon README, the full PR body, CHANGELOG beyond a grep, or the other workflows (release-autotag.yml, release-guard) at head in this round; round 1 covered them and the delta did not touch them.
- crates.io state ("not on crates.io yet") is not verifiable from the tree; I rely on round 1's recorded lookups.
- This is a simulated reader assessment, not a usability study.

## Summary answer

R-1 and R-5 as I read them are fixed. The `.continuum/release.yml` order now agrees with every other list. RELEASE.md line 39 was not updated when `wesley-cli-canon` joined the verified package args and still names only `wesley-ir` and `wesley-core`; I could tell from the code, but not from the document, what is verified before upload.
