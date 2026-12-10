# WATSON_REPAIRS: wesley-pr1114-r1 (recall)

Plain voice. Head 96ccff0c03d7930917d3b3f90025a2e513154fbf. My first deposition (WATSON_FIRST.md) is unchanged. Prior exposure now: I read HOLMES.md, MORIARTY.md and the front office's provisional adjudication (F-1 to F-6). I re-read RELEASE.md L9, L39, L68, crates/wesley-cli-canon/src/lib.rs L1-15 and its tests' include_str! lines at head. I ran nothing. I did not re-query crates.io; the registry state (wesley-ir and wesley-core exist; wesley-cli-canon and wesley-bin return 404) is REPORTED by Holmes (H-F-1, lookup) and Moriarty (M-A-6, 2026-12-10T02:53Z, EXECUTED by Moriarty). Proposed text below is PROPOSED, not validated, and nothing was applied to the repository.

ID mapping: F-1 = H-F-1 = M-F-2 = W-F-1. F-2 = H-F-2 = W-F-2 (Moriarty M-A-7). F-3 = H-F-3 = M-F-3 = W-F-5. F-4 = H-F-4 = M-F-4 = W-F-3. F-5 = H-F-5 = M-F-4 = W-F-4 (docs/README only; README.md stays historical). F-6 = H-F-6 = M-F-1.

## Repair Menu (ordered by impact, then yield per effort)

### W-R-1. Correct the token guidance in RELEASE.md (F-1)
- Finding: F-1. Type: DOC. Disposition: REQUIRED_REPAIR. Scope: THIS_CHANGE.
- Reader and wrong action: the person who provisions or checks `CARGO_REGISTRY_TOKEN` before the next release. Following RELEASE.md L68, they give the token create rights for `wesley-ir` only. `wesley-ir` already exists on crates.io; `wesley-cli-canon` and `wesley-bin` do not. The publish job uploads `wesley-ir`, then crates.io refuses to create `wesley-cli-canon`, and the release stops half-published at a tag that cannot move.
- Violated criterion: "RELEASE.md and docs match the implemented behavior" and the release-pipeline acceptance bar. The PR changed this paragraph (six to seven) while leaving a sentence that is false for the crate it adds.
- Concrete edit, RELEASE.md L68. Replace the two sentences
  "The first run that publishes `wesley-ir` needs a token authorized to create `wesley-ir` and update the other crates. Subsequent releases need update permission for all seven crates."
  with
  "A crate's first publication creates it on crates.io, so the token must be allowed to publish new crates as well as new versions. The next release is such a run for `wesley-cli-canon` and `wesley-bin`, which are not on crates.io yet. The other five crates already exist and only need update permission. Once all seven exist, a release needs update permission for all seven. Publishing is irreversible, and the job publishes in the order above: if crates.io refuses to create a crate, the crates before it are already published."
- Fact check of the new wording against evidence:
  - "wesley-cli-canon and wesley-bin are not on crates.io": 404 on both per Moriarty M-A-6 and Holmes H-F-1. These are point-in-time facts (2026-12-10) and will go stale after the release, so the sentence is phrased as "the next release" and should be reworded or dropped after that release (see dependency).
  - "The other five exist": wesley-ir and wesley-core are confirmed by both reports. wesley-emit-codec, wesley-emit-rust and wesley-emit-typescript are confirmed by README.md L57-66 (published with 0.4.0-alpha.2, links to crates.io) but I have no registry lookup of my own for them. UNVERIFIED by me. The minimal safe wording avoids naming them: replace "The other five crates already exist and only need update permission" with "The crates that already exist only need update permission."
  - "published in the order above": RELEASE.md L9 lists the order, and `publish.rs` iterates PUBLISH_CRATES (SOURCE). Holds.
  - "may be refused ... crates before it are already published": consistent with the existing recovery sentence that follows, which I propose to keep unchanged ("If crates.io rejects an upload, correct the credential and re-run the failed job...").
  - I did not check which crates.io token scope names exist ("publish-new" / "publish-update" in the crates.io token UI). The wording therefore uses plain words, not scope names. Adding scope names would be a new unverified claim.
- Alternative minimal wording if the maintainer prefers fewer time-bound claims: "A crate's first publication creates it, so the token must be allowed to publish new crates. Check which of the seven are already on crates.io before the run (Listing 4.1 does this for a released version); the token needs create rights for each one that is not, and update rights for the rest."
- Effort: about 10 minutes, one paragraph. Dependencies: none. A later change after the release should drop the time-bound sentence.
- Acceptance check: a reader who has only RELEASE.md can state that the token must be able to create `wesley-cli-canon`; no sentence in RELEASE.md says "seven" without matching the xtask list. Validation: PROPOSED (wording checked against the cited evidence only; no reader trial).

### W-R-2. Say where wesley-cli-canon's package is first checked (F-2)
- Finding: F-2. Type: DOC (alternatively CODE, see below). Disposition: FOLLOW_UP. Scope: THIS_CHANGE or FOLLOW_UP, maintainer's choice. Not required: the crate verifies today (Moriarty M-A-4, EXECUTED), and no reader would take a wrong action, only be unsure.
- Concrete edit, RELEASE.md L39 last two sentences: after "packages and builds `wesley-ir` and `wesley-core` together" and the registry-verification sentence, change "The publish job packages the emitters and CLI against their released dependencies." to "The publish job packages `wesley-cli-canon`, the emitters and the CLI; none of them is built from a package before the tag." Check: this says `wesley-cli-canon` is not verified before the tag, which matches VERIFIED_PACKAGE_ARGS (`-p wesley-ir -p wesley-core`, SOURCE, repo:xtask/src/release_crates.rs). It would be wrong if the CODE option below is taken.
- CODE option: add `-p wesley-cli-canon` to VERIFIED_PACKAGE_ARGS (it has no sibling dependencies, so it can be verified without the temporary registry). That moves the first build of the tarball before the tag. Effort 30-60 minutes including a test. It changes which command runs in `release-check`; it is not authorized by me and the front office should decide.
- Acceptance: RELEASE.md says correctly where the cli-canon tarball is first built. Validation: PROPOSED.

### W-R-3. Crate README and doc example point outside the package (F-3)
- Finding: F-3. Type: CODE plus DOC. Disposition: FOLLOW_UP. Scope: FOLLOW_UP. The crate publishes cleanly and docs.rs builds (Moriarty M-A-4, Holmes packaged-doc.log); the packaged `cargo test` fails to compile. The same test practice exists in five other crates (Moriarty M-A-4, SOURCE), so this is an existing convention, not a defect new to this PR; the doc example (`src/lib.rs` L8-15, `include_str!("../../../test/fixtures/...")`) is unique to this crate.
- Readers affected: a crates.io consumer who copies the crate-level example (it only compiles inside the repository) and reads the README's `schemas/...` and `test/fixtures/...` paths that are not in the tarball. Wrong action: they look for files that are not there. Low harm.
- Concrete edit options, in order of preference: (a) replace the doc example's `include_str!` with a small inline JSON literal or mark the block `no_run`/`ignore` with inline JSON; (b) in the README, replace the two relative paths with absolute GitHub URLs for the schema and fixture. (c) Leave the tests as they are or add the fixtures with `include`, a policy choice the maintainer owns.
- Effort: 30-90 minutes for (a) and (b). Dependencies: a decision on policy (c). Acceptance: `cargo test --doc` and `cargo test` from the unpacked package pass, or the README no longer names files that are absent. Validation: PROPOSED.

### W-R-4. Align the .continuum/release.yml publish order with xtask (F-4)
- Finding: F-4. Type: DOC (config). Disposition: FOLLOW_UP. Scope: THIS_CHANGE is cheap (one line move). No in-repo code reads the file (Moriarty M-A-1, Holmes), so nobody would act wrongly today; commit da6d213a's message says "in dependency order" and the two orders differ, which could mislead a reader of the config.
- Concrete edit: in `.continuum/release.yml` `publish.registries[0].packages`, put `wesley-ir` before `wesley-cli-canon`. Separately (pre-existing, not from this PR): `verify: cargo info {package}@{version}` lacks `--registry crates-io`, which RELEASE.md says is needed. Effort 5 minutes. Acceptance: the list order equals PUBLISH_CRATES order. Validation: PROPOSED. Limit: I do not know whether an external Continuum tool consumes this file or its order.

### W-R-5. List wesley-cli-canon in docs/README.md (F-5)
- Finding: F-5. Type: DOC. Disposition: FOLLOW_UP. Scope: THIS_CHANGE (cheap) or FOLLOW_UP.
- Concrete edit: docs/README.md L17, add "[CLI Canon](../crates/wesley-cli-canon/README.md)" to the "Library users can go directly to" list. Effort 5 minutes. README.md L57's "all six crates" describes the 0.4.0-alpha.2 release and is true; do not change it in this PR. It should change with the release/install-line PR; note it there (see dependencies). Acceptance: every published library crate's README is linked from docs/README.md. Validation: PROPOSED.

### W-R-6. Make the ordering test read the real dependency graph (F-6)
- Finding: F-6. Type: TEST. Disposition: FOLLOW_UP. Scope: FOLLOW_UP.
- Reader and wrong action: a contributor who adds a sibling dependency to a crate's Cargo.toml without editing the `dependencies` table; tests pass and the publish job fails midway after irreversible uploads. Not present at head (Moriarty M-A-3).
- Concrete edit: assert that each crate's table entry equals its sibling path/version dependencies from the manifests (xtask already parses them in release_manifests.rs), or from `cargo metadata`. Effort 1-3 hours. Acceptance: both Moriarty mutants (`core-before-ir-with-edge-dropped`, `cli-canon-gains-undeclared-core-dependency`) fail. Validation: PROPOSED.

### Contributor guidance (not a finding, listed for completeness)
Nothing was found to be wrong; there is no page that lists the places to update when a crate is added (my first deposition). I do not require it. If wanted, a short "Adding a crate" list in RELEASE.md (xtask list, workflow loop, Listing 4.1, count words, architecture table, `.continuum/release.yml`, docs/README.md, token create rights) would address it. Disposition: FOLLOW_UP, optional, no adverse consequence identified beyond what W-R-1 and W-R-4/5 cover.

## Dependencies and ordering
- W-R-1 stands alone and is the only required repair. W-R-2 wording depends on whether the CODE option is taken. W-R-4 and W-R-5 are independent one-line edits. After the next release, W-R-1's time-bound sentence and README.md's six-crate table need a follow-up edit in the release PR.
- Audiences checked before saying "nothing to do" for each non-required item: maintainer (W-R-2, 4), contributor (W-R-4, 5, 6), crates.io consumer (W-R-3, 5). None has an adverse consequence meeting the REQUIRED_REPAIR rule.

## Probe Triage

| ID | Probe (source) | Disposition | Rationale and destination |
| --- | --- | --- | --- |
| W-P-1 | Mutant `cli-canon-removed-from-publish-set` (Moriarty; Holmes `mutant-remove-canon.log` is the same fault by hand) | ARCHIVE | KILLED by the existing membership test. The maintained test already expresses the contract; no new test. Calibration evidence only. Both authors agree; the two runs use different patches, so do not merge their names without comparing digests. |
| W-P-2 | Mutant `core-published-before-ir` (Moriarty; Holmes `mutant-core-before-ir.log`) | ARCHIVE | KILLED by the existing ordering test ("wesley-core must be published after wesley-ir"). Already covered by the maintained test. |
| W-P-3 | Mutant `core-before-ir-with-edge-dropped` (SURVIVED) | MINIMIZE_THEN_PROMOTE | Extract with W-R-6: a test that compares the table to the manifests would fail on it. Oracle follows from the contract (order respects the real dependencies), independent of the implementation. Validate by re-running it, expecting failure on the new test and pass on the control. Cost: small, as the xtask test suite already runs it. |
| W-P-4 | Mutant `cli-canon-gains-undeclared-core-dependency` (SURVIVED) | MINIMIZE_THEN_PROMOTE | Same destination (W-R-6). Note it changes Cargo.toml and Cargo.lock; the promoted test should build its fixture manifest in a temporary directory rather than mutate the real tree. |
| W-P-5 | Control mutant `cli-canon-published-last` (valid order, passes) | ARCHIVE | Negative control for W-P-3 and W-P-4. Keep it as evidence that the promoted test does not reject a valid order. |
| W-P-6 | Packaged tarball `cargo test` / `cargo test --doc` failures (Moriarty `tarball-test.*`, Holmes `packaged-*.log`) | RETAIN_IN_SPECIALIZED_SUITE (proposed) | Only if the maintainer decides packaged tests must pass; then a package-and-test check in the release workflow with the `wesley-ir` control. Otherwise ARCHIVE as evidence for F-3. Do not promote as a unit test: it needs network and a full build. |
| W-P-7 | `cargo package -p wesley-cli-canon` with verification, exit 0 (Holmes, Moriarty) | ARCHIVE | Passing run; the contract is covered by W-R-2's CODE option if taken. |
| W-P-8 | crates.io name and category lookups (Moriarty M-A-6; Holmes) | ARCHIVE | Point-in-time registry facts; they will go stale and cannot be a maintained test. They support W-R-1's wording only on the stated date. |

All destinations are PROPOSED; none is a maintained or validated test. Mutation calibration (Moriarty) is not a reproduction of the author's historical RED, which Moriarty notes is not in the commit history.

## Limits
Source reading plus the other roles' reported results. I did not re-run any probe, query crates.io, or check crates.io token scope names. The statement that the three emitter crates exist on crates.io rests on README.md, not on a registry lookup of mine. The proposed wording is unvalidated by a reader trial.
