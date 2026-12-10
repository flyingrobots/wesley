# Decision check: wesley-pr1114-r1

Plain voice. Phase: decision check. Head 96ccff0c03d7930917d3b3f90025a2e513154fbf, base 4a9b8a91c79142d504bec45305dccf5e326c4072.

## Reviewer basis

- Actual basis: FRESH_AGENT. This was a new context with no exposure to the PR, the case or the testimony before this check. I did not author the PR, the testimony or the draft case.
- Author overlap: none known. The PR author's session may share the same human principal (header).
- Read: the checker packet; the draft `case/CASE_FILE.md` (sha256 e11f739c…a0e123, input digest 2b877876…7aba1); `case/ERRATA.md` (empty); `case/FINDINGS_PROVISIONAL.md`; `evidence/holmes/HOLMES.md`; `evidence/moriarty/MORIARTY.md`; `evidence/watson/WATSON_FIRST.md` and `WATSON_REPAIRS.md`; the PR body snapshot; `header.json`. In tree-head: the full base...head diff, `RELEASE.md` L60-75, `README.md` L50-75, `docs/README.md` L15-19, `xtask/src/release_crates.rs`, `xtask/src/publish.rs` L1-200, `xtask/src/package_archives.rs` L7-20, `xtask/src/main.rs` L84-96, `.continuum/release.yml` L95-115, `.github/workflows/release-crates.yml` (step outline), `.github/workflows/rust-native.yml` L135-151, `crates/wesley-cli-canon/Cargo.toml` and `src/lib.rs` L1-20, the four commit messages. I spot-checked Holmes's RED/GREEN logs and Moriarty's mutant patches, outputs and digests.
- Ran (EXECUTED in this check, artifacts under `evidence/checker/`):
  - Read-only crates.io API GETs for all seven crates, generic User-Agent, at 2026-12-10T02:58:11Z (`cratesio/summary.txt` b28e180e…6ac6 and per-crate JSON).
  - `cargo metadata --no-deps --offline --locked --format-version 1` in tree-head (`metadata.json` 77ee67a8…873e), and a Python check of the publish order against every sibling dependency.
  - Read-only `gh` queries of past `release-crates.yml` runs and the failed log of run 47142408031 attempt 1 (`past-release-runs.json` 3bdeccc0…c071; `run-47142408031-attempt1-failed.log` 11890034…7085; the token appears only as GitHub's `***` mask).
  - `git grep` across the whole tree-head for "six", "seven", crate-name sequences, `-p wesley-` enumerations, `PUBLISH_CRATES`, `VERIFIED_PACKAGE_ARGS`, and crate paths in `.github`, `scripts`, root config files, `xtask`.
- Not run: `cargo package`, `cargo publish --dry-run`, preflight, release-check or any workflow. I rely on the investigators' saved packaging logs for that, and I read them. I made no edits to any worktree; `git -C tree-head status --short` was empty after my runs.
- Isolation: local macOS, no sandbox, network on, no credentials read or used.

## Checked IDs

### Item 1. RELEASE.md L68 is stale, and wesley-cli-canon is not on crates.io

HOLDS.

- `repo:RELEASE.md#L68@817fa11f747b4b3a57ee9dfd1c30e5f4580301a8` (blob at head) reads: "The first run that publishes `wesley-ir` needs a token authorized to create `wesley-ir` and update the other crates. Subsequent releases need update permission for all seven crates."
- crates.io at 2026-12-10T02:58:11Z: wesley-ir 200 (only version 0.4.0-alpha.2); wesley-core, wesley-emit-codec, wesley-emit-rust and wesley-emit-typescript 200 (max 0.4.0-alpha.2); wesley-cli-canon 404; wesley-bin 404. So "the first run that publishes wesley-ir" is already past, and the next release must create two crates, not one. "Update permission for all seven" is false for that release.
- New corroborating evidence (EXECUTED, read-only gh). The previous release, v0.4.0-alpha.2 (run 47142408031), failed on attempt 1 in "Publish crates" with `the remote server responded with an error (status 403 Forbidden): this token does not have the required permissions to perform this action` while uploading wesley-ir, which was then a new crate (its only crates.io version is 0.4.0-alpha.2). Attempt 3 succeeded. This failure mode has therefore occurred in practice. It does not show what the current token's scopes are. Last time the failure came at the first crate, before any upload. Next time wesley-ir is an update, so it uploads first and the refusal comes at wesley-cli-canon, second in `PUBLISH_CRATES` (`xtask/src/publish.rs` L40-55).

### Item 2. Nothing else lists or counts six published crates

HOLDS, with one exception that bears on F-5 (see F-5 below).

- "six" (case-insensitive, whole word, excluding CHANGELOG): README.md L57 (historical 0.4.0-alpha.2 statement, its table names the old `wesley-cli` crate), plus four unrelated uses (ADR-0001 L87, RFC 0001 L80, rust-standard L336, testing-standard L330). "seven" appears only in RELEASE.md L9/39/66/68/94, architecture.md L3, and unrelated uses (RFC 0001 L505, rust-standard L384/L392, which count workspace members).
- Files that name both wesley-ir and wesley-emit-typescript: `.continuum/release.yml`, `release-crates.yml`, CHANGELOG, Cargo.lock, Cargo.toml, README.md, RELEASE.md, `docs/README.md`, `docs/architecture.md`, `xtask/src/release_crates.rs`. Of these, all release machinery lists seven. Cargo.toml `members` is the workspace list, not the publish list.
- `PUBLISH_CRATES` is the only list in xtask. Its consumers are publish.rs (execute loop, plan, dry run), package_archives.rs (`check_package_file_sets`), release_manifests.rs, release_files.rs and package_readme.rs (docs-check README link check). Other hardcoded names in xtask are the wesley-bin `src/main.rs` special case, lean_core (wesley-core only), and test fixtures. No test asserts a count.
- `release-autotag.yml` names no crate. It runs `cargo xtask release-check` (L134). `.github/workflows/pages.yml` path filters and `rust-native.yml` `-p` uses are build/CI scoping, not the publish set. The `minimum-rust` job checks the whole workspace at the workspace MSRV, which covers wesley-cli-canon (`rust-version.workspace = true`). `scripts/` contains no publish list.
- Exception: `docs/README.md` L17 links the READMEs of exactly the six previously published crates (ir, core, bin, codec, rust, typescript) and omits wesley-cli-canon. It gives no count, but it is a docs location that enumerates the published crates (it includes the CLI and excludes the unpublished wesley-wasm).

### Item 3. The order ir, cli-canon, core, ... respects the real dependencies

HOLDS. Basis: EXECUTED (cargo metadata, all dependency kinds).

- Sibling dependencies: ir none; cli-canon none; core→ir; codec→core; rust→core, codec; typescript→core, codec; bin→core, rust, typescript (all normal, no dev or build). wesley-wasm→core (unpublished). Nothing depends on cli-canon.
- The script found no violation for the seven-crate order. The declared `dependencies` fields in `release_crates.rs` L19-55 equal these edges.
- `.continuum/release.yml` order (cli-canon, ir, core, …) is also a valid topological order.

### Item 4. Severity, disposition and missing findings

#### F-1 (MODERATE, REQUIRED_REPAIR): HOLDS

- Status CONFIRMED is supported by source and by my registry lookup.
- Adverse-consequence rule: the impact chain names (a) acceptance criterion 5 ("RELEASE.md and docs match the implemented behavior") and (b) a named audience, the release operator, who would provision a token as the text describes. It qualifies for REQUIRED_REPAIR.
- MODERATE is defensible. The trigger leads to a partial, irreversible state: the new wesley-ir version is uploaded and the rest of the set is not. Recovery is documented at L68 ("correct the credential and re-run"), and `publish.rs` L41-50 skips indexed versions, so the impact is bounded and not HIGH. The historical 403 shows the trigger is realistic. This is prevalence, not severity.
- Origin note: the wesley-ir clause was already stale on base (wesley-ir was created on 2026-12-03, before this PR). The case's origin split (INTRODUCED for cli-canon, pre-existing for wesley-bin) is fair. It could also record the stale wesley-ir clause as PRE_EXISTING.
- Requested addition: add the run-47142408031 attempt-1 evidence to F-1's sources and prevalence.

#### F-2 (LOW, FOLLOW_UP): HOLDS

- Source confirms the mechanism. `VERIFIED_PACKAGE_ARGS` is `-p wesley-ir -p wesley-core` (`release_crates.rs` L4-11).
- The gauntlet runs `release-guard`, `cargo test --workspace --all-features`, `release-artifacts` and `package-crates` (a list-only check). The non-execute `publish-crates` dry run, which would verify cli-canon because it has no dependencies, is not invoked by any workflow or RELEASE.md step.
- RELEASE.md L39 omits cli-canon but states nothing false. Today the tarball verifies (Holmes `package-verify-cli-canon.log`, exit 0). No criterion is violated and no reader is led into a wrong action, so FOLLOW_UP is correct under the rule.
- It is cheap, and the maintainer may prefer to take W-R-2 now.

#### F-3 (LOW, FOLLOW_UP): HOLDS, with a note

- Criterion 4 lists "README, packaged files, builds from the packaged tarball". Packaging with verification and the tarball build pass. Tests and the doctest fail to compile from the tarball (Holmes and Moriarty logs), README names paths absent from the package, and five other published crates follow the same test practice.
- "Package and publish cleanly" is met. The case should say in one line why compile failures of packaged tests do not count as "packaged files" failing criterion 4: Cargo's publish verification compiles only the library, and the practice is project-wide.
- The `//!` example at `src/lib.rs` L8-15 is unique to this crate and will render on docs.rs with a repository-relative `include_str!`. That is a consumer-visible oddity, LOW.

#### F-4 (LOW, FOLLOW_UP): HOLDS

- Membership agrees with the other lists. The order differs, but it is valid. Commit da6d213a says "in dependency order", which is true for this order.
- No in-repo code reads the file (grep: only the comment at autotag.rs L114). The verify line without `--registry` is pre-existing.
- Criterion 2's wording ("every place that enumerates … agrees") is about the crate set, so FOLLOW_UP is consistent. It is a one-line move if the author wants the mirrors identical.

#### F-5 (LOW, FOLLOW_UP): FAILS

- Criterion 2 reads: "No release check or workflow is left listing six crates: every place that enumerates or verifies the published crates agrees (…, RELEASE.md, docs, and any others found)." It names docs explicitly and asks for every enumerating place.
- `repo:docs/README.md#L17@96ccff0c` enumerates the published crates (the six that were published, CLI included, unpublished wasm excluded) and now disagrees with the seven-crate set.
- The case's decision relevance ("No release check or workflow lists six; navigation omission only") reads only the first clause of the criterion and drops "docs". Under the adverse-consequence rule, a CONFIRMED finding whose chain names (a) a recorded acceptance criterion violation qualifies for REQUIRED_REPAIR whatever its severity. LOW does not bar it.
- Recommendation: rule F-5 REQUIRED_REPAIR with W-R-5 (add `[CLI Canon](../crates/wesley-cli-canon/README.md)` to docs/README.md L17), scope THIS_CHANGE, and add it to the path to READY.
- Alternatively, the front office may record an explicit ruling that docs/README.md L17 is a navigation list and not an enumeration of "the published crates". It must then give the basis, because the list's membership tracks the published set exactly.
- README.md L57 remains correctly excluded: it states what a past release published, and it names `wesley-cli`, not `wesley-bin`.

#### F-6 (LOW, FOLLOW_UP): HOLDS

- Both surviving mutants reverify by digest (`mutants/patches.sha256` matches my shasum of all five patches), and their outputs show all test binaries passing.
- The order is correct today (item 3). No criterion is violated, because criterion 6 is about behavioral tests, and these tests are behavioral.
- The PR body sentence "asserts every crate comes after its dependencies" means declared dependencies. That is a slight overstatement relevant to criterion 7, but not one that leads a reader into a wrong action.

#### Missing-finding search

- Publish job timeout versus seven crates: NOT a finding. Past `publish-crates` jobs ran about 6-7 minutes against `timeout-minutes: 30`: v0.3.0-alpha.4 took 5 min 36 s in total with a 29 s "Publish crates" step; v0.4.0-alpha.2 attempt 3 took 7 min 24 s with a 42 s step. One more small crate (dependencies hex, serde, serde_json, sha2, thiserror) adds a dry-run build, an upload and an index poll. In the worst case each crate's index poll is bounded at 30×10 s (`publish.rs` L181-184), and seven worst-case polls would be 35 min. That worst case already existed at six crates (30 min), and observed polls are seconds. This is a pre-existing theoretical bound, not a consequence of this PR. Basis: REPORTED (GitHub run metadata) plus INFERENCE.
- Packaged file list: Holmes `package-list-cli-canon.txt` has Cargo.toml, README.md, src/*.rs, tests/*.rs, Cargo.lock and VCS info, with no stray files. There is no license file, which matches the other crates.
- Workflow steps that enumerate crates differently: only the visibility loop (L226), which lists seven in the xtask order.
- xtask docs-check and README link checks iterate `PUBLISH_CRATES` (package_readme.rs L11). Holmes ran docs-check with exit 0.
- crates.io first-publication limits for two new crates in one run: not examined. I know of no in-repo evidence. I am not raising a hypothesis.
- No new finding.

#### Probe dispositions P-1, P-2, P-3: HOLD

- P-1 is MINIMIZE_THEN_PROMOTE, PROPOSED, tied to FOLLOW_UP F-6. It is not decision-critical, and the mutants are calibrated and reverified by digest.
- P-2 is ARCHIVE.
- P-3 is conditional RETAIN_IN_SPECIALIZED_SUITE or ARCHIVE, PROPOSED.
- None is presented as validated. The case collapses Watson's W-P-1..W-P-8 into three entries without a mapping table. A mapping line would help, but this is not material.

#### Coverage matrix: needs an update

- "workflow 30-minute timeout": now examined by this check (see the missing-finding search).
- "token scope": not examined, but the historical 403 is now on record.

### Item 5. Proposed repair wording (R-1 / W-R-1)

HOLDS on facts. Two refinements are suggested.

Fact checks of Watson's primary wording against my evidence:

- "wesley-cli-canon and wesley-bin, which are not on crates.io yet": true at 2026-12-10T02:58Z (404 for both).
- "The other five crates already exist and only need update permission": the existence part is now verified for all five (200). Watson marked the three emitters UNVERIFIED; my lookup closes that gap.
- "the job publishes in the order above": true (`publish.rs` L40, RELEASE.md L9).
- "if crates.io refuses to create a crate, the crates before it are already published": true in effect. Earlier crates are either uploaded in this run or were already indexed and skipped.
- "Publishing is irreversible": true for a new version of an existing crate, which can only be yanked. It invents no guarantee.

Refinements, optional and not conditions of the check:

- (a) crates.io API tokens can also be restricted to crate names or patterns. A token with new-crate permission whose crate scope does not cover `wesley-cli-canon` or `wesley-bin` would still be refused. Basis: prior knowledge of crates.io scoped tokens, not verified in this case. If the author adds this, it should be phrased without naming UI scope labels unless checked, for example "…allowed to publish new crates, and, if it is limited to certain crate names, those names must include `wesley-cli-canon` and `wesley-bin`."
- (b) The sentence is time-bound. Watson's dependency note says it must be revised in the release PR. The case should carry that as a follow-up, or prefer Watson's alternative, time-independent wording.

Path to READY form:

- The records rule asks the path to READY to name repair IDs tied to finding IDs.
- The draft's path lists only "F-1", and R-1 appears only in the notes.
- It should read: R-1 (DOC, F-1, RELEASE.md L68 per W-R-1). If F-5 is ruled REQUIRED_REPAIR, it should add R-5 (DOC, F-5, docs/README.md L17 per W-R-5).

## Remaining material reassurances checked

- RL-2, "Seven crates in dependency order with cli-canon: SUPPORTED": HOLDS (items 2, 3; `PUBLISH_CRATES` and workflow L220/L226).
- "Nothing lists six: SUPPORTED within the release machinery": HOLDS as scoped. But criterion 2 is not limited to the release machinery (F-5).
- "Package cleanly: SUPPORTED for publish": HOLDS on investigators' executed logs, which I read but did not rerun.
- "PR RED/GREEN claims reproduced": HOLDS. Holmes `base-list-with-new-tests.log` shows membership FAILED with the quoted message and ordering ok. The head log shows both ok. These reproduce the claim; they are not the author's historical run, which the commits do not contain.
- "Tests are behavioral": HOLDS (`tests.rs` asserts over `PUBLISH_CRATES` data).
- PR body continuum claims (adds wesley-ir, which was missing; keeps wesley-core first per autotag.rs): HOLD (diff; `autotag.rs` L114-115 per investigators; `.continuum` version_sources begins with wesley-core).

## New claims in repairs

- R-1: the five factual claims listed under item 5 are all supported at the stated time. The optional scope sentence in refinement (a) is UNVERIFIED in this case.
- R-5 (if adopted): "every published library crate's README is linked from docs/README.md" is checkable after the edit. It makes no new external claim.

## Incomplete checks and decision relevance

- I did not rerun packaging. This is not decision-critical, because two investigators' executed logs agree and I read them.
- The current token's scopes are unknown and may not be inspected. This is not decision-critical: F-1 is a documentation obligation either way.

## Exact draft decision checked

"Decision: CHANGES_REQUIRED." Why READY is withheld: ["F-1"]. Path to READY: ["F-1"]. Batched follow-ups: ["F-2","F-3","F-4","F-5","F-6"]. Findings: MODERATE 1, LOW 5.

The decision value CHANGES_REQUIRED HOLDS. There is no CRITICAL or HIGH finding, no disqualifier and no decision-critical uncertainty, and at least one established required repair. The path to READY FAILS as drafted:

- It omits F-5, which criterion 2 makes a required repair.
- It names finding IDs without the repair IDs.

## Proposed errata (for the front office; testimony unchanged)

- Case F-5: disposition FOLLOW_UP → REQUIRED_REPAIR. Decision relevance should cite criterion 2's "docs" clause. Add repair R-5 = W-R-5.
- Case F-1 sources and prevalence: add GitHub run 47142408031 attempt 1, the 403 on the first publication of wesley-ir (`evidence/checker/run-47142408031-attempt1-failed.log`). Add the checker's crates.io lookups for all seven crates.
- Coverage matrix: move "workflow 30-minute timeout" to examined (past durations; pre-existing worst-case poll bound noted).
- Path to READY: name R-1 (F-1) and, if F-5 is ruled required, R-5 (F-5).

## Recommendation

Revise and recheck. The front office should rule on F-5 against criterion 2. My reading is that it is REQUIRED_REPAIR. The front office should then restate the path to READY with repair IDs and add the F-1 evidence. The decision value CHANGES_REQUIRED does not change. These are material edits to the path to READY, so they need a recheck.

## Recheck (edition 600fd20d…5daf86)

Same reviewer, same context as the check above. The basis is now SEQUENTIAL_SELF_CHECK of edits I proposed. I read `case/CASE_FILE.md` (sha256 010d8ead…2898) and `case_in/case.json` (sha256 afa7ffd1…3a73). I checked only the changed material and ran nothing new.

- F-1: HOLDS.
  - The sources now cite my seven-crate lookups and the run-47142408031 attempt-1 log.
  - The prevalence line ("the same failure happened on the previous release") is accurate as far as the log goes. The log shows a 403 for missing token permissions while wesley-ir was a new crate. It does not name the missing scope, and the source entry words it no more strongly than that.
  - Severity, disposition and the adverse-consequence chain are unchanged and still hold.
- F-5: HOLDS.
  - The disposition is REQUIRED_REPAIR. The impact and decision relevance cite criterion 2's docs clause, which meets rule (a).
  - Minor gap: the sources list only the testimony. Adding `repo:docs/README.md#L17@96ccff0c03d7930917d3b3f90025a2e513154fbf` would make it self-standing.
- Path to READY: HOLDS. Both "why READY is withheld" and "path to READY" are [F-1, F-5]. RL-3 names R-1 (F-1, RELEASE.md L68 per W-R-1) and R-5 (F-5, docs/README.md L17 per W-R-5). The follow-ups are [F-2, F-3, F-4, F-6]. With no CRITICAL or HIGH finding, CHANGES_REQUIRED is correct.
- RL-3: HOLDS.
- RL-4: HOLDS. It matches the evidence: the tarball build verifies, packaged tests fail to compile, and the same pattern exists in five other crates.
- RL-2: FAILS as now standing. It still says "Nothing lists six: SUPPORTED within the release machinery" and "Only the RELEASE.md token paragraph fails (F-1)". RL-3 contradicts the second sentence. The records rule allows a correction to supersede an old ruling only when both are kept and the current one is identified. Nothing marks RL-2 as superseded in part, and `ERRATA.md` is still `[]` although F-5's disposition and the path to READY changed after the check.
  - Fix: append an erratum, for example "E-1, 2026-12-10: RL-2's 'Only … fails (F-1)' and F-5 FOLLOW_UP superseded by RL-3; reason: decision check; affected: path to READY". Alternatively, add a note to RL-2 pointing to RL-3.
  - The earlier edition is kept under `versions/2b877876…`, so nothing is lost. The current paper is still internally inconsistent.
- Coverage matrix: HOLDS. The timeout is now listed as examined, with the 6-7 minute figure. Token scope is still not examined, and the past 403 is noted. The area label still includes "workflow 30-minute timeout", but the status text resolves it.

Recommendation: revise and recheck is no longer needed for substance. Issue once RL-2 is reconciled with RL-3 through an erratum or a pointer. That is a bookkeeping edit that does not change any finding, disposition or the decision. If the front office makes exactly that edit, it may issue without a further recheck. Adding the F-5 repository citation is optional.
