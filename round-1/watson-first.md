# Watson: first deposition (blind reader assessment)

Case `wesley-pr1130-r1`, round 1. Target: pull request flyingrobots/wesley#1130 at head `368222116b7b24a063089b1fa5df9f7753a4cd73`, base `713a6cd0eee2cf7679d3d77de7baad80008f1822`. Phase: first deposition only. This is a simulated reader assessment, not a usability study. It contains no probes, no repairs and no decision.

## Declaration

- Prior exposure: none beyond the commissioning message, the role packet (`packets/watson.md`), the binding rules (`packets/binding-rules.md`) and the files listed below. I was told nothing about what anyone thinks of this change.
- I did not read `evidence/holmes`, `evidence/moriarty`, `scratch`, `reports`, the author's worktree or its notes directories.
- I ran nothing: no cargo, no build, no test, no `gh`. I used only file reads and text searches in `tree-holmes` (read-only) and `evidence/source/`. I wrote only this file.
- Reviewer basis: fresh agent context. I am not the author of the target.

## Material read

All repository paths are at the sealed head, read in `tree-holmes` (`git rev-parse HEAD` printed the sealed head).

| Source | What I read |
| --- | --- |
| `evidence/source/pr-1130-body.md` | whole |
| `evidence/source/pr-1130.diff` | whole |
| `evidence/source/pr-1130-author-evidence-comment.md` | whole |
| `evidence/source/issue-1120.json`, `issue-1131.json`, `pr-1130-meta.json`, `retrieved-at.txt` | whole |
| `crates/wesley-cli-canon/README.md`, `Cargo.toml` | whole |
| `crates/wesley-cli-canon/src/lib.rs` | lines 1-30 |
| `crates/wesley-cli-canon/tests/canon_vectors.rs`, `canon_validation.rs` | file headers and `include_str!` lines; `repository_schema.rs` whole (from the diff) |
| `CHANGELOG.md` | headings, lines 14-20 and 60-76 |
| `AGENTS.md` (as supplied in my instructions), `docs/testing-standard.md`, `docs/rust-standard.md`, `RELEASE.md`, `docs/ci.md`, `.github/pull_request_template.md` | whole |
| Text searches over the tree | the old and new fixture paths, the schema file name, `repository_schema`, `jsonschema`, `proptest`, `exclude`/`include` keys in manifests, `cli-canon` in `RELEASE.md`, `docs/*.md`, `README.md`, `CONTRIBUTING.md` |

_Table 1. Material behind this deposition. Everything about the red and green runs is REPORTED by the author; I reproduced none of it._

Not read: draft pull request #1114, `docs/architecture.md`, `docs/rfc/0001-wesley-cli.md`, the `xtask` sources (file names only), the workflows, the full bodies of the test files.

## Summary

I can follow this change. The pull request body, the evidence comment, the commit message, the diff and the changed pages tell one consistent story, and the counts agree with each other everywhere I compared them (16 and 18 packaged files; 12 + 4 tests and 1 documentation example from the archive; 12 + 4 + 1 and 1 in the workspace; four `couldn't read` errors). The limits are stated openly: no automated test, no CI gate, a packaging warning, and the schema test absent from the package.

One point needs a decision that the text leaves to the reader (W-F-1). The rest are small.

## Per-perspective answers

### Maintainer deciding the merge

**Do I need to change anything?** Nothing in my own setup. I do have to make one judgment before merging: whether a hand-run acceptance command satisfies the bug-fix rule, or whether I am granting an exception (W-F-1).

**Can I tell from this?** Mostly yes.

- What changed and why: clear. "Every file that a packaged target of `wesley-cli-canon` reads at compile time is inside the package." (PR body, Invariant affected.)
- Whether it resolves #1120: the issue's Definition of Done is "Merged with the acceptance command run in the PR evidence", and the comment holds a red and a green run. I can tell the claim; the runs are the author's, as the body says: "Both runs are author-time observations".
- What is not covered: stated. "Nothing in CI builds tests from a packaged crate. A later `include_str!` that leaves the crate directory would compile in the workspace and fail only from the archive. flyingrobots/wesley#1131 tracks a gate for it."
- Interaction with #1114: stated as a trial merge the author ran. I cannot check it from the material I have.
- Whether the standards are met: I cannot tell on one point, see W-F-1.
- The unchecked box "`cargo xtask legacy-preflight` passes, if Node tooling or the lockfile changed" is consistent with its own condition (neither changed). Two Markdown files changed, and `docs/ci.md` says the Markdown checks live in `legacy-preflight`; the metadata snapshot shows "Repository hygiene preflight" with conclusion SUCCESS, so I am not left guessing.

### Release operator who will package and publish the crate

**Do I need to change anything?** No step changes. I should expect one new warning line when Cargo packages this crate.

**Can I tell from this?** Yes from the pull request; less so from the tree alone.

- The warning is named exactly and explained: "Cargo prints `warning: ignoring test repository_schema as tests/repository_schema.rs is not included in the published package` each time it packages this crate. That is the exclusion working." The green listing shows the same line.
- `RELEASE.md` tells me to "read `cargo package --list` yourself if a crate's contents changed". The evidence comment gives the 18-file list, so that reading is possible without rerunning.
- At this head `RELEASE.md` says "Six crates are published to crates.io" and does not name `wesley-cli-canon`. The body says #1114 "adds this crate to the published set". So the procedure for publishing this crate is not in this change, and the body does not pretend it is. See W-F-5 for where the warning explanation lives after merge.
- "`cargo xtask` release commands read only Cargo's exit status" is a statement I take on the author's word; I did not read the `xtask` sources.

### Downstream consumer or packager building or testing from the `.crate` archive

**Do I need to change anything?** No. The library is unchanged ("No library code changes. The package gains two fixture files and loses no file it had."). `RELEASE.md` does not list this crate as published, so I read this as a fix that arrives before any release of the crate; no page says that in one sentence, and I did not check the registry.

**Can I tell from this?** Yes for the main point, with two small gaps.

- The crate README now says what is and is not in the archive: "It is not part of the packaged crate." (schema) and "Both are in the packaged crate." (fixtures). That is what I need.
- I will run 16 tests and 1 documentation example from the archive, not 17. The body says so: "The packaged crate no longer runs the schema test. It runs only in the repository." The README and CHANGELOG say the schema test is "in a file excluded from the package".
- Gap: the archive still declares the `jsonschema` development dependency, which no packaged target uses (W-F-2). Nothing tells me that.
- Gap: a comment inside the archive points at a file the archive does not contain (W-F-4).

### Contributor adding tests to `crates/wesley-cli-canon`

**Do I need to change anything?** Yes, a habit: a test that should build from the package must read only files inside the crate directory, and a test that reads repository files belongs in a file listed in `exclude`.

**Can I tell from this?** Only if I open the right file (W-F-3). The rule is written in the headers of `tests/canon_vectors.rs` and `tests/repository_schema.rs` and in a `Cargo.toml` comment. It is not in `tests/canon_validation.rs`, `src/lib.rs`, the crate README, or `docs/testing-standard.md`, and nothing fails in the workspace if I break it. The pull request says the last part plainly and files #1131.

## Claims as a reader meets them

| ID | Proposition (source) | Assessment | Basis | Note |
| --- | --- | --- | --- | --- |
| W-C-1 | The two `qw` fixtures moved with no content change (PR body, Approach) | SUPPORTED | SOURCE | The diff shows `similarity index 100%` for both renames. |
| W-C-2 | `test/fixtures/cli-canon/qw.graphql` stays because `wesley-bin` reads it (PR body) | SUPPORTED | SOURCE | The file is present; `crates/wesley-bin/tests/cli/cli_canon.rs` lines 51 and 247 name it. |
| W-C-3 | No other reader of the moved files remains at the old path (commit message: "No other crate read them") | SUPPORTED for the paths I searched | SOURCE | A text search for the old path and file names found no remaining reference outside the changelog entry. A reader that builds the path at run time or by a directory walk would not show in this search. |
| W-C-4 | The schema test moved unchanged (PR body) | SUPPORTED | SOURCE | The removed and added function bodies in the diff are the same text. |
| W-C-5 | The acceptance command is red at `f52c9b4d` and green at `36822211` (PR body, comment) | UNRESOLVED by me | REPORTED | Listings are in the comment, with "`Compiling` and download lines ... removed". I ran nothing. |
| W-C-6 | The workspace still runs the same 17 tests and 1 documentation example (PR body) | UNRESOLVED by me | REPORTED | Consistent with the diff (one test moved, none removed). Not executed. |
| W-C-7 | `cargo xtask preflight` passes (checklist) | UNRESOLVED by me | REPORTED | The metadata snapshot records "Rust product preflight" SUCCESS for the head. I did not look at what that job ran. |
| W-C-8 | The two pull requests can merge in either order; trial merge clean (PR body, Relation to #1114) | UNRESOLVED by me | REPORTED | Not inspected. |
| W-C-9 | `cargo xtask` release commands read only Cargo's exit status (PR body, Failure modes) | UNRESOLVED by me | REPORTED | Not inspected. |

_Table 2. Reader-relevant claims. UNRESOLVED here means "I did not check it in this phase", not "doubtful"._

## Observations

### W-F-1. The checked "Bug fix" box says a test was added; the next sentence says none was

- Evidence: PR body, Kind of change: "- [x] Bug fix: adds a test that was observed red on the unfixed code", followed by "This is a bug fix, but it adds no automated test. The red observation is the issue's acceptance command, run by hand at the unfixed revision". Tests added: "None."
- Contract the reader will compare it with: `docs/testing-standard.md` rule 12, "Every bug fix ships with a test observed red on the unfixed code ... \"Too trivial\", \"hard to test\", and \"the patch is obvious\" are not exemptions."; rule 3, Table 3.1, "Bug fix | Adds a test, observed red first (rule 12)"; the template comment "Exactly one. The test diff must match it". Against that, issue #1120's test plan names "Golden: the acceptance command" and its Definition of Done asks only for "the acceptance command run in the PR evidence".
- What the reader cannot tell: whether the pull request claims that the hand-run command meets rule 12, or asks the maintainer to accept a departure from it until #1131. The body discloses the facts fully but never says which of the two it is, and does not cite rule 12. The body does cite rule 4 elsewhere, so the omission stands out.
- Impact: maintainer reads only the checkboxes, or reads the disclosure as compliance → merges without recording a decision on rule 12 → the acceptance criterion "Repository binding rules ... and the pull request template's own declarations" is settled by default, not by choice.
- Status: CONFIRMED as a textual tension (SOURCE). Whether it is a rule violation is for adjudication, not for me. Severity: UNKNOWN (it depends on how the owner reads rule 12 against the issue's test plan). Origin: INTRODUCED. Intentionality: UNKNOWN. Disclosure: the facts are DISCLOSED to the maintainer; the standing under rule 12 is not stated. Disposition: INVESTIGATE. Decision relevance: bears on acceptance criterion 5.

### W-F-2. The package keeps a development dependency that no packaged target uses

- Evidence: `crates/wesley-cli-canon/Cargo.toml` line 24, `jsonschema = { version = "0.64", default-features = false }`; the only use in the crate is `tests/repository_schema.rs` line 20 (`jsonschema::validator_for`), and line 10 of the manifest excludes that file from the package. `proptest` is still used by the packaged `tests/canon_validation.rs`.
- What the reader cannot tell: the pull request body, README and CHANGELOG do not mention it. Issue #1131 mentions in passing that "the build compiles `jsonschema` and `proptest` again for the unpacked crate".
- Impact: a packager who runs `cargo test` from the archive, or who must supply every declared development dependency, resolves and builds `jsonschema` although no packaged test uses it. That consequence is my inference from the manifest; I did not run it. No test fails because of it.
- Status: CONFIRMED for the unused declaration (SOURCE); the cost is INFERENCE. Severity: LOW. Origin: INTRODUCED (before this change the packaged `canon_vectors.rs` used it). Intentionality: UNKNOWN. Disclosure: UNDISCLOSED to the consumer and packager. Disposition: FOLLOW_UP. Decision relevance: none of the recorded acceptance criteria speaks to it.

### W-F-3. The rule a contributor must follow is written only in two test headers and a manifest comment

- Evidence: `tests/canon_vectors.rs` lines 4-5, "Every input is inside the crate directory, so these tests also build from the packaged crate. The JSON Schema test is in `repository_schema.rs`."; `tests/repository_schema.rs` lines 4-7; `Cargo.toml` line 9, "This test reads the JSON Schema at the repository root, which a package cannot contain." The header of `tests/canon_validation.rs` (lines 1-3) and the crate README say nothing about it.
- What the reader cannot tell: a contributor who adds a new test file, or edits `canon_validation.rs` or the documentation example, meets no statement of the rule and no failing check. The pull request says the check is missing ("would compile in the workspace and fail only from the archive") and files #1131, so the maintainer knows; the contributor is told only by the two headers.
- Impact: contributor adds an `include_str!` that leaves the crate, or a repository-reading test file without an `exclude` entry → workspace and CI stay green → the packaged crate's tests stop compiling again, unnoticed until #1131 lands.
- Status: CONFIRMED as a documentation location fact (SOURCE); the regression path is the one the pull request itself describes. Severity: LOW. Origin: EXPOSED (the gap in CI predates the change; the convention is new). Disclosure: DISCLOSED to the maintainer, partly to the contributor. Disposition: FOLLOW_UP (already tracked in part by #1131). Decision relevance: issue #1120 does not require a gate.

### W-F-4. A packaged comment points at a file that is not in the package

- Evidence: `tests/canon_vectors.rs` line 5, "The JSON Schema test is in `repository_schema.rs`." The file is packaged (green listing); `repository_schema.rs` is not.
- Impact: a reader of the unpacked archive looks for the file and does not find it. `Cargo.toml.orig` in the archive carries the `exclude` line and its comment, and the README says the schema is not packaged, so the answer is one step away.
- Status: CONFIRMED (SOURCE, plus the REPORTED file list). Severity: INFORMATIONAL. Disposition: ACCEPTED as it stands unless the front office sees more in it; I identify no wrong action.

### W-F-5. Where the packaging warning is explained after merge

- Evidence: the warning is explained in the pull request body, the evidence comment and the commit message. In the tree, the `Cargo.toml` comment explains the exclusion but not that Cargo warns about it. `RELEASE.md` and `docs/ci.md` do not mention this crate at this head.
- Impact: a release operator who meets `warning: ignoring test repository_schema ...` later, without this pull request open, has the manifest comment and `git log` to go on. That is probably enough; AGENTS.md says "Git is the archive". I record it because the operator audience was named and the release page for this crate is in another pull request (#1114).
- Status: CONFIRMED (SOURCE). Severity: INFORMATIONAL. Disposition: ACCEPTED; no wrong action identified.

### W-F-6. Small wording points

None of these changed what I would do; I list them so they are not rediscovered.

- CHANGELOG: "The `qw` digest fixture moved from `test/fixtures/cli-canon/`". Two files moved (`qw.canon.json` and `qw.canon.sha256`) and `qw.graphql` remains in the old directory. The README line names both moved files, so a reader who needs the detail finds it.
- README: the schema link targets the `main` branch (`.../blob/main/schemas/wesley-cli-canon-v1.schema.json`). A reader of a packaged version is sent to whatever `main` holds then, not to the revision the crate was built from.
- PR body: "recorded in full in the first pull request comment"; the comment itself says "`Compiling` and download lines are removed from the listings". The comment is the accurate one.
- PR body uses `cargo package -p wesley-cli-canon --locked`; the issue's acceptance line has no `--locked`. The body quotes its own command, so this is visible.
- Status: CONFIRMED (SOURCE). Severity: INFORMATIONAL. Disposition: ACCEPTED.

## What read cleanly

- The Alternatives rejected table answers the obvious question (why not copy or move the schema) before I had to ask it, and ties the answer to the issue's own named risk, "fixture drift between the copies".
- The README change answers the consumer's question in the place a consumer looks.
- The body separates author-time observation from replay, as the template asks.
- "Closes flyingrobots/wesley#1120" and a filed follow-on (#1131) meet the AGENTS.md rules on naming an issue and on follow-on work, as far as text can show.

## Limits

- No execution of any kind. Every statement about what Cargo packages, compiles, warns or runs is the author's report or my inference from source.
- I did not read #1114, so I cannot speak to the interaction claim (W-C-8).
- I did not read the `xtask` sources or the workflows, so I cannot speak to what the release commands or the CI jobs look at (W-C-7, W-C-9).
- W-C-3 rests on text search for literal paths; a reader that walks `test/fixtures/` or `crates/*/tests/` by directory would not appear in it.
- I did not check crates.io, so "this crate has not been published" is read from `RELEASE.md` only.
- I did not check that the README's new external link resolves or how the repository's link checker treats it.
- Severity and disposition values above are a reader's provisional labels for the front office to adjudicate. I prescribe no repairs.
