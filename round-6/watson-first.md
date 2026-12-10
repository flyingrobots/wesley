# Watson: first deposition, case wesley-pr1104-r6

Role: Watson, blind first reading. Phase: round 6 initial inquiry. Plain voice.
Sealed head: 9990ec6c9652274682640b3d2498df6e3b1ba11a (confirmed with
`git rev-parse HEAD` in the subject worktree). Range
713a6cd0eee2cf7679d3d77de7baad80008f1822..9990ec6c9652274682640b3d2498df6e3b1ba11a.

## Prior exposure

None to this pull request, its earlier rounds, or other roles' testimony. I did
not read exhibits/prior-findings.md, the r4 or r5 case directories, or any other
role's directory. General knowledge of GraphQL (October 2021 specification) only.

## What I read

All basis SOURCE (inspection of bytes at the sealed head or in the exhibits).
Nothing was built or run.

- exhibits/pr-body.md, exhibits/issue-1035.md, exhibits/issue-1110.md.
- `git diff --stat` of the range, and the full diff of `CHANGELOG.md`,
  `docs/architecture.md`, `docs/testing-standard.md`,
  `crates/wesley-core/README.md`, `crates/wesley-bin/tests/cli/schema.rs`,
  `crates/wesley-core/src/adapters/apollo.rs`,
  `crates/wesley-core/src/adapters/apollo/schema_roots.rs`,
  `crates/wesley-core/src/domain/normalized_sdl.rs`,
  `crates/wesley-core/src/domain/mod.rs`,
  `crates/wesley-core/tests/generated_contracts.rs`.
- In full at head: `domain/normalized_schema_definition.rs`,
  `domain/normalized_literal.rs`, `adapters/apollo/schema_directive_spelling.rs`,
  the fixture pair `test/fixtures/normalized-sdl/schema-definition*.graphql`,
  `tests/normalized_schema_roots.rs` lines 1-320.
- Test names in `normalized_schema_description.rs` and
  `normalized_schema_directive_arguments.rs` (grep only, bodies not read).
- `resolve_root_types` and `implicit_root_types` in `schema_roots.rs`
  (lines 180-260), `render_directives` in `normalized_sdl.rs` (lines 270-360),
  `lower_schema_sdl` and `parse_and_lower`.
- A grep for other documentation of `normalize-sdl` / normalized SDL
  (`docs/cli.md`, `docs/getting-started.md`, `crates/wesley-bin/src/help.rs`):
  none describes schema-definition behavior, so none is stale.

Not read: the bodies of the description and directive-argument tests, test
`operations_compile_the_same_against_normalized_custom_roots`, Rust standard and
testing standard in full, the #1040/#1106 diff itself.

## Audience and the two questions

### Repository owner (decides the digest contract and merges)

"Can I tell from this?" Mostly yes. The description states the decision it
implements, gives the normal form as a table (Table 1), maps each row of the
#1110 contract table to named tests (Table 2), lists which digests move and
which do not, names the six fixtures whose digest moved, and lists every
deferred gap with its issue. The test counts I could check by grep match the
description (15 in `normalized_schema_roots.rs`, 6 in
`normalized_schema_description.rs`, 12 in `normalized_schema_directive_arguments.rs`,
4 new family tests, 1 CLI golden), and the size figures add up against the
diff stat (565 production lines added, 1,118 test and fixture lines, 71 doc
lines). The 2,801 distinct descriptions figure in `docs/testing-standard.md`
matches 1+7+49+343+2401 for 7 non-empty pieces up to length 4.

"Do I need to do anything?" Two things are not clear from the description; see
W-F-1 and W-F-2.

### Maintainers of wesley-core

I can follow where the logic lives. `schema_definition_form` chooses the form,
`normalized_schema_definition.rs` renders it, `schema_directive_spelling.rs`
spells directive literals from source. Doc comments on each state their
contract and the refusals. `normalize_schema_sdl` now calls
`parse_document` + `lower_document` directly instead of `lower_schema_sdl`;
I checked `lower_schema_sdl` is exactly that pair, so the rustdoc claim that it
"propagates the parse and lowering errors from `lower_schema_sdl`" still holds.
The literal renderer moved to `normalized_literal.rs` is the same logic, with
the slice index rewritten as `get(1..)`; I see no behavior change below the
schema level, consistent with the CHANGELOG's "Below the schema level nothing
changed".

Small wording difference, no consequence I can name: `docs/architecture.md`
says the defaults are the object types "the document declares", while the
README and the code (`implicit_root_types`) include types the document only
extends.

### Consumers who store normalized-SDL digests or read normalized SDL

"Do I need to change anything?" The CHANGELOG answers: re-pin a stored
`normalize-sdl --hash` / `compute_content_hash` digest for a schema with
non-default effective roots, a schema-level directive, or a schema description;
`schema hash` / `compute_registry_hash` do not move. It lists the shapes that
trigger the change and the new refusals, with a workaround for the brace-less
form (`extend schema @directive`). I could act on this.

The entry sits under `### Fixed` (CHANGELOG.md line 68) with an inline bold
"Breaking, new refusals" label, not under `### Changed`. Issue 1110 allowed
"a breaking or fixed heading", and the #1040 behavior change just above it uses
the same heading, so this follows house practice. Noted, not a finding.

Readers of normalized text will now see `extend schema @...` as a first line
for a source that wrote `schema @dir { query: Query }` with default roots
(test at `normalized_schema_roots.rs#L206-L233`). That is documented in the
CHANGELOG "Normal form" bullet and the README. Noted, not a finding.

## Findings

### W-F-1: the CHANGELOG's directive-refusal sentence has the wrong subject

- Related: acceptance criterion "documentation claims match the code";
  CHANGELOG disclosure of the new refusals.
- Status: CONFIRMED. Basis: SOURCE.
- Evidence: repo:CHANGELOG.md#L79@9990ec6c9652274682640b3d2498df6e3b1ba11a.
  The bullet says "The other commands (`schema lower`, `schema hash`,
  `schema operations`, `emit`) still accept both documents ...; #1128 tracks
  refusing them there too. They also fail, with a lowering error in the
  `directive` area, for a schema-level directive that repeats an argument name
  ...". The nearest antecedent of "They" is "the other commands". The intended
  subject is `normalize_schema_sdl` and `wesley normalize-sdl`, from the start of
  the bullet. The same bullet then says the other commands keep the last value
  ("and the other commands still do (flyingrobots/wesley#1138)"), so the
  paragraph contradicts itself on a first reading. The code agrees with the
  intended meaning: the refusal is only in `schema_directive_spellings`, which
  only `normalize_schema_sdl` calls (`apollo.rs` diff).
- Impact: a consumer reading the CHANGELOG to learn whether `schema lower`,
  `schema hash` or `emit` now refuse `@wes_cfg(mode: A, mode: B)` → may conclude
  they do, and skip checking schemas they feed to those commands, or expect an
  error that does not come. The end of the paragraph corrects it for a careful
  reader.
- Severity: LOW. Bounded misreading of one sentence; the correct statement is in
  the same paragraph.
- Prevalence: one sentence. Origin: INTRODUCED. Intentionality: NO (by the
  surrounding text). Disclosure: N/A.
- Suggested disposition: FOLLOW_UP or THIS_CHANGE at the front office's choice;
  Watson prescribes no repair in this phase.

### W-F-2: the description does not say which test carries the "#1104 and #1106 joint regression coverage" obligation

- Related: acceptance criterion 4 ("Root resolution from pull request 1106
  (issue 1040) and normalization hold together: joint regression coverage");
  exhibits/issue-1110.md line 135.
- Status: CONFIRMED (as a reader gap; not a claim that coverage is missing).
  Basis: SOURCE, INFERENCE.
- Evidence: exhibits/pr-body.md lines 35-50 ("The #1110 contract, row by row")
  map the eight table rows of #1110 to tests, but the joint-coverage sentence
  that follows the table in #1110 has no row. The coverage appears to exist:
  `rooted_schema` in repo:crates/wesley-core/tests/generated_contracts.rs
  (the diff's lines 168-226 region) generates state 3, an `extend schema`
  binding that replaces an implicit default (the #1040 rule, with a comment
  naming #1115), and the family tests compare `list_schema_operations_sdl`
  output before and after normalizing. Test
  `root_omitted_beside_a_default_named_type_stays_omitted_after_normalizing`
  cites #1040 in its oracle comment
  (`normalized_schema_roots.rs#L161-L178`). The description says the normalizer
  uses the #1040 model (pr-body.md line 15) but never says "this is the joint
  coverage".
- Impact: the owner, checking #1110's contract before merging, cannot tick that
  obligation from the description and must infer it from the test code. Wrong
  action risk: low; the likely result is a question, not a wrong merge.
- Severity: LOW. Origin: INTRODUCED (description). Intentionality: UNKNOWN.
  Disclosure: N/A.
- Suggested disposition: FOLLOW_UP (description wording), unless the front
  office finds the coverage itself inadequate, which is outside a reader's
  reading.

### W-F-3: the owner's answer on the wider digest scope is not on the record I was given

- Related: acceptance criterion 3 (digest change disclosed); the #1110 decision
  scope; audience "the repository owner".
- Status: HYPOTHESIS. Basis: SOURCE (exhibits only), INFERENCE.
- Evidence: exhibits/issue-1110.md lines 146-160: a comment posted after the
  decision tells the owner the digest change is wider than "schemas with
  explicit root bindings" (it covers every schema with a schema-level directive
  or a description, and in this repository mainly composition packages that
  begin `extend schema @wes_package(...)`), and asks: "If that wider scope is not
  what you meant to accept, say so before #1104 merges." The exhibit has no
  later reply. CHANGELOG.md#L72 states "James Ross decided this as option A",
  covering all three kinds of change. The description (pr-body.md lines 52-58)
  gives the full scope accurately but does not mention that a question to the
  owner is pending.
- Assessment: the #1110 contract's last row ("Schema extensions, schema-level
  directives and descriptions: no silent information loss") arguably already
  commits to this scope, so the owner may consider the question answered by the
  decision itself. I cannot tell from the material whether the owner has
  answered elsewhere.
- Impact if unanswered: the owner merges a digest change for `@wes_package`
  composition schemas believing the decision covered only root bindings, or a
  consumer re-pins on the CHANGELOG's attribution before the owner has agreed.
- Severity: UNKNOWN (depends on whether the owner has accepted; the change itself
  is disclosed accurately).
- Suggested disposition: INVESTIGATE (front office: check the live issue for an
  owner reply).

## Claims I checked and found sound (SOURCE)

- W-C-1: Table 1 of the description matches `schema_definition_form`
  (schema_roots.rs, new lines ~129-178) and `render_schema_definition`
  (normalized_schema_definition.rs#L65-L90): implicit + no description + no
  directives writes nothing; implicit + directives writes `extend schema @...`;
  otherwise one `schema` definition, roots in query, mutation, subscription
  order; two definitions or a definition with no resolved root is refused in the
  `schema` area. SUPPORTED.
- W-C-2: The three directive refusals and the 64-level bound are as described
  (schema_directive_spelling.rs#L14, #L35-L44, #L97-L102, #L171-L173). SUPPORTED.
- W-C-3: The README's Listing 4 is consistent with the renderer (types sorted by
  name, `Mutation` written as an ordinary type). SUPPORTED by reading; not run.
- W-C-4: The fixture golden `schema-definition.normalized.graphql` matches the
  testing-standard prose: description, both `@contact` applications and both
  bindings in one definition, `Mutation` not bound. SUPPORTED.
- W-C-5: Digest-comparison figures (29 same, 11 refused, 6 differ over 46 files),
  "118 meanings, 118 normal forms" and "69 accepted pairings" are REPORTED by
  the author; I did not run anything to check them.

## Limits

Read-only reader assessment of the description, CHANGELOG, README, architecture
and testing-standard text, checked against the source where a claim was
specific. No execution. I did not judge test strength, number behavior (out of
scope, #1137), or correctness of the block-string rule beyond reading it. This
is a simulated reader, not a usability study.

Overall: I could follow the change and, as a consumer, would know to re-pin
digests for schemas with non-default roots, schema directives or a description.
As the owner I could not tell from the description alone whether the wider
digest scope still awaits my answer (W-F-3), or which test is the joint #1040
coverage (W-F-2). One CHANGELOG sentence reads as the opposite of what the code
does until the end of its paragraph (W-F-1).
