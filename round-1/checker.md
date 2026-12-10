# Decision check: case wesley-pr1130-r1

Checked edition: `cc6d7aff01683b0324fd95d6c769ea6c868c63c473e42b1d1a9810d8e74c7782` (`papers/CASE_FILE.md`, prepared from `case.json`). Date of the check: 2026-12-10 (UTC). Paths are relative to the case directory or to the repository root.

## 1. Reviewer basis and prior exposure

- **Basis:** FRESH_AGENT. A new agent context. I took no part in the inquiries, the recall or the adjudication, and I did not write the reviewed change.
- **Prior exposure:** none before the commissioning message. I then read the draft case and all testimony, as the brief requires, so every check below was made with the findings in view. This is a check of the case, not a blind review of the code.
- **Author overlap:** none.
- **Read in full:** `packets/checker.md`, `packets/binding-rules.md`, `papers/CASE_FILE.md`, `reports/PROVISIONAL_ADJUDICATION.md`, `evidence/holmes/HOLMES.md`, `evidence/moriarty/MORIARTY.md`, `evidence/moriarty/COMMANDS.md`, `evidence/watson/WATSON_FIRST.md`, `evidence/watson/WATSON_REPAIRS.md`, `evidence/source/pr-1130-body.md`, `pr-1130.diff`, `pr-1130-author-evidence-comment.md`, the bodies of `issue-1120.json` and `issue-1131.json`, and at the sealed head `AGENTS.md`, `docs/testing-standard.md` and `.github/pull_request_template.md`.
- **Read in part:** `docs/rust-standard.md` (sections 17, 19, 22, 23, 27 and the ratchet; headings of the rest); `evidence/source/pr-1130-meta.json` (all fields, long values cut at 1,500 characters); all six Holmes transcripts (`preflight-head.txt` by its result, exit and count lines only); all six Moriarty transcripts with `Compiling` lines filtered; the four mutant records, three patches and five result directories; `failed-setup/README.txt`; `xtask/src/preflight.rs` lines 1-60, `xtask/src/package_archives.rs` lines 1-70, `xtask/src/release_crates.rs` lines 1-20; the fresh-blind-pass paragraph of the skill's `SKILL.md`.
- **Ran (read-only):** `shasum -a 256 -c evidence/source/SHA256SUMS` (7 of 7 OK); SHA-256 of the four testimony files against `reports/FROZEN_TESTIMONY.sha256` (all four match); the canonical SHA-256 of `case.json` (equals the edition digest); `git rev-parse`, `git diff --stat`, `git log`, `git grep` and `git ls-files` in `tree-holmes` and `tree-base`; four `cargo tree --offline --locked` listings in the unpacked head archive under `scratch/moriarty/head/unpack/`, output saved in `scratch/checker/`. `Cargo.lock` there had the same SHA-256 before and after. `tree-holmes` and `tree-base` were clean after my reads.
- **Did not run:** any cargo build or test, any mutant, any `gh` command. I created no worktree. I did not read the author's worktree or notes.
- **Not inspected:** the investigators' scratch build output other than the one unpacked archive; the scripts under `evidence/holmes/scripts` and most of `evidence/moriarty/scripts` (I read `archive_test_in_copy.sh` and the head of `run_mutants.sh`); draft #1114 itself.

## 2. Exact draft decision

`CHANGES_REQUIRED`, on F-1 alone. Path to READY as drafted: "Either Path A: R-1 then R-2 variant A; or Path B: the repository owner's explicit recorded acceptance of the departure from rule 12 for this pull request, then R-2 variant B. Not both. A new head needs reassessment."

## 3. Checked IDs

F-1, F-2, F-3; RUL-1 to RUL-7; R-1 to R-6; P-1 to P-13; the decision, its precedence, the coverage limits, the coverage matrix and the path to READY. No sampling of further SUPPORTED claims was assigned or used; the claims I reopened are the ones the rulings rest on.

## 4. Results per ID

### Findings

| ID | Result | Evidence I checked |
| --- | --- | --- |
| F-1 status CONFIRMED | HOLDS | The diff adds no test function: the one `#[test]` in the new file is the function removed from `canon_vectors.rs`, with the same 15 lines. The PR body ticks "Bug fix: adds a test that was observed red on the unfixed code", then says "it adds no automated test" and "Tests added: None". `xtask/src/preflight.rs` lines 8-31 run fmt, file limits, manifest lints, Clippy, docs-check, `cargo test --workspace`, lean-core, `--help` and docs replay; nothing packages. The only `"package"` argument lists in `xtask/src` are `package_archives.rs` (`--list`) and `VERIFIED_PACKAGE_ARGS` (two other crates, library verification). No workflow line unpacks an archive or tests in one. Mutant `packaged-test-includes-repository-schema`: `results/escape-workspace/result.json` exit 0, PASSED, first build in its target directory (8.60 s); `results/escape-archive/stderr.txt` shows `couldn't read` at `tests/canon_vectors.rs:19:34`, exit 101. |
| F-1 disposition REQUIRED_REPAIR, clause (a) | HOLDS | Read by me at the sealed head: rule 12, `docs/testing-standard.md` lines 198-202 ("Every bug fix ships with a test observed red on the unfixed code"; its one conversion is for an irreproducible failure; "hard to test" is named as no exemption; "Prevents: ... folklore in place of suite state"). Rule 3, lines 100-107 ("Bug fix: Adds a test, observed red first (rule 12)"; "the test diff must match"). Template line 11 ("Exactly one. The test diff must match it"). `AGENTS.md` ("Binding standards"; "new code complies from its first commit"). The header lists these as an acceptance criterion. The failure reproduces on demand (two base runs in this case), so the conversion does not apply. Issue #1120's Test plan and Definition of Done ask for the command run in the PR evidence; they do not say that no automated test is needed, they do not cite rule 12, and meeting them does not conflict with also meeting rule 12. So a recorded contract is violated. See CE-2 for a sentence of the standard the draft does not cite. |
| F-1 severity LOW | HOLDS | If triggered, the result is the defect of #1120 again: `cargo test` from the archive fails to compile. The library build, `cargo package` verification and `cargo publish --dry-run` are not affected (A1 and A6 transcripts exit 0 for those at the head; the base archive also packaged and verified with exit 0 while its tests failed). That is a minor impairment of a secondary use. Likelihood is recorded separately as prevalence UNKNOWN, as the records require. |
| F-1 alternative (owner acceptance) | HOLDS, with CE-2 | The records allow ACCEPTED with an explicit basis, and say an acceptance required by repository rules must come from the user. The pull request's author account is the repository owner's, but the commits carry agent trailers and neither the body nor the issues states a decision on rule 12, so the case cannot read an acceptance into them. The draft is right not to. It should cite the standard's own wording for this path (CE-2). |
| F-1 scope of "passes every gate" | HOLDS, with a limit to state | Executed for one step only: `cargo test -p wesley-cli-canon --locked` on the mutant. That no other gate would catch it is from source (preflight, workflows), which I confirmed. The finding's basis line (SOURCE and EXECUTED) is right; the sentence should not be read as an executed full preflight on the mutant (CE-6). |
| F-2 CONFIRMED, LOW, FOLLOW_UP | HOLDS | Packaged `Cargo.toml` at the head still has `[dev-dependencies.jsonschema]` (`acceptance-head.txt`, manifest sections); Holmes's `cargo test` in the archive lists `Compiling jsonschema v0.64.0`; `grep` for `jsonschema` in the unpacked `src` and `tests` finds nothing (both investigators). `docs/rust-standard.md` rule 19 sets no rule that a packaged manifest carry only used development dependencies, and in the workspace the dependency is used. No contract violated, no wrong action for any of the four audiences, nothing essential lost. Tests pass from the archive. |
| F-2 note "Not reconciled" | FAILS as a statement of what the evidence allows; no effect on the decision | The two counts reconcile. See section 6 and CE-1. |
| F-3 CONFIRMED, INFORMATIONAL, ACCEPTED | HOLDS | Each point is in the tree or the snapshots as described (`canon_vectors.rs` lines 4-5; `Cargo.toml` line 9; `CHANGELOG.md` line 73; README line 7; PR body "recorded in full" against the comment's "lines are removed"). No audience is led to a wrong action. The draft drops one of Watson's points, the `--locked` difference between the body and the issue; both forms were run here and pass (CE-8). |

### Rulings (material reassurances)

| ID | Result | Evidence I checked |
| --- | --- | --- |
| RUL-1 | HOLDS, scope as stated | `evidence/holmes/transcripts/acceptance-head.txt`: `Packaged 18 files`, `cargo test` 12 passed, 4 passed, 1 documentation example passed, `exit=0`, no enclosing workspace, `Cargo.lock unchanged`. `evidence/moriarty/transcripts/A1-head-package.txt`: the same counts, exit 0, also for `--locked --offline`, `--doc`, `--release` and `--all-targets --all-features`. Both transcripts give archive SHA-256 `ecf95075c289b3a70a2691cff0b7f6474d51b7c4278048d6c074d1cdd1cc2c90`, 25,752 bytes. Base controls (`acceptance-base.txt`, `A1-base-package.txt`): `Packaged 16 files`, four `couldn't read` errors, exit 101; `cargo test --doc` fails with a fifth `couldn't read` in `src/lib.rs`, exit 101. `f52c9b4d^{tree}` and `713a6cd0^{tree}` are both `6df66e18...` (my `git rev-parse`). The limits in the ruling match what ran. Holmes's `cargo package` printed `Updating crates.io index`, so packaging used the network; the ruling does not claim otherwise. |
| RUL-2 | HOLDS | The two sorted file lists in the Holmes transcripts differ only by the two fixtures, both present only at the head. `workspace-tests.txt` and `A3-workspace-lists.txt`: 18 names at each revision (17 tests and the documentation example), identical sorted names, 12 + 5 + 1 at the base and 12 + 4 + 1 + 1 at the head, exit 0. Schema mutant, valid rerun: `results/schema-rerun/` exit 101, panic at `tests/repository_schema.rs:23:5`, "\"moriartyAbsent\" is a required property". Digest mutant: `results/digest/` exit 101, `assert_eq` left `...5c`, right `...5d`. The digest trial ran in the shared target directory after the stale-binary incident, but its failure message carries the altered digest, so the mutated file was compiled in. The invalid first schema trial (0.06 s build, PASSED) is kept and not relied on. |
| RUL-3 | HOLDS, limits as stated | My own `git grep` at the base for `qw\.canon` and `fixtures/cli-canon`: only files of `crates/wesley-cli-canon` and two `qw.graphql` lines in `wesley-bin`. At the head no old path remains outside `CHANGELOG.md`. The directory walkers in `wesley-core` tests read `schemas/*.schema.json`, `test/fixtures/ir-parity` and `.graphql` files under `test/fixtures`. `preflight-head.txt`: `exit=0`, `elapsed_seconds=76`, 78 `test result: ok` lines, no `FAILED`. `A6-head-gates.txt`: `cargo publish --dry-run` packaged 18 files, `aborting upload due to dry run`, exit 0. `A5-merge-1114.txt`: automatic merge, four `release_crates` tests pass, `docs-check` exit 0, the three-crate `cargo package` exit 0, acceptance on the merged tree 12 + 4 + 1, exit 0. `pr-1130-meta.json` lists nine check runs, all SUCCESS, including "Repository hygiene preflight" (REPORTED). |
| RUL-4 | HOLDS, incomplete (CE-2) | The reading of the issue against the standard is sound, as set out under F-1. The ruling says the alternative is acceptance "only by the owner's explicit recorded basis" and rests that on the review's own records. The standard itself gives the form: "A \"no\" needs a revision or a written risk decision" (`docs/testing-standard.md` line 386, governing checklist items 3 and 4 at lines 390-391, which are rules 12 and 3). That supports Path B and says what it must be: written. |
| RUL-5 | HOLDS for the red-run method; HOLDS with a correction for Path B (CE-3) | Showing the new check red against the crate files of the unfixed tree in a throwaway worktree is consistent with `AGENTS.md` ("Never amend, rebase, squash"). On Path B, what the template criterion and the standard need is the written decision on the pull request. Variant B cannot make the declaration "match the diff": the bug-fix box stays ticked and its words stay untrue. It records the exception. |
| RUL-6 | HOLDS | The skill's condition is "material code revisions ... reviewed only by investigators who saw earlier findings". There is one sealed head and no revision in this round. Holmes, Moriarty and Watson's first deposition each declare a fresh context. |
| RUL-7 | HOLDS | `pr-1130-meta.json`: `isDraft: true`, `state: OPEN`. |

### Repairs

| ID | Result | New factual claims and what I found |
| --- | --- | --- |
| R-1 (REQUIRED_REPAIR, THIS_CHANGE, PROPOSED) | HOLDS as the Path A repair; design limits to carry (CE-4) | It resolves F-1 by adding the test rule 12 asks for, at the boundary where the defect shows. "Issue #1131 sizes it at 3": `.size_hours: 3`, confirmed. The acceptance conditions follow from #1131's Acceptance and from the base runs in this case. Not validated, and the draft says PROPOSED: nothing was built. Three points in Watson's design that the case file's one-paragraph edit drops: (1) `cargo package` contacted the registry index in Holmes's run, so a step that must be hermetic (rule 8) has to package offline, as the existing `cargo_package_file_list` does; (2) offline resolution of the unpacked build was observed on a warm cache only; (3) the red of this check is a compile error of a packaged test target, which is the outcome under test, and the pull request should say so because rule 4 says "A compile error is not a kill". The effort figure is the issue's estimate, not a measurement. |
| R-2 (REQUIRED_REPAIR, THIS_CHANGE) | HOLDS on Path A; HOLDS with corrected wording on Path B (CE-3) | Variant B's sentences are true of the evidence: the change departs from rules 3 and 12; the red observation is the hand-run acceptance command (reproduced twice here); #1131 is open with the title "Gate: build wesley-cli-canon tests from its packaged crate"; no existing expectation is edited (the diff changes include paths and a header comment, and moves one function). The owner's statement is a placeholder that only the owner can fill. Variant A is a template; its bracketed parts do not exist yet. The edit line "Make Kind of change and Tests added match the diff" overstates variant B, as noted under RUL-5. |
| R-3 (FOLLOW_UP) | HOLDS | `canon_validation.rs` has one `include_str!`, line 9, inside the crate. The quoted warning is the one in the transcripts. `exclude` holds one path. No guarantee is invented. Formatter not run, as stated. |
| R-4 (FOLLOW_UP) | HOLDS | Each clause of the proposed sentence is supported (see F-2). It gives no count. With CE-1 a count could now be given, but none is needed. |
| R-5 (FOLLOW_UP) | HOLDS | A proposal to file an issue. Watson's supporting facts check out: `xtask/Cargo.toml` has `publish = false` and declares `jsonschema`; `wesley-core` and `wesley-bin` declare it and have no `publish = false`. |
| R-6 (ACCEPTED, optional) | HOLDS | The three replacement sentences match the tree and the snapshots. |

Follow-up dispositions by audience: for the maintainer, F-2 and F-3 change no merge obligation. For the release operator, the new warning is explained in the manifest comment and `git log`; nothing fails. For the downstream packager, tests pass and the cost is extra packages to build. For the contributor, the gap is the missing check, which is F-1; R-3 stays a follow-up on either path, and on Path B it is the only guard a contributor meets until #1131, which the draft's notes keep in view through R-3.

### Probe dispositions

| ID | Result | Reason |
| --- | --- | --- |
| P-1 MINIMIZE_THEN_PROMOTE, PROPOSED | HOLDS | The oracle (Cargo's exit status in the unpacked archive) follows from the issue's Acceptance line, not from the implementation. Setup and diagnostic failure are told apart in the remaining work. Not validated, and labelled so. It blocks the decision only through F-1. |
| P-2 ARCHIVE | HOLDS | All variants passed; no contract asks for them as gates. |
| P-3 MINIMIZE_THEN_PROMOTE, PROPOSED | UNRESOLVED as labelled; not decision relevant (CE-5) | Its stated destination is "a calibration run ... recorded in the pull request", which is not a maintained test. By the records' table that destination is ARCHIVE, with reuse as the calibration of P-1's step. The label fits only if the author keeps a small failing fixture for the step. The remaining work named (rerun against the step itself; the archive trial used `--allow-dirty --no-verify` in a copy without Git metadata) is correct. |
| P-4 ARCHIVE | HOLDS | Mutation calibration of two assertions already in the suite; rule 4 forbids gating on a mutation score. |
| P-5 ARCHIVE | HOLDS | Faulty probe, kept beside its valid rerun; it supports no claim. |
| P-6 ARCHIVE | HOLDS | Three empty patches and four records in `failed-setup/`; nothing ran. |
| P-7 ARCHIVE | HOLDS | A maintained form would pin test names (a change detector) or read source text, which the standard excludes. |
| P-8 ARCHIVE | HOLDS | Bound to `16c26867`; the repeat-if-moved note is kept. |
| P-9 ARCHIVE | HOLDS | Existing gates. |
| P-10 ARCHIVE | HOLDS | Exit 0; no publication. |
| P-11 ARCHIVE | HOLDS; its rationale "counts not reconciled" is superseded by CE-1 | |
| P-12 ARCHIVE | HOLDS | `cargo tree -p jsonschema` does not select a non-member; not evidence. |
| P-13 ARCHIVE | HOLDS | Source inspection; the workspace suite is the executed counterpart. |

No probe is declared validated. The two proposed graduations are optional for any decision except through F-1.

### Decision

| Item | Result | Reason |
| --- | --- | --- |
| Precedence | HOLDS | No CRITICAL or HIGH finding; no demonstrated disqualifier, so not BLOCKED. No decision-critical evidence is missing: the facts of F-1 are established and what remains is the owner's choice between two paths, so not INVESTIGATION_REQUIRED. One CONFIRMED finding with a required repair gives CHANGES_REQUIRED. |
| Acceptance criteria 1 and 2 (Acceptance, Outcome) | HOLDS as met | RUL-1. |
| Criterion 3 (Definition of Done) | HOLDS, but the case file gives it no ruling of its own (CE-7) | The run is in the PR evidence (the author's comment, REPORTED, reproduced here). "Merged" is future. |
| Criterion 4 (Test plan) | HOLDS, same gap (CE-7) | Golden: the acceptance command, executed. Edge: the documentation example passes from the head archive and fails from the base archive. Drift between copies: `git ls-files` at the head shows one schema file and one copy of each `qw` fixture, so there is no second copy. The adjudication says this; the case file does not. |
| Criterion 5 (binding rules and template) | HOLDS as not met | F-1. |
| Coverage limits | HOLDS | Each listed limit matches the testimony. "Minimum supported Rust" and "Windows artifact replacement" are among the nine reported checks, and none of them builds tests from the archive, as the limit says. The last limit (no formal GitHub review) states GitHub's behaviour as fact; no review submission was attempted in this case, so it is not an observation of this case. It does not affect the decision. |
| Coverage matrix empty, stateful review N/A | HOLDS | The nine changed paths are a changelog line, a manifest line, a README, a documentation comment, three test files and two renamed fixtures. None polls, retries, saves evidence, decides identity or readiness, or recovers. |
| Path to READY | HOLDS for Path A; Path B needs the wording of CE-3 | Path A is minimal: without R-2 variant A the body would say "Tests added: None" beside a new test. Path B as drafted asks for the owner's acceptance and then a body edit. The standard asks for "a written risk decision"; no recorded contract distinguishes a body edit from the owner's written statement on the pull request. The minimal Path B is the written decision, covering rules 3 and 12, on the pull request. Variant B is a good place for it. |
| Batched follow-ups | HOLDS in substance (CE-9) | The rendered section lists the finding F-2, not the repairs. R-3, R-4 and R-5 are visible only in Notes. |

## 5. New claims in repairs

Listed in the Repairs table. None invents a guarantee or tells an audience it has nothing to do. Two claims stay unverified and are labelled so by the draft: everything bracketed in R-2 variant A, and the working of R-1's step. One claim is overstated: that R-2 variant B makes the declaration match the diff.

## 6. The package counts in F-2: reconciled

Both counts are correct for the command each investigator ran. The difference is build-dependency edges.

- Holmes ran `cargo tree -e normal,dev`. That leaves out build-dependencies: 84 packages, 37 with `jsonschema` pruned, 47 removed.
- Moriarty ran `cargo tree` with default edges, which include build-dependencies: 86 packages, 38 pruned, 48 removed.
- I reran both forms in the unpacked head archive (`cargo tree --offline --locked --prefix none`, with and without `-e normal,dev`, with and without `--prune jsonschema`, deduplicated). Results: 86 and 38 with default edges; 84 and 37 with `-e normal,dev`. The two packages present only with default edges are `autocfg v1.5.0` and `version_check v0.9.5`. `version_check` is a build-dependency of `ahash`, reached only through `jsonschema`; `autocfg` is a build-dependency of `num-traits`, which `proptest` also needs, so it stays after pruning. Lists: `scratch/checker/all-default.txt`, `all-normal-dev.txt`, `pruned-default.txt`, `pruned-normal-dev.txt`.
- Cross-check from an execution already in evidence: the `cargo test` section of `evidence/holmes/transcripts/acceptance-head.txt` has 86 `Compiling` lines, including the crate itself and both `autocfg` and `version_check`.

So `cargo test` from the archive compiles 86 packages including the crate; 48 of them, `jsonschema` and 47 others, are there only because of `jsonschema`. Holmes's "47" counts `jsonschema` itself and misses `version_check`. The draft's instruction "Quote no number until reconciled" can be lifted; the draft's "differ by two" is right for the totals (84 and 86) and the surplus differs by one (47 and 48). All counts are for this host and lockfile; `cargo tree` lists packages for the host platform.

## 7. Dropped, softened or overstated

- **Dropped, small:** the adjudication's point that no copy of the schema or fixtures exists (Test plan, drift) is not in the case file (CE-7). Watson's `--locked` point is not in F-3 (CE-8). Watson's design conditions for R-1 are shortened to one paragraph (CE-4). Moriarty's limit that the escape mutant was run against one test step, not a full preflight, is not in F-1 (CE-6).
- **Softened:** nothing material. Watson's first deposition put W-F-1 at UNKNOWN and INVESTIGATE; the recall explains the move to LOW and REQUIRED_REPAIR, and the frozen deposition is unchanged (digests match).
- **Overstated:** "Not reconciled" for the counts (CE-1); "match the diff" for R-2 variant B (CE-3). F-1's second impact sentence, "a maintainer reading the ticked box believes a red-first test exists", is weak as a wrong-action claim because the next line of the body says no test was added; the draft rests the disposition on clause (a) only, which is correct, and should not be read as relying on clause (b).
- **Handling note:** the stdout and stderr files under `evidence/moriarty/mutants/results/` have no `Compiling` lines and no absolute paths, so they were filtered after the run like the transcripts. `COMMANDS.md` states this for transcripts only. No conclusion depends on the removed lines.
- **Not softened:** Moriarty left F-1's disposition to adjudication and named the other reading (FOLLOW_UP if the issue's test plan satisfies rule 12). RUL-4 answers that reading openly and keeps the owner's acceptance as the alternative.

## 8. Incomplete checks and their decision relevance

| Not done | Relevance |
| --- | --- |
| I did not rerun any build, test or mutant; RUL-1 to RUL-3 rest on the investigators' transcripts, which I read as SOURCE. Two separate executions agree on counts, exit codes and the archive digest. | Not decision-critical: the decision turns on F-1, whose facts I confirmed from the diff, the body, the standards and the xtask and workflow sources. |
| R-1 is unbuilt; its offline and timing assumptions are untested. | Not decision-critical now. It becomes the subject of the next round if Path A is taken. |
| The acceptance command on Linux, Windows or Rust 1.88 was run by nobody. | Stated as a coverage limit. No acceptance criterion names a platform. |
| Draft #1114 was not read by me; RUL-3's merge result is bound to `16c26867`. | Stated in the ruling. |
| Whether the pull request's own disclosure, or issues #1120 and #1131 taken together, already amount to the owner's written risk decision. | This is the owner's to say, not a reviewer's. It is exactly the choice Path B puts to the owner; it does not make the decision uncertain. |

## 9. Proposed errata

Each is checked against the evidence cited above. None changes the decision, a finding's status, severity or disposition, or the set of required repairs on Path A.

- **CE-1 (F-2 notes, P-11, adjudication F-2).** Original: "Holmes counted 84 ... Moriarty counted 86 and 38. Not reconciled. Quote no number until reconciled." Correction: "Reconciled by the decision check. Holmes's command (`-e normal,dev`) leaves out build-dependencies; Moriarty's (default edges) includes them. With build-dependencies, `cargo test` from the archive compiles 86 packages including the crate, 38 without `jsonschema`; 48 packages, `jsonschema` and 47 others, are present only because of it. Holmes's own test run shows 86 `Compiling` lines." Affected decisions: none.
- **CE-2 (RUL-4, F-1 adverse consequence).** Add: "`docs/testing-standard.md` line 386 says of reviewer checklist items 3 (rule 12) and 4 (rule 3): 'A \"no\" needs a revision or a written risk decision.' Path A is the revision. Path B is the written risk decision, and it has to come from the owner." Affected decisions: none; it grounds Path B in the repository's own text.
- **CE-3 (RUL-5, R-2, path to READY).** Original: "Path B: the repository owner's explicit recorded acceptance ... then R-2 variant B" and R-2 "Make Kind of change and Tests added match the diff". Correction: "Path B: the owner's written risk decision for rules 3 and 12 on this pull request, recorded on the pull request. R-2 variant B puts it in the body and is the recommended form; an owner comment on the pull request meets the same need. Variant B does not make the ticked box true; it records the exception beside it." If the front office keeps the body edit as strictly required instead, it should name the contract that requires the body and not a comment, and that changed wording needs a recheck.
- **CE-4 (R-1).** Add to the edit: "Package offline (`cargo package` contacted the registry index in this case); the offline unpacked build was observed on a warm cache only; the pull request states that the check's red is a compile error of a packaged test target and that this is the outcome under test (rule 4)."
- **CE-5 (P-3).** Relabel ARCHIVE with the note "reused as the calibration run for P-1's step", or keep MINIMIZE_THEN_PROMOTE only with a maintained failing fixture as the destination.
- **CE-6 (F-1 mechanism).** Add: "Executed for the crate's test step only; that no other gate packages and tests the crate is from source."
- **CE-7 (rulings).** Add a ruling for criteria 3 and 4: "Definition of Done: the run is in the PR evidence (REPORTED, reproduced in this case); 'merged' is pending. Test plan: golden executed; edge (documentation example) passes at the head and fails at the base; no second copy of the schema or fixtures exists at the head, so drift between copies cannot occur."
- **CE-8 (F-3).** Add the dropped point: "The PR body's command has `--locked`; the issue's does not. Both forms were run and pass."
- **CE-9 (Batched follow-ups).** Name the repairs in the issued account: R-3 (F-1 and F-3), R-4 and R-5 (F-2).
- **CE-10 (coverage limits, last item).** Reword to: "No formal GitHub review was attempted; GitHub does not accept a request-changes review from the pull request's own author account, so the verdict is in the case comment."

## 10. Recommendation

**Issue as drafted, with the errata above applied in a new edition.** The decision `CHANGES_REQUIRED` on F-1 holds on the evidence, F-1 meets the adverse-consequence rule under clause (a) on my own reading of the standards, LOW is the right severity, and no finding is missing, inflated or quietly lowered. CE-3 touches the wording of Path B; if it is applied as written here, no further check is needed. Any other change to a finding, a required repair or the path to READY needs a recheck. A fresh blind code pass is not required for this round.

Valid only for the recorded artifacts, environment and examined scope.
