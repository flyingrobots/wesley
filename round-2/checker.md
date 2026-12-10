# Decision check, case wesley-pr1114-r2

Plain voice. Draft checked: `case/CASE_FILE.md` with case-input-sha256 `f02106a32b96381af883cc6ab5c532efa700fde6eea7d2067510b0de88cc6bdd`.

## Reviewer basis and exposure

- Actual reviewer basis: FRESH_AGENT. I had not seen this case, the round 1 case, the PR or its testimony before this check. I did not author the PR, the testimony or the draft case.
- Author overlap: none known. The front office and the PR author may share one human principal (header).
- Review basis: DELTA_ANCESTOR 96ccff0c03d7930917d3b3f90025a2e513154fbf to eb3bc1bea1608368db1290c13c35f97c26ad247f. The decision is judged against the seven recorded acceptance criteria, not against round 1.

## What I read and ran

Read: the checker packet; the draft CASE_FILE.md, ERRATA.md (empty), FINDINGS_PROVISIONAL.md; HOLMES.md (targeted), MORIARTY.md (targeted), WATSON_REPAIRS.md (whole), BLIND_PASS.md (head, manifest, findings and coverage), header-blind.json; the round 1 CASE_FILE.md (F-3, F-6, RL-4 and decision). From `tree-head` at eb3bc1be: `xtask/src/release_crates.rs`, `xtask/src/release_crates/tests.rs` (blob 9e00cb05eff11a9560e5ba369b146f4d174c1c16), `xtask/src/package_archives.rs` (call site), `xtask/src/release_manifests.rs#L110-L160`, `xtask/src/publish.rs` (grep), `RELEASE.md` lines 9, 30-45, 60-94, `.continuum/release.yml`, `docs/README.md#L17`, `README.md#L50-L66`, `crates/wesley-cli-canon/Cargo.toml`, its README (grep), `AGENTS.md#L54`, `docs/testing-standard.md#L74,L253`; `git diff 96ccff0c eb3bc1be` and `git diff 4a9b8a91 eb3bc1be` for the touched files; `git show 96ccff0c -- .continuum/release.yml`.

Ran (all under `evidence/checker/`, private `CARGO_TARGET_DIR=evidence/checker/target`, scratch worktree `evidence/checker/wt` made with `git -C ~/git/wesley worktree add --detach` at eb3bc1be; no edits to the main checkout or to `tree-head`; no `cargo publish` of any form; no credentials read):

| ID | Command (cwd `evidence/checker/wt`) | Result | Artifact |
| --- | --- | --- | --- |
| K-X-1 | `cargo package -p wesley-ir -p wesley-cli-canon -p wesley-core --allow-dirty -v` (the exact `VERIFIED_PACKAGE_ARGS`) | exit 0. Log shows `Verifying wesley-cli-canon`, `Verifying wesley-ir`, then `Verifying wesley-core` with `Unpacking wesley-ir v0.4.0-alpha.2 (registry .../target/package/tmp-registry)`; `target/package/tmp-registry` exists | `pkg.log` |
| K-X-2 | `cargo test -p xtask release_crates` | exit 0; the four `release_crates::tests` pass | `xtask-release-crates.log` |
| K-X-3 | `cargo metadata --no-deps --offline` piped to a short Python check of every sibling edge (including target-specific and renamed) against the `PUBLISH_CRATES` order | no order violation; no sibling dependency is target-specific or renamed | inline (stdout recorded below) |
| K-X-4 | crates.io API GET for each of the seven crates, generic User-Agent, 2026-12-10T03:27:04Z | wesley-ir, wesley-core, wesley-emit-codec, wesley-emit-rust, wesley-emit-typescript: 200, max_version 0.4.0-alpha.2. wesley-cli-canon, wesley-bin: 404 | inline |
| K-X-5 | `gh pr view 1114 --json body,updatedAt,headRefOid,isDraft` (read-only); GraphQL `lastEditedAt` | headRefOid eb3bc1be, draft, updatedAt 2026-12-10T03:12:36Z, body lastEditedAt 2026-12-10T02:45:36Z. Body identical to the round 1 snapshot except one trailing newline | `pr-1114-live.json` (sha256 5b7a0872823c00b3e23edaf2f2dd8a3aac4d8befb430c835406757e1fa15202a), `pr-1114-live-body.md` (sha256 eeaa0bcd7e7aee9ac16840d3cf24914cd05e929c3b143d910923f2cb0534594e) |
| K-X-6 | `gh issue view 1120` | OPEN, "Make wesley-cli-canon tests build from its packaged crate", created 2026-12-10T03:10:45Z | inline |

K-X-3 output (sibling edges at head): ir none; cli-canon none; core: ir; emit-codec: core; emit-typescript: core, emit-codec; emit-rust: core, emit-codec; bin: core, emit-rust, emit-typescript; wesley-wasm (`publish = []`): core. All `kind` normal, no `target`, no `rename`.

Not run: mutants (reported by Holmes, Moriarty, blind; I did not replay them), `cargo xtask release-check` end to end, `cargo publish --dry-run`, fmt and clippy. Retained: the worktree `evidence/checker/wt` (registered in the main repository's worktree list; remove with `git worktree remove`) and `evidence/checker/target`.

## Per-ID results

### F-7 (LOW, REQUIRED_REPAIR, criterion 5): HOLDS

- `RELEASE.md#L39@eb3bc1be` still says `release-check` "packages and builds `wesley-ir` and `wesley-core` together" and that Cargo verifies "before either crate is available on crates.io". SOURCE.
- `xtask/src/release_crates.rs#L4-L13@eb3bc1be` `VERIFIED_PACKAGE_ARGS` is `package -p wesley-ir -p wesley-cli-canon -p wesley-core --allow-dirty`; `package_archives.rs#L13` runs it. The delta `96ccff0c..eb3bc1be` adds `wesley-cli-canon` to the args and does not touch line 39 (RELEASE.md hunk is line 68 only). SOURCE; K-X-1 shows cli-canon is in fact verified by that command. EXECUTED.
- No other Markdown file describes what `release-check` packages (`git grep` over `*.md` outside CHANGELOG), so R-6 on line 39 is sufficient for criterion 5 as far as this search goes.
- Adverse-consequence rule: met through (a), a violation of recorded criterion 5. Severity LOW is reasonable: the doc understates verification; it does not cause a bad publish.

### F-8 (LOW, REQUIRED_REPAIR, criterion 7): HOLDS, not moot

- The live body (K-X-5) is the round 1 body. It was last edited at 02:45:36Z, before the head commit (2026-12-09T19:11:45-08:00, 03:11:45Z) and before #1120 was filed, and its content matches the round 1 snapshot. It lists two tests "(commit `95cd8b3c`)", says the ordering test "passed before and after", and has no account of `declared_dependencies_match_the_manifests`, `every_crate_without_dependencies_is_verified_before_any_upload`, the rename to `every_crate_is_published_after_its_manifest_dependencies`, the `VERIFIED_PACKAGE_ARGS` change, the RELEASE.md token rewrite, the `docs/README.md` link, the `.continuum/release.yml` package reorder in 31cff2c0, or #1120. SOURCE of the saved body against the head tree.
- Adverse-consequence rule: met through (a), criterion 7 ("including its claims about RED/GREEN of the added tests and about the .continuum/release.yml changes").
- One correction to the stated mechanism (not to the result): the body's sentence that 96ccff0c "keeps `wesley-core` first" refers to `version_sources`, and `wesley-core` is still first there at head (`git show 96ccff0c`; `.continuum/release.yml` at head). That sentence is still true. What the body lacks is the 31cff2c0 reorder of `publish.registries[0].packages` to ir, cli-canon, core. See E-1.
- The case cites "gh pr view 1114 body at head eb3bc1be" with no saved path; the header's `evidence/front_office/pr-body.md` does not exist (directory empty). Cite `evidence/checker/pr-1114-live-body.md` by digest. See E-3.

### F-1 (round 1 MODERATE): HOLDS as repaired

- `RELEASE.md#L68@eb3bc1be`: "The next release creates `wesley-cli-canon` and `wesley-bin`, which are not on crates.io yet, and updates the other five, so its token needs both permissions." K-X-4 at 03:27Z: those two 404, the other five 200 at 0.4.0-alpha.2. EXECUTED. The statement is time-bound and will need revision after the next release; that is informational.

### F-2 (round 1 LOW): HOLDS as repaired

- cli-canon is in `VERIFIED_PACKAGE_ARGS` (SOURCE) and is verified by that command before any upload (K-X-1, EXECUTED). The doc half is correctly carried by F-7.

### F-5 (round 1 LOW): HOLDS as repaired

- `docs/README.md#L17@eb3bc1be` links seven crate READMEs including `../crates/wesley-cli-canon/README.md`. SOURCE.

### WITHDRAWN-as-repaired for F-1, F-2, F-5: HOLDS for the decision, with a recording caveat

No active obligation remains, so the decision is unaffected. But WITHDRAWN in these records means the finding was withdrawn, and the findings ledger gives withdrawal precedence over repair when counting. If the ledger records these as WITHDRAWN events, `summarize` will count three real, repaired findings as withdrawn. Record ledger events as REPAIRED (event) for F-1, F-2, F-5; keep the case-file status as the builder requires, with "REPAIRED at eb3bc1be" in the mechanism as drafted. See E-4.

### F-6 (MODERATE, FOLLOW_UP): HOLDS

- Mechanism confirmed by SOURCE: `manifest_workspace_dependencies` in `tests.rs` reads only top-level `dependencies`, `build-dependencies`, `dev-dependencies` by key; `release_manifests.rs#L110-L160` (`dependency_tables`, `package` alias resolution) already handles target tables and renames. The surviving mutants are REPORTED (Holmes, Moriarty, blind); I did not replay them.
- Severity precedence: MODERATE is below HIGH; an open MODERATE finding does not prevent READY whatever its disposition. Correctly applied.
- Adverse-consequence rule: for REQUIRED_REPAIR the impact chain would need (a) a violated criterion, (b) a named audience taking a wrong action, or (c) a loss of integrity or essential use. Criterion 3 concerns the publish order, which holds today: K-X-3 checks every sibling edge, including target and renamed forms, and finds none out of order and none in a form the test misses. Criterion 6 (tests execute behavior) also holds. The conditional harm needs a future dependency of a form that does not exist today. FOLLOW_UP is the default for a confirmed finding that fails the rule, so the disposition is defensible against REQUIRED_REPAIR.
- MODERATE rather than LOW by impact-if-triggered is consistent with "judge severity by impact if triggered". The impact chain says the order error "shows only at publish after irreversible uploads, burning the version"; `publish.rs` runs a per-crate dry run before each upload, so the bad crate itself would not upload, but earlier crates would already be on crates.io and the fix needs a new tag. "Partial release, version burned" is the accurate wording; no change to the ruling.

### F-3 (LOW, FOLLOW_UP) against criterion 4: HOLDS, with one gap in reasoning

- Confirmed by SOURCE: `crates/wesley-cli-canon/tests/canon_vectors.rs#L15-L17`, `canon_validation.rs#L9` and `src/lib.rs#L11` `include_str!` paths under `../../../`; README lines 7 and 18 name `schemas/...` and `test/fixtures/...` as plain paths. Tarball test and doctest failure is REPORTED (blind EV-5, EV-6; Holmes; Moriarty). K-X-1 shows the library builds and verifies from the packaged tarball.
- Criterion 4 lists "packaged files" and "builds from the packaged tarball". The library builds from the tarball; packaged test files do not compile. Round 1 RL-4 ruled that Cargo's publish verification compiles only the library and that this pattern is project-wide, so the package is clean for publishing. That ruling is a reasonable reading, but the round 2 draft states "criterion 4 (package and publish cleanly) holds" without restating it, and the blind pass explicitly left "whether B-F-4 falls inside the packaged files criterion" to the front office (BLIND_PASS.md next check 3). Add a round 2 ruling carrying RL-4 forward so the criterion reading is visible in this case. See E-5. Tracking issue #1120 exists and is open (K-X-6).

### F-4 residue (LOW, FOLLOW_UP) against criterion 2: HOLDS

- `.continuum/release.yml` lists seven packages in xtask order (SOURCE). Its `verify: cargo info {package}@{version}` lacks `--registry crates-io`, which RELEASE.md Listing 4.1 (line 86) uses. Criterion 2 is that every place enumerating or verifying the published crates agrees on the set; the verify template is per package and covers all seven, so the set agrees. The flag is pre-existing and has no in-repo consumer. FOLLOW_UP is correct.

### F-9, F-10 (LOW, FOLLOW_UP): HOLDS

- F-9: the args test filters to dependency-free crates (SOURCE `tests.rs#L69-L83`), so dropping `wesley-core` or adding `--no-verify` is not caught. Current args are correct (K-X-1). No criterion fails.
- F-10: nothing compares `PUBLISH_CRATES` with publishable workspace members. K-X-3 shows the seven non-`publish = []` library and binary members equal the list (wesley-wasm and xtask have `publish = []`). No criterion fails.

### Criterion 6 (tests execute behavior): no finding; ruling missing

The four tests inspect `PUBLISH_CRATES` and `VERIFIED_PACKAGE_ARGS` values and parse `Cargo.toml` as TOML (SOURCE). `docs/testing-standard.md#L253` says a test that "searches documentation, configuration, or source text" is not a behavior test; the blind pass flagged this for the front office (B-C-16). A structural TOML parse of the manifest is not a string search, and `release_manifests.rs` tests already do the same in this repository. I agree criterion 6 holds, but the case should say so. See E-5.

### Missing findings

None established. Checked: no remaining "six" listing in a release path (`README.md#L57` describes the published 0.4.0-alpha.2 and was ruled historical in round 1; still true); RELEASE.md line 9, Listing 4.1, the workflow loop at `release-crates.yml#L226` and `.continuum` list seven in the xtask order; the cli-canon manifest has description, license, readme, repository, documentation, five keywords, valid category slugs; the delta adds no other doc text about `release-check`.

### Blind pass method: HOLDS as far as its report shows

`header-blind.json` has no `prior_case` and its evidence locations omit the round 1 case. BLIND_PASS.md declares that no PR comments, reviews, evidence branch or other case directories were read and states no prior knowledge; it does not mention #1120 or any F-n ID. It read the PR body, which is part of the target, not prior findings. Its independent findings (B-F-1, B-F-2, B-F-3, B-F-4, B-F-6) match F-7, F-8, F-6, F-3 and F-10. Limit: blindness is self-reported; I cannot verify what the agent's context contained beyond its packet. Same-model contexts are not statistically independent.

### Probe triage: HOLDS

P-1 MINIMIZE_THEN_PROMOTE is PROPOSED and tied to FOLLOW_UP findings; it does not bear on the decision. P-2 ARCHIVE correctly keeps the faulty shared-target-dir and lockfile-hunk runs out of the findings.

## Repair wording (WATSON_REPAIRS.md)

### W-R-1 / R-6 (F-7): HOLDS with one wording fix

- "packages and builds `wesley-ir`, `wesley-cli-canon` and `wesley-core` in one `cargo package` command": true (SOURCE, K-X-1).
- "Cargo verifies the core package against the packaged IR from a temporary registry": true. K-X-1 log: `Verifying wesley-core` then `Unpacking wesley-ir v0.4.0-alpha.2 (registry .../target/package/tmp-registry)`. Cargo used the packaged IR from the temporary registry even though wesley-ir 0.4.0-alpha.2 is already on crates.io. EXECUTED with rustc/cargo 1.100.1; older cargo versions may behave differently (MSRV and the CI toolchain were not examined).
- "`wesley-cli-canon` depends on no other Wesley crate, so it is packaged and built on its own in the same command": true (`PUBLISH_CRATES` empty dependencies; K-X-3; `Verifying wesley-cli-canon` in K-X-1).
- "before `wesley-ir` is available on crates.io": inaccurate as written. wesley-ir is already on crates.io (K-X-4). The meaning is the version being released. Use "before the new `wesley-ir` version is on crates.io". See E-2.
- Watson's "temporary-registry sentence not independently confirmed" limit is now closed by K-X-1.

### W-R-2 / R-7 (F-8): HOLDS with three wording fixes

- Test names, tables read, and the rename: true (SOURCE `tests.rs` at head; `git show 96ccff0c:xtask/src/release_crates/tests.rs` has `every_crate_is_published_after_its_dependencies`). The "9e00cb05" Watson cites is the blob ID of `tests.rs` at head, not a commit; fine as a locator, but it must not appear in the body as a commit.
- "It failed before the list change with 'wesley-cli-canon is published'": matches the `.expect` message at `tests.rs#L8`; the RED itself is REPORTED by the author.
- The `.continuum` paragraph's text is accurate (da6d213a adds wesley-ir; 96ccff0c keeps wesley-core the primary version source; 31cff2c0 reorders packages to the xtask order). Watson's rationale that "the body says `wesley-core` stays first; the delta moved the order" conflates `version_sources` with `publish.registries[0].packages`. Correct the rationale, not the proposed text. See E-1.
- For the renamed test, "It passed before this change because the old list was in order" claims a result for a manifest-reading test that did not exist before this change. Watson's own rule in the same section forbids that. Attribute it to the original test: "Its original form, `every_crate_is_published_after_its_dependencies`, passed before the list change because the old list was already in order." See E-2.
- The proposed Approach omits two changed files, `CHANGELOG.md` and `crates/wesley-cli-canon/Cargo.toml` (adds `documentation`), so it fails Watson's own acceptance check "every test and file in the diff appears in the body". Add them. See E-2.
- "the next release creates `wesley-cli-canon` and `wesley-bin`, which are not on crates.io": true at 03:27Z (K-X-4).
- The mutation-check placeholder is left for the author and correctly labelled as calibration. Keep it that way; the author must not fill it with runs it did not make.

## Decision

- Precedence: no CRITICAL or HIGH finding is open; nothing is BLOCKED. No decision-critical uncertainty: criteria 1, 3 and 4 are supported by execution (K-X-1, K-X-3) and testimony; criterion 2 by source. Two CONFIRMED findings with REQUIRED_REPAIR remain (F-7 under criterion 5, F-8 under criterion 7). So CHANGES_REQUIRED is correct.
- Path to READY: R-6 (DOC, F-7: RELEASE.md line 39 per W-R-1 with E-2) and R-7 (PR_BODY, F-8: body per W-R-2 with E-2). The draft's `path_to_ready` lists finding IDs and RL-3 maps them to R-6 and R-7; the decision statement should name both repair IDs with their findings.
- Batched follow-ups F-3, F-4, F-6, F-9, F-10: all below HIGH; none changes the decision.
- Coverage that must stay visible in the decision statement: `release-check` end to end, `cargo publish --dry-run`, workflow execution, MSRV and Linux packaging, and token scopes were not examined. None is decision-critical for this merge gate: the package verification that `release-check` runs was executed directly (K-X-1), and publication is outside scope.

Exact draft decision (as checked): "Decision: CHANGES_REQUIRED." with Why READY is withheld `["F-7","F-8"]`, Path to READY `["F-7","F-8"]`, RL-3 "Path to READY: R-6 (DOC, F-7, RELEASE.md line 39 per W-R-1) and R-7 (PR_BODY, F-8 per W-R-2)."

Proposed decision statement: "CHANGES_REQUIRED at eb3bc1be. The pipeline publishes seven crates in dependency order with wesley-cli-canon included, nothing lists six, and wesley-cli-canon packages and verifies cleanly. RELEASE.md line 39 (F-7) and the PR description (F-8) do not match the head. Path to READY: R-6 (F-7) and R-7 (F-8). Not examined: release-check end to end, cargo publish --dry-run, workflow execution, MSRV and Linux packaging, token scopes."

## Recommendation

Issue as drafted, with the errata below applied. The decision value, the path to READY and every disposition hold. The errata correct one rationale, three phrases in the proposed repair text, and the record keeping; none changes a finding, a severity, a disposition or the decision. If the front office changes any finding or disposition while applying them, recheck.

## Proposed errata (append-only; original testimony unchanged)

- E-1. WATSON_REPAIRS.md W-R-2, "Violated criterion" bullet. Original: "The `.continuum` account is also stale: the body says `wesley-core` stays first; the delta moved the order to ir, cli-canon, core." Correction: the body's "keeps `wesley-core` first" refers to `version_sources`, where `wesley-core` is still first at head; that sentence is true. The body is stale because it omits the 31cff2c0 reorder of `publish.registries[0].packages` to ir, cli-canon, core. Evidence: `git show 96ccff0c -- .continuum/release.yml`; `.continuum/release.yml` at eb3bc1be; `git diff 96ccff0c eb3bc1be -- .continuum/release.yml`. Affects: F-8 mechanism wording (add the reorder to the omissions); not the disposition.
- E-2. WATSON_REPAIRS.md proposed text. (a) W-R-1: replace "before `wesley-ir` is available on crates.io" with "before the new `wesley-ir` version is on crates.io" (wesley-ir 0.4.0-alpha.2 is on crates.io, K-X-4). (b) W-R-2 Tests added: replace "It passed before this change because the old list was in order; it guards future edits." with "Its original form, `every_crate_is_published_after_its_dependencies`, passed before the list change because the old list was already in order; it guards future edits." (c) W-R-2 Approach: also name `CHANGELOG.md` and the `documentation` field added to `crates/wesley-cli-canon/Cargo.toml`. Affects: R-6, R-7 wording; validation stays PROPOSED.
- E-3. Case evidence: F-8 source "gh pr view 1114 body at head eb3bc1be" has no saved artifact, and the header's `evidence/front_office/pr-body.md` does not exist. Add `evidence/checker/pr-1114-live-body.md` (sha256 eeaa0bcd7e7aee9ac16840d3cf24914cd05e929c3b143d910923f2cb0534594e, retrieved 2026-12-10T03:27Z, body lastEditedAt 2026-12-10T02:45:36Z) and replace the Notes sentence "PR body round 2 snapshot not saved" accordingly.
- E-4. Ledger: record F-1, F-2 and F-5 as REPAIRED events at round 2, not WITHDRAWN, so `ledger.py summarize` counts them as repaired; the case-file status may stay WITHDRAWN with "REPAIRED at eb3bc1be" in the mechanism.
- E-5. Add two round 2 rulings: (a) F-3 vs criterion 4: carry round 1 RL-4 forward (publish verification compiles the library; it builds from the tarball, K-X-1; packaged tests are tracked in #1120), answering blind next check 3; (b) criterion 6: the tests parse manifests as TOML and inspect constants; this is not a string search under AGENTS.md line 54 or `docs/testing-standard.md` line 253, answering blind B-C-16.
- E-6 (minor). F-6 impact: "order error shows only at publish after irreversible uploads, burning the version" should read "the dependent crate's pre-upload dry run fails after earlier crates are uploaded: a partial release, and the version is burned". `publish.rs` runs a dry run before each upload. Severity and disposition unchanged.
