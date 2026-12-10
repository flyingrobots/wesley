# Watson: recall (Repair Menu, Probe Triage, notes on the adjudication)

Case `wesley-pr1130-r1`, round 1. Target: pull request flyingrobots/wesley#1130 at head `368222116b7b24a063089b1fa5df9f7753a4cd73`, base `713a6cd0eee2cf7679d3d77de7baad80008f1822`. Phase: recall. My first deposition, `evidence/watson/WATSON_FIRST.md`, is frozen and unchanged.

## Basis

- Same context as the first deposition; I am its author. I am not the author of the target.
- Read for this phase: `evidence/holmes/HOLMES.md`; `evidence/moriarty/MORIARTY.md`; `reports/PROVISIONAL_ADJUDICATION.md`; `evidence/holmes/transcripts/packaged-dev-deps.txt`; the first 30 lines of `evidence/moriarty/transcripts/A7-unused-dev-dependency.txt`; directory listings of both evidence directories. At the sealed head in `tree-holmes` (read only): `xtask/src/preflight.rs` lines 1-45, `xtask/src/package_archives.rs` lines 1-70, the `jsonschema` and `publish` lines of every member manifest, the workspace member list, the names of the files in `xtask/tests/`.
- Not read: the other transcripts, the scripts, the mutant patches and result files, `COMMANDS.md`. I rely on the two testimonies for what those contain; that is REPORTED from my side.
- Ran nothing: no cargo, no build, no test, no `gh`. Nothing below is implemented. Every repair is proposed text or design for the author; the review has no authority over the pull request's branch.
- Finding IDs are the front office's provisional F-1, F-2 and F-3. Local mapping, from the adjudication: F-1 = H-F-1, M-F-1, W-F-1, W-F-3; F-2 = H-F-2, M-F-2, W-F-2; F-3 = W-F-4, W-F-5, W-F-6.

## 1. Repair Menu

Ordered by decision necessity, then by yield for the effort. "Validation" says what I checked: wording marked VALIDATED was compared claim by claim with the tree at the sealed head (SOURCE only). That does not mean it was implemented, integrated or executed.

### Path to READY in one place

One of these two sets, not both:

- **Path A:** W-R-1, then W-R-2 (variant A).
- **Path B:** the repository owner's explicit, recorded acceptance of the departure from rule 12 for this pull request, then W-R-2 (variant B). A reviewer cannot supply that acceptance.

Everything else (W-R-3 to W-R-6) is a follow-up and does not change the decision.

### W-R-1. An automated check that builds the crate's tests from its archive, in this pull request

- **Finding IDs:** F-1 (H-F-1, M-F-1, W-F-1; it also removes most of W-F-3).
- **Type:** CI and TEST (new `xtask` code), with DOC and CHANGELOG companions.
- **Concrete edit (design, not text):** bring the gate of flyingrobots/wesley#1131 into this pull request. One `cargo xtask` step that packages `wesley-cli-canon`, unpacks the `.crate` into a scratch directory the step owns and that has no `Cargo.toml` in any parent, runs `cargo test --offline` there, and reports how many tests ran. It must run where a pull request is gated (the preflight, or a step of the product job), not only at release. Design points the tree and the testimony make necessary:
  - The step must tell a setup failure from the diagnostic failure and say which occurred: `cargo package` failing, the unpack failing or offline resolution failing is setup; `cargo test` exiting non-zero in the archive is the defect. `docs/testing-standard.md` rule 4 says "A compile error is not a kill"; here the compile error of a packaged test target is the observed outcome itself, and the pull request should say so in those terms.
  - A separate target directory for the unpacked build. Moriarty's first schema trial passed on a stale binary from a shared `CARGO_TARGET_DIR` (MORIARTY.md, Faulty-probe corrections 1); rule 4 names this trap ("Stale artifacts").
  - The check must execute Cargo. A check that searches the test sources for `../../` is not available: AGENTS.md says "Never add a test that searches documentation, a workflow file, or source code for a string."
  - The existing packaging code is `xtask/src/package_archives.rs`; it lists files and verifies the library build and runs no tests from an archive. `xtask/src/preflight.rs` runs `cargo test --workspace` and packages nothing.
  - Companions required by AGENTS.md ("change the page that describes it in the same pull request ... and add a `CHANGELOG.md` entry"): the sentence in `docs/ci.md` that lists what preflight runs, if the step joins preflight, and a changelog line.
- **Audience:** maintainer (a gate that holds the property), contributor (a failing check that names the unreadable file), release operator and downstream packager (the defect cannot return unnoticed).
- **Rationale:** `docs/testing-standard.md` rule 12, "Every bug fix ships with a test observed red on the unfixed code", and rule 3, Table 3.1, "Bug fix | Adds a test, observed red first (rule 12)". Moriarty's mutant `packaged-test-includes-repository-schema` passes the workspace test step (exit 0) and fails only in the hand-run archive test (exit 101), so no existing gate holds the fix.
- **Adverse-consequence rule:** met under clause (a), violation of a recorded contract: the case header lists the binding standards and the template's declarations as acceptance criteria, and rule 12 names no exemption for a failure that reproduces on demand. Clause (b) also has a reader: a maintainer who reads the ticked box "adds a test that was observed red on the unfixed code" and merges on the belief that the suite now holds this property.
- **Effort range and assumptions:** 2 to 4 hours. Issue #1131 sizes the gate at 3 hours. Assumes the unpacked build resolves offline from the cache the workspace build has filled, which both investigators observed on a warm cache only. The added run time is not measured for CI; the author's green run reports `Finished ... in 8.42s` and Moriarty reports a first build of this crate's tests in 8.60 s, both on a local warm cache.
- **Disposition:** REQUIRED_REPAIR, unless Path B is taken.
- **Scope:** THIS_CHANGE.
- **Dependencies:** none to start. W-R-5 would shorten the unpacked build but is not needed first. If this lands here, #1131 is resolved by this pull request and its `blocked_by` relation no longer applies; the pull request body should then name #1131 too.
- **Acceptance check:** (1) the step exits 0 at the new head and its report names 16 tests and 1 documentation example from the archive; (2) with the crate's files as they are at `f52c9b4d` (the unfixed tree) the step exits non-zero and shows Cargo's `couldn't read` errors; (3) with the one-line mutant `packaged-test-includes-repository-schema` (the mutant #1131 names) the step exits non-zero with `couldn't read`; (4) the added time is stated against the 10 minute preflight budget of rule 9. Items 2 and 3 are run in throwaway worktrees and recorded in the pull request as author-time observations.
- **Validation:** PROPOSED. Nothing was built. The counts in item 1 are the ones Holmes and Moriarty observed by hand at the sealed head.

### W-R-2. Make the pull request's declaration match what the diff contains

- **Finding IDs:** F-1 (W-F-1, H-C-14).
- **Type:** PR_BODY.
- **Concrete edit, variant A (after W-R-1):** replace the paragraph under "Kind of change" and the first sentence of "Tests added" with the facts of the new check. Template for the author; the bracketed parts are the author's to fill from real runs and I have not verified them:

  > This is a bug fix. The added test is `[name of the xtask step]`, which runs `cargo test` from the packaged crate. No existing expectation is edited: one test moves to another file unchanged.
  >
  > Tests added: `[name of the xtask step]`. Red with the crate as it is at `f52c9b4d`: four `couldn't read` compile errors. Green at `[new head]`: `[counts from the step's report]`. Both runs are author-time observations.

- **Concrete edit, variant B (owner accepts the departure):** replace the paragraph under "Kind of change" with:

  > This is a bug fix that adds no automated test. That departs from `docs/testing-standard.md` rules 3 and 12. The red observation is the issue's acceptance command, run by hand at the unfixed revision; see Tests added. flyingrobots/wesley#1131 tracks the automated check. The repository owner accepted this departure for this pull request: `[link to, or quotation of, the owner's statement]`. No existing expectation is edited: one test moves to another file unchanged.

- **Audience:** maintainer deciding the merge; anyone who later reads the merged pull request as the record of why the fix has no test.
- **Rationale:** the template says of the four boxes "Exactly one. The test diff must match it". The ticked box says a test was added and the next sentence says none was. Under variant B the body should say that it departs from the rule and who accepted that, instead of leaving the reader to infer which of the two it claims.
- **Adverse-consequence rule:** met under clause (a) for the same contract as W-R-1 (the template's declaration is a listed acceptance criterion). On Path A this repair is the bookkeeping half of W-R-1: without it "Tests added: None" would become false.
- **Effort range and assumptions:** 10 to 15 minutes. Variant B assumes the owner's statement exists first.
- **Disposition:** REQUIRED_REPAIR.
- **Scope:** THIS_CHANGE.
- **Dependencies:** variant A depends on W-R-1; variant B depends on the owner's acceptance.
- **Acceptance check:** the body no longer asserts that a test was added unless one was; under variant B the departure and the acceptance are both stated in the body.
- **Validation:** variant B wording VALIDATED against the tree and snapshots (SOURCE): rule 3 carries Table 3.1 and rule 12 is the bug-fix rule in `docs/testing-standard.md`; #1131 is open and titled "Gate: build wesley-cli-canon tests from its packaged crate"; the last sentence is the body's own and H-C-5 supports it. The bracketed acceptance is not something I can validate. Variant A: PROPOSED; its bracketed parts do not exist yet.

### W-R-3. Say the packaging convention, and the warning, where a contributor and an operator will meet them

- **Finding IDs:** F-1 (W-F-3); F-3 (W-F-5).
- **Type:** DOC (source comments).
- **Concrete edit:** two comment changes.
  - `crates/wesley-cli-canon/Cargo.toml`, replace the comment above `exclude` with:

    ```toml
    # Tests that read files outside this crate directory go in files listed here: a package
    # cannot contain those files. `tests/repository_schema.rs` reads the JSON Schema at the
    # repository root. Cargo prints "ignoring test `repository_schema`" when it packages
    # this crate; that warning is expected.
    ```

  - `crates/wesley-cli-canon/tests/canon_validation.rs`, add to the file header:

    ```rust
    //! Every input is inside the crate directory, so these tests also build from
    //! the packaged crate.
    ```

- **Audience:** contributor adding tests to this crate; release operator who sees the warning without this pull request open.
- **Rationale:** at the sealed head the convention is written in the headers of `canon_vectors.rs` and `repository_schema.rs` and in a one-line manifest comment about one file. A contributor who edits `canon_validation.rs` or adds a test file meets no statement of it. The warning is explained only in the pull request and the commit message.
- **Adverse-consequence rule:** not met. No recorded contract requires these comments; the wrong action (an escaping `include_str!`) is caught by W-R-1 if that lands. If Path B is taken there is no check at all until #1131, and these comments are then the only guard a contributor meets, which raises their value but not their disposition.
- **Effort range and assumptions:** 5 to 10 minutes.
- **Disposition:** FOLLOW_UP.
- **Scope:** FOLLOW_UP. It can ride along if the author touches the branch for W-R-1.
- **Dependencies:** none.
- **Acceptance check:** `cargo fmt --check` still passes; the comments state nothing the tree contradicts.
- **Validation:** wording VALIDATED (SOURCE and REPORTED). `canon_validation.rs` line 9 is its only `include_str!` and Holmes found no file reads at run time in the crate (H-C-6). The warning text is the one in both acceptance transcripts as quoted in H-C-8 (``warning: ignoring test `repository_schema` as `tests/repository_schema.rs` is not included in the published package``). `exclude` holds that one path at the sealed head. Not checked: whether the 100-column formatter setting or any TOML lint objects to the comment's line lengths.

### W-R-4. Disclose the unused development dependency in the pull request body

- **Finding IDs:** F-2.
- **Type:** PR_BODY.
- **Concrete edit:** add one item to "Failure modes":

  > - The packaged crate still declares the `jsonschema` development dependency. Its only user is the excluded `tests/repository_schema.rs`, so `cargo test` from the archive resolves and compiles `jsonschema` and the packages reached only through it for no packaged test. Library consumers are unaffected.

- **Audience:** maintainer; downstream packager who reads the pull request or its follow-up.
- **Rationale:** the "Failure modes" list names the lost schema test and the warning but not this consequence of the same exclusion.
- **Adverse-consequence rule:** not met: no contract violated, no wrong action, nothing essential lost. Both investigators reached the same conclusion.
- **Effort range and assumptions:** 5 minutes.
- **Disposition:** FOLLOW_UP.
- **Scope:** FOLLOW_UP; may ride along with W-R-2.
- **Dependencies:** none. Superseded if W-R-5 is done in this pull request.
- **Acceptance check:** the sentence is in the body and gives no package count that has not been reconciled.
- **Validation:** wording VALIDATED (SOURCE and REPORTED). The only `jsonschema` use in the crate is `tests/repository_schema.rs` line 20; the manifest excludes that file and still declares the dependency. The wording deliberately gives no number: Holmes's list of packages reached only through `jsonschema` has 47 lines including `jsonschema` itself, Moriarty reports 48 including it, and the two were not reconciled.

### W-R-5. Decide where the schema test should live so the published crate does not carry `jsonschema`

- **Finding IDs:** F-2.
- **Type:** CODE and TEST (design for a follow-up issue).
- **Concrete edit (design):** file a follow-up issue that chooses between: (a) leaving things as they are, with the reason recorded; (b) moving `qw_canon_fixture_validates_against_draft_2020_12_schema` out of this package into a member that is never published and already depends on `jsonschema`, then removing `jsonschema` from this crate's `[dev-dependencies]` and the `exclude` line with it. Facts that bear on (b), all at the sealed head: the test body uses only `serde_json` and `jsonschema`, not the `wesley_cli_canon` API; `xtask` has `publish = false` and declares `jsonschema`; `wesley-core` and `wesley-bin` also declare it but are published, so moving the test there would give one of the crates the issue left out of scope a new read outside its own directory. Cargo has no per-target development dependencies (MORIARTY.md, M-F-2), so nothing short of moving the test removes the dependency from the package.
- **Audience:** downstream packager; maintainer.
- **Rationale:** every `cargo test` from the archive pays for the dependency. `docs/rust-standard.md` rule 19.1 counts compile cost and supply-chain surface against each dependency. Option (b) would also remove the packaging warning and the dangling comment of W-R-6.
- **Adverse-consequence rule:** not met.
- **Effort range and assumptions:** 15 minutes to file the issue; 1 to 2 hours to do (b), assuming the test moves without change and that a test in `xtask` reading a fixture under `crates/wesley-cli-canon/tests/fixtures/` is acceptable under testing-standard rule 1. That last point is a judgment for the owner; I have not assessed it.
- **Disposition:** FOLLOW_UP.
- **Scope:** FOLLOW_UP. AGENTS.md: "Follow-on work is filed as issues, not left in comments."
- **Dependencies:** if W-R-1 exists, its report shows the effect (fewer packages built in the unpacked run). The oracle note in `canon_vectors.rs` and the README sentence about the excluded test file would need the matching edit.
- **Acceptance check:** for (b): the workspace still lists the same 17 tests and 1 documentation example; the archive's manifest has no `jsonschema` entry; the archive test still passes.
- **Validation:** PROPOSED. The facts listed were checked by SOURCE; no option was built or run.

### W-R-6. Small wording corrections

- **Finding IDs:** F-3 (W-F-4, W-F-6).
- **Type:** CHANGELOG, DOC, PR_BODY.
- **Concrete edit:**
  - `CHANGELOG.md` line 73, second sentence: "The `qw` fixture files `qw.canon.json` and `qw.canon.sha256` moved from `test/fixtures/cli-canon/` to `crates/wesley-cli-canon/tests/fixtures/`, and the test that reads `schemas/wesley-cli-canon-v1.schema.json` is in a file excluded from the package (#1120)."
  - `crates/wesley-cli-canon/tests/canon_vectors.rs` line 5: "The JSON Schema test is in `repository_schema.rs`, which is not in the packaged crate."
  - PR body, "Tests added": "Both runs are author-time observations, recorded in the first pull request comment with `Compiling` and download lines removed."
  - No edit proposed for the README's link to `main`: a link pinned to a release tag cannot be written before that tag exists, and I found no wrong action that follows from the link as it is.
- **Audience:** changelog reader; reader of the unpacked archive; maintainer.
- **Rationale:** each sentence says slightly less or more than the fact. None changed what I would do as any of the four readers.
- **Adverse-consequence rule:** not met. F-3 is INFORMATIONAL, so it cannot be a required repair.
- **Effort range and assumptions:** 10 minutes for all three.
- **Disposition:** ACCEPTED as the pull request stands; the edits are optional.
- **Scope:** FOLLOW_UP; may ride along.
- **Dependencies:** the `canon_vectors.rs` sentence becomes wrong if W-R-5 (b) is done; it would then name the new home of the test.
- **Acceptance check:** each sentence matches the tree.
- **Validation:** wording VALIDATED (SOURCE and REPORTED): two files moved and `qw.graphql` stayed (diff; H-C-5); the archive has no `repository_schema.rs` (H-C-3); the author's comment states the removal of `Compiling` and download lines.

## 2. Probe Triage

No destination below is a maintained or validated test. Where a destination is proposed, the remaining validation is named.

| ID | Probe (origin) | Intended contract | Disposition | Rationale and remaining work |
| --- | --- | --- | --- | --- |
| W-P-1 | Acceptance run at the head and at the base: package, unpack outside any workspace, `cargo test` and `cargo test --doc` (Holmes P1, P2; Moriarty M-A-1) | Issue #1120 Acceptance; the pull request's invariant | MINIMIZE_THEN_PROMOTE | Destination: the `xtask` step of W-R-1 (or #1131). Minimal form: the issue's command plus the unpacked `cargo test`, which already runs the documentation example. The oracle (Cargo's exit status in the archive) follows from the issue, not from the implementation. Remaining: write the step; show it red on the unfixed crate tree and on the mutant of W-P-3; separate setup failure from diagnostic failure; own and remove its scratch directory; run `--offline`; state its measured time. The base and head transcripts stay archived as this case's evidence. |
| W-P-2 | The extra invocations on the unpacked head archive: `--locked --offline`, `--release`, `--all-targets --all-features`, Clippy with warnings denied (Moriarty M-A-1) | Outcome of #1120 under ordinary variations | ARCHIVE | All passed. Keeping each as a gate would multiply the unpacked build for a crate with no features of its own to vary; the maintenance cost is not justified by a LOW finding. The `--offline` result is from a warm cache and says nothing about a cold one. |
| W-P-3 | Mutant `packaged-test-includes-repository-schema`, two trials: `escape-workspace` (passes) and `escape-archive` (fails with `couldn't read`) (Moriarty M-A-2) | The invariant; rule 12 | MINIMIZE_THEN_PROMOTE | Destination: the calibration of W-P-1's step, as #1131's Acceptance already names it. It is the demonstration that the step can fail for the intended reason (rule 4). The repository has no mutation tooling (testing-standard ledger, rule 4), so the calibration is a recorded run in the pull request, not a suite entry, unless the author chooses to keep a small refusal fixture for the step. Remaining: rerun the mutant against the step itself; Moriarty's archive trial used `--allow-dirty --no-verify` in a copy without Git metadata, which is not how the step will package. |
| W-P-4 | Mutants `schema-demands-absent-property` (valid rerun) and `moved-digest-fixture-altered` (Moriarty M-A-4) | The moved schema test and the golden digest test still read what they name | ARCHIVE | Both were killed, with failures that name the test. This is mutation calibration of two unchanged assertions at the sealed head, not a regression to keep: rule 4 forbids gating on a mutation score and the assertions themselves are already in the suite. The results may be cited in the pull request as calibration evidence. |
| W-P-5 | First trial of the schema mutant, PASSED on a stale test binary from a shared target directory (Moriarty, Faulty-probe corrections 1) | none; the mutated schema was never compiled | ARCHIVE | Faulty probe, kept with its correction in `mutants/results/schema/` beside the valid `schema-rerun`. It establishes nothing about the product. It does carry a design lesson for W-R-1: one target directory per build under test. |
| W-P-6 | Failed-setup records: empty patches and four record files produced under zsh with `PATH` replaced (Moriarty, Faulty-probe corrections 2; `failed-setup/`) | none | ARCHIVE | Setup failure; nothing was run with them. Neither a pass nor a diagnostic failure. |
| W-P-7 | Workspace test-list comparison at base and head, and the text and blob identity checks of the moved function and fixtures (Holmes P3; Moriarty M-A-3) | "The workspace still runs the same 17 tests and 1 documentation example"; "moves unchanged" | ARCHIVE | A one-time differential for a "nothing changed" claim about this diff. A maintained form would pin a list of test names, which is a change detector, and the text comparison reads source, which the standards exclude as a test subject. |
| W-P-8 | Trial merge with draft #1114 at `16c26867`: `git merge-tree` (Holmes P5); uncommitted merge, four `release_crates` tests, `docs-check`, three-crate `cargo package`, acceptance on the merged tree (Moriarty M-A-5) | The pull request's "Relation to #1114" paragraph | ARCHIVE | #1114 is a draft and its head can move, so the result is bound to that one commit. The durable checks are #1114's own `release_crates` tests and `release-check`, which will package this crate once #1114 adds it to the published set. Remaining, as a next check and not a test: repeat if #1114's head changes before either merges. The uncommitted merge is retained in `tree-moriarty-merge1114`. |
| W-P-9 | Head gates: `cargo xtask preflight` (Holmes P4); `cargo fmt --check`, `rust-file-limits`, `docs-check`, Clippy on the crate (Moriarty M-A-6) | Checklist claims of the pull request | ARCHIVE | These are the repository's existing gates, already maintained and run in CI; there is nothing to promote. Holmes's 76 s is a warm-cache local figure and is not evidence about the 10 minute budget. |
| W-P-10 | `cargo publish --dry-run -p wesley-cli-canon --locked` (Moriarty M-A-6) | The publish path accepts the excluded test target | ARCHIVE | Exit 0. At the sealed head the crate is not in `PUBLISH_CRATES`, so no release command packages it; the maintained home for a publish-path check is the release tooling after #1114, not this pull request. No publication took place. |
| W-P-11 | Dependency tree of the unpacked archive with and without `jsonschema` (Holmes P6; Moriarty M-A-7), and the search for `jsonschema` in the packaged sources | Cost of the leftover development dependency (F-2) | ARCHIVE | Supports F-2. A maintained check for unused development dependencies would need a new tool or a manifest-reading test, neither justified at LOW. The two counts differ by one in the surplus (47 and 48, each including `jsonschema` itself) and were not reconciled; reconcile before quoting a number anywhere. If W-R-5 (b) is done, its acceptance check covers the same ground once. |
| W-P-12 | `cargo tree -p jsonschema` printing 0 (Moriarty, Faulty-probe corrections 3) | none | ARCHIVE | Faulty sub-measurement: the command does not select a non-member package. Kept with its correction; not evidence. |
| W-P-13 | Source searches for other readers of the moved fixtures and for directory walkers (Holmes H-C-5 c; Moriarty M-A-8) | "No other crate read them" | ARCHIVE | Source inspection for this diff. The executed counterpart, the whole workspace suite passing at the head, already exists as a gate. A maintained search would be a test that reads source text. |

_Table 1. Probe dispositions. Two probes have a proposed maintained destination (W-P-1 and its calibration W-P-3); both depend on W-R-1 or #1131 being built, and neither blocks the decision except through F-1._

Checked against all four dispositions: I found no probe that belongs in a specialized suite (RETAIN_IN_SPECIALIZED_SUITE) and none that already expresses its contract as a maintained test (PROMOTE). The acceptance run is close to PROMOTE but exists only as investigators' shell scripts, not as repository code, so it has to be extracted first.

## 3. Notes on the provisional adjudication and on my first deposition

### Where I agree

- F-1 as CONFIRMED, LOW, REQUIRED_REPAIR under clause (a), with the owner's recorded acceptance as the only alternative. In the first deposition I left W-F-1 at severity UNKNOWN and INVESTIGATE because I could not tell which reading of rule 12 the pull request relied on. The other testimony settles the facts (no test added; the mutant survives every workspace gate; the consequence if triggered is the original defect) and the rule's own text gives no exemption that fits. I now read W-F-1 as the reader-side view of the same finding at LOW. The deposition stays as written.
- F-2 as LOW and FOLLOW_UP. My W-F-2 called the cost an inference; it is now EXECUTED by two investigators.
- F-3 as INFORMATIONAL and ACCEPTED.

### Where I differ or would add

1. **Path B needs the body corrected as well as the acceptance recorded.** The provisional path to READY names "the owner's explicit recorded acceptance ... with #1131 as the follow-up". With only that, the merged pull request still shows a ticked box that says a test was added. The template's "Exactly one. The test diff must match it" is a listed acceptance criterion in its own right, so I include W-R-2 (variant B) in Path B. This is a small addition, not a different decision.
2. **Folding W-F-3 into F-1 hides a second audience.** The mechanism is the same, but the repair is not: the gate serves the maintainer, while the contributor's gap is where the convention is written. If Path B is taken, F-1 is closed by acceptance and the contributor is left with two file headers and no check until #1131. I keep that visible as W-R-3. It remains FOLLOW_UP either way.
3. **"Fails on the unfixed code" needs care in how it is shown.** The adjudication asks for "an automated check that fails on the unfixed code and on the mutant". The check will not exist at `f52c9b4d`, and the branch cannot be rebased to put it there (AGENTS.md: "Never amend, rebase, squash"). The red has to be shown by running the new step against the crate's files as they were at the unfixed tree, in a throwaway worktree, and the pull request should say that this is how it was observed. I wrote W-R-1's acceptance check that way.
4. **The unreconciled package count.** The adjudication reports the surplus as "47 or 48". From the one transcript and one excerpt I read: Holmes's list has 47 lines including `jsonschema`, Moriarty's count is 48 including it. No repair text of mine quotes a number for that reason.

### How other first-deposition entries read now

- W-C-5, W-C-6 and W-C-7 (red and green acceptance runs, the unchanged workspace test set, preflight): I marked them UNRESOLVED by me. Holmes and Moriarty executed all three at the sealed head; they are SUPPORTED on that basis, REPORTED from my side.
- W-C-8 (relation to #1114): SUPPORTED by Moriarty's executed trial at `16c26867`, for that commit only.
- W-C-9 (release commands read only the exit status): SUPPORTED by Holmes's source reading (H-C-8) and by `package_archives.rs` lines 33-61, which I have now read: it checks the status and parses standard output only.
- W-C-3 (no other reader): my limit about directory walkers is answered; both investigators read the walkers' roots.
- W-F-4 (comment naming a file absent from the archive): Holmes shows the packaged manifest has `autotests = false` and two `[[test]]` entries, so there is no dangling target, only the dangling sentence. It stays INFORMATIONAL.
- My statement in the consumer section that the crate is not yet published rested on `RELEASE.md`. Holmes confirms that the crate is not in `PUBLISH_CRATES` at the sealed head. Neither of us asked the registry.

## Limits

- Nothing in this file was executed or implemented. Effort figures are estimates; the only measured times cited are other parties' warm-cache local runs.
- Replacement wording was checked against the tree at the sealed head and against the two testimonies. It was not checked against Prettier, markdownlint, `rustfmt` or the documentation checks.
- W-R-1 and W-R-5 are designs. Their open questions (where the step runs, how it packages a dirty tree, whether a test in `xtask` may read a fixture in another crate's directory) are the author's and the owner's to settle.
- I did not read the mutant patches, result files or most transcripts; statements about them come from MORIARTY.md and HOLMES.md.
- The owner's acceptance in Path B cannot come from this review.
