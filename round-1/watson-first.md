# Watson: first deposition

Case `wesley-pr1104-r1`, pull request flyingrobots/wesley#1104, head `4ca023d30aff46613a1502fcdc534c741f9a4d8a`, base `713a6cd0eee2cf7679d3d77de7baad80008f1822`. Phase: first deposition, a simulated reader assessment. This is not a usability study, and it prescribes no repairs.

## Summary

I could follow the change, and each of the three readers can tell what to do. The owner can see what was decided, what the pull request does about each row of the contract, and which digests move. A maintainer can find the rule, the code that chooses the form and the tests. A consumer is told when a stored digest must be re-pinned and when it need not be.

Five places could leave a reader with a wrong or incomplete picture. None of them hides the digest change. They are W-F-1 to W-F-5 below; all rest on source inspection only.

## Declarations

- **Prior exposure:** none. Fresh context. I had not seen the pull request, the issues or this code before the assignment. I have not seen any other investigator's output.
- **Read:** `exhibits/pr-body.md`, `exhibits/issue-1035.md`, `exhibits/issue-1110.md`; the six commit messages in the range; the diff of `CHANGELOG.md`, `docs/architecture.md`, `docs/testing-standard.md`, `crates/wesley-core/README.md`; the rustdoc on `normalize_schema_sdl`. To check what the prose says against what it describes, I also read `crates/wesley-core/src/adapters/apollo/schema_roots.rs`, `crates/wesley-core/src/domain/normalized_schema_definition.rs`, part of `crates/wesley-core/tests/normalized_schema_roots.rs`, the new fixture pair, and the first lines of the fixtures the pull request names.
- **Ran:** read-only `git log`, `git diff`, `git ls-files` and `grep` in the subject worktree. No build, no test, no probe, no `wesley` invocation.
- **Could not inspect:** the GitHub pages themselves (only the saved exhibits), `docs/cli.md` beyond its `normalize-sdl` headings, and anything downstream of this repository.
- **Basis of every observation:** SOURCE (the bytes of the documents and code) and INFERENCE from them. Nothing here is EXECUTED. Where I report what the pull request says it ran, that is REPORTED.

## Audience and available material

| Reader | Decision they face | Material they would meet |
| --- | --- | --- |
| Repository owner | Merge or not; what to tell users | Pull request description, issue 1110 and its comments, issue 1035, `CHANGELOG.md` entry, commit messages |
| Maintainer of `wesley-core` | How to work on this code next | `docs/architecture.md`, `crates/wesley-core/README.md`, rustdoc, `docs/testing-standard.md`, commit messages, the tests |
| Consumer of normalized SDL or its digests | "Do I need to change anything?" | `CHANGELOG.md` entry, `crates/wesley-core/README.md`, rustdoc on `normalize_schema_sdl` |

## Per-perspective answers

### The repository owner

**Can I tell what was decided and whether this pull request delivers it?** Yes. The pull request opens with "Implements the decision in flyingrobots/wesley#1110 (option A)" (`exhibits/pr-body.md` line 3), and its second table maps each of the eight contract rows from the decision comment to named tests (`exhibits/pr-body.md` lines 32-41, against `exhibits/issue-1110.md` lines 117-126). The issue 1035 acceptance case and its implicit-root control are pointed out under that table ("the first and seventh rows", line 43). I did not check that the tests do what the table says; that is not a reader's question.

**Can I tell which digests move?** Yes. The description states the rule ("change for a schema whose effective roots differ from the implicit defaults, or that has a schema-level directive or a description", line 47), what does not move (`wesley schema hash` and `compute_registry_hash`, same line), and a repository count: "29 gave the same digest, 11 are refused by both ... and 6 differ" (line 49). The arithmetic is consistent (29 + 11 + 6 = 46), as are the test counts across the description and commit messages (13 = 12 new + 1 kept; red commit 8 + 2 + 1 = 11 failing; five tests passing on red, five calibrated).

**Do I know what to tell users?** Yes: the `CHANGELOG.md` entry is written to be relayed. It leads with a bold sentence, "Normalized SDL digests change for some schemas." (`CHANGELOG.md` line 72), then separate bullets for changed digests, unchanged digests, the normal form and the new refusals (lines 73-76), with the instruction "Re-pin any stored digest of such a schema." (line 73).

**What I would want to notice before merging:** W-F-2 (the last comment on the decision issue disagrees with the changelog), W-F-3 (the accepted digest change is wider than the words of option A), and W-F-5 (the list of affected repository files reads as complete, and I could not confirm that from the page).

### The maintainer of wesley-core

**Can I find the rule and the code?** Yes. `docs/architecture.md` line 71 states the principle, the three parts of the normal form, the refusals, and ends by naming both locations: "The types are in `domain/normalized_schema_definition.rs`, and the choice between the forms is `schema_definition_form` in `adapters/apollo/schema_roots.rs`." Both files exist and their rustdoc agrees with the page (`crates/wesley-core/src/adapters/apollo/schema_roots.rs` lines 129-143; `crates/wesley-core/src/domain/normalized_schema_definition.rs` lines 22-45).

**Can I tell what is deliberately left undone?** Yes. Invalid root bindings are "still accepted by lowering and are written as resolved; flyingrobots/wesley#1115 owns rejecting them" (`exhibits/pr-body.md` line 61). The IR not recording roots is tracked by flyingrobots/wesley#1121 (`docs/architecture.md` line 71; `crates/wesley-core/README.md` line 87). The directive-order equivalence is stated as a known property (`exhibits/pr-body.md` line 62).

**Can I tell how the goldens and generated tests are reviewed?** Yes. `docs/testing-standard.md` line 365 says what to inspect in the new `schema-definition` golden, and line 331 records the 343 generated documents.

**What would trip me:** W-F-1. Four documents I would read first state the rule without the condition the code applies. W-F-4 also bears on me: the refusals live in the normalizer and not in lowering, which the prose implies but never says outright.

### The consumer of normalized SDL or its digests

**Do I need to change anything?** I can tell. If my schema has roots that differ from the implicit defaults, a schema-level directive, or a schema description, its `wesley normalize-sdl --hash` value changes and I must re-pin it (`CHANGELOG.md` line 73). If it has none of those, its bytes and digest are what they were (line 74). If I only use `wesley schema hash` or `compute_registry_hash`, nothing changes for any schema (line 74). The three root cases are spelled out in the parenthesis on line 73, and the example of an explicit binding that does not change the digest is given on line 74.

**If I read normalized SDL, what will look different?** The text may now begin with a `schema` definition, or with one `extend schema @...` line (`CHANGELOG.md` line 75). `crates/wesley-core/README.md` lines 56-85 show an input and its output side by side, which answered my questions faster than the prose did.

**Might my input stop normalizing?** I am told so: two `schema` definitions, or a `schema` definition that binds no root, "fails with a lowering error in the `schema` area" (`CHANGELOG.md` line 76). What I am not told is in W-F-4.

**What would trip me:** W-F-1, if I try to predict the output for a schema that has a description and default roots; and W-F-2, if I follow the changelog's reference to the decision issue and read its last comment.

## Cited observations

### W-F-1. "Roots equal to the defaults are not written" is stated without its condition in four places

- **Status:** CONFIRMED. **Basis:** SOURCE.
- **What the reader meets.** The rule is given unconditionally in:
  - the rustdoc on `normalize_schema_sdl`: "Root bindings that equal the implicit defaults ... are not written" (`crates/wesley-core/src/adapters/apollo.rs` lines 112-116);
  - `crates/wesley-core/README.md` line 54: "When the roots are exactly the implicit defaults it writes no binding";
  - `docs/architecture.md` line 71: "when the effective roots equal the implicit defaults ... no binding is written";
  - `CHANGELOG.md` line 75: "roots that equal the implicit defaults are not written."
- **What the code and one test do.** A schema with a description and default roots gets a full `schema` definition with its roots written. The choice is `description.is_none() && roots == ...` (`crates/wesley-core/src/adapters/apollo/schema_roots.rs` lines 171-174), and `schema_description_survives_normalizing` expects `schema {\n  query: Query\n}` under the description (`crates/wesley-core/tests/normalized_schema_roots.rs` lines 266-282). The pull request description has it right: "Any other roots, or a description" (`exhibits/pr-body.md` line 21), and so does the rustdoc on the private `schema_definition_form` ("and the schema has no description", `schema_roots.rs` lines 131-134).
- **Effect on the reader.** A consumer or maintainer who reads only the public rustdoc, the README, the architecture page or the changelog's normal-form bullet would predict that a described schema with default roots normalizes with no bindings, and would then have to wonder where the description goes, since `docs/architecture.md` says directives fall back to `extend schema` but a description cannot. The digest guidance is not affected: `CHANGELOG.md` lines 73-74 do list the description among the causes of a changed digest. I identified no wrong action beyond a wrong prediction of the output text.

### W-F-2. The last comment on issue 1110 says nothing in the repository is affected; the changelog names five files

- **Status:** CONFIRMED. **Basis:** SOURCE.
- **What the reader meets.** The later of the two comments on the decision issue reads: "accept new content hashes for schemas that use them. Nothing in the repo is affected (no fixture or example binds an operation root)." (`exhibits/issue-1110.md` line 134, dated 04:13Z, after the decision comment at 02:31Z on line 97). The changelog says: "In this repository that is `test/fixtures/cli-canon/qw.graphql` and four files under `test/fixtures/composition/`" (`CHANGELOG.md` line 73), and the pull request description says six tracked files differ (`exhibits/pr-body.md` line 49).
- **Why both can be read as true, and why that does not help.** The comment speaks of root bindings; the five files change through schema-level directives or a description. A reader has to work that out. The comment is also the newest entry in the thread, restates the decision without the contract table, and scopes the hash change to "schemas that use" explicit root bindings.
- **Effect on the reader.** `CHANGELOG.md` line 72 sends readers to flyingrobots/wesley#1110. A consumer or the owner who reads that thread to its end leaves with a narrower statement of who is affected than the changelog gives, and with "nothing in the repo is affected" against a named list of five. This is in an exhibit, not in the diff; the changelog itself is unambiguous.

### W-F-3. The accepted digest change is wider than the words of option A and of the pull request title

- **Status:** CONFIRMED as an observation about wording. **Basis:** SOURCE, INFERENCE.
- **What the reader meets.** Option A is worded "schemas with explicit root bindings get new hashes" (`exhibits/issue-1110.md` line 38), decision D1 as "Preserve the meaning of explicit root bindings ... and accept the content-hash changes that follow" (line 102), and the pull request is titled "preserve GraphQL operation root bindings in normalized SDL". In the repository, none of the five existing files that change does so through a root binding: all change "through schema-level directives or a description" (`CHANGELOG.md` line 73). Four of them are composition packages that begin `extend schema @wes_package(...)` (for example `test/fixtures/composition/core.graphql` line 1).
- **Is it disclosed?** Yes, plainly, in the description's first paragraph and digest section (`exhibits/pr-body.md` lines 3, 47, 49) and in the changelog. The contract's last row ("Schema extensions, schema-level directives and descriptions: No silent information loss", `exhibits/issue-1110.md` line 126) implies it.
- **Effect on the reader.** The owner can tell, but only by reading past the title and the decision's wording. By inference from the repository's own fixtures, the class of user most likely to see a new digest is anyone normalizing a schema that carries a schema-level directive such as `@wes_package`, not the user of custom root names the issue was written about. Whether that matches what the owner meant to accept is the owner's call; I can only say the material lets them see it.
- **Related, and stated in the material:** downstream exposure is not measured anywhere I read. Issue 1110 says "Neither has been measured" (line 49); the pull request counts this repository only.

### W-F-4. The new refusals: what to write instead, and which commands refuse, are left to inference

- **Status:** CONFIRMED. **Basis:** SOURCE, INFERENCE.
- **What the reader meets.** "a document with more than one `schema` definition, or with a `schema` definition that binds no root (the brace-less `schema @directive`, which the parser admits), fails with a lowering error in the `schema` area. Both normalized before" (`CHANGELOG.md` line 76).
- **What is not said.**
  - The entry does not say what a user of the brace-less form should write instead. The answer can be inferred from the bullet above it ("Directives on an implicit-root schema are one `extend schema @...` line", line 75), but the two are not connected.
  - The refusal is described as "a lowering error", and the rustdoc says the function "Also returns a lowering error" beyond those of `lower_schema_sdl` (`crates/wesley-core/src/adapters/apollo.rs` lines 121-124). From the source, the check is made only inside `normalize_schema_sdl` (line 128), so by inference `wesley schema lower` and `wesley schema hash` still accept a document that `wesley normalize-sdl` now refuses with an error of the lowering kind. No page says so in those words. I did not run either command.
  - `docs/architecture.md` line 69, which this pull request does not touch, still lists "`schema @...` and `extend schema @...`" as the schema-level directive applications that are recorded. Read beside the new paragraph on line 71, `schema @...` can be taken for the brace-less form that is now refused by the normalizer.
- **Placement.** The entry sits under "Fixed" in "Unreleased" without a "Breaking" marker. The previous release marked a change that newly rejects inputs as "**Breaking:**" (`CHANGELOG.md` line 181). Issue 1110 allowed "a breaking or fixed heading" (`exhibits/issue-1110.md` line 38), and the bold lead sentence does the signalling here. I note it only because a reader who scans for the word would not find it.
- **Effect on the reader.** A consumer whose input is newly refused learns that it fails and why, and must infer the replacement spelling. A consumer who sees "lowering error" from `normalize-sdl` and success from `schema lower` on one file may be puzzled. The pull request reports that no tracked file is newly refused (11 refused "by both", `exhibits/pr-body.md` line 49).

### W-F-5. The list of affected repository files reads as complete, and two similar files are not accounted for by name

- **Status:** CONFIRMED as a "cannot tell from this". **Basis:** SOURCE.
- **What the reader meets.** `CHANGELOG.md` line 73 says "In this repository that is" one file and "four files under `test/fixtures/composition/` (`collision`, `core`, `core-dup` and `core-ext`)". Two more files in that directory begin with the same directives: `test/fixtures/composition/protocol.graphql` and `test/fixtures/composition/game.graphql` (line 1 of each: `extend schema @wes_package(...)`).
- **What the material offers.** Only the aggregate: "11 are refused by both (operation documents and invalid fixtures)" (`exhibits/pr-body.md` line 49). Both files use a type they do not define (`Widget`), so they may well be among the eleven, but the eleven are not listed and I ran nothing.
- **Effect on the reader.** An owner checking the changelog's list against the directory finds six look-alike files and four names, and cannot settle the difference from the page. No consumer action depends on it.

## Things I checked and found clear

- **Proposed against shipped.** The first commit's message says the hash change "is a public contract decision pending in flyingrobots/wesley#1110, so this PR stays draft" (commit `d51e983c`). That is history; the head commit, the description and the changelog all speak of the decision as made, and the description records that the earlier assertion "contradicted #1110 and is replaced" (`exhibits/pr-body.md` line 70). I was not confused about which is current.
- **Release.** The changelog entry is under "Unreleased" and names `0.4.0-alpha.3` (`CHANGELOG.md` line 72), matching D1 and D2 (`exhibits/issue-1110.md` lines 102-103). Nothing in the material claims a release was made.
- **Registry hash.** That roots do not reach `compute_registry_hash` is said in the description, the changelog, the README and the architecture page, each with the tracking issue. A consumer of the registry hash is not led to think it now distinguishes roots.
- **The worked example.** Listings 3 and 4 in `crates/wesley-core/README.md` agree with the golden pair `test/fixtures/normalized-sdl/schema-definition.graphql` and `.normalized.graphql` in shape: roots from `schema` and `extend schema` in one definition, and a type named `Mutation` left unbound.
- **Red-first record.** The red commit's message lists what fails and why, and says why it was pushed together with the green commit (commit `92339db6`). A maintainer can reconstruct the order of work.

## Limits

- This is one simulated reader per perspective, reading once. It does not show what real readers would do.
- I verified no behavior. Every statement about what the normalizer does comes from reading source and test text, or from the pull request's own report.
- I did not assess whether the tests in the description's second table establish the contract rows; I checked only that the named tests exist in `normalized_schema_roots.rs` (thirteen test functions, as stated).
- I did not read `generated_contracts.rs`, the CLI test harness, or the root-resolution suite from pull request 1106.
- I did not examine whether the normal form's `extend schema @...` line with no `schema` definition is accepted by other GraphQL tools; a consumer who feeds normalized SDL to another parser might ask, and the material does not say.
- Unexamined: `docs/cli.md`, the repository `README.md`, and any downstream documentation that describes normalized SDL.
