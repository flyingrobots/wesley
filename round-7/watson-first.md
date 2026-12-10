# Watson first deposition: wesley-pr1104-r7

Case: wesley-pr1104-r7, round 7. Phase: blind first reading. Plain voice.
Reviewed head: 05f574c0e53d8d68bc42e6d016e943fa1cce66b7 (confirmed with `git rev-parse HEAD` in the subject worktree). Base: 713a6cd0eee2cf7679d3d77de7baad80008f1822.

## Prior exposure and basis

- Fresh context. I have no memory of earlier rounds. I did not read other roles' evidence, earlier case directories, or `exhibits/prior-findings.md` (present in the exhibits directory but not named for me in the header; left unread to keep this reading blind).
- The test comments in the tree name earlier Baker Street findings (for example "round 6 ... finding F-6"). I read those comments as part of the source; they told me only that earlier rounds existed.
- Read: the role packet; `exhibits/pr-body.md`, `exhibits/issue-1035.md`, `exhibits/issue-1110.md`; the diff of the range for `CHANGELOG.md`, `crates/wesley-core/README.md`, `docs/architecture.md`, `docs/testing-standard.md`, `apollo.rs`, `schema_roots.rs`, the CLI test and the new fixtures; the full files `normalized_schema_definition.rs`, `schema_directive_spelling.rs`, `normalized_schema_description.rs`; lines 150-393 of `generated_contracts.rs`; `implicit_root_types` in `schema_roots.rs`; the test names in `normalized_schema_roots.rs` and `normalized_schema_directive_arguments.rs`; `git log` and `git diff --numstat` of the range; the CHANGELOG heading list.
- Ran: read-only git and grep commands only. No build, no tests, no wesley binary. Nothing here is EXECUTED.
- Not inspected: `normalized_literal.rs`, `normalized_sdl.rs`, the bodies of most core tests, the root model code beyond `implicit_root_types`, `docs/cli.md`, issues other than 1035 and 1110.

## Audiences and what each needs to know

### Repository owner (decides the digest contract and merges)

Question: can I tell what I am accepting, and does it match what I decided in #1110?

Yes, mostly. The PR body opens with the decision it implements, Table 1 gives the normal form in five rows, "Digest compatibility" says which commands change digests and which do not, and Table 2 maps every #1110 row to named tests. I could find each named test in the tree. The size and the two refusal families are disclosed, with follow-up issues for what is left out.

Two things I had to work out for myself:

1. The digest change is wider than "schemas with explicit root bindings". The third comment on #1110 (2026-12-10T05:53:31Z) says so and asks the owner to object before merge if the wider scope was not meant. The exhibit has no reply. The PR body states the wider scope plainly ("or that has a schema-level directive or a description"), so the owner can see it, but the body does not say that a question to the owner is still open. Contract row 8 of #1110 ("schema-level directives and descriptions: no silent information loss") requires keeping those parts, and keeping them must change the digest, so I read the decision as already covering the wider scope. See W-F-2.
2. #1110 requires "joint regression coverage" for #1106 root resolution and normalization. The PR body does not use that phrase or point at the tests that meet it. I could infer it: the rooted family test in `generated_contracts.rs` compares `list_schema_operations_sdl` output (the #1040 root model) before and after normalization over 343 documents, and the "Alternatives rejected" section says that test caught a break under the #1040 root model. An owner ticking off the #1110 obligations would have to make the same inference. See W-F-3.

### Maintainers of wesley-core

Question: can I tell where the behavior lives and what rule it follows?

Yes. `docs/architecture.md` names the rule (#1110), the four ways the schema definition follows it, the files (`domain/normalized_schema_definition.rs`, `adapters/apollo/schema_directive_spelling.rs`, `schema_definition_form` in `adapters/apollo/schema_roots.rs`), and the places where the rule is not yet met, each with an issue. The doc comment on `normalize_schema_sdl` lists the new errors. I checked these statements against the code I read:

- No binding is written when the resolved roots equal `implicit_root_types` and there is no description; otherwise a `schema` definition lists every root in query, mutation, subscription order (`schema_roots.rs` `schema_definition_form`; `normalized_schema_definition.rs` lines 65-90). Matches.
- Directives sorted by name with a stable sort, so repeats stay in document order; arguments and object fields in name order through `BTreeMap` (lines 95-113; `schema_directive_spelling.rs`). Matches.
- Repeated argument name, repeated object field, and nesting past 64 are refused in the `directive` area before insertion into the map (`schema_directive_spelling.rs` lines 97-102, 171-173, 35-44). Matches.
- Two `schema` definitions and a definition with no roots are refused in the `schema` area. Matches.
- The block-string rule in `block_string_holds` matches the list in CHANGELOG and the PR body (ends in quote or backslash, blank first or last line, all later lines indented, control characters other than tab and line feed, contains `"""`). The empty string is written as a block string, and the new test distinguishes it from no description.

Small wording difference, no consequence found: `docs/architecture.md` and the `normalize_schema_sdl` doc comment say the implicit defaults are the object types of those names "the document declares"; the README says "defines or extends". `implicit_root_types` counts both definitions and extensions, so "declares" is meant in the broad sense.

### Consumers who store normalized-SDL digests or read normalized SDL

Question: do I need to change anything, and can I tell from the CHANGELOG?

Yes, I can tell. The entry is under `[Unreleased]` / `### Fixed`, starts with a bold "Normalized SDL digests change for some schemas", and says "Re-pin any stored digest of such a schema." It names which schemas change (effective roots differ from the defaults, with examples; any schema-level directive; any description), which do not (implicit or default-equal roots with neither), and that `wesley schema hash` / `compute_registry_hash` do not change. The new refusals are marked "Breaking" and give the workaround (`extend schema @directive`). Number spelling is named as unchanged with an issue.

A consumer who scans only `### Changed` or looks for a "Breaking" section heading would miss this, because the breaking refusals sit inside a `### Fixed` bullet. The bold lead text makes this unlikely to be missed by someone reading the entry. I record this as an observation, not a finding.

## Findings

### W-F-1: PR body test-and-fixture line count is stale

- Related: PR body, section "Size".
- Status: CONFIRMED. Basis: SOURCE.
- Evidence: the PR body says "1,118 lines in 7 test and fixture files". `git diff --numstat 713a6cd0..05f574c0` gives additions of 5 (`cli/schema.rs`), 229 (`generated_contracts.rs`), 175 (`normalized_schema_description.rs`), 318 (`normalized_schema_directive_arguments.rs`), 376 (`normalized_schema_roots.rs`), 24 and 19 (fixtures): 1,146. The difference, 28, equals the size of the test added in 7671f931. The other two counts in that sentence (565 added and 107 removed in 7 production files; 71 documentation lines) match numstat.
- Impact: none identified. No reader takes a different action because of 28 lines.
- Severity: INFORMATIONAL. Origin: INTRODUCED (by the description edit not following 7671f931). Disposition: ACCEPTED or FOLLOW_UP at the front office's choice; cannot be REQUIRED_REPAIR.

### W-F-2: The owner's confirmation of the wider digest scope is asked for and not recorded

- Related: #1110 third comment; PR body "Digest compatibility".
- Status: CONFIRMED that the question was asked and that the exhibit shows no answer. Whether an answer exists elsewhere: UNKNOWN. Basis: SOURCE (exhibit).
- Evidence: #1110 comment of 2026-12-10T05:53:31Z: "If that wider scope is not what you meant to accept, say so before #1104 merges." No later comment in `exhibits/issue-1110.md`.
- Impact: if the owner did not mean to accept digest changes for schemas with schema-level directives or descriptions, merging would change those digests (in this repository: `qw.graphql` and four composition fixtures, none pinned). My reading is that contract row 8 already requires this, so the decision covers it.
- Severity: INFORMATIONAL. Disposition: none required from the author; the owner's merge decision answers it. Decision relevance: the requested decision is "under the decision recorded in #1110"; the front office may want to note that this question is open.

### W-F-3: The #1110 "joint regression coverage" obligation is not mapped to tests in the PR body

- Related: #1110 decision comment ("#1104 and #1106 get joint regression coverage for root resolution and normalization"); acceptance criterion 4 of this case.
- Status: CONFIRMED as a gap in the description. Basis: SOURCE. Whether the coverage itself exists: I believe so (INFERENCE) from the rooted family test in `generated_contracts.rs` lines 240-321, which runs `list_schema_operations_sdl` on source and normalized text, and from `operations_compile_the_same_against_normalized_custom_roots`; not EXECUTED.
- Impact: the owner checking the #1110 obligations finds rows for the invariant table but no row or sentence for joint coverage, and must infer it. No wrong action identified; the cost is a slower check.
- Severity: LOW. Disposition: FOLLOW_UP (PR_BODY), unless the front office judges criterion 4 to need an explicit pointer.

## Observations without findings

- Test counts in the PR body (15, 7, 12) match `#[test]` counts in the three new files.
- The PR body calls three tests in `normalized_schema_directive_arguments.rs` "the three literal-kind tests"; the file has five tests whose names concern literal kind (single enum for a list, single input object for a list, enum at a custom scalar, wide integer, enum on an undeclared directive). Not consequential.
- The test comment in `normalized_schema_description.rs` argues that injectivity plus the fixed point shows the description reads back unchanged. Taken over the test set alone this needs the read-back value to be in the set; it holds in general because `render_description` is injective by construction (distinct prefixes for the two forms, each one-to-one). The claim is sound with the code; the test alone does not show it for values outside the set.

## Limits

- Source reading only. I did not run the tests, the differential digest run, or the CLI; every claim in the PR body about counts of passing tests, red commits, calibration runs and the 46-file differential remains REPORTED.
- I did not read `normalized_literal.rs` or the changes to `normalized_sdl.rs`, so I cannot say from my own reading that the move is behavior-preserving.
- This is a simulated reader assessment, not a usability study.

Summary: I can follow this change and know what to do as owner, maintainer and consumer. The two points I had to infer are W-F-2 and W-F-3; neither leads me to a wrong action.
